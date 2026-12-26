//! Virtual terminal cell frame primitives mirroring Rex's `rex.tui.style` and `frame:print`.

use serde::{Deserialize, Serialize};

/// Styling attributes mapped directly to `rex.tui.style{ ... }`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[allow(clippy::struct_excessive_bools)]
pub struct Style {
    /// Foreground hex color (e.g. `"#6fc28b"`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fg: Option<String>,
    /// Background hex color (e.g. `"#0c1116"`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bg: Option<String>,
    /// Bold text weight.
    #[serde(default, skip_serializing_if = "is_false")]
    pub bold: bool,
    /// Dimmed text styling.
    #[serde(default, skip_serializing_if = "is_false")]
    pub dim: bool,
    /// Italic styling.
    #[serde(default, skip_serializing_if = "is_false")]
    pub italic: bool,
    /// Underlined styling.
    #[serde(default, skip_serializing_if = "is_false")]
    pub underline: bool,
}

#[allow(clippy::trivially_copy_pass_by_ref)]
const fn is_false(value: &bool) -> bool {
    !*value
}

impl Style {
    /// Creates an unstyled default style.
    pub const fn plain() -> Self {
        Self {
            fg: None,
            bg: None,
            bold: false,
            dim: false,
            italic: false,
            underline: false,
        }
    }

    /// Sets the foreground hex color.
    #[must_use]
    pub fn fg(mut self, color: impl Into<String>) -> Self {
        self.fg = Some(color.into());
        self
    }

    /// Sets the background hex color.
    #[must_use]
    pub fn bg(mut self, color: impl Into<String>) -> Self {
        self.bg = Some(color.into());
        self
    }

    /// Enables bold rendering.
    #[must_use]
    pub const fn bold(mut self) -> Self {
        self.bold = true;
        self
    }

    /// Enables dim rendering.
    #[must_use]
    pub const fn dim(mut self) -> Self {
        self.dim = true;
        self
    }

    /// Enables italic rendering.
    #[must_use]
    pub const fn italic(mut self) -> Self {
        self.italic = true;
        self
    }

    /// Enables underlined rendering.
    #[must_use]
    pub const fn underline(mut self) -> Self {
        self.underline = true;
        self
    }
}

/// A styled text fragment printed inside a [`DrawOp`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Span {
    /// UTF-8 text content.
    pub text: String,
    /// Optional style attributes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub style: Option<Style>,
}

impl Span {
    /// Creates an unstyled span.
    pub fn raw(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            style: None,
        }
    }

    /// Creates a styled span.
    pub fn styled(text: impl Into<String>, style: Style) -> Self {
        Self {
            text: text.into(),
            style: Some(style),
        }
    }
}

/// One positioned `frame:print(x, y, ...)` draw instruction (1-indexed for Rex).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DrawOp {
    /// 1-based column coordinate.
    pub x: u16,
    /// 1-based row coordinate.
    pub y: u16,
    /// Ordered spans rendered starting at `(x, y)`.
    pub spans: Vec<Span>,
}

/// Mutable drawing buffer passed to [`crate::RexBlock::render`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Frame {
    /// Available frame width in terminal cells.
    pub width: u16,
    /// Available frame height in terminal cells.
    pub height: u16,
    /// Recorded draw instructions.
    pub ops: Vec<DrawOp>,
}

impl Frame {
    /// Allocates an empty frame with the given viewport dimensions.
    pub const fn new(width: u16, height: u16) -> Self {
        Self {
            width,
            height,
            ops: Vec::new(),
        }
    }

    /// Appends a `frame:print(x, y, spans...)` operation.
    pub fn print(&mut self, x: u16, y: u16, spans: impl Into<Vec<Span>>) {
        if x == 0 || y == 0 || x > self.width || y > self.height {
            return;
        }
        self.ops.push(DrawOp {
            x,
            y,
            spans: spans.into(),
        });
    }

    /// Convenience helper to print a single plain text string at `(x, y)`.
    pub fn print_text(&mut self, x: u16, y: u16, text: impl Into<String>) {
        self.print(x, y, vec![Span::raw(text)]);
    }

    /// Convenience helper to print a single styled string at `(x, y)`.
    pub fn print_styled(&mut self, x: u16, y: u16, text: impl Into<String>, style: Style) {
        self.print(x, y, vec![Span::styled(text, style)]);
    }
}
