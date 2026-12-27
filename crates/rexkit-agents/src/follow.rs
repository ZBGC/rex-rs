//! Notices when an agent starts and finishes a turn, and saves what it changed.

use crate::turns::{now_ms, Repo, Turn};
use rexkit_block::{
    task::{Task, TaskState},
    AgentStatus,
};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

const BEGIN: &str = "rexkit-agents.begin";
const END: &str = "rexkit-agents.end";

/// Follows one agent, and saves its turns. Keep it in the block's state.
///
/// Give it each [`on_agents`](rexkit_block::RexBlock::on_agents), and call [`work`] in `main`:
///
/// ```no_run
/// use rexkit_agents::{work, Follower};
/// use rexkit_block::{task, AgentStatus};
///
/// # let agents: Vec<AgentStatus> = Vec::new();
/// // First thing in `main`: saving a turn happens in the background.
/// if task::serve(|name, input, _| work(name, &input).unwrap_or_else(|| Err("unknown work".into()))) {
///     return;
/// }
///
/// // In `on_agents`.
/// let mut follower = Follower::default();
/// if let Some(turn) = follower.update(&agents) {
///     let files = follower.repo().and_then(|repo| repo.files(&turn).ok());
///     println!("{} changed {files:?}", turn.app);
/// }
/// ```
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Follower {
    /// Without one, the agent's own directory is used.
    directory: Option<PathBuf>,
    repo: Option<Repo>,
    agent: Option<AgentStatus>,
    /// When the running turn started, in Unix milliseconds.
    running: Option<u64>,
    /// The terminal of the agent in that turn, which may be gone when it ends.
    pane: String,
    beginning: Option<Task>,
    ending: Option<Task>,
    error: Option<String>,
}

impl Follower {
    /// Uses the repository that holds `directory`, whatever directory the agent is in.
    pub fn set_directory(&mut self, directory: Option<PathBuf>) {
        self.directory = directory;
    }

    /// The agent that it follows. It stays with one while that is there, and otherwise prefers one
    /// that is working.
    pub const fn agent(&self) -> Option<&AgentStatus> {
        self.agent.as_ref()
    }

    /// The Git repository that the agent works in.
    pub const fn repo(&self) -> Option<&Repo> {
        self.repo.as_ref()
    }

    /// Whether the agent is in a turn. One that waits for permission still is.
    pub const fn is_running(&self) -> bool {
        self.running.is_some()
    }

    /// Takes the last problem with saving a turn, if there was one.
    pub const fn take_error(&mut self) -> Option<String> {
        self.error.take()
    }

    /// Takes the status of every agent, and returns a turn that has just been saved. A turn that
    /// changed no files isn't one.
    ///
    /// Several blocks can follow the same agent. Each gets the turn, and it's saved once.
    pub fn update(&mut self, agents: &[AgentStatus]) -> Option<Turn> {
        self.choose(agents);
        self.checkpoint();
        if let Some(Err(error)) = poll(&mut self.beginning) {
            self.error = Some(error);
        }
        match poll(&mut self.ending)? {
            Ok(turn) => serde_json::from_value(turn).ok(),
            Err(error) => {
                self.error = Some(error);
                None
            }
        }
    }

    fn choose(&mut self, agents: &[AgentStatus]) {
        let current = self
            .agent
            .as_ref()
            .and_then(|agent| agents.iter().find(|other| other.block_id == agent.block_id));
        let mut candidates = agents.iter().filter(|agent| {
            self.directory.is_some() || agent.directory.as_deref().and_then(Repo::find).is_some()
        });
        let next = current.or_else(|| {
            let first = candidates.next()?;
            if first.state == "working" {
                return Some(first);
            }
            Some(candidates.find(|a| a.state == "working").unwrap_or(first))
        });
        let directory = self.directory.clone();
        let directory = directory.or_else(|| next.and_then(|agent| agent.directory.clone()));
        // An agent can change its directory, but its turn stays in one repository.
        if self.running.is_none() && self.repo.as_ref().map(Repo::root) != directory.as_deref() {
            if let Some(repo) = directory.as_deref().and_then(Repo::find) {
                self.repo = Some(repo);
            }
        }
        self.agent = next.cloned();
    }

