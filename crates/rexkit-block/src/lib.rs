#![cfg_attr(test, allow(clippy::expect_used, clippy::unwrap_used))]

//! Rust custom block harness for Superlogical Rex (`1.1.0-preview.2+`).
//!
//! Implement [`RexBlock`] for your application, emit the companion Lua shim with
//! [`generate_init_lua`] / [`generate_block_lua`], and serve Rex requests via
//! [`BlockRuntime::run_stdio`].

pub mod frame;
pub mod install;
pub mod lua_gen;
pub mod process;
pub mod protocol;
pub mod task;
pub mod widgets;

pub use frame::{DrawOp, Frame, Span, Style};
pub use install::{config_dir, install, load_plugin, run};
pub use lua_gen::{
    generate_block_lua, generate_block_lua_with, generate_init_lua, BlockLuaOptions,
};
pub use protocol::{
    AgentStatus, BlockMethodSpec, BlockRequest, BlockResponse, BlockSpec, KeyEvent, Message,
    MouseEvent, MouseKind, RexCall,
};

use serde_json::{json, Value};
use std::io::{self, BufRead, Write};
use thiserror::Error;

/// Errors produced by [`BlockRuntime`].
#[derive(Debug, Error)]
pub enum BlockRuntimeError {
    /// Underlying standard I/O error.
    #[error("block stdio I/O error: {0}")]
    Io(#[from] io::Error),

    /// Failed to serialize or deserialize a protocol message.
    #[error("block protocol JSON error: {0}")]
    Json(#[from] serde_json::Error),
}

/// Core trait implemented by every custom Rust Rex block.
///
/// Rex stops any command that outlives the callback that started it, so the generated Lua runs
/// the binary once per event: [`on_init`](Self::on_init), the event, [`render`](Self::render),
/// then [`save_state`](Self::save_state). Anything a block must remember between events has to
/// be in the state it saves, and time has to be measured with the wall clock.
pub trait RexBlock {
    /// Static metadata describing this block's flavor, title, methods, and binary.
    fn spec(&self) -> BlockSpec;

    /// Called once on creation with previously persisted JSON state (if any).
    fn on_init(&mut self, _state: Option<Value>) {}

    /// Called after [`on_init`](Self::on_init) with the options that the block was opened with, as
    /// in `rex block new FLAVOR '{"file":"todo.md"}'`.
    fn on_options(&mut self, _options: Value) {}

    /// Called with the size of the block, in cells, before it is drawn or handles an event.
    fn on_resize(&mut self, _width: u16, _height: u16) {}

    /// Renders the current UI into `frame` (`1..=width`, `1..=height`).
    fn render(&self, frame: &mut Frame);

    /// Handles a keyboard press from Rex.
    fn on_key(&mut self, _event: KeyEvent) {}

    /// Called when the block gains or loses the keyboard focus, such as when the user clicks another
    /// pane. A new block hears nothing until its focus first changes.
    fn on_focus(&mut self, _focused: bool) {}

    /// Handles pasted text.
    fn on_paste(&mut self, _text: &str) {}

    /// Handles a mouse click or scroll event from Rex.
    fn on_mouse(&mut self, _event: MouseEvent) {}

    /// Handles a periodic timer tick.
    ///
    /// Only called if `block.lua` was generated with [`BlockLuaOptions::tick_interval`].
    fn on_tick(&mut self, _elapsed_ms: u64) {}

    /// Handles the current status of coding agents and other programs, in every session.
    ///
    /// Called before [`on_tick`](Self::on_tick), at most once a second, if `block.lua` was generated with
    /// [`BlockLuaOptions::watch_agents`].
    fn on_agents(&mut self, _agents: &[AgentStatus]) {}

    /// Handles a message that another block sent with [`RexCall::message`].
    ///
    /// Only called if `block.lua` was generated with [`BlockLuaOptions::receive_messages`].
    fn on_message(&mut self, _message: &Message) {}

    /// Answers a message that another block sent, such as one that asks what is selected here.
    /// `None` means that this block has no answer.
    ///
    /// If you don't write this, it calls [`on_message`](Self::on_message).
    fn answer(&mut self, message: &Message) -> Option<Value> {
        self.on_message(message);
        None
    }

    /// Handles the answer to a [`RexCall::ask`]. It comes from another block, so show it to the user
    /// instead of acting on it alone.
    ///
    /// If nobody answered, [`on_call_failed`](Self::on_call_failed) gets [`RexCall::MESSAGE`].
    fn on_answer(&mut self, _answer: &Message) {}

    /// Executes a structured method called via `rex block call`.
    fn on_method(&mut self, name: &str, _args: Value) -> Result<Value, String> {
        Err(format!("unknown block method: {name}"))
    }

    /// Returns calls for Rex to make after this event, such as typing into a terminal. A block's
    /// program can't make them itself, because it may not find the `rex` command.
    fn take_calls(&mut self) -> Vec<RexCall> {
        Vec::new()
    }

    /// Handles a call from [`take_calls`](Self::take_calls) that failed.
    fn on_call_failed(&mut self, _method: &str, _error: &str) {}

    /// Returns a JSON snapshot to persist in Rex's `block.state`, if state changed.
    fn save_state(&self) -> Option<Value> {
        None
    }
}

/// Wraps a block's state for its trip through Lua, which has one empty table for both `[]` and
/// `{}`. As text, an empty list comes back as a list.
fn pack_state(state: &Value) -> Value {
    json!({ "json": state.to_string() })
}

/// Undoes [`pack_state`]. State saved before it existed is returned as it is.
fn unpack_state(state: Value) -> Value {
    state
        .get("json")
        .and_then(Value::as_str)
        .and_then(|text| serde_json::from_str(text).ok())
        .unwrap_or(state)
}

/// Requests that aren't in [`BlockRequest`], because a new variant there would break code that
/// matches on it.
#[derive(serde::Deserialize)]
#[serde(tag = "op", rename_all = "snake_case")]
enum LaterRequest {
    Focus {
        focused: bool,
    },
    Message {
        topic: String,
        #[serde(default)]
        data: String,
        #[serde(default)]
        from: Option<String>,
    },
    Answer {
        topic: String,
        data: String,
        #[serde(default)]
        from: Option<String>,
    },
}

/// What the block's Lua says it can do, in the init request. Lua that an older version generated
/// says nothing.
#[derive(serde::Deserialize)]
struct Lua {
    starts: bool,
}

/// The method name with which the generated Lua starts a background process.
const START: &str = "rexkit.start";

/// Runtime driver that connects a [`RexBlock`] implementation to Rex over JSON-lines stdio.
pub struct BlockRuntime<B> {
    block: B,
    last_width: u16,
    last_height: u16,
}

impl<B: RexBlock> BlockRuntime<B> {
    /// Wraps a [`RexBlock`] in a runnable stdio daemon.
    pub const fn new(block: B) -> Self {
        Self {
            block,
            last_width: 80,
            last_height: 24,
        }
    }

    fn saved(&self) -> Option<Value> {
        self.block.save_state().map(|state| pack_state(&state))
    }

    /// Processes a single [`BlockRequest`] and returns the corresponding [`BlockResponse`].
    pub fn handle(&mut self, request: BlockRequest) -> (BlockResponse, bool) {
        match request {
            BlockRequest::Init {
                state,
                options,
                size,
            } => {
                // Rex gives a new block an empty table.
                let state = state.filter(|state| *state != json!({}));
                self.block.on_init(state.map(unpack_state));
                if let Some(options) = options {
                    self.block.on_options(options);
                }
                if let Some((width, height)) = size {
                    self.last_width = width;
                    self.last_height = height;
                    self.block.on_resize(width, height);
                }
                let saved = self.saved();
                (BlockResponse::frame(Vec::new(), saved), false)
            }
            BlockRequest::Paste { text } => {
                self.block.on_paste(&text);
                (BlockResponse::frame(Vec::new(), None), false)
            }
            BlockRequest::CallFailed { method, error } => {
                self.block.on_call_failed(&method, &error);
                (BlockResponse::frame(Vec::new(), None), false)
            }
            BlockRequest::Draw { width, height } => {
                self.last_width = width;
                self.last_height = height;
                self.block.on_resize(width, height);
                let mut frame = Frame::new(width, height);
                self.block.render(&mut frame);
                (BlockResponse::frame(frame.ops, None), false)
            }
            BlockRequest::Key { event } => {
                self.block.on_key(event);
                let mut frame = Frame::new(self.last_width, self.last_height);
                self.block.render(&mut frame);
                (BlockResponse::frame(frame.ops, self.saved()), false)
            }
            BlockRequest::Mouse { event } => {
                self.block.on_mouse(event);
                let mut frame = Frame::new(self.last_width, self.last_height);
                self.block.render(&mut frame);
                (BlockResponse::frame(frame.ops, self.saved()), false)
            }
            BlockRequest::Tick { elapsed_ms } => {
                self.block.on_tick(elapsed_ms);
                let mut frame = Frame::new(self.last_width, self.last_height);
                self.block.render(&mut frame);
                (BlockResponse::frame(frame.ops, None), false)
            }
            BlockRequest::Agents { agents } => {
                self.block.on_agents(&agents);
                (BlockResponse::frame(Vec::new(), None), false)
            }
            BlockRequest::Method { name, args } => match self.block.on_method(&name, args) {
                Ok(result) => (BlockResponse::method_ok(result, self.saved()), false),
                Err(err) => (BlockResponse::err(err), false),
            },
            BlockRequest::Shutdown => {
                let mut calls = self.block.take_calls();
                let starts = process::take_starts().into_iter();
                calls.extend(starts.map(|args| RexCall::new(START, json!({ "args": args }))));
                let mut response = BlockResponse::frame(Vec::new(), self.saved());
                response.calls = calls;
                (response, true)
            }
        }
    }

    fn handle_later(&mut self, request: LaterRequest) -> BlockResponse {
        match request {
            LaterRequest::Focus { focused } => self.block.on_focus(focused),
            LaterRequest::Message { topic, data, from } => match serde_json::from_str(&data) {
                Ok(data) => {
                    let answer = self.block.answer(&Message { topic, data, from });
                    // As text, so that Lua keeps empty lists as they are.
                    let result = answer.map(|answer| Value::String(answer.to_string()));
                    let mut response = BlockResponse::frame(Vec::new(), None);
                    response.result = result;
                    return response;
                }
                Err(err) => return BlockResponse::err(format!("data isn't JSON: {err}")),
            },
            LaterRequest::Answer { topic, data, from } => {
                let data = serde_json::from_str(&data).unwrap_or_default();
                self.block.on_answer(&Message { topic, data, from });
            }
        }
        BlockResponse::frame(Vec::new(), None)
    }

    /// Runs the JSON-lines event loop over `stdin` and `stdout` until EOF or `shutdown`.
    pub fn run_stdio(&mut self) -> Result<(), BlockRuntimeError> {
        let stdin = io::stdin();
        let stdout = io::stdout();
        self.run_io(stdin.lock(), stdout.lock())
    }

    /// Runs the JSON-lines event loop over arbitrary reader/writer handles (useful for tests).
    pub fn run_io<R: BufRead, W: Write>(
        &mut self,
        reader: R,
        mut writer: W,
    ) -> Result<(), BlockRuntimeError> {
        for line in reader.lines() {
            let line = line?;
            let trimmed = line.trim();
            if trimmed.is_empty() {
                continue;
            }
            if let Ok(request) = serde_json::from_str(trimmed) {
                let response = self.handle_later(request);
                writeln!(writer, "{}", serde_json::to_string(&response)?)?;
                writer.flush()?;
                continue;
            }
            // `BlockRequest::Init` can't get a new field without breaking programs that make one.
            if serde_json::from_str::<Lua>(trimmed).is_ok_and(|lua| lua.starts) {
                process::rex_can_start();
            }
            let response = match serde_json::from_str::<BlockRequest>(trimmed) {
                Ok(req) => {
                    let (resp, should_exit) = self.handle(req);
                    let encoded = serde_json::to_string(&resp)?;
                    writeln!(writer, "{encoded}")?;
                    writer.flush()?;
                    if should_exit {
                        break;
                    }
                    continue;
                }
                Err(err) => BlockResponse::err(format!("invalid request: {err}")),
            };
            let encoded = serde_json::to_string(&response)?;
            writeln!(writer, "{encoded}")?;
            writer.flush()?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct CounterBlock {
        count: u32,
    }

    impl RexBlock for CounterBlock {
        fn spec(&self) -> BlockSpec {
            BlockSpec {
                flavor: "dev.rexkit.counter".to_owned(),
                plugin_name: "counter".to_owned(),
                action_name: "counter_open".to_owned(),
                title: "Counter".to_owned(),
                category: "Tools".to_owned(),
                keywords: "counter".to_owned(),
                description: "Test counter".to_owned(),
                binary_name: "counter".to_owned(),
                daemon_args: vec![],
                methods: vec![],
            }
        }

        fn on_init(&mut self, state: Option<Value>) {
            if let Some(val) = state.and_then(|s| s.get("count").and_then(Value::as_u64)) {
                self.count = u32::try_from(val).unwrap_or(0);
            }
        }

        fn render(&self, frame: &mut Frame) {
            frame.print_text(2, 2, format!("Count: {}", self.count));
        }

        fn on_focus(&mut self, focused: bool) {
            if !focused {
                self.count = 0;
            }
        }

        fn on_key(&mut self, event: KeyEvent) {
            if event.key == "+" {
                self.count = self.count.saturating_add(1);
            }
        }

        fn on_method(&mut self, name: &str, _args: Value) -> Result<Value, String> {
            match name {
                "get" => Ok(json!({ "count": self.count })),
                _ => Err(format!("unknown method: {name}")),
            }
        }

        fn save_state(&self) -> Option<Value> {
            Some(json!({ "count": self.count }))
        }
    }

    #[test]
    fn a_block_hears_about_its_focus() {
        let input = "{\"op\":\"init\",\"state\":{\"count\":5}}\n{\"op\":\"focus\",\"focused\":false}\n{\"op\":\"shutdown\"}\n";
        let mut output = Vec::new();
        let mut rt = BlockRuntime::new(CounterBlock { count: 0 });
        rt.run_io(input.as_bytes(), &mut output).expect("run_io");
        let output = String::from_utf8(output).expect("utf8");
        assert_eq!(output.lines().count(), 3);
        assert_eq!(rt.block.count, 0);
    }

    /// Says how many letters a message has, and remembers what others answer.
    struct Letters(String);
    impl RexBlock for Letters {
        fn spec(&self) -> BlockSpec {
            CounterBlock { count: 0 }.spec()
        }
        fn render(&self, _frame: &mut Frame) {}
        fn answer(&mut self, message: &Message) -> Option<Value> {
            Some(json!({ "letters": message.data.as_str()?.len() }))
        }
        fn on_answer(&mut self, answer: &Message) {
            self.0 = answer.data.to_string();
        }
    }

    #[test]
    fn blocks_answer_each_other() {
        let request = |line: &str| serde_json::from_str::<LaterRequest>(line).unwrap();
        let mut rt = BlockRuntime::new(Letters(String::new()));
        let asked = rt.handle_later(request(r#"{"op":"message","topic":"x","data":"\"four\""}"#));
        assert_eq!(asked.result, Some(json!(r#"{"letters":4}"#)));
        let none = rt.handle_later(request(r#"{"op":"message","topic":"x","data":"4"}"#));
        assert_eq!((none.ok, none.result), (true, None));
        rt.handle_later(request(r#"{"op":"answer","topic":"x","data":"[]"}"#));
        assert_eq!(rt.block.0, "[]");
    }

    #[test]
    fn a_message_needs_json() {
        let mut rt = BlockRuntime::new(CounterBlock { count: 0 });
        let mut message = |data: &str| {
            rt.handle_later(LaterRequest::Message {
                topic: "x".to_owned(),
                data: data.to_owned(),
                from: None,
            })
        };
        assert!(message("[]").ok);
        assert!(!message("[").ok);
    }

    #[test]
    fn stdio_loop_handles_init_key_draw_and_method() {
        let input = concat!(
            r#"{"op":"init","state":{"count":5}}"#,
            "\n",
            r#"{"op":"key","event":{"key":"+"}}"#,
            "\n",
            r#"{"op":"method","name":"get","args":{}}"#,
            "\n",
            r#"{"op":"shutdown"}"#,
            "\n",
        );
        let mut output = Vec::new();
        let mut rt = BlockRuntime::new(CounterBlock { count: 0 });
        rt.run_io(input.as_bytes(), &mut output).expect("run_io");

        let text = String::from_utf8(output).expect("utf8");
        let lines: Vec<BlockResponse> = text
            .lines()
            .map(|l| serde_json::from_str(l).expect("valid response"))
            .collect();
        assert_eq!(lines.len(), 4);
        assert_eq!(
            lines[1].state.clone().map(unpack_state),
            Some(json!({ "count": 6 }))
        );
        assert_eq!(lines[2].result, Some(json!({ "count": 6 })));
    }

    #[test]
    fn state_hides_its_lists_from_lua() {
        let state = json!({ "typed": [], "missed": {} });
        assert_eq!(pack_state(&state)["json"], r#"{"missed":{},"typed":[]}"#);
        assert_eq!(unpack_state(pack_state(&state)), state);
        assert_eq!(unpack_state(state.clone()), state);
    }

    #[test]
    fn a_new_block_has_no_state() {
        struct Opened(Option<bool>);
        impl RexBlock for Opened {
            fn spec(&self) -> BlockSpec {
                CounterBlock { count: 0 }.spec()
            }
            fn on_init(&mut self, state: Option<Value>) {
                self.0 = Some(state.is_none());
            }
            fn render(&self, _frame: &mut Frame) {}
        }
        for (state, new) in [(json!({}), true), (json!({ "json": "{}" }), false)] {
            let mut runtime = BlockRuntime::new(Opened(None));
            runtime.handle(BlockRequest::Init {
                state: Some(state),
                options: None,
                size: None,
            });
            assert_eq!(runtime.block.0, Some(new));
        }
    }
}
