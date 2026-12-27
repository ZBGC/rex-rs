#![cfg_attr(test, allow(clippy::expect_used, clippy::unwrap_used))]

//! Zero-dependency encoder, parser, and TTY-safe emitter for Rex's
//! **OSC 7501 Program Status Protocol**.
//!
//! Programs running inside Superlogical Rex (and compatible terminals) emit
//! `ESC ] 7501 ; <kv-pairs> ST` escape sequences so the terminal can display
//! live status pills (`working`, `blocked`, `done`, `error`, `idle`) and
//! trigger attention notifications.
//!
//! # Example
//! ```
//! use rexkit_osc::{ProgramStatus, StatusState};
//!
//! let seq = ProgramStatus::new(StatusState::Working)
//!     .with_app("rex-wpm")
//!     .with_message("Running 30s Rust snippet sprint")
//!     .encode();
//!
//! assert!(seq.starts_with("\x1b]7501;"));
//! assert!(seq.ends_with("\x1b\\"));
//! ```

use std::fmt;
use std::io::{self, IsTerminal, Write};

/// OSC numeric identifier for the Program Status Protocol.
pub const OSC_CODE: u16 = 7501;

/// Maximum sanitized message byte length before base64 encoding.
pub const MAX_MESSAGE_BYTES: usize = 200;

/// Program execution state reported to Rex.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum StatusState {
    /// The program is actively executing work.
    Working,
    /// The program is waiting on human input or approval.
    Blocked,
    /// The program finished its current task successfully.
    Done,
    /// The program encountered an error.
    Error,
    /// The program is idle and ready for input.
    Idle,
    /// Clear any previously reported program status.
    Clear,
}

impl StatusState {
    /// Returns the wire-format state string.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Working => "working",
            Self::Blocked => "blocked",
            Self::Done => "done",
            Self::Error => "error",
            Self::Idle => "idle",
            Self::Clear => "clear",
        }
    }

    /// Parses a wire-format state string.
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "working" => Some(Self::Working),
            "blocked" => Some(Self::Blocked),
            "done" => Some(Self::Done),
            "error" => Some(Self::Error),
            "idle" => Some(Self::Idle),
            "clear" => Some(Self::Clear),
            _ => None,
        }
    }

    /// Returns `true` if this state should draw the user's attention.
    pub const fn needs_attention(self) -> bool {
        matches!(self, Self::Blocked | Self::Error | Self::Done)
    }
}

impl fmt::Display for StatusState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// A structured OSC 7501 program status report.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProgramStatus {
    /// Current execution state.
    pub state: StatusState,
    /// Optional application identifier (e.g. `"claude"`, `"agy"`, `"rex-wpm"`).
    pub app: Option<String>,
    /// Optional short human-readable status message.
    pub message: Option<String>,
    /// Optional progress percentage (`0..=100`).
    pub progress: Option<u8>,
}

impl ProgramStatus {
    /// Creates a new status report with the given state.
    pub const fn new(state: StatusState) -> Self {
        Self {
            state,
            app: None,
            message: None,
            progress: None,
        }
    }

    /// Sets the sanitized `app` field.
    #[must_use]
    pub fn with_app(mut self, app: impl Into<String>) -> Self {
        let sanitized = sanitize_token(&app.into());
        if !sanitized.is_empty() {
            self.app = Some(sanitized);
        }
        self
    }

    /// Sets the `msg` field (sanitized and capped to [`MAX_MESSAGE_BYTES`]).
    #[must_use]
    pub fn with_message(mut self, message: impl Into<String>) -> Self {
        let sanitized = sanitize_message(&message.into());
        if !sanitized.is_empty() {
            self.message = Some(sanitized);
        }
        self
    }

    /// Sets an optional progress percentage, clamped to `0..=100`.
    #[must_use]
    pub const fn with_progress(mut self, percent: u8) -> Self {
        self.progress = Some(if percent > 100 { 100 } else { percent });
        self
    }

    /// Encodes the report into a complete `ESC ] 7501 ; ... ESC \` sequence.
    pub fn encode(&self) -> String {
        let mut fields = Vec::with_capacity(4);
        fields.push(format!("state={}", self.state.as_str()));

        if let Some(app) = &self.app {
            let clean = sanitize_token(app);
            if !clean.is_empty() {
                fields.push(format!("app={clean}"));
            }
        }

        if let Some(progress) = self.progress {
            fields.push(format!("progress={}", progress.min(100)));
        }

        if let Some(message) = &self.message {
            let clean = sanitize_message(message);
            if !clean.is_empty() {
                fields.push(format!("msg={}", base64_encode(clean.as_bytes())));
            }
        }

        format!("\x1b]{OSC_CODE};{}\x1b\\", fields.join(":"))
    }