    fn checkpoint(&mut self) {
        let Some(root) = self.repo.as_ref().map(Repo::root) else {
            return;
        };
        let agent = self.agent.as_ref();
        let state = agent.map(|agent| agent.state.as_str());
        match (self.running, state) {
            // The end of the last turn has to be saved before this one starts.
            (None, Some("working")) if self.ending.is_none() => {
                let started = now_ms();
                let pane = agent.map_or("", |agent| &agent.block_id);
                let app = agent.and_then(|agent| agent.app.as_deref());
                let input = json!({ "root": root, "started": started, "pane": pane, "app": app.unwrap_or("agent") });
                match Task::start(BEGIN, &input) {
                    Ok(task) => {
                        self.beginning = Some(task);
                        self.running = Some(started);
                        self.pane = pane.to_owned();
                    }
                    Err(err) => self.error = Some(err.to_string()),
                }
            }
            (Some(started), state) if !matches!(state, Some("working" | "blocked")) => {
                // Until its start is saved, a missing turn isn't one that changed nothing.
                let saved = self.beginning.is_none();
                let input =
                    json!({ "root": root, "started": started, "pane": self.pane, "saved": saved });
                match Task::start(END, &input) {
                    Ok(task) => self.ending = Some(task),
                    Err(err) => self.error = Some(err.to_string()),
                }
                self.running = None;
            }
            _ => {}
        }
    }
}

/// The task's result once it has one, after which the task is dropped.
fn poll(task: &mut Option<Task>) -> Option<Result<Value, String>> {
    let result = match task.as_mut()?.poll() {
        TaskState::Done(value) => Ok(value),
        TaskState::Failed(error) => Err(error),
        _ => return None,
    };
    *task = None;
    Some(result)
}

/// Does a [`Follower`]'s work in the background, or returns `None` if `name` isn't its work.
///
/// Call it from [`task::serve`](rexkit_block::task::serve).
pub fn work(name: &str, input: &Value) -> Option<Result<Value, String>> {
    if name != BEGIN && name != END {
        return None;
    }
    let text = |key: &str| input[key].as_str().unwrap_or_default();
    let started = input["started"].as_u64().unwrap_or_default();
    let result = Repo::find(Path::new(text("root")))
        .ok_or_else(|| "the repository is gone".into())
        .and_then(|repo| {
            if name == BEGIN {
                repo.begin(started, text("app"), text("pane"))
                    .map(|()| Value::Null)
            } else {
                let saved = input["saved"] == true;
                Ok(json!(repo.end(started, text("pane"), saved)?))
            }
        });
    Some(result.map_err(|err| err.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::turns::tests::TempRepo;

    fn status(block: &str, state: &str, directory: &Path) -> AgentStatus {
        AgentStatus {
            block_id: block.to_owned(),
            state: state.to_owned(),
            directory: Some(directory.to_owned()),
            ..AgentStatus::default()
        }
    }

    #[test]
    fn stays_with_an_agent_and_prefers_one_that_works() {
        let repo = TempRepo::new();
        let root = repo.0.root();
        let outside = std::env::temp_dir();
        let mut follower = Follower::default();
        follower.choose(&[
            status("a", "working", &outside),
            status("b", "idle", root),
            status("c", "working", root),
        ]);
        assert_eq!(follower.agent().unwrap().block_id, "c");
        assert_eq!(follower.repo().unwrap().root(), root);
        follower.choose(&[status("b", "working", root), status("c", "done", root)]);
        assert_eq!(follower.agent().unwrap().block_id, "c");
        follower.choose(&[status("b", "idle", root)]);
        assert_eq!(follower.agent().unwrap().block_id, "b");
    }

    #[test]
    fn two_followers_save_a_turn_once() {
        let repo = TempRepo::new();
        repo.write("a.txt", "1\n");
        let root = repo.0.root();
        let begin = |started: u64| {
            let input = json!({ "root": root, "started": started, "pane": "p", "app": "x" });
            work(BEGIN, &input).unwrap().unwrap();
        };
        let end = |started: u64| {
            let input = json!({ "root": root, "started": started, "pane": "p", "saved": true });
            let turn = work(END, &input).unwrap().unwrap();
            serde_json::from_value::<Turn>(turn).unwrap()
        };
        begin(10_000);
        begin(11_000);
        repo.write("a.txt", "2\n");
        let first = end(10_000);
        assert_eq!(first.id, 10_000);
        assert_eq!(end(11_000), first);
        assert_eq!(repo.0.turns().unwrap(), std::slice::from_ref(&first));
        assert_eq!(repo.0.files(&first).unwrap(), ["a.txt"]);
        assert!(work("other", &Value::Null).is_none());
    }
}
