#![cfg_attr(test, allow(clippy::unwrap_used))]

//! A chat window for Claude Code and Antigravity in a Rex pane.
//!
//! It runs their own commands, with the user's own sign-in, and never with permission to do
//! everything: a chat can read files, or also edit them.

mod answer;
mod store;
mod text;

use rexkit_block::{
    process::{home_dir, run_in_background},
    widgets::{rounded_box, truncate, width, TextInput},
    BlockLuaOptions, BlockMethodSpec, BlockSpec, Frame, KeyEvent, MouseEvent, MouseKind, RexBlock,
    Span, Style,
};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{collections::BTreeMap, env, error::Error, fs, io, path::PathBuf, time::Duration};
use store::{ids, now_ms, read, write, Chat, Files, Live, Message};

const BLUE: &str = "#7aa2f7";
const RED: &str = "#e0605a";
/// Width of the chat list, which only shows in blocks at least `WIDE` cells wide.
const SIDEBAR: u16 = 28;
const WIDE: u16 = 76;
/// The most rows of the input to show.
const INPUT_ROWS: usize = 6;

#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
struct Window {
    /// The chat on screen. Without one, the next message starts a new chat.
    id: Option<String>,
    /// Settings for a new chat.
    draft: Chat,
    input: TextInput,
    /// Rows scrolled up from the newest message.
    scroll: usize,
    notice: String,
    #[serde(skip)]
    size: (u16, u16),
}

/// Where things are drawn, for a block of a certain size.
struct Layout {
    left: u16,
    width: u16,
    /// Rows for messages.
    page: usize,
    /// Top of the input box.
    input: u16,
}

impl Window {
    fn files(&self) -> Option<Files> {
        self.id.as_deref().map(Files::of)
    }

    fn chat(&self) -> Chat {
        let saved = self.files().and_then(|files| read(&files.chat()));
        saved.unwrap_or_else(|| self.draft.clone())
    }

    fn live(&self) -> Option<Live> {
        read(&self.files()?.live())
    }

    fn layout(&self) -> Layout {
        let (width, height) = self.size;
        let left = if width >= WIDE { SIDEBAR } else { 0 };
        let width = width - left;
        let (rows, _) = self.input.rows(input_cells(width));
        let shown = u16::try_from(rows.len().min(INPUT_ROWS)).unwrap_or(1);
        // The box's borders, and a line of settings below it.
        let input = height.saturating_sub(shown + 2).max(1);
        Layout {
            left,
            width,
            page: usize::from(input.saturating_sub(3)),
            input,
        }
    }

    fn send(&mut self) -> io::Result<()> {
        let text = self.input.text().trim().to_owned();
        if text.is_empty() {
            return Ok(());
        }
        if self.live().is_some_and(|live| !live.stalled()) {
            "Wait for the answer, or press esc to stop it".clone_into(&mut self.notice);
            return Ok(());
        }
        let mut chat = self.chat();
        if chat.dir.as_os_str().is_empty() {
            chat.dir = home_dir().unwrap_or_else(env::temp_dir);
        }
        chat.messages.push(Message {
            user: true,
            text,
            seconds: 0,
            failed: false,
        });
        let id = self.id.get_or_insert_with(|| now_ms().to_string());
        let files = Files::of(id);
        write(&files.chat(), &chat)?;
        let _ = fs::remove_file(files.stop());
        let live = Live {
            started: now_ms(),
            updated: now_ms(),
            ..Live::default()
        };
        write(&files.live(), &live)?;
        run_in_background(&["answer", id])?;
        self.input.take();
        self.scroll = 0;
        Ok(())
    }

    fn stop(&self) -> io::Result<()> {
        let Some(files) = self.files() else {
            return Ok(());
        };
        match self.live() {
            Some(live) if live.stalled() => fs::remove_file(files.live()),
            Some(_) => fs::write(files.stop(), ""),
            None => Ok(()),
        }
    }

    fn open(&mut self, id: Option<String>) {
        if id.is_none() {
            // A new chat starts with the current one's settings.
            let chat = self.chat();
            self.draft = Chat {
                agent: chat.agent,
                access: chat.access,
                dir: chat.dir,
                ..Chat::default()
            };
        }
        self.id = id;
        self.scroll = 0;
    }

    /// Opens the chat `step` places down the list. The new chat is above the first one.
    fn go(&mut self, step: isize) {
        let ids = ids();
        let at = self
            .id
            .as_ref()
            .and_then(|id| ids.iter().position(|i| i == id));
        let place = at.map_or(0, |at| at + 1).saturating_add_signed(step);
        let id = place
            .checked_sub(1)
            .map(|at| at.min(ids.len().saturating_sub(1)));
        self.open(id.and_then(|at| ids.get(at).cloned()));
    }

