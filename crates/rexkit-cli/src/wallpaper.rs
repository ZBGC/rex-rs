//! `rexkit wallpaper`: runs a program, such as your shell, with a picture behind its text.
//!
//! The program gets a terminal of its own. What it prints is passed on as it is, and the picture is put
//! back behind it, with the Kitty graphics protocol, whenever it scrolled or was cleared.

#![allow(clippy::redundant_pub_crate)] // `unreachable_pub` asks for `pub(crate)`.

use crate::Result;
use image::{imageops::FilterType, DynamicImage, ImageReader};
use rustix::{
    event::{poll, PollFd, PollFlags},
    fs::{Mode, OFlags},
    process::{ioctl_tiocsctty, setsid},
    pty::{grantpt, openpt, ptsname, unlockpt, OpenptFlags},
    termios::{isatty, tcgetattr, tcgetwinsize, tcsetattr, tcsetwinsize, OptionalActions, Winsize},
};
use signal_hook::consts::{SIGHUP, SIGTERM, SIGWINCH};
use std::{
    env,
    fmt::Write as _,
    fs,
    io::{self, Read, Write},
    os::unix::{fs::DirBuilderExt, net::UnixStream, process::CommandExt, process::ExitStatusExt},
    path::{Path, PathBuf},
    process::{self, Command},
    thread,
    time::{SystemTime, UNIX_EPOCH},
};

/// Kitty's number for the picture. Any will do that the program doesn't use itself.
const ID: u32 = 771_001;

/// Below the text, and also below the background colors of cells.
const BEHIND: i32 = -1_073_741_825;

/// The longest side of the picture that is given to Rex. It keeps all of it in memory.
const LARGEST: u32 = 2560;

/// The first word of the command that this one starts, in the new terminal.
pub(crate) const INSIDE: &str = "wallpaper-inside";

struct Options<'a> {
    picture: &'a str,
    /// How much of the picture is taken away, in percent.
    dim: u8,
    light: bool,
    program: Vec<String>,
}

fn options<'a>(words: &[&'a str]) -> Result<Options<'a>> {
    let (mut picture, mut dim, mut light, mut program) = (None, 55, false, Vec::new());
    let mut words = words.iter();
    while let Some(&word) = words.next() {
        match word {
            "--" => program = words.by_ref().map(|&word| word.to_owned()).collect(),
            "--light" => light = true,
            "--dim" => {
                dim = words
                    .next()
                    .and_then(|amount| amount.parse().ok())
                    .filter(|amount| *amount <= 100)
                    .ok_or("--dim needs a number from 0, the whole picture, to 100, none of it")?;
            }
            _ if word.starts_with("--") => return Err(format!("unknown option {word}").into()),
            _ if picture.is_none() => picture = Some(word),
            _ => return Err(format!("put -- before the program: -- {word}").into()),
        }
    }
    if program.is_empty() {
        program.push(env::var("SHELL").unwrap_or_else(|_| "/bin/sh".to_owned()));
    }
    Ok(Options {
        picture: picture.ok_or("which picture? For example: rexkit wallpaper photo.jpg")?,
        dim,
        light,
        program,
    })
}

/// A directory that only this user can read, which is deleted in the end.
struct Scratch(PathBuf);

