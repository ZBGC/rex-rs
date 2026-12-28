//! Wire protocol types shared between Rex's Lua block shim and a Rust [`crate::BlockRuntime`].

use crate::frame::DrawOp;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::path::PathBuf;

/// Metadata describing a single callable block method (`rex block call`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BlockMethodSpec {
    /// Method identifier (e.g. `"start"`, `"mode"`, `"stats"`).
    pub name: String,
    /// Short human-readable description exposed by `rex api describe`.
    pub description: String,
    /// Argument map (`arg_name -> Rex Lua type string`, e.g. `"string?"`).
    #[serde(default)]
    pub args: BTreeMap<String, String>,
    /// Optional default key binding (Rex `1.1.0-preview.4+` `keys` field).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub keys: Option<String>,
}

/// Static declaration metadata for a custom Rex block plugin.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BlockSpec {
    /// Reverse-DNS flavor name (e.g. `"com.example.notes.pane"`).
    ///
    /// Rex loads only one plugin for each prefix, which is everything before the last dot. So
    /// give each plugin its own, such as `com.example.notes` here.
    pub flavor: String,
    /// Short Lua module/plugin name (e.g. `"rex_wpm"`).
    pub plugin_name: String,
    /// Default command palette action name (e.g. `"rex_wpm_open"`).
    pub action_name: String,
    /// Display title shown in Rex panes and command palette.
    pub title: String,
    /// Command palette category (e.g. `"Tools"`, `"Games"`, `"Data"`).
    pub category: String,
    /// Space-separated command palette search keywords.
    pub keywords: String,
    /// Human-readable description of the block.
    pub description: String,
    /// Executable name spawned by the Lua shim (e.g. `"rex-wpm"`).
    pub binary_name: String,
    /// CLI arguments passed when starting the Rust block daemon (e.g. `["--block-daemon"]`).
    #[serde(default)]
    pub daemon_args: Vec<String>,
    /// Structured methods exposed via `rex block call`.
    #[serde(default)]
    pub methods: Vec<BlockMethodSpec>,
}

/// Keyboard input event forwarded from Rex into the block.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct KeyEvent {
    /// Key character or symbolic name (e.g. `"a"`, `"Enter"`, `"Backspace"`, `"Tab"`, `"Esc"`).
    pub key: String,
    /// Whether Ctrl was held.
    #[serde(default)]
    pub ctrl: bool,
    /// Whether Alt/Option was held.
    #[serde(default)]
    pub alt: bool,
    /// Whether Shift was held.
    #[serde(default)]
    pub shift: bool,
}

/// Mouse event kind forwarded from Rex.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum MouseKind {
    /// Mouse button pressed.
    Down,
    /// Mouse button released.
    Up,
    /// Mouse dragged while held.
    Drag,
    /// Scroll wheel up.
    ScrollUp,
    /// Scroll wheel down.
    ScrollDown,
}

/// Mouse input event forwarded from Rex.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MouseEvent {
    /// 1-based column cell.
    pub x: u16,
    /// 1-based row cell.
    pub y: u16,
    /// Event kind.
    pub kind: MouseKind,
    /// Mouse button name if applicable (`"left"`, `"right"`, `"middle"`).
    #[serde(default)]
    pub button: Option<String>,
}

/// What a program in a terminal last reported with OSC 7501. Coding agents report one, and so can
/// builds and other long-running programs.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct AgentStatus {
    /// Session that holds the terminal.
    pub session_id: String,
    /// The terminal's block.
    pub block_id: String,
    /// Program name (e.g. `"claude-code"`).
    #[serde(default)]
    pub app: Option<String>,
    /// `"idle"`, `"working"`, `"blocked"`, `"done"`, `"error"`, or a state added to Rex later.
    pub state: String,
    /// What the program is doing or waiting for.
    #[serde(default)]
    pub message: Option<String>,
    /// Working directory of the program in the terminal's foreground.
    #[serde(default)]
    pub directory: Option<PathBuf>,
}

/// A call to Rex's server API, for the block's Lua to make. See [`crate::RexBlock::take_calls`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RexCall {
    /// Method name (e.g. `"session.new_split"`). `rex api list` lists them.
    pub method: String,
    /// The method's arguments, as an object.
    pub params: Value,
}

/// A message from another block. See the
/// [block message convention](https://github.com/ZBGC/rexkit/blob/main/docs/block-messages.md).
///
/// Anything that can reach the Rex server can send one, so show it to the user instead of acting on
/// it alone.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Message {
    /// What it's about, such as `"selection"`.
    pub topic: String,
    /// The topic's data.
    #[serde(default)]
    pub data: Value,
    /// The sender's block ID, if it gave one.
    #[serde(default)]
    pub from: Option<String>,
}

impl RexCall {
    /// The method name of a [`message`](Self::message). The generated Lua sends these, and not Rex.
    pub const MESSAGE: &'static str = "rexkit.message";

    /// Give this as a call's `session_id` for the session that the block itself is in.
    ///
    /// ```
    /// use rexkit_block::RexCall;
    /// use serde_json::json;
    ///
    /// let layout = json!({ "block": { "flavor": "com.superlogical.terminal.shell" } });
    /// let call = RexCall::new(
    ///     "session.new_window",
    ///     json!({ "session_id": RexCall::HERE, "layout": layout }),
    /// );
    /// ```
    pub const HERE: &'static str = "rexkit.here";

