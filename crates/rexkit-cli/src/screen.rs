//! `screen` of the Perl launcher in `rexkit.lua`, for the picture proxy on Windows.
//!
//! The block prints a placeholder for each cell of a picture, in a color that is the picture's
//! number, and `kit.image` says in a file of that number what to send for it, in the kitty
//! graphics protocol.

#![allow(clippy::redundant_pub_crate)] // `unreachable_pub` asks for `pub(crate)`.

use std::{collections::HashMap, fs, path::PathBuf};

/// The first bytes say which block this is.
const PREAMBLE: usize = 17;
/// What begins and ends a drawing.
const BEGIN: &[u8] = b"\x1b[?2026h";
const END: &[u8] = b"\x1b[?2026l";
/// Don't hold more than this for the end of a drawing.
const MOST: usize = 8_000_000;
/// What the block prints, and what the protocol wants.
const STAND_IN: &[u8] = "\u{fffd}".as_bytes();
const PLACEHOLDER: &[u8] = "\u{10eeee}".as_bytes();

/// The screen of one block, on its way to Rex.
#[derive(Default)]
pub(crate) struct Screen {
    dir: PathBuf,
    /// What isn't given to Rex yet.
    pub(crate) held: Vec<u8>,
    begun: bool,
    /// The picture behind the block, or 0.
    behind: u32,
    /// The size in which each picture was last sent.
    sent: HashMap<u32, String>,
    /// The picture on the screen of each group, such as the frames of a video.
    group: HashMap<String, u32>,
}

