//! Strongly-typed request, response, and event models for the Rex Server API.

use rexkit_osc::StatusState;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Response from `server.version`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ServerVersion {
    /// Semantic version string reported by the Rex server.
    pub rex_version: String,
    /// Platform identifier (e.g. `darwin_arm64`, `windows_amd64`, `linux_amd64`).
    #[serde(default)]
    pub platform: Option<String>,
    /// Server API revision number when reported.
    #[serde(default)]
    pub api_revision: Option<u64>,
}

/// Direction for splitting a pane in Rex.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SplitDirection {
    /// Place the new pane beside the anchor pane.
    Horizontal,
    /// Place the new pane above or below the anchor pane.
    Vertical,
}

/// Side relative to an anchor pane when creating a split.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SplitSide {
    /// Insert before the anchor pane.
    Before,
    /// Insert after the anchor pane.
    After,
}

/// Layout specification for spawning a block inside a window or split.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BlockLayout {
    /// Block configuration payload.
    pub block: BlockSpawnSpec,
}

/// Specification for a single block to create.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BlockSpawnSpec {
    /// Registered block flavor (e.g. `com.superlogical.terminal`, `dev.rexkit.wpm`).
    pub flavor: String,
    /// Optional display label for the pane.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// Optional flavor-specific initial settings.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub args: Option<Value>,
}

/// Request payload for `session.new_split`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct NewSplitRequest {
    /// Target session identifier.
    pub session_id: String,
    /// Anchor block ID to split next to.
    pub anchor_id: String,
    /// Split axis.
    pub direction: SplitDirection,
    /// Insertion side relative to the anchor.
    pub side: SplitSide,
    /// Fraction of space assigned to the new split (`0.0..1.0`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ratio: Option<f64>,
    /// Layout describing the new block.
    pub layout: BlockLayout,
    /// Optional idempotency key (`1.0.0-preview.26+`) preventing duplicate creation on retry.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub idempotency_key: Option<String>,
}

/// Request payload for `session.set_block_label`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SetBlockLabelRequest {
    /// Target session ID.
    pub session_id: String,
    /// Target block ID.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub block_id: Option<String>,
    /// New human-readable display label.
    pub label: String,
}

/// Request payload for `block.method` (`rex block call`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BlockMethodRequest {
    /// Target session ID.
    pub session_id: String,
    /// Target block ID.
    pub block_id: String,
    /// Method name registered by the block.
    pub method: String,
    /// Optional JSON arguments passed to the block method.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub args: Option<Value>,
}

/// Request payload for focusing a block.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FocusBlockRequest {
    /// Target session ID.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub session_id: Option<String>,
    /// Block ID, label, or suffix to focus.
    pub block_id: String,
}

/// Generic revision response returned by mutating session calls.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RevisionResponse {
    /// Monotonic session revision number.
    pub revision: u64,
}

/// Summary of an active block reported by `rex block list --json` or session view.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BlockSummary {
    /// Unique block identifier (e.g. `block:<uuid>`).
    pub block_id: String,
    /// Block flavor (e.g. `com.superlogical.terminal.shell`).
    pub flavor: String,
    /// What provides the block (e.g. `com.superlogical.terminal`).
    #[serde(default)]
    pub creator_name: Option<String>,
    /// Human-readable label if set.
    #[serde(default)]
    pub label: Option<String>,
    /// Window that holds the block.
    #[serde(default)]
    pub window_id: Option<String>,
    /// Host running this block.
    #[serde(default)]
    pub host_id: Option<String>,
}

/// Summary of an available Server API method from `rex api list`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ApiMethodSummary {
    /// Dot-delimited method name (e.g. `session.set_block_label`).
    pub name: String,
    /// Short one-line description from the server.
    pub description: String,
}

/// Full JSON Schema descriptor for one Server API method (from `rex api describe`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MethodDescriptor {
    /// Dot-delimited method name.
    pub name: String,
    /// Human-readable description.
    #[serde(default)]
    pub description: String,
    /// Input JSON Schema object, if present.
    #[serde(default)]
    pub input_schema: Option<Value>,
    /// Output JSON Schema object, if present.
    #[serde(default)]
    pub output_schema: Option<Value>,
}

