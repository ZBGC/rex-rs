//! What the picture proxy does to a block's screen on Windows. It is the same as `screen` in the
//! Perl launcher of `rexkit.lua`, which macOS and Linux use.
//!
//! Pictures use the kitty graphics protocol. The block prints a placeholder for each cell, in a
//! color that is the picture's number, and Rex's Lua lets everything but the placeholder itself
//! through. `kit.image` says in a file of that number what the picture is.

#![allow(clippy::redundant_pub_crate)] // `unreachable_pub` asks for `pub(crate)`.

use std::{collections::HashMap, fs, io::BufRead, path::PathBuf};

/// The first bytes say which block this is.
const PREAMBLE: usize = 17;
/// Each drawing ends in this way.
const END: &[u8] = b"\x1b[?2026l";
const BEGIN: &[u8] = b"\x1b[?2026h";
/// Don't hold more than this for the end of a drawing.
const MOST: usize = 8_000_000;
/// What the block prints for the placeholder, U+FFFD, and what the protocol wants, U+10EEEE.
const STAND_IN: &[u8] = "\u{fffd}".as_bytes();
const PLACEHOLDER: &[u8] = "\u{10eeee}".as_bytes();

/// The screen of one block, on its way to Rex.
pub(crate) struct Screen {
    /// Where `kit.image` says what the pictures are.
    dir: PathBuf,
    held: Vec<u8>,
    begun: bool,
    /// The picture behind the block, or 0.
    behind: u64,
    /// The size in which each picture was last sent.
    sent: HashMap<u64, String>,
    /// The picture on the screen of each group, such as the frames of a video.
    group: HashMap<String, u64>,
}

impl Screen {
    pub(crate) fn new(dir: PathBuf) -> Self {
        Self {
            dir,
            held: Vec::new(),
            begun: false,
            behind: 0,
            sent: HashMap::new(),
            group: HashMap::new(),
        }
    }

    /// Takes what the block wrote, and returns what to give Rex now.
    pub(crate) fn push(&mut self, data: &[u8]) -> Vec<u8> {
        self.held.extend_from_slice(data);
        let mut out = Vec::new();
        if !self.begun {
            if self.held.len() < PREAMBLE {
                return out;
            }
            out.extend(self.held.drain(..PREAMBLE));
            self.begun = true;
        }
        if let Some(end) = rfind(&self.held, END) {
            let drawing: Vec<u8> = self.held.drain(..end + END.len()).collect();
            self.send(&drawing, &mut out);
        }
        let unfinished = find(&self.held, BEGIN).is_some() || ends_in_an_escape(&self.held);
        if !unfinished || self.held.len() > MOST {
            let rest = std::mem::take(&mut self.held);
            self.send(&rest, &mut out);
        }
        out
    }

    /// What is left when the block closes.
    pub(crate) fn finish(&mut self) -> Vec<u8> {
        std::mem::take(&mut self.held)
    }

    /// Adds `text` to `out`, with the pictures that it shows.
    fn send(&mut self, text: &[u8], out: &mut Vec<u8>) {
        let (mut pictures, mut after) = (Vec::new(), Vec::new());
        for id in shown(text) {
            self.picture(id, &mut pictures, &mut after);
        }
        out.append(&mut pictures);
        let mut rest = text;
        while let Some(at) = find(rest, STAND_IN) {
            let end = at + STAND_IN.len();
            out.extend_from_slice(&rest[..at]);
            if rest.get(end).is_some_and(|&byte| starts_a_mark(byte)) {
                out.extend_from_slice(PLACEHOLDER);
            } else {
                out.extend_from_slice(STAND_IN);
            }
            rest = &rest[end..];
        }
        out.extend_from_slice(rest);
        out.append(&mut after);
    }

    /// The first line of the file that says what the picture `id` is.
    fn wanted(&self, id: u64) -> Option<String> {
        let file = fs::File::open(self.dir.join(id.to_string())).ok()?;
        let mut line = String::new();
        std::io::BufReader::new(file).read_line(&mut line).ok()?;
        Some(line)
    }