    /// Parses a raw OSC 7501 escape sequence or its `state=...` payload.
    pub fn parse(input: &str) -> Result<Self, ParseError> {
        let payload = strip_osc_envelope(input)?;
        let mut state = None;
        let mut app = None;
        let mut message = None;
        let mut progress = None;

        for segment in payload.split(':') {
            if segment.is_empty() {
                continue;
            }
            let Some((key, value)) = segment.split_once('=') else {
                return Err(ParseError::MalformedField(segment.to_owned()));
            };
            match key {
                "state" => {
                    state = Some(
                        StatusState::parse(value)
                            .ok_or_else(|| ParseError::UnknownState(value.to_owned()))?,
                    );
                }
                "app" => {
                    if !value.is_empty() {
                        app = Some(value.to_owned());
                    }
                }
                "progress" => {
                    let pct = value
                        .parse::<u8>()
                        .map_err(|_| ParseError::InvalidProgress(value.to_owned()))?;
                    progress = Some(pct.min(100));
                }
                "msg" => {
                    let bytes = base64_decode(value)?;
                    let decoded = String::from_utf8(bytes).map_err(|_| ParseError::InvalidUtf8)?;
                    message = Some(decoded);
                }
                _ => {}
            }
        }

        let state = state.ok_or(ParseError::MissingState)?;
        Ok(Self {
            state,
            app,
            message,
            progress,
        })
    }

    /// Writes the encoded OSC 7501 sequence to `writer`.
    pub fn write_to<W: Write>(&self, writer: &mut W) -> io::Result<()> {
        writer.write_all(self.encode().as_bytes())?;
        writer.flush()
    }

    /// Emits the sequence to `stdout` only when `stdout` is an interactive TTY.
    ///
    /// Returns `Ok(true)` if emitted, or `Ok(false)` when skipped because
    /// output is piped or redirected.
    pub fn emit_to_stdout_if_tty(&self) -> io::Result<bool> {
        let mut stdout = io::stdout().lock();
        if !stdout.is_terminal() {
            return Ok(false);
        }
        self.write_to(&mut stdout)?;
        Ok(true)
    }
}

/// Errors produced when decoding an OSC 7501 payload.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParseError {
    /// Envelope prefix was present for a different OSC code.
    WrongOscCode,
    /// A `key=value` segment was missing `=`.
    MalformedField(String),
    /// Required `state=` field was absent.
    MissingState,
    /// State value was not recognized.
    UnknownState(String),
    /// Progress value was not a valid integer.
    InvalidProgress(String),
    /// Base64 `msg` field was invalid.
    InvalidBase64,
    /// Decoded `msg` bytes were not valid UTF-8.
    InvalidUtf8,
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::WrongOscCode => write!(f, "expected OSC {OSC_CODE} sequence"),
            Self::MalformedField(field) => write!(f, "malformed OSC 7501 field: {field}"),
            Self::MissingState => write!(f, "missing required 'state' field"),
            Self::UnknownState(state) => write!(f, "unknown OSC 7501 state: {state}"),
            Self::InvalidProgress(val) => write!(f, "invalid progress value: {val}"),
            Self::InvalidBase64 => write!(f, "invalid base64 in 'msg' field"),
            Self::InvalidUtf8 => write!(f, "decoded 'msg' payload is not valid UTF-8"),
        }
    }
}

impl std::error::Error for ParseError {}

fn strip_osc_envelope(input: &str) -> Result<&str, ParseError> {
    if let Some(rest) = input.strip_prefix("\x1b]") {
        let Some((code, body)) = rest.split_once(';') else {
            return Err(ParseError::WrongOscCode);
        };
        if code != "7501" {
            return Err(ParseError::WrongOscCode);
        }
        let trimmed = body
            .strip_suffix("\x1b\\")
            .or_else(|| body.strip_suffix('\x07'))
            .unwrap_or(body);
        Ok(trimmed)
    } else {
        Ok(input)
    }
}

fn sanitize_token(input: &str) -> String {
    input
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
        .take(64)
        .collect()
}

fn sanitize_message(input: &str) -> String {
    let cleaned: String = input
        .chars()
        .map(|c| match c {
            '\n' | '\r' | '\t' => ' ',
            c if c.is_control() => ' ',
            c => c,
        })
        .collect();
    let trimmed = cleaned.trim();
    if trimmed.len() <= MAX_MESSAGE_BYTES {
        return trimmed.to_owned();
    }
    let mut end = MAX_MESSAGE_BYTES;
    while end > 0 && !trimmed.is_char_boundary(end) {
        end -= 1;
    }
    trimmed[..end].to_owned()
}