    /// Changes the chat's settings, unless the agent is using them.
    fn change(&mut self, change: impl FnOnce(&mut Chat)) -> io::Result<()> {
        if self.live().is_some() {
            "Not during an answer".clone_into(&mut self.notice);
            return Ok(());
        }
        let mut chat = self.chat();
        change(&mut chat);
        if let Some(files) = self.files() {
            return write(&files.chat(), &chat);
        }
        self.draft = chat;
        Ok(())
    }

    fn change_agent(&mut self) -> io::Result<()> {
        if self.id.is_some() {
            "Start a new chat (ctrl+n) to change the agent".clone_into(&mut self.notice);
            return Ok(());
        }
        self.change(|chat| chat.agent = chat.agent.next())
    }

    fn report(&mut self, result: io::Result<()>) {
        if let Err(err) = result {
            self.notice = err.to_string();
        }
    }

    /// Every row of the conversation, with its indent.
    fn rows(chat: &Chat, live: Option<&Live>, cells: usize) -> Vec<(usize, Vec<Span>)> {
        let dim = Style::plain().dim();
        let mut rows = Vec::new();
        for message in &chat.messages {
            if message.user {
                bubble(&mut rows, &message.text, cells);
                continue;
            }
            let label = truncate(&format!("Worked for {}", duration(message.seconds)), cells);
            rows.push((0, vec![Span::styled(label, dim.clone())]));
            rows.push((0, Vec::new()));
            for mut row in text::markdown(&message.text, cells) {
                if message.failed {
                    for span in &mut row {
                        span.style = Some(Style::plain().fg(RED));
                    }
                }
                rows.push((0, row));
            }
            rows.push((0, Vec::new()));
        }
        if let Some(live) = live {
            let seconds = now_ms().saturating_sub(live.started) / 1000;
            let state = if live.stalled() {
                "The agent stopped answering. Press esc, then try again".to_owned()
            } else {
                let spinner = ["◐", "◓", "◑", "◒"][usize::try_from(seconds % 4).unwrap_or(0)];
                let doing = if live.activity.is_empty() {
                    "Working"
                } else {
                    &live.activity
                };
                format!("{spinner} {doing} · {}", duration(seconds))
            };
            let state = truncate(&state.replace('\n', " "), cells);
            rows.push((0, vec![Span::styled(state, dim)]));
            rows.push((0, Vec::new()));
            rows.extend(
                text::markdown(&live.text, cells)
                    .into_iter()
                    .map(|row| (0, row)),
            );
        }
        rows
    }

    fn draw_sidebar(&self, frame: &mut Frame) {
        let dim = Style::plain().dim();
        let cells = usize::from(SIDEBAR) - 5;
        let selected = Style::plain().bg("#3a4256").fg("#ffffff");
        let new = if self.id.is_none() {
            selected.clone()
        } else {
            Style::plain()
        };
        frame.print_styled(2, 2, format!(" {:<cells$}", "+ New chat"), new);
        for (y, id) in (4..frame.height).zip(ids()) {
            let files = Files::of(&id);
            let Some(chat) = read::<Chat>(&files.chat()) else {
                continue;
            };
            let busy = files.live().exists();
            let title = truncate(chat.title(), cells - 2);
            let pad = " ".repeat(cells - 2 - width(&title));
            let style = if self.id.as_ref() == Some(&id) {
                selected.clone()
            } else {
                Style::plain()
            };
            let mut dot = style.clone();
            dot.fg = Some(BLUE.to_owned());
            frame.print(
                2,
                y,
                vec![
                    Span::styled(format!(" {title}{pad}"), style),
                    Span::styled(if busy { "● " } else { "  " }, dot),
                ],
            );
        }
        for y in 1..=frame.height {
            frame.print_styled(SIDEBAR, y, "│", dim.clone());
        }
    }

    fn draw_input(&self, frame: &mut Frame, layout: &Layout, chat: &Chat) {
        let dim = Style::plain().dim();
        let x = layout.left + 2;
        let (rows, cursor) = self.input.rows(input_cells(layout.width));
        let first = (cursor + 1).saturating_sub(INPUT_ROWS);
        let shown = rows.len().min(INPUT_ROWS);
        let height = u16::try_from(shown).unwrap_or(1) + 2;
        let top = layout.input;
        rounded_box(frame, x, top, layout.width.saturating_sub(3), height, &dim);
        for (y, row) in (top + 1..).zip(rows.into_iter().skip(first).take(shown)) {
            frame.print(x + 2, y, row);
        }
        if self.input.is_empty() {
            let hint = format!("Message {}", chat.agent.name());
            frame.print_styled(x + 3, top + 1, hint, dim.clone());
        }
        if !self.notice.is_empty() {
            let notice = truncate(&self.notice, usize::from(layout.width.saturating_sub(8)));
            frame.print_styled(x + 2, top, format!(" {notice} "), Style::plain().fg(RED));
        }
    }