    /// What has to go before the text with the picture `id`, and what after it.
    fn picture(&mut self, id: u64, before: &mut Vec<u8>, after: &mut Vec<u8>) {
        let Some(wanted) = self.wanted(id) else {
            return;
        };
        let mut words = wanted.splitn(6, ' ');
        let mut word = || words.next().unwrap_or_default();
        let (columns, rows, old, group, back, path) =
            (word(), word(), word(), word(), word(), word());
        // What is behind the whole block, below its text. It's sent once.
        let back: u64 = back.parse().unwrap_or(0);
        if back != self.behind {
            if self.behind != 0 {
                delete(after, self.behind);
            }
            self.behind = 0;
            if let Some(its) = (back != 0).then(|| self.wanted(back)).flatten() {
                let mut words = its.splitn(3, ' ');
                let mut word = || words.next().unwrap_or_default();
                let (wide, tall, file) = (word(), word(), word());
                if let Ok(picture) = fs::read(file) {
                    self.behind = back;
                    before.extend_from_slice(b"\x1b7\x1b[H");
                    let keys =
                        format!("a=T,i={back},c={wide},r={tall},z=-1073741825,C=1,f=100,q=2,");
                    transmit(before, keys, &picture);
                    before.extend_from_slice(b"\x1b8");
                }
            }
        }
        let size = format!("c={columns},r={rows}");
        match self.sent.get_mut(&id) {
            Some(sent) if *sent == size => return,
            Some(sent) => {
                let place =
                    format!("\x1b_Ga=d,d=i,i={id},q=2\x1b\\\x1b_Ga=p,U=1,i={id},{size},q=2\x1b\\");
                before.extend_from_slice(place.as_bytes());
                *sent = size;
                return;
            }
            None => {}
        }
        let Ok(picture) = fs::read(path) else {
            return;
        };
        self.sent.insert(id, size.clone());
        // Of a group, Rex keeps only the one on the screen. The last one goes once this one is
        // there, so that nothing flickers.
        if group != "-" {
            if let Some(last) = self.group.insert(group.to_owned(), id) {
                if last != id {
                    delete(after, last);
                    self.sent.remove(&last);
                }
            }
        }
        if let Ok(old @ 1..) = old.parse::<u64>() {
            delete(before, old);
        }
        transmit(
            before,
            format!("a=T,U=1,i={id},{size},f=100,q=2,"),
            &picture,
        );
    }
}

fn delete(to: &mut Vec<u8>, id: u64) {
    to.extend_from_slice(format!("\x1b_Ga=d,d=I,i={id},q=2\x1b\\").as_bytes());
}

/// Sends a PNG file, in parts of 4096 bytes of Base64.
fn transmit(to: &mut Vec<u8>, mut keys: String, picture: &[u8]) {
    let data = base64(picture);
    let mut parts = data.chunks(4096).peekable();
    while let Some(part) = parts.next() {
        let more = u8::from(parts.peek().is_some());
        to.extend_from_slice(format!("\x1b_G{keys}m={more};").as_bytes());
        to.extend_from_slice(part);
        to.extend_from_slice(b"\x1b\\");
        keys.clear();
    }
}

fn base64(data: &[u8]) -> Vec<u8> {
    const LETTERS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut text = Vec::with_capacity(data.len().div_ceil(3) * 4);
    for three in data.chunks(3) {
        let mut bytes = [0; 4];
        bytes[1..=three.len()].copy_from_slice(three);
        let bits = u32::from_be_bytes(bytes);
        for at in 0..4 {
            text.push(if at <= three.len() {
                LETTERS[(bits >> (18 - 6 * at)) as usize & 63]
            } else {
                b'='
            });
        }
    }
    text
}

fn find(text: &[u8], part: &[u8]) -> Option<usize> {
    text.windows(part.len()).position(|window| window == part)
}

fn rfind(text: &[u8], part: &[u8]) -> Option<usize> {
    text.windows(part.len()).rposition(|window| window == part)
}

/// Whether the last escape sequence may still go on.
fn ends_in_an_escape(text: &[u8]) -> bool {
    let tail = text
        .iter()
        .rev()
        .find(|byte| !matches!(byte, b'[' | b'?' | b'0'..=b'9' | b';'));
    tail == Some(&0x1b)
}

/// The first byte of a mark that numbers a row or column.
const fn starts_a_mark(byte: u8) -> bool {
    matches!(byte, 0xcc | 0xcd | 0xd2..=0xdf | 0xe0 | 0xe1)
}