const B64_TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

fn base64_encode(input: &[u8]) -> String {
    let mut out = String::with_capacity(input.len().div_ceil(3) * 4);
    for chunk in input.chunks(3) {
        let b0 = u32::from(chunk[0]);
        let b1 = if chunk.len() > 1 {
            u32::from(chunk[1])
        } else {
            0
        };
        let b2 = if chunk.len() > 2 {
            u32::from(chunk[2])
        } else {
            0
        };
        let triple = (b0 << 16) | (b1 << 8) | b2;

        out.push(B64_TABLE[((triple >> 18) & 0x3F) as usize] as char);
        out.push(B64_TABLE[((triple >> 12) & 0x3F) as usize] as char);
        if chunk.len() > 1 {
            out.push(B64_TABLE[((triple >> 6) & 0x3F) as usize] as char);
        } else {
            out.push('=');
        }
        if chunk.len() > 2 {
            out.push(B64_TABLE[(triple & 0x3F) as usize] as char);
        } else {
            out.push('=');
        }
    }
    out
}

fn base64_val(byte: u8) -> Option<u32> {
    match byte {
        b'A'..=b'Z' => Some(u32::from(byte - b'A')),
        b'a'..=b'z' => Some(u32::from(byte - b'a' + 26)),
        b'0'..=b'9' => Some(u32::from(byte - b'0' + 52)),
        b'+' => Some(62),
        b'/' => Some(63),
        _ => None,
    }
}

#[allow(clippy::cast_possible_truncation)]
fn base64_decode(input: &str) -> Result<Vec<u8>, ParseError> {
    let bytes = input.as_bytes();
    if bytes.is_empty() {
        return Ok(Vec::new());
    }
    if !bytes.len().is_multiple_of(4) {
        return Err(ParseError::InvalidBase64);
    }

    let mut out = Vec::with_capacity((bytes.len() / 4) * 3);
    for chunk in bytes.as_chunks::<4>().0 {
        let a = base64_val(chunk[0]).ok_or(ParseError::InvalidBase64)?;
        let b = base64_val(chunk[1]).ok_or(ParseError::InvalidBase64)?;
        let c = if chunk[2] == b'=' {
            None
        } else {
            Some(base64_val(chunk[2]).ok_or(ParseError::InvalidBase64)?)
        };
        let d = if chunk[3] == b'=' {
            None
        } else {
            Some(base64_val(chunk[3]).ok_or(ParseError::InvalidBase64)?)
        };

        out.push(((a << 2) | (b >> 4)) as u8);
        if let Some(c_val) = c {
            out.push((((b & 0x0F) << 4) | (c_val >> 2)) as u8);
            if let Some(d_val) = d {
                out.push((((c_val & 0x03) << 6) | d_val) as u8);
            }
        } else if d.is_some() {
            return Err(ParseError::InvalidBase64);
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip_status_with_message_and_progress() {
        let status = ProgramStatus::new(StatusState::Blocked)
            .with_app("claude-code")
            .with_progress(75)
            .with_message("Approve git push?\nline2");

        let encoded = status.encode();
        assert!(encoded.starts_with("\x1b]7501;state=blocked:app=claude-code:progress=75:msg="));
        assert!(encoded.ends_with("\x1b\\"));

        let decoded = ProgramStatus::parse(&encoded).expect("valid osc 7501");
        assert_eq!(decoded.state, StatusState::Blocked);
        assert_eq!(decoded.app.as_deref(), Some("claude-code"));
        assert_eq!(decoded.progress, Some(75));
        assert_eq!(decoded.message.as_deref(), Some("Approve git push? line2"));
        assert!(decoded.state.needs_attention());
    }

    #[test]
    fn clamps_long_utf8_messages_on_char_boundary() {
        let long = "🦀".repeat(80);
        let status = ProgramStatus::new(StatusState::Working).with_message(long);
        let msg = status.message.as_deref().expect("message present");
        assert!(msg.len() <= MAX_MESSAGE_BYTES);
        assert!(msg.is_char_boundary(msg.len()));
    }

    #[test]
    fn parses_bel_terminated_sequence() {
        let raw = "\x1b]7501;state=done:app=watch\x07";
        let decoded = ProgramStatus::parse(raw).expect("valid BEL terminated sequence");
        assert_eq!(decoded.state, StatusState::Done);
        assert_eq!(decoded.app.as_deref(), Some("watch"));
    }

    #[test]
    fn rejects_wrong_osc_code() {
        let err = ProgramStatus::parse("\x1b]9;hello\x1b\\").expect_err("wrong code");
        assert_eq!(err, ParseError::WrongOscCode);
    }
}