impl Screen {
    pub(crate) fn new(dir: PathBuf) -> Self {
        Self {
            dir,
            ..Self::default()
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
        if let Some(end) = self.held.windows(END.len()).rposition(|part| part == END) {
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

    /// Adds `text` to `out`, with the pictures that it shows.
    fn send(&mut self, mut text: &[u8], out: &mut Vec<u8>) {
        let mut after = Vec::new();
        for id in shown(text) {
            self.picture(id, out, &mut after);
        }
        while let Some(at) = find(text, STAND_IN) {
            let (before, rest) = text.split_at(at);
            text = &rest[STAND_IN.len()..];
            let marked = text.first().is_some_and(|&byte| starts_a_mark(byte));
            out.extend_from_slice(before);
            out.extend_from_slice(if marked { PLACEHOLDER } else { STAND_IN });
        }
        out.extend_from_slice(text);
        out.append(&mut after);
    }

    /// What the file of the picture `id` says.
    fn wanted(&self, id: u32) -> Option<String> {
        fs::read_to_string(self.dir.join(id.to_string())).ok()
    }

    /// What has to go before the text with the picture `id`, and what after it.
    fn picture(&mut self, id: u32, before: &mut Vec<u8>, after: &mut Vec<u8>) {
        let Some(wanted) = self.wanted(id) else {
            return;
        };
        let mut words = wanted.splitn(6, ' ');
        let mut word = || words.next().unwrap_or_default();
        let (columns, rows, old, group, back, path) =
            (word(), word(), word(), word(), word(), word());
        // What is behind the whole block, below its text. It's sent once.
        let back = back.parse().unwrap_or(0);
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
        if let Some(sent) = self.sent.get_mut(&id) {
            if *sent != size {
                let place =
                    format!("\x1b_Ga=d,d=i,i={id},q=2\x1b\\\x1b_Ga=p,U=1,i={id},{size},q=2\x1b\\");
                before.extend_from_slice(place.as_bytes());
                *sent = size;
            }
            return;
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
        if let Ok(old @ 1..) = old.parse() {
            delete(before, old);
        }
        let keys = format!("a=T,U=1,i={id},{size},f=100,q=2,");
        transmit(before, keys, &picture);
    }
}

fn delete(to: &mut Vec<u8>, id: u32) {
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
        text.extend((0..4).map(|at| {
            if at <= three.len() {
                LETTERS[(bits >> (18 - 6 * at)) as usize & 63]
            } else {
                b'='
            }
        }));
    }
    text
}

fn find(text: &[u8], part: &[u8]) -> Option<usize> {
    text.windows(part.len()).position(|window| window == part)
}

/// Whether the last escape sequence may still go on.
fn ends_in_an_escape(text: &[u8]) -> bool {
    let mut back = text.iter().rev();
    back.find(|byte| !matches!(byte, b'[' | b'?' | b'0'..=b'9' | b';')) == Some(&0x1b)
}

/// The first byte of a mark that numbers a row or column.
const fn starts_a_mark(byte: u8) -> bool {
    matches!(byte, 0xcc | 0xcd | 0xd2..=0xdf | 0xe0 | 0xe1)
}

/// The numbers of the pictures in `text`: the foreground color before a placeholder.
fn shown(text: &[u8]) -> Vec<u32> {
    let mut found = Vec::new();
    for (at, byte) in text.iter().enumerate() {
        let next = text.get(at + 1..).unwrap_or_default();
        let mark = next.get(STAND_IN.len());
        if *byte == b'm' && next.starts_with(STAND_IN) && mark.is_some_and(|&m| starts_a_mark(m)) {
            let codes = text[..at].rsplit(|byte| !matches!(byte, b'0'..=b'9' | b';'));
            let codes = codes.into_iter().next().unwrap_or_default();
            found.extend((0..codes.len()).find_map(|from| color(&codes[from..])));
        }
    }
    found
}

/// The number that `38;2;R;G;B` at the start of `codes` stands for.
fn color(codes: &[u8]) -> Option<u32> {
    let mut parts = codes.strip_prefix(b"38;2;")?.split(|&byte| byte == b';');
    let mut number = || -> Option<u8> { std::str::from_utf8(parts.next()?).ok()?.parse().ok() };
    Some(u32::from_be_bytes([0, number()?, number()?, number()?]))
}

/// A screen as text, with spaces where the pictures are, as `picture::without_pictures` does it.
#[cfg(windows)]
pub(crate) fn without_pictures(screen: &str) -> String {
    let mut inside = false;
    let text: String = screen
        .chars()
        .filter_map(|c| {
            if c == '\u{10eeee}' {
                inside = true;
                return Some(' ');
            }
            inside &= starts_a_mark(c.encode_utf8(&mut [0; 4]).as_bytes()[0]);
            (!inside).then_some(c)
        })
        .collect();
    let rows: Vec<&str> = text.lines().map(str::trim_end).collect();
    rows.join("\n").trim_end().to_owned()
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    const HEAD: &[u8] = b"0123456789abcdefg";

    #[test]
    fn holds_back_what_is_not_finished() {
        let mut screen = Screen::default();
        for (data, out) in [
            (&HEAD[..5], &b""[..]),
            (&HEAD[5..], HEAD),
            (b"\x1b[?2026hhello", b""),
            (b"\x1b[?2026l\x1b[3", b"\x1b[?2026hhello\x1b[?2026l"),
            (b"1mred", b"\x1b[31mred"),
            (b"\x1b", b""),
        ] {
            assert_eq!(screen.push(data), out);
        }
        assert_eq!(screen.held, b"\x1b");
    }

    #[test]
    fn adds_the_pictures() {
        let dir = std::env::temp_dir().join(format!("rexkit screen {}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        // The path has a space, as a user's may.
        let png = dir.join("a picture.png");
        fs::write(&png, b"abc").unwrap();
        let png = png.display();
        fs::write(dir.join("9"), format!("80 24 {png}")).unwrap();
        let mut screen = Screen::new(dir.clone());
        screen.push(HEAD);

        let new = "\x1b_Ga=T,U=1,i=";
        let data = "f=100,q=2,m=0;YWJj\x1b\\";
        let behind = format!("\x1b7\x1b[H\x1b_Ga=T,i=9,c=80,r=24,z=-1073741825,C=1,{data}\x1b8");
        let gone = |id| format!("\x1b_Ga=d,d=I,i={id},q=2\x1b\\");
        // The picture, what its file says, and what goes before and after the drawing.
        for (id, says, before, after) in [
            (
                1,
                "4 2 7 - 0",
                format!("{}{new}1,c=4,r=2,{data}", gone(7)),
                String::new(),
            ),
            (1, "4 2 7 - 0", String::new(), String::new()),
            (
                1,
                "8 4 7 - 0",
                "\x1b_Ga=d,d=i,i=1,q=2\x1b\\\x1b_Ga=p,U=1,i=1,c=8,r=4,q=2\x1b\\".into(),
                String::new(),
            ),
            (
                2,
                "4 2 0 clip 0",
                format!("{new}2,c=4,r=2,{data}"),
                String::new(),
            ),
            (3, "4 2 0 clip 0", format!("{new}3,c=4,r=2,{data}"), gone(2)),
            // It was forgotten, so it's sent again.
            (2, "4 2 0 clip 0", format!("{new}2,c=4,r=2,{data}"), gone(3)),
            (
                4,
                "4 2 0 - 9",
                format!("{behind}{new}4,c=4,r=2,{data}"),
                String::new(),
            ),
            (4, "4 2 0 - 0", String::new(), gone(9)),
        ] {
            fs::write(dir.join(id.to_string()), format!("{says} {png}")).unwrap();
            let cell = |stand_in| format!("\x1b[38;2;0;0;{id}m{stand_in}\u{305}");
            let drawing = |cell| format!("\x1b[?2026h{cell} \u{fffd} \x1b[?2026l");
            let out = screen.push(drawing(cell('\u{fffd}')).as_bytes());
            let want = format!("{before}{}{after}", drawing(cell('\u{10eeee}')));
            assert_eq!(String::from_utf8(out).unwrap(), want, "{says}");
        }
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn encodes_and_splits_a_picture() {
        for (data, text) in [
            (&b"f"[..], "Zg=="),
            (b"ab", "YWI="),
            (b"\xff\xfe\xfd", "//79"),
        ] {
            assert_eq!(base64(data), text.as_bytes());
        }
        let mut out = Vec::new();
        transmit(&mut out, "a=T,".to_owned(), &[0; 3073]);
        let text = String::from_utf8(out).unwrap();
        assert!(text.starts_with("\x1b_Ga=T,m=1;AAAA"));
        assert!(text.ends_with("\x1b\\\x1b_Gm=0;AA==\x1b\\"));
    }

    #[test]
    fn reads_the_color_among_other_codes() {
        let text = "\x1b[1;38;2;0;1;2;48;2;3;4;5m\u{fffd}\u{305}";
        assert_eq!(shown(text.as_bytes()), [258]);
    }

    #[cfg(windows)]
    #[test]
    fn prints_spaces_for_pictures() {
        let screen = "a\u{10eeee}\u{305}\u{30d}b\u{10eeee}\u{305}\n";
        assert_eq!(without_pictures(screen), "a b");
    }
}
