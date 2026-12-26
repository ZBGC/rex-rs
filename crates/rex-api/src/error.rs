//! Error types for [`crate::RexClient`] and schema operations.

use thiserror::Error;

/// Errors returned by Rex Server API operations.
#[derive(Debug, Error)]
pub enum RexApiError {
    /// Failed to spawn or communicate with the `rex` executable.
    #[error("failed to execute rex CLI: {0}")]
    Io(#[from] std::io::Error),

    /// The `rex` CLI exited with a non-zero status code.
    #[error("rex command failed (exit {exit_code:?}): {stderr}")]
    CommandFailed {
        /// Process exit code if available.
        exit_code: Option<i32>,
        /// Standard error output from `rex`.
        stderr: String,
    },

    /// JSON serialization or deserialization failed.
    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),

    /// The Rex server returned a structured API error.
    #[error("rex server error ({code}): {message}")]
    Server {
        /// Machine-readable error code (e.g. `bad_request`, `method_not_found`).
        code: String,
        /// Human-readable diagnostic message.
        message: String,
    },
}

/// Convenience result alias for Rex API calls.
pub type Result<T> = std::result::Result<T, RexApiError>;
