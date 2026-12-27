//! Parts that many blocks need: wrapped text, a text input, a scrolling list, and a bar.

use crate::{Frame, KeyEvent, MouseEvent, MouseKind, Span, Style};
use serde::{Deserialize, Serialize};
use std::ops::Range;
use unicode_width::{UnicodeWidthChar, UnicodeWidthStr};

/// How many cells `text` takes up.
pub fn width(text: &str) -> usize {
    text.width()
}

/// Shortens `text` to at most `cells`, ending it with `…` if anything was cut.
pub fn truncate(text: &str, cells: usize) -> String {
    if width(text) <= cells {
        return text.to_owned();
    }
    let mut out = String::new();
    let mut used = 1;
    for ch in text.chars() {
        used += ch.width().unwrap_or(0);
        if used > cells {
            break;
        }
        out.push(ch);
    }
    if cells > 0 {
        out.push('…');
    }
    out
}

/// Splits `text` into rows of at most `cells`, at spaces where it can. Returns the byte range of
/// each row. A row's range leaves out the space or newline that ended it.
pub fn wrap(text: &str, cells: usize) -> Vec<Range<usize>> {
    let cells = cells.max(1);
    let mut rows = Vec::new();
    let mut offset = 0;
    for line in text.split('\n') {
        let mut start = offset;
        let mut used = 0;
        let mut space = None;
        for (at, ch) in line.char_indices().map(|(i, ch)| (offset + i, ch)) {
            let size = ch.width().unwrap_or(0);
            if used + size > cells && at > start {
                if ch == ' ' {
                    rows.push(start..at);
                    start = at + 1;
                    used = 0;
                    space = None;
                    continue;
                }
                let (end, next) = space.map_or((at, at), |space| (space, space + 1));
                rows.push(start..end);
                start = next;
                used = width(&text[start..at]);
                space = None;
            }
            if ch == ' ' {
                space = Some(at);
            }
            used += size;
        }
        let end = offset + line.len();
        rows.push(start.min(end)..end);
        offset = end + 1;
    }
    rows
}

/// Draws a bar `cells` wide that is filled to `ratio`, from 0 to 1. A ratio above 0 fills at least
/// one cell, and only 1 fills them all.
pub fn bar(ratio: f64, cells: usize, style: Style) -> Vec<Span> {
    let ratio = ratio.clamp(0.0, 1.0);
    #[allow(
        clippy::cast_possible_truncation,
        clippy::cast_precision_loss,
        clippy::cast_sign_loss
    )]
    let mut full = (ratio * cells as f64) as usize;
    if ratio > 0.0 {
        full = full.max(1).min(cells);
    }
    vec![
        Span::styled("█".repeat(full), style),
        Span::styled("░".repeat(cells - full), Style::plain().dim()),
    ]
}

/// A text input. Save it with the block's state.
///
/// Give it the events from [`on_key`](crate::RexBlock::on_key) and
/// [`on_paste`](crate::RexBlock::on_paste). Methods with `keys` get those keys first, so a block
/// with a text input shouldn't give its methods letters.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct TextInput {
    text: String,
    /// Byte offset of the cursor.
    cursor: usize,
}

impl TextInput {
    /// The text typed so far.
    pub fn text(&self) -> &str {
        &self.text
    }

    /// Whether nothing is typed.
    pub const fn is_empty(&self) -> bool {
        self.text.is_empty()
    }

    /// Replaces the text, and moves the cursor to its end.
    pub fn set(&mut self, text: impl Into<String>) {
        self.text = text.into();
        self.cursor = self.text.len();
    }

    /// Returns the text, and clears the input.
    pub fn take(&mut self) -> String {
        self.cursor = 0;
        std::mem::take(&mut self.text)
    }

    /// Inserts `text` at the cursor. Line endings become `\n`, and other control characters are
    /// left out.
    pub fn insert(&mut self, text: &str) {
        let clean: String = text
            .replace("\r\n", "\n")
            .replace('\r', "\n")
            .replace('\t', "    ")
            .chars()
            .filter(|&ch| ch == '\n' || !ch.is_control())
            .collect();
        self.text.insert_str(self.cursor, &clean);
        self.cursor += clean.len();
    }