    fn draw_settings(frame: &mut Frame, layout: &Layout, chat: &Chat) {
        let dim = Style::plain().dim();
        let agent = chat.agent.name();
        let keys = "ctrl+r access · ctrl+t agent · ctrl+n new";
        let left = format!("{} · {}", chat.access.name(), folder(chat));
        let room = usize::from(layout.width).saturating_sub(8 + width(agent));
        let left = truncate(&left, room);
        frame.print_styled(layout.left + 3, frame.height, &left, dim.clone());
        if width(&left) + width(keys) + 4 < room {
            let x = layout.left + 5 + u16::try_from(width(&left)).unwrap_or(0);
            frame.print_styled(x, frame.height, format!("  {keys}"), dim);
        }
        let x = frame
            .width
            .saturating_sub(2 + u16::try_from(agent.len()).unwrap_or(0));
        frame.print_styled(x, frame.height, agent, Style::plain().bold());
    }
}

/// Cells for text in the input box: the width without its margins, borders, and padding.
fn input_cells(width: u16) -> usize {
    usize::from(width.saturating_sub(8)).max(1)
}

fn folder(chat: &Chat) -> String {
    let home = home_dir().unwrap_or_default();
    if chat.dir.as_os_str().is_empty() || chat.dir == home {
        return "~".to_owned();
    }
    chat.dir.strip_prefix(&home).map_or_else(
        |_| chat.dir.display().to_string(),
        |rest| format!("~/{}", rest.display()),
    )
}

/// Adds the user's message, in a box on the right.
fn bubble(rows: &mut Vec<(usize, Vec<Span>)>, message: &str, cells: usize) {
    let border = Style::plain().dim();
    let most = (cells * 7 / 10).saturating_sub(4).max(1);
    let lines: Vec<&str> = rexkit_block::widgets::wrap(message, most)
        .into_iter()
        .map(|range| &message[range])
        .collect();
    let inner = lines.iter().map(|line| width(line)).max().unwrap_or(0);
    let indent = cells.saturating_sub(inner + 4);
    let edge = "─".repeat(inner + 2);
    rows.push((
        indent,
        vec![Span::styled(format!("╭{edge}╮"), border.clone())],
    ));
    for line in lines {
        let pad = " ".repeat(inner - width(line));
        rows.push((
            indent,
            vec![
                Span::styled("│ ", border.clone()),
                Span::raw(line),
                Span::styled(format!("{pad} │"), border.clone()),
            ],
        ));
    }
    rows.push((indent, vec![Span::styled(format!("╰{edge}╯"), border)]));
    rows.push((0, Vec::new()));
}

fn duration(seconds: u64) -> String {
    match seconds {
        0..=59 => format!("{seconds}s"),
        _ => format!("{}m {:02}s", seconds / 60, seconds % 60),
    }
}

impl RexBlock for Window {
    fn spec(&self) -> BlockSpec {
        let text = BTreeMap::from([("text".to_owned(), "string".to_owned())]);
        BlockSpec {
            flavor: "dev.rexkit.chat.window".to_owned(),
            plugin_name: "rexkit_chat".to_owned(),
            action_name: "rexkit_chat_open".to_owned(),
            title: "Chat".to_owned(),
            category: "Agents".to_owned(),
            keywords: "chat claude antigravity gemini ask".to_owned(),
            description: "Chat with Claude Code or Antigravity.".to_owned(),
            binary_name: "rexkit-chat".to_owned(),
            daemon_args: Vec::new(),
            methods: vec![BlockMethodSpec {
                name: "ask".to_owned(),
                description: "Send a message in the open chat.".to_owned(),
                args: text,
                keys: None,
            }],
        }
    }

    fn on_init(&mut self, state: Option<Value>) {
        *self = state
            .and_then(|state| serde_json::from_value(state).ok())
            .unwrap_or_default();
    }

    fn on_options(&mut self, options: Value) {
        if self.draft.dir.as_os_str().is_empty() {
            if let Some(dir) = options["dir"].as_str() {
                let home = dir
                    .strip_prefix("~/")
                    .and_then(|rest| Some(home_dir()?.join(rest)));
                self.draft.dir = home.unwrap_or_else(|| PathBuf::from(dir));
            }
        }
    }

    fn on_resize(&mut self, width: u16, height: u16) {
        self.size = (width, height);
    }

    fn save_state(&self) -> Option<Value> {
        serde_json::to_value(self).ok()
    }