    /// Sends a message to the other blocks in the session, or only to those of the flavor `to`.
    ///
    /// They get it in [`on_message`](crate::RexBlock::on_message). If none took it,
    /// [`on_call_failed`](crate::RexBlock::on_call_failed) gets [`MESSAGE`](Self::MESSAGE).
    pub fn message(to: Option<&str>, topic: &str, data: &Value) -> Self {
        // As text, so that Lua keeps empty lists as they are.
        let params = json!({ "to": to, "topic": topic, "data": data.to_string() });
        Self::new(Self::MESSAGE, params)
    }

    /// Asks the other blocks in the session, or only those of the flavor `to`.
    ///
    /// The first [`answer`](crate::RexBlock::answer) comes back in
    /// [`on_answer`](crate::RexBlock::on_answer). If nobody answers,
    /// [`on_call_failed`](crate::RexBlock::on_call_failed) gets [`MESSAGE`](Self::MESSAGE).
    pub fn ask(to: Option<&str>, topic: &str, data: &Value) -> Self {
        let mut call = Self::message(to, topic, data);
        call.params["ask"] = Value::Bool(true);
        call
    }

    /// Calls `method` with `params`.
    pub fn new(method: impl Into<String>, params: Value) -> Self {
        Self {
            method: method.into(),
            params,
        }
    }

    /// Pastes `text` into a terminal and presses Enter, as one input that nothing can split.
    ///
    /// Don't send this to an agent whose state is `blocked`: Enter could approve what it asks.
    pub fn submit(session_id: &str, block_id: &str, text: &str) -> Self {
        Self::new(
            "block.method",
            json!({
                "session_id": session_id,
                "block_id": block_id,
                "method": "input",
                "args": { "parts": [{ "paste": text }, { "key": "enter" }] },
            }),
        )
    }
}

/// Incoming JSON-lines request from the Rex Lua shim to the Rust block daemon.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case")]
pub enum BlockRequest {
    /// Initialize or restore a block instance with previously saved state.
    Init {
        /// Restored JSON state from Rex's `block.state`, if any.
        #[serde(default)]
        state: Option<Value>,
        /// Options that the block was opened with.
        #[serde(default)]
        options: Option<Value>,
        /// Width and height of the block in cells.
        #[serde(default)]
        size: Option<(u16, u16)>,
    },
    /// Handle pasted text.
    Paste {
        /// The text.
        text: String,
    },
    /// Report that Rex refused a [`RexCall`].
    CallFailed {
        /// The method that was called.
        method: String,
        /// Why it failed.
        error: String,
    },
    /// Render the block for a viewport of `(width, height)` cells.
    Draw {
        /// Viewport width in cells.
        width: u16,
        /// Viewport height in cells.
        height: u16,
    },
    /// Handle a keyboard press.
    Key {
        /// Key details.
        event: KeyEvent,
    },
    /// Handle a mouse interaction.
    Mouse {
        /// Mouse details.
        event: MouseEvent,
    },
    /// Handle a periodic tick (used for live timers, WPM updates, animations).
    Tick {
        /// Elapsed milliseconds since last tick.
        elapsed_ms: u64,
    },
    /// Report the programs that have a status, such as coding agents.
    Agents {
        /// Every status in every session.
        agents: Vec<AgentStatus>,
    },
    /// Invoke a structured block method (`rex block call`).
    Method {
        /// Method name.
        name: String,
        /// Method arguments JSON object.
        #[serde(default)]
        args: Value,
    },
    /// Gracefully shut down the block worker.
    Shutdown,
}

/// Outgoing JSON-lines response from the Rust block daemon back to Rex.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BlockResponse {
    /// Whether the operation succeeded.
    pub ok: bool,
    /// Rendered draw instructions (present on `draw` or state-changing ops).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub ops: Vec<DrawOp>,
    /// Updated persistent state for Rex to save in `block.state`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub state: Option<Value>,
    /// Method return payload (present for `method` requests).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub result: Option<Value>,
    /// Calls for Rex to make (present for `shutdown` requests).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub calls: Vec<RexCall>,
    /// Error message when `ok == false`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

impl BlockResponse {
    /// Creates a successful response carrying rendered draw ops and optional state.
    pub const fn frame(ops: Vec<DrawOp>, state: Option<Value>) -> Self {
        Self {
            ok: true,
            ops,
            state,
            result: None,
            calls: Vec::new(),
            error: None,
        }
    }

    /// Creates a successful response for a structured block method call.
    pub const fn method_ok(result: Value, state: Option<Value>) -> Self {
        Self {
            ok: true,
            ops: Vec::new(),
            state,
            result: Some(result),
            calls: Vec::new(),
            error: None,
        }
    }

    /// Creates an error response.
    pub fn err(message: impl Into<String>) -> Self {
        Self {
            ok: false,
            ops: Vec::new(),
            state: None,
            result: None,
            calls: Vec::new(),
            error: Some(message.into()),
        }
    }
}