    /// Handles a key, and returns whether it was one that edits text or moves the cursor.
    ///
    /// Enter isn't, so that the block can submit the text. Shift+Enter and Alt+Enter add a line.
    pub fn on_key(&mut self, event: &KeyEvent) -> bool {
        match (event.key.as_str(), event.ctrl, event.alt) {
            ("Enter", false, _) if event.shift || event.alt => self.insert("\n"),
            ("Space", false, false) => self.insert(" "),
            ("Backspace", false, false) => {
                let start = self.before();
                self.text.replace_range(start..self.cursor, "");
                self.cursor = start;
            }
            ("Delete", false, false) => {
                let end = self.after();
                self.text.replace_range(self.cursor..end, "");
            }
            ("w", true, false) | ("Backspace", false, true) => {
                let start = self.word_start();
                self.text.replace_range(start..self.cursor, "");
                self.cursor = start;
            }
            ("u", true, false) => {
                self.text.replace_range(..self.cursor, "");
                self.cursor = 0;
            }
            ("Left", false, false) => self.cursor = self.before(),
            ("Right", false, false) => self.cursor = self.after(),
            ("Left", _, true) | ("Left", true, _) => self.cursor = self.word_start(),
            ("Home", _, _) | ("a", true, false) => self.cursor = 0,
            ("End", _, _) | ("e", true, false) => self.cursor = self.text.len(),
            (key, false, false) if key.chars().count() == 1 => self.insert(key),
            _ => return false,
        }
        true
    }

    fn before(&self) -> usize {
        let before = self.text[..self.cursor].char_indices().next_back();
        before.map_or(0, |(at, _)| at)
    }

    fn after(&self) -> usize {
        let next = self.text[self.cursor..].chars().next();
        self.cursor + next.map_or(0, char::len_utf8)
    }

    fn word_start(&self) -> usize {
        let trimmed = self.text[..self.cursor].trim_end();
        trimmed.rfind(char::is_whitespace).map_or(0, |at| {
            at + trimmed[at..].chars().next().map_or(1, char::len_utf8)
        })
    }

    /// Splits the text into rows of at most `cells`, with the cursor drawn on them. Returns the
    /// rows, and which one has the cursor.
    pub fn rows(&self, cells: usize) -> (Vec<Vec<Span>>, usize) {
        let ranges = wrap(&self.text, cells);
        let row = ranges
            .iter()
            .rposition(|range| range.start <= self.cursor)
            .unwrap_or(0);
        let cursor = Style::plain().fg("#101216").bg("#d8dce4");
        let rows = ranges.into_iter().enumerate().map(|(i, range)| {
            if i != row {
                return vec![Span::raw(&self.text[range])];
            }
            let at = self.cursor.min(range.end);
            let under = self.text[at..range.end].chars().next();
            let next = at + under.map_or(0, char::len_utf8);
            vec![
                Span::raw(&self.text[range.start..at]),
                Span::styled(under.unwrap_or(' ').to_string(), cursor.clone()),
                Span::raw(&self.text[next..range.end]),
            ]
        });
        (rows.collect(), row)
    }
}

/// A list that scrolls to keep its selected row in view. Save it with the block's state.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct List {
    /// The selected row, counted from 0.
    pub selected: usize,
    offset: usize,
}

impl List {
    /// Handles arrows, `j`, `k`, page keys, Home, End, and the wheel's keys. `len` is the number
    /// of rows, and `page` how many fit. Returns whether it was one of those keys.
    pub fn on_key(&mut self, event: &KeyEvent, len: usize, page: usize) -> bool {
        if event.ctrl || event.alt {
            return false;
        }
        let last = len.saturating_sub(1);
        self.selected = match event.key.as_str() {
            "Up" | "k" => self.selected.saturating_sub(1),
            "Down" | "j" => self.selected + 1,
            "Pageup" => self.selected.saturating_sub(page),
            "Pagedown" => self.selected + page,
            "Home" => 0,
            "End" => last,
            _ => return false,
        }
        .min(last);
        true
    }

    /// Handles a click or the wheel over a list drawn from row `top`. Returns whether a click
    /// selected a row.
    pub fn on_mouse(&mut self, event: &MouseEvent, top: u16, len: usize, page: usize) -> bool {
        let last = len.saturating_sub(1);
        match event.kind {
            MouseKind::ScrollUp => self.selected = self.selected.saturating_sub(3),
            MouseKind::ScrollDown => self.selected = (self.selected + 3).min(last),
            MouseKind::Down if event.y >= top => {
                let row = usize::from(event.y - top);
                let at = self.visible(len, page).start + row;
                if row < page && at < len {
                    self.selected = at;
                    return true;
                }
            }
            _ => {}
        }
        false
    }