/// A screen as text, with spaces where the pictures are, as `picture::without_pictures` does it.
#[cfg(windows)]
pub(crate) fn without_pictures(screen: &str) -> String {
    let mut text = String::new();
    let mut inside = false;
    for c in screen.chars() {
        if c == '\u{10eeee}' {
            text.push(' ');
            inside = true;
        } else if !(inside && starts_a_mark(c.encode_utf8(&mut [0; 4]).as_bytes()[0])) {
            text.push(c);
            inside = false;
        }
    }
    let rows: Vec<&str> = text.lines().map(str::trim_end).collect();
    rows.join("\n").trim_end().to_owned()
}

/// The numbers of the pictures in `text`: the foreground color before a placeholder.
fn shown(text: &[u8]) -> Vec<u64> {
    let mut found = Vec::new();
    for at in 1..text.len() {
        let end = at + STAND_IN.len();
        if text[at - 1] != b'm'
            || !text[at..].starts_with(STAND_IN)
            || !text.get(end).is_some_and(|&byte| starts_a_mark(byte))
        {
            continue;
        }
        let codes = &text[..at - 1];
        let start = codes
            .iter()
            .rposition(|byte| !matches!(byte, b'0'..=b'9' | b';'))
            .map_or(0, |other| other + 1);
        let codes = &codes[start..];
        if let Some(id) = (0..codes.len()).find_map(|from| color(&codes[from..])) {
            found.push(id);
        }
    }
    found
}

