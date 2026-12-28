#![cfg_attr(test, allow(clippy::expect_used, clippy::unwrap_used))]

//! One API for the coding agents that people run in Rex, so a block doesn't have to know how each
//! of them works.
//!
//! - [`Follower`] tells a block what an agent changed, each time it finishes a turn.
//! - [`turns`] lists saved turns, shows their changes, and undoes them.
//! - [`ask()`] asks an agent something, and follows its answer. With [`ask_with`], the user decides
//!   what it may do.
//! - [`conversations()`] lists the conversations that agents have saved, with their projects.
//! - [`usage()`] tells how much of each plan's limits is used.
//! - [`models()`] lists the models that an agent offers.
//!
//! It runs the user's own `claude`, `codex` and `agy` commands, with their sign-in. Asking counts toward
//! their plan's limits, and the rest uses no tokens.
//!
//! The types are saved as the JSON in
//! [Agent data](https://github.com/ZBGC/rexkit/blob/main/docs/agent-data.md).

mod ask;
mod conversations;
mod follow;
mod models;
pub mod turns;
mod usage;

pub use ask::{ask, ask_with, Access, Answer, Next, Question, Step, StepState};
pub use conversations::{conversations, project, Conversation};
pub use follow::{work, Follower};
pub use models::{models, Model};
pub use turns::{Repo, Turn};
pub use usage::{all_usage, usage, Limit, Limits};

use rexkit_block::{process::find_program, AgentStatus};
use serde::{Deserialize, Serialize};
use std::{fmt, path::PathBuf};

/// Why something failed, in words for the user.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Error(String);

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for Error {}

impl From<String> for Error {
    fn from(text: String) -> Self {
        Self(text)
    }
}

impl From<&str> for Error {
    fn from(text: &str) -> Self {
        Self(text.to_owned())
    }
}

/// The result of asking an agent, or Git, for something.
pub type Result<T> = std::result::Result<T, Error>;

/// A coding agent that this crate can talk to.
///
/// [`Follower`] and [`turns`] work with every agent that reports its status to Rex, and not only
/// with these.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub enum Agent {
    /// Claude Code, the `claude` command.
    #[default]
    #[serde(rename = "claude-code", alias = "Claude")]
    Claude,
    /// Codex, the `codex` command. Only [`ask()`], [`ask_with`] and [`models()`] know it so far.
    #[serde(rename = "codex", alias = "Codex")]
    Codex,
    /// Antigravity, the `agy` command.
    #[serde(rename = "antigravity", alias = "Antigravity")]
    Antigravity,
}

impl Agent {
    /// Every agent that this crate can ask.
    pub const KNOWN: &'static [Self] = &[Self::Claude, Self::Codex, Self::Antigravity];

    /// The agents that everything in this crate works with. [`KNOWN`](Self::KNOWN) has more.
    pub const ALL: [Self; 2] = [Self::Claude, Self::Antigravity];

    /// The name for people.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Claude => "Claude",
            Self::Codex => "Codex",
            Self::Antigravity => "Antigravity",
        }
    }

    /// The name in saved data, such as `claude-code`.
    pub const fn id(self) -> &'static str {
        match self {
            Self::Claude => "claude-code",
            Self::Codex => "codex",
            Self::Antigravity => "antigravity",
        }
    }

    /// The name of its command.
    pub const fn program(self) -> &'static str {
        match self {
            Self::Claude => "claude",
            Self::Codex => "codex",
            Self::Antigravity => "agy",
        }
    }

    /// The agent with this [`id`](Self::id) or command.
    pub fn from_name(name: &str) -> Option<Self> {
        Self::KNOWN
            .iter()
            .copied()
            .find(|agent| [agent.id(), agent.program()].contains(&name))
    }

    /// The agent that reported a status, if it's one of these.
    pub fn of(status: &AgentStatus) -> Option<Self> {
        Self::from_name(status.app.as_deref()?)
    }

    /// Where its command is, or `None` if it isn't installed.
    pub fn find(self) -> Option<PathBuf> {
        find_program(self.program())
    }

    fn require(self) -> Result<PathBuf> {
        self.find()
            .ok_or_else(|| format!("{} isn't installed", self.program()).into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn agents_are_saved_by_id_and_old_names_still_load() {
        for &agent in Agent::KNOWN {
            let json = serde_json::to_string(&agent).unwrap();
            assert_eq!(json, format!("{:?}", agent.id()));
            let old = format!("{:?}", format!("{agent:?}"));
            assert_eq!(serde_json::from_str::<Agent>(&old).unwrap(), agent);
        }
        assert_eq!(Agent::from_name("agy"), Some(Agent::Antigravity));
        assert_eq!(Agent::from_name("vim"), None);
    }
}