    fn on_key(&mut self, event: KeyEvent) {
        self.notice.clear();
        let page = self.layout().page.max(2);
        let result = match (event.key.as_str(), event.ctrl) {
            ("Enter", false) if !event.shift && !event.alt => self.send(),
            ("Esc", _) => self.stop(),
            ("n", true) => {
                self.open(None);
                Ok(())
            }
            ("t", true) => self.change_agent(),
            ("r", true) => self.change(|chat| chat.access = chat.access.next()),
            ("Up", true) => {
                self.go(-1);
                Ok(())
            }
            ("Down", true) => {
                self.go(1);
                Ok(())
            }
            ("Pageup", _) => {
                self.scroll += page / 2;
                Ok(())
            }
            ("Pagedown", _) => {
                self.scroll = self.scroll.saturating_sub(page / 2);
                Ok(())
            }
            _ => {
                self.input.on_key(&event);
                Ok(())
            }
        };
        self.report(result);
    }

    fn on_paste(&mut self, text: &str) {
        self.input.insert(text);
    }

    fn on_mouse(&mut self, event: MouseEvent) {
        let layout = self.layout();
        match event.kind {
            MouseKind::ScrollUp => self.scroll += 3,
            MouseKind::ScrollDown => self.scroll = self.scroll.saturating_sub(3),
            MouseKind::Down if event.x < layout.left => match event.y {
                2 => self.open(None),
                4.. => {
                    if let Some(id) = ids().into_iter().nth(usize::from(event.y - 4)) {
                        self.open(Some(id));
                    }
                }
                _ => {}
            },
            _ => {}
        }
    }

    fn on_tick(&mut self, _elapsed_ms: u64) {
        // Scrolling can't go past the first message.
        let layout = self.layout();
        let cells = usize::from(layout.width.saturating_sub(5));
        let rows = Self::rows(&self.chat(), self.live().as_ref(), cells).len();
        self.scroll = self.scroll.min(rows.saturating_sub(layout.page));
    }

    fn on_method(&mut self, name: &str, args: Value) -> Result<Value, String> {
        if name != "ask" {
            return Err(format!("unknown method: {name}"));
        }
        self.input.set(args["text"].as_str().ok_or("missing text")?);
        self.notice.clear();
        self.send().map_err(|err| err.to_string())?;
        if self.notice.is_empty() {
            Ok(json!({ "chat": self.id }))
        } else {
            Err(self.notice.clone())
        }
    }

    fn render(&self, frame: &mut Frame) {
        let layout = self.layout();
        let chat = self.chat();
        if layout.left > 0 {
            self.draw_sidebar(frame);
        }
        let x = layout.left + 3;
        let cells = usize::from(layout.width.saturating_sub(5));
        if chat.messages.is_empty() {
            let title = "What should we work on?";
            let middle = x + layout.width.saturating_sub(5 + 23) / 2;
            let y = (layout.input / 2).max(1);
            frame.print_styled(middle, y, title, Style::plain().bold());
        } else {
            let title = truncate(chat.title(), cells);
            frame.print_styled(x, 1, title, Style::plain().bold());
        }
        let rows = Self::rows(&chat, self.live().as_ref(), cells);
        let last = rows
            .len()
            .saturating_sub(self.scroll)
            .max(layout.page.min(rows.len()));
        let first = last.saturating_sub(layout.page);
        for (y, (indent, row)) in (3..).zip(&rows[first..last]) {
            frame.print(x + u16::try_from(*indent).unwrap_or(0), y, row.clone());
        }
        self.draw_input(frame, &layout, &chat);
        Self::draw_settings(frame, &layout, &chat);
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = env::args().skip(1).collect();
    if let [command, id] = &args[..] {
        if command == "answer" {
            return answer::run(id);
        }
    }
    let options = BlockLuaOptions::default().tick_interval(Duration::from_millis(500));
    Ok(rexkit_block::run(Window::default(), &options)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn message(user: bool, text: &str) -> Message {
        Message {
            user,
            text: text.to_owned(),
            seconds: 64,
            failed: false,
        }
    }

    #[test]
    fn nothing_is_wider_than_the_block() {
        let chat = Chat {
            messages: vec![
                message(true, "日本語 a_long_word_without_spaces and more\nsecond"),
                message(false, "# Title\n- **bold** text that wraps `code here`"),
            ],
            ..Chat::default()
        };
        let live = Live {
            activity: "Bash a very long command\nwith lines".to_owned(),
            started: now_ms(),
            updated: now_ms(),
            ..Live::default()
        };
        for cells in 12..60 {
            for (indent, row) in Window::rows(&chat, Some(&live), cells) {
                let size: usize = row.iter().map(|span| width(&span.text)).sum();
                assert!(indent + size <= cells, "{row:?} in {cells}");
            }
        }
    }

    #[test]
    fn draws_at_any_size() {
        let mut window = Window::default();
        window.input.set("some text\nto type");
        for (width, height) in [(1, 1), (10, 3), (40, 12), (120, 40)] {
            window.on_resize(width, height);
            window.render(&mut Frame::new(width, height));
        }
    }
}