impl Scratch {
    fn new() -> Result<Self> {
        let now = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
        let path = env::temp_dir().join(format!("rexkit-wallpaper-{}-{now}", process::id()));
        fs::DirBuilder::new().mode(0o700).create(&path)?;
        Ok(Self(path))
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn read_picture(path: &Path, scratch: &Path) -> Result<DynamicImage> {
    let problem = |err: &dyn std::fmt::Display| format!("{}: {err}", path.display());
    let reader = ImageReader::open(path)
        .and_then(ImageReader::with_guessed_format)
        .map_err(|err| problem(&err))?;
    if reader.format().is_some() {
        return Ok(reader.decode().map_err(|err| problem(&err))?);
    }
    // macOS knows more kinds, such as the HEIC of iPhones.
    let png = scratch.join("converted.png");
    let converted = Command::new("sips")
        .args(["-s", "format", "png"])
        .arg(path)
        .arg("--out")
        .arg(&png)
        .output();
    if converted.is_ok_and(|output| output.status.success()) && png.exists() {
        return Ok(image::open(png).map_err(|err| problem(&err))?);
    }
    Err(problem(&"use a JPEG, PNG, WebP or GIF").into())
}

/// Moves each color toward black, or white, so that text on it can be read.
fn dim(picture: &DynamicImage, amount: u8, light: bool) -> image::RgbImage {
    // What is transparent becomes black or white too.
    let toward = if light { 255_u32 } else { 0 };
    let mut pixels = image::RgbImage::new(picture.width(), picture.height());
    for (to, from) in pixels.pixels_mut().zip(picture.to_rgba8().pixels()) {
        let keep = u32::from(from[3]) * u32::from(100 - amount.min(100));
        for (to, from) in to.0.iter_mut().zip(from.0) {
            let mixed = (u32::from(from) * keep + toward * (25_500 - keep)) / 25_500;
            *to = u8::try_from(mixed).unwrap_or(u8::MAX);
        }
    }
    pixels
}

/// The largest part in the middle of a picture that has the shape of the pane, as x, y, width and height.
fn crop(picture: (u32, u32), size: Winsize) -> (u32, u32, u32, u32) {
    let (mut wide, mut tall) = (u64::from(size.ws_xpixel), u64::from(size.ws_ypixel));
    if wide == 0 || tall == 0 {
        // Unknown. Most cells are twice as tall as wide.
        (wide, tall) = (u64::from(size.ws_col), u64::from(size.ws_row) * 2);
    }
    let (wide, tall) = (wide.max(1), tall.max(1));
    let part = |other: u32, by: u64, of: u64, most: u32| {
        u32::try_from((u64::from(other) * by / of).max(1)).map_or(most, |part| part.min(most))
    };
    let width = part(picture.1, wide, tall, picture.0);
    let height = part(picture.0, tall, wide, picture.1);
    (
        (picture.0 - width) / 2,
        (picture.1 - height) / 2,
        width,
        height,
    )
}

fn base64(data: &[u8]) -> String {
    const LETTERS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut text = String::new();
    for three in data.chunks(3) {
        let byte = |i: usize| u32::from(three.get(i).copied().unwrap_or(0));
        let bits = byte(0) << 16 | byte(1) << 8 | byte(2);
        for i in 0..4 {
            text.push(if i > three.len() {
                '='
            } else {
                char::from(LETTERS[(bits >> (18 - 6 * i) & 63) as usize])
            });
        }
    }
    text
}

#[derive(Default, Clone, Copy, PartialEq, Eq, Debug)]
enum State {
    #[default]
    Text,
    /// In a character, with this many bytes to go.
    Character(u8),
    Escape,
    Control,
    /// In a title, a picture, or the like, up to its end.
    Long,
    LongEscape,
}

/// Follows what the program prints, to know when the picture can be put back, and when it has to be sent again.
#[derive(Default)]
struct Follower {
    state: State,
    control: Vec<u8>,
    /// The screen was cleared, and the picture with it.
    cleared: bool,
    /// The program saved the cursor's place, and will go back to it. There is only one such place.
    saved: bool,
}

impl Follower {
    fn follow(&mut self, output: &[u8]) {
        for &byte in output {
            self.state = match (self.state, byte) {
                (State::Long | State::LongEscape, 0x07 | 0x18 | 0x1a)
                | (State::LongEscape, b'\\')
                | (State::Control, 0x18 | 0x1a) => State::Text,
                (State::Long, 0x1b) => State::LongEscape,
                (State::Long, _) => State::Long,
                (_, 0x1b) => State::Escape,
                (State::Escape | State::LongEscape, _) => self.escape(byte),
                (State::Control, 0x40..=0x7e) => {
                    self.control(byte);
                    State::Text
                }
                (State::Control, _) => {
                    if self.control.len() < 64 {
                        self.control.push(byte);
                    }
                    State::Control
                }
                (State::Character(left), 0x80..=0xbf) if left > 1 => State::Character(left - 1),
                (_, 0xc2..=0xdf) => State::Character(1),
                (_, 0xe0..=0xef) => State::Character(2),
                (_, 0xf0..=0xf4) => State::Character(3),
                _ => State::Text,
            };
        }
    }

    fn escape(&mut self, byte: u8) -> State {
        match byte {
            b'[' => {
                self.control.clear();
                return State::Control;
            }
            b']' | b'P' | b'_' | b'^' | b'X' => return State::Long,
            // Such as the choice of a character set, which has one more byte.
            0x20..=0x2f => return State::Escape,
            b'7' => self.saved = true,
            b'8' => self.saved = false,
            b'c' => (self.cleared, self.saved) = (true, false),
            _ => {}
        }
        State::Text
    }

    fn control(&mut self, last: u8) {
        match (self.control.as_slice(), last) {
            (b"" | b"0" | b"1" | b"2" | b"3" | b"22", b'J') => self.cleared = true,
            (b"!", b'p') => (self.cleared, self.saved) = (true, false),
            (b"", b's') => self.saved = true,
            (b"", b'u') => self.saved = false,
            (modes, b'h' | b'l') if modes.starts_with(b"?") => {
                for mode in modes[1..].split(|&byte| byte == b';') {
                    match mode {
                        // The other screen has its own saved place.
                        b"47" | b"1047" | b"1049" => (self.cleared, self.saved) = (true, false),
                        b"1048" => self.saved = last == b'h',
                        _ => {}
                    }
                }
            }
            _ => {}
        }
    }

    /// Whether something can be printed between what the program prints.
    fn between(&self) -> bool {
        self.state == State::Text && !self.saved
    }
}

struct Wallpaper {
    /// The picture's path, as the protocol wants it.
    path: String,
    size: (u32, u32),
}

impl Wallpaper {
    fn send(&self) -> String {
        format!("\x1b_Ga=t,t=f,f=100,i={ID},q=2;{}\x1b\\", self.path)
    }

    fn place(&self, pane: Winsize) -> String {
        let (x, y, wide, tall) = crop(self.size, pane);
        let (columns, rows) = (pane.ws_col, pane.ws_row);
        format!(
            "\x1b7\x1b[H\x1b_Ga=p,i={ID},p=1,z={BEHIND},x={x},y={y},w={wide},h={tall},c={columns},r={rows},C=1,q=2\x1b\\\x1b8"
        )
    }
}

/// Starts the program in the terminal that this process was given.
pub(crate) fn inside(program: &[&str]) -> Result<()> {
    let [name, args @ ..] = program else {
        return Err("no program".into());
    };
    setsid()?;
    ioctl_tiocsctty(io::stdin())?;
    Err(format!("{name}: {}", Command::new(name).args(args).exec()).into())
}

/// Runs the program, and returns what it exits with.
pub(crate) fn run(words: &[&str]) -> Result<u8> {
    let options = options(words)?;
    let terminal = io::stdin();
    if !isatty(&terminal) || !isatty(io::stdout()) {
        return Err("run this in a Rex pane".into());
    }
    let scratch = Scratch::new()?;
    let mut picture = read_picture(Path::new(options.picture), &scratch.0)?;
    if picture.width().max(picture.height()) > LARGEST {
        picture = picture.resize(LARGEST, LARGEST, FilterType::Triangle);
    }
    let file = scratch.0.join("picture.png");
    dim(&picture, options.dim, options.light).save(&file)?;
    let wallpaper = Wallpaper {
        path: base64(file.as_os_str().as_encoded_bytes()),
        size: (picture.width(), picture.height()),
    };
    drop(picture);

    let main = openpt(OpenptFlags::RDWR | OpenptFlags::NOCTTY)?;
    grantpt(&main)?;
    unlockpt(&main)?;
    let mut size = tcgetwinsize(io::stdout())?;
    let theirs = rustix::fs::open(
        ptsname(&main, Vec::new())?,
        OFlags::RDWR | OFlags::NOCTTY,
        Mode::empty(),
    )?;
    tcsetwinsize(&theirs, size)?;
    let before = tcgetattr(&terminal)?;
    tcsetattr(&theirs, OptionalActions::Now, &before)?;

    // The program must not keep our end of its terminal, or it would never end.
    rustix::io::fcntl_setfd(&main, rustix::io::FdFlags::CLOEXEC)?;
    let (signals, tell) = UnixStream::pair()?;
    let (stop, tell_stop) = UnixStream::pair()?;
    signal_hook::low_level::pipe::register(SIGWINCH, tell)?;
    signal_hook::low_level::pipe::register(SIGHUP, tell_stop.try_clone()?)?;
    signal_hook::low_level::pipe::register(SIGTERM, tell_stop)?;
    let mut child = Command::new(env::current_exe()?)
        .arg(INSIDE)
        .args(&options.program)
        .stdin(theirs.try_clone()?)
        .stdout(theirs.try_clone()?)
        .stderr(theirs)
        .spawn()?;

    let mut raw = before.clone();
    raw.make_raw();
    tcsetattr(&terminal, OptionalActions::Drain, &raw)?;
    let mut output = fs::File::from(main);
    let mut input = output.try_clone()?;
    // It ends with this process.
    thread::spawn(move || io::copy(&mut io::stdin().lock(), &mut input));

    let shown = show(&wallpaper, &mut output, &signals, &stop, &mut size);
    // Closes the program's terminal, if it still runs. The thread above has it too, so that isn't enough.
    if matches!(shown, Ok(false)) {
        if let Some(group) = i32::try_from(child.id())
            .ok()
            .and_then(rustix::process::Pid::from_raw)
        {
            let _ = rustix::process::kill_process_group(group, rustix::process::Signal::HUP);
        }
    }
    let mut last = String::new();
    write!(last, "\x1b_Ga=d,d=I,i={ID},q=2\x1b\\")?;
    let _ = print(last.as_bytes());
    let _ = tcsetattr(&terminal, OptionalActions::Drain, &before);
    if !shown? {
        return Ok(1);
    }
    let status = child.wait()?;
    let code = status
        .code()
        .unwrap_or_else(|| 128 + status.signal().unwrap_or(0));
    Ok(u8::try_from(code).unwrap_or(1))
}

fn print(data: &[u8]) -> io::Result<()> {
    let mut out = io::stdout().lock();
    out.write_all(data)?;
    out.flush()
}

/// Passes on what the program prints, up to its end. Returns false if this process has to stop before.
fn show(
    wallpaper: &Wallpaper,
    output: &mut fs::File,
    mut signals: &UnixStream,
    stop: &UnixStream,
    size: &mut Winsize,
) -> Result<bool> {
    let mut follower = Follower::default();
    let mut buffer = vec![0; 65536];
    let mut waiting = true;
    print((wallpaper.send() + &wallpaper.place(*size)).as_bytes())?;
    loop {
        let mut ready = [
            PollFd::new(&*output, PollFlags::IN),
            PollFd::new(signals, PollFlags::IN),
            PollFd::new(stop, PollFlags::IN),
        ];
        match poll(&mut ready, None) {
            Err(rustix::io::Errno::INTR) => continue,
            other => other?,
        };
        let [printed, resized, stopped] = ready.map(|one| !one.revents().is_empty());
        if stopped {
            return Ok(false);
        }
        let mut all = Vec::new();
        if resized {
            let _ = signals.read(&mut [0; 64])?;
            *size = tcgetwinsize(io::stdout())?;
            tcsetwinsize(&*output, *size)?;
            waiting = true;
        }
        if printed {
            match output.read(&mut buffer) {
                // Linux says so with an error.
                Ok(0) | Err(_) => return Ok(true),
                Ok(count) => {
                    follower.follow(&buffer[..count]);
                    all.extend_from_slice(&buffer[..count]);
                    waiting = true;
                }
            }
        }
        if waiting && follower.between() {
            if std::mem::take(&mut follower.cleared) {
                all.extend_from_slice(wallpaper.send().as_bytes());
            }
            all.extend_from_slice(wallpaper.place(*size).as_bytes());
            waiting = false;
        }
        print(&all)?;
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    fn after(output: &[&str]) -> (bool, bool) {
        let mut follower = Follower::default();
        for part in output {
            follower.follow(part.as_bytes());
        }
        (follower.between(), follower.cleared)
    }

    #[test]
    fn the_picture_stays_out_of_what_the_program_prints() {
        assert_eq!(after(&["hello\r\n"]), (true, false));
        for open in [
            "\x1b",
            "\x1b[1;3",
            "\x1b]0;title",
            "\x1b]0;title\x1b",
            "\x1b(",
        ] {
            assert_eq!(after(&[open]), (false, false), "{open:?}");
        }
        assert_eq!(after(&["\x1b]0;title\x1b", "\\"]), (true, false));
        assert_eq!(after(&["\x1b]0;[2J\x07"]), (true, false));
        let mut follower = Follower::default();
        for (byte, between) in "❯".bytes().zip([false, false, true]) {
            follower.follow(&[byte]);
            assert_eq!(follower.between(), between);
        }
        // Its saved place isn't replaced by ours.
        assert_eq!(after(&["\x1b7\x1b[9;9Hx"]), (false, false));
        assert_eq!(after(&["\x1b7\x1b[9;9Hx", "\x1b8"]), (true, false));
        assert_eq!(after(&["\x1b[s", "x", "\x1b[u"]), (true, false));
    }

    #[test]
    fn a_cleared_picture_is_sent_again() {
        for clear in [
            "\x1b[H\x1b[2J",
            "\x1b[J",
            "\x1b[?1049h",
            "\x1b[?25;1049l",
            "\x1bc",
        ] {
            assert_eq!(after(&[clear]), (true, true), "{clear:?}");
            let start = &clear[..clear.len() - 1];
            assert_eq!(
                after(&[start, &clear[clear.len() - 1..]]),
                (true, true),
                "{clear:?}"
            );
        }
        assert_eq!(after(&["\x1b[2K\x1b[?25h"]), (true, false));
    }

    #[test]
    fn a_picture_is_cut_and_never_squeezed() {
        let pane = |columns, rows, wide, tall| Winsize {
            ws_col: columns,
            ws_row: rows,
            ws_xpixel: wide,
            ws_ypixel: tall,
        };
        assert_eq!(
            crop((1600, 900), pane(50, 50, 500, 1000)),
            (575, 0, 450, 900)
        );
        assert_eq!(crop((900, 1600), pane(50, 50, 0, 0)), (50, 0, 800, 1600));
        assert_eq!(
            crop((1000, 1000), pane(1, 1, 2000, 1000)),
            (0, 250, 1000, 500)
        );
        assert_eq!(crop((1, 1), pane(0, 0, 0, 0)), (0, 0, 1, 1));
    }

    #[test]
    fn a_picture_is_dimmed_for_dark_and_light_text() {
        let picture = DynamicImage::ImageRgba8(image::RgbaImage::from_pixel(
            1,
            1,
            image::Rgba([200, 100, 0, 255]),
        ));
        assert_eq!(dim(&picture, 50, false).get_pixel(0, 0).0, [100, 50, 0]);
        assert_eq!(dim(&picture, 0, false).get_pixel(0, 0).0, [200, 100, 0]);
        assert_eq!(dim(&picture, 100, true).get_pixel(0, 0).0, [255; 3]);
    }

    #[test]
    fn options_and_paths() {
        let parsed = options(&["a.jpg", "--dim", "20", "--", "vim", "--clean"]).unwrap();
        assert_eq!((parsed.picture, parsed.dim), ("a.jpg", 20));
        assert_eq!(parsed.program, ["vim", "--clean"]);
        for wrong in [
            &["a.jpg", "--dim", "101"][..],
            &["a.jpg", "vim"],
            &["--dim"],
            &[],
        ] {
            assert!(options(wrong).is_err(), "{wrong:?}");
        }
        assert_eq!(base64(b"/tmp/a"), "L3RtcC9h");
        assert_eq!(base64(b"ab"), "YWI=");
        assert_eq!(base64(b"a"), "YQ==");
    }
}