/// The number that `38;2;R;G;B` at the start of `codes` stands for.
fn color(codes: &[u8]) -> Option<u64> {
    let mut parts = codes.strip_prefix(b"38;2;")?.split(|&byte| byte == b';');
    let mut number = || -> Option<u64> { std::str::from_utf8(parts.next()?).ok()?.parse().ok() };
    let (red, green, blue) = (number()?, number()?, number()?);
    red.checked_mul(65536)?
        .checked_add(green.checked_mul(256)?)?
        .checked_add(blue)
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use std::path::Path;

    const HEAD: &[u8] = b"0123456789abcdefg";

    struct Folder(PathBuf);

    impl Folder {
        fn new(name: &str) -> Self {
            let dir =
                std::env::temp_dir().join(format!("rexkit screen {name} {}", std::process::id()));
            fs::create_dir_all(&dir).unwrap();
            Self(dir)
        }

        /// A picture as `kit.image` announces it, in a file whose name has a space.
        fn want(&self, id: u64, size: (u32, u32), old: u64, group: &str, back: u64) {
            let png = self.0.join("a picture.png");
            fs::write(&png, b"PNG").unwrap();
            let line = format!(
                "{} {} {old} {group} {back} {}",
                size.0,
                size.1,
                png.display()
            );
            fs::write(self.0.join(id.to_string()), line).unwrap();
        }

        fn path(&self) -> &Path {
            &self.0
        }
    }

    impl Drop for Folder {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn screen(folder: &Folder) -> Screen {
        let mut screen = Screen::new(folder.path().to_owned());
        assert_eq!(screen.push(HEAD), HEAD);
        screen
    }

    fn cell(id: u64) -> String {
        format!(
            "\x1b[38;2;{};{};{}m\u{fffd}\u{305}\u{305}\x1b[39m",
            id >> 16,
            id >> 8 & 255,
            id & 255
        )
    }

    fn drawing(text: &str) -> Vec<u8> {
        format!("\x1b[?2026h{text}\x1b[?2026l").into_bytes()
    }

    fn pushed(screen: &mut Screen, text: &str) -> String {
        String::from_utf8(screen.push(&drawing(text))).unwrap()
    }

    #[test]
    fn encodes_base64() {
        for (data, text) in [
            (&b""[..], ""),
            (b"f", "Zg=="),
            (b"fo", "Zm8="),
            (b"foo", "Zm9v"),
            (b"foobar", "Zm9vYmFy"),
            (b"\xff\xfe\xfd", "//79"),
        ] {
            assert_eq!(base64(data), text.as_bytes());
        }
    }

    #[test]
    fn splits_a_large_picture() {
        let mut out = Vec::new();
        transmit(&mut out, "a=T,".to_owned(), &vec![0; 3073]);
        let text = String::from_utf8(out).unwrap();
        assert!(text.starts_with("\x1b_Ga=T,m=1;AAAA"));
        assert!(text.ends_with("\x1b\\\x1b_Gm=0;AA==\x1b\\"));
    }

    #[test]
    fn leaves_other_text_as_it_is() {
        let folder = Folder::new("plain");
        let mut screen = screen(&folder);
        let text = "a \u{fffd} b \x1b[38;2;1;2;3mc";
        assert_eq!(screen.push(text.as_bytes()), text.as_bytes());
    }

    #[test]
    fn waits_for_the_preamble_and_the_end_of_a_drawing() {
        let folder = Folder::new("parts");
        let mut screen = Screen::new(folder.path().to_owned());
        assert_eq!(screen.push(&HEAD[..5]), b"");
        assert_eq!(screen.push(&HEAD[5..]), HEAD);
        assert_eq!(screen.push(b"\x1b[?2026hhello"), b"");
        assert_eq!(
            screen.push(b"\x1b[?2026l\x1b[3"),
            b"\x1b[?2026hhello\x1b[?2026l"
        );
        assert_eq!(screen.push(b"1mred"), b"\x1b[31mred");
        assert_eq!(screen.push(b"\x1b"), b"");
        assert_eq!(screen.finish(), b"\x1b");
    }

    #[test]
    fn sends_a_picture_once_and_places_it_again_at_another_size() {
        let folder = Folder::new("once");
        folder.want(66051, (4, 2), 7, "-", 0);
        let mut screen = screen(&folder);
        let first = pushed(&mut screen, &cell(66051));
        let picture =
            "\x1b_Ga=d,d=I,i=7,q=2\x1b\\\x1b_Ga=T,U=1,i=66051,c=4,r=2,f=100,q=2,m=0;UE5H\x1b\\";
        assert!(
            first.starts_with(&format!("{picture}\x1b[?2026h")),
            "{first:?}"
        );
        assert!(first.contains("\u{10eeee}\u{305}\u{305}"), "{first:?}");
        assert!(!first.contains('\u{fffd}'));
        let again = pushed(&mut screen, &cell(66051));
        assert!(again.starts_with("\x1b[?2026h"), "{again:?}");

        folder.want(66051, (8, 4), 7, "-", 0);
        let resized = pushed(&mut screen, &cell(66051));
        assert!(resized
            .starts_with("\x1b_Ga=d,d=i,i=66051,q=2\x1b\\\x1b_Ga=p,U=1,i=66051,c=8,r=4,q=2\x1b\\"));
    }

    #[test]
    fn removes_the_last_of_a_group_after_the_next_is_there() {
        let folder = Folder::new("group");
        folder.want(1, (4, 2), 0, "clip9", 0);
        folder.want(2, (4, 2), 0, "clip9", 0);
        let mut screen = screen(&folder);
        pushed(&mut screen, &cell(1));
        let next = pushed(&mut screen, &cell(2));
        assert!(next.ends_with("\x1b[?2026l\x1b_Ga=d,d=I,i=1,q=2\x1b\\"));
        // It was forgotten, so it's sent again.
        assert!(pushed(&mut screen, &cell(1)).contains("a=T,U=1,i=1,"));
    }

    #[test]
    fn puts_a_picture_behind_the_block_and_takes_it_away() {
        let folder = Folder::new("behind");
        folder.want(5, (4, 2), 0, "-", 9);
        let png = folder.path().join("a picture.png");
        fs::write(folder.path().join("9"), format!("80 24 {}", png.display())).unwrap();
        let mut screen = screen(&folder);
        let first = pushed(&mut screen, &cell(5));
        assert!(first.starts_with(
            "\x1b7\x1b[H\x1b_Ga=T,i=9,c=80,r=24,z=-1073741825,C=1,f=100,q=2,m=0;UE5H\x1b\\\x1b8"
        ));
        folder.want(5, (4, 2), 0, "-", 0);
        let gone = pushed(&mut screen, &cell(5));
        assert!(gone.ends_with("\x1b[?2026l\x1b_Ga=d,d=I,i=9,q=2\x1b\\"));
    }

    #[cfg(windows)]
    #[test]
    fn prints_spaces_for_pictures() {
        let screen = "a\u{10eeee}\u{305}\u{30d}b\u{10eeee}\u{305}\u{30e}\n";
        assert_eq!(without_pictures(screen), "a b");
    }

    #[test]
    fn reads_the_color_among_other_codes() {
        let text = "\x1b[1;38;2;0;1;2;48;2;3;4;5m\u{fffd}\u{305}";
        assert_eq!(shown(text.as_bytes()), [258]);
        // Without a mark it isn't a placeholder.
        assert_eq!(
            shown("\x1b[38;2;0;1;2m\u{fffd} ".as_bytes()),
            Vec::<u64>::new()
        );
    }
}