    /// The rows to draw when `page` of them fit.
    pub fn visible(&self, len: usize, page: usize) -> Range<usize> {
        let page = page.max(1);
        let selected = self.selected.min(len.saturating_sub(1));
        let offset = self
            .offset
            .clamp((selected + 1).saturating_sub(page), selected)
            .min(len.saturating_sub(page));
        offset..(offset + page).min(len)
    }

    /// Remembers the scroll position. Call this before the state is saved, so that moving the
    /// selection within the page doesn't scroll.
    pub fn settle(&mut self, len: usize, page: usize) {
        self.selected = self.selected.min(len.saturating_sub(1));
        self.offset = self.visible(len, page).start;
    }
}

/// Draws a box with rounded corners. `width` and `height` include its border.
pub fn rounded_box(frame: &mut Frame, x: u16, y: u16, width: u16, height: u16, style: &Style) {
    if width < 2 || height < 2 {
        return;
    }
    let line = "─".repeat(usize::from(width - 2));
    frame.print_styled(x, y, format!("╭{line}╮"), style.clone());
    for row in y + 1..y + height - 1 {
        frame.print_styled(x, row, "│", style.clone());
        frame.print_styled(x + width - 1, row, "│", style.clone());
    }
    frame.print_styled(x, y + height - 1, format!("╰{line}╯"), style.clone());
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key(key: &str) -> KeyEvent {
        KeyEvent {
            key: key.to_owned(),
            ctrl: false,
            alt: false,
            shift: false,
        }
    }

    fn wrapped(text: &str, cells: usize) -> Vec<&str> {
        wrap(text, cells).into_iter().map(|r| &text[r]).collect()
    }

    #[test]
    fn wraps_at_spaces_and_splits_long_words() {
        assert_eq!(wrapped("aa bb cc", 5), ["aa bb", "cc"]);
        assert_eq!(wrapped("aa bbbbbbb", 4), ["aa", "bbbb", "bbb"]);
        assert_eq!(wrapped("a\n\nb", 9), ["a", "", "b"]);
        assert_eq!(wrapped("", 9), [""]);
        assert_eq!(wrapped("日本語", 4), ["日本", "語"]);
        for cells in 1..12 {
            for row in wrapped("the quick  brown fox — jumps", cells) {
                assert!(width(row) <= cells, "{row:?} in {cells}");
            }
        }
    }

    #[test]
    fn truncates_by_width() {
        assert_eq!(truncate("hello", 5), "hello");
        assert_eq!(truncate("hello!", 5), "hell…");
        assert_eq!(truncate("日本語", 4), "日…");
    }

    #[test]
    fn edits_text_with_accents() {
        let mut input = TextInput::default();
        for k in [
            "h",
            "é",
            "Space",
            "x",
            "Left",
            "Backspace",
            "Backspace",
            "e",
        ] {
            assert!(input.on_key(&key(k)));
        }
        assert_eq!(input.text(), "hex");
        assert!(!input.on_key(&key("Enter")));
        input.insert("a\r\nb\u{1b}");
        assert_eq!(input.text(), "hea\nbx");
        assert_eq!(input.take(), "hea\nbx");
        assert!(input.is_empty());
    }

    #[test]
    fn the_cursor_is_on_its_row() {
        let mut input = TextInput::default();
        input.set("aa bb cc");
        let (rows, row) = input.rows(5);
        assert_eq!((rows.len(), row), (2, 1));
        assert_eq!(rows[1][1].text, " ");
        input.on_key(&key("Home"));
        assert_eq!(input.rows(5).0[0][1].text, "a");
    }

    #[test]
    fn a_list_scrolls_only_when_it_must() {
        let mut list = List::default();
        for _ in 0..4 {
            list.on_key(&key("Down"), 10, 3);
            list.settle(10, 3);
        }
        assert_eq!(list.visible(10, 3), 2..5);
        list.on_key(&key("Up"), 10, 3);
        assert_eq!(list.visible(10, 3), 2..5);
        list.on_key(&key("End"), 10, 3);
        assert_eq!(list.visible(10, 3), 7..10);
        assert_eq!(list.visible(0, 3), 0..0);
        assert_eq!(list.visible(2, 3), 0..2);
    }

    #[test]
    fn a_bar_never_hides_use_or_overstates_it() {
        let full = |ratio| width(&bar(ratio, 10, Style::plain())[0].text);
        assert_eq!(
            [full(0.0), full(0.01), full(0.99), full(1.0)],
            [0, 1, 9, 10]
        );
    }
}