/// Live attention snapshot for a single pane/agent tracked via Rex events.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PaneAttention {
    /// Block ID reporting status.
    pub block_id: String,
    /// Session ID containing the block, if known.
    #[serde(default)]
    pub session_id: Option<String>,
    /// Pane label or app name.
    #[serde(default)]
    pub label: Option<String>,
    /// App identifier from OSC 7501 (e.g. `claude`, `agy`, `codex`).
    #[serde(default)]
    pub app: Option<String>,
    /// Current state string (`working`, `blocked`, `done`, `error`, `idle`).
    pub state: String,
    /// Optional human-readable status message.
    #[serde(default)]
    pub message: Option<String>,
}

impl PaneAttention {
    /// Reads a record from `program_status` or `program_status_changed`.
    pub(crate) fn from_record(session_id: &str, block_id: &str, record: &Value) -> Self {
        let text = |key: &str| record[key].as_str().map(ToOwned::to_owned);
        Self {
            block_id: block_id.to_owned(),
            session_id: Some(session_id.to_owned()),
            label: None,
            app: text("effective_app").or_else(|| text("app")),
            state: text("state").unwrap_or_else(|| "clear".to_owned()),
            message: text("msg"),
        }
    }

    /// Parses the string state into a typed [`StatusState`].
    pub fn status_state(&self) -> Option<StatusState> {
        StatusState::parse(&self.state)
    }

    /// Returns `true` when this pane requires user attention.
    pub fn needs_attention(&self) -> bool {
        self.status_state()
            .is_some_and(StatusState::needs_attention)
    }
}

/// Event emitted on Rex's event stream (`rex events`).
///
/// Rex nests events: a `session_event` holds the session's event, and a `block_event` in it holds
/// the block's. The accessors look through that nesting.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RexEvent {
    /// Outer event type (e.g. `session_event`, `session_created`).
    #[serde(rename = "type")]
    pub kind: String,
    /// The event's fields.
    #[serde(default)]
    pub payload: Value,
}

impl RexEvent {
    /// Session the event is about, if any.
    pub fn session_id(&self) -> Option<&str> {
        self.payload["session_id"].as_str()
    }

    /// Block that emitted the event, if any.
    pub fn block_id(&self) -> Option<&str> {
        self.block_event()?["block_id"].as_str()
    }

    /// Name of the block's event (e.g. `program_status_changed`), if a block emitted it.
    pub fn block_event_name(&self) -> Option<&str> {
        self.block_event()?["name"].as_str()
    }

    fn block_event(&self) -> Option<&Value> {
        let event = &self.payload["event"];
        (self.kind == "session_event" && event["type"] == "block_event").then(|| &event["payload"])
    }

    /// Extracts the new status if a program in a terminal changed its status.
    ///
    /// The state is `clear` if the program removed its status.
    pub fn as_pane_attention(&self) -> Option<PaneAttention> {
        if self.block_event_name() != Some("program_status_changed") {
            return None;
        }
        let record = &self.block_event()?["payload"]["record"];
        Some(PaneAttention::from_record(
            self.session_id()?,
            self.block_id()?,
            record,
        ))
    }
}

#[cfg(test)]
mod event_tests {
    use super::*;

    // From Rex 1.1.0-preview.4.
    const STATUS: &str = r#"{"type":"session_event","payload":{"session_id":"session:1","event":{"type":"block_event","payload":{"block_id":"block:2","creator_name":"com.superlogical.terminal","name":"program_status_changed","payload":{"id":"","record":{"state":"working","app":"claude-code","effective_app":"claude-code","msg":"hi"},"reason":"report"}}}}}"#;

    #[test]
    fn reads_a_nested_status_event() {
        let event: RexEvent = serde_json::from_str(STATUS).unwrap();
        let status = event.as_pane_attention().unwrap();
        assert_eq!(status.session_id.as_deref(), Some("session:1"));
        assert_eq!(status.block_id, "block:2");
        assert_eq!(status.app.as_deref(), Some("claude-code"));
        assert_eq!(status.state, "working");
        assert_eq!(status.message.as_deref(), Some("hi"));
    }

    #[test]
    fn other_events_have_no_status() {
        let json = r#"{"type":"session_created","payload":{"session_id":"session:1"}}"#;
        let event: RexEvent = serde_json::from_str(json).unwrap();
        assert_eq!(event.session_id(), Some("session:1"));
        assert_eq!(event.as_pane_attention(), None);
    }
}
