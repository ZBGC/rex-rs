//! Asks an agent something, and follows its answer.

use crate::{Agent, Error, Result};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{
    io::{self, BufRead, BufReader, Read, Write},
    ops::ControlFlow,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::mpsc::{channel, RecvTimeoutError},
    thread,
    time::{Duration, Instant},
};

/// How often to show progress.
const EVERY: Duration = Duration::from_millis(100);

/// What an agent may do. It can't ask the user for permission here, so nothing would.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub enum Access {
    /// Read files, and change nothing.
    #[default]
    #[serde(rename = "read", alias = "Read")]
    Read,
    /// Also edit files.
    #[serde(rename = "edit", alias = "Edit")]
    Edit,
}

/// Something to ask an agent.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Question {
    /// Who to ask.
    pub agent: Agent,
    /// What to ask.
    pub prompt: String,
    /// Where the agent works.
    pub directory: PathBuf,
    /// What it may do. Only read, unless you say otherwise.
    #[serde(default)]
    pub access: Access,
    /// A [`Model::id`](crate::Model), or `None` for the agent's default.
    #[serde(default)]
    pub model: Option<String>,
    /// The conversation to continue, from an earlier [`Answer`].
    #[serde(default)]
    pub conversation: Option<String>,
}

impl Question {
    /// Starts a new conversation in `directory`, in which the agent can only read files.
    pub fn new(agent: Agent, prompt: impl Into<String>, directory: impl Into<PathBuf>) -> Self {
        Self {
            agent,
            prompt: prompt.into(),
            directory: directory.into(),
            access: Access::Read,
            model: None,
            conversation: None,
        }
    }

    /// Sets what the agent may do.
    #[must_use]
    pub const fn access(mut self, access: Access) -> Self {
        self.access = access;
        self
    }

    /// Sets the model, by its [`Model::id`](crate::Model).
    #[must_use]
    pub fn model(mut self, model: Option<String>) -> Self {
        self.model = model;
        self
    }

    /// Continues the conversation of an earlier [`Answer`].
    #[must_use]
    pub fn conversation(mut self, conversation: Option<String>) -> Self {
        self.conversation = conversation;
        self
    }

    /// The command line, and what to write to its input.
    fn command(&self) -> Result<(Command, &str)> {
        let mut command = Command::new(self.agent.require()?);
        command.args(["--output-format", "stream-json"]);
        if let Some(model) = &self.model {
            command.args(["--model", model]);
        }
        let input = match self.agent {
            Agent::Claude => {
                command.args(["-p", "--verbose", "--include-partial-messages"]);
                match self.access {
                    Access::Read => {
                        command.args(["--tools", "Read,Glob,Grep", "--strict-mcp-config"])
                    }
                    Access::Edit => command.args(["--permission-mode", "acceptEdits"]),
                };
                if let Some(conversation) = &self.conversation {
                    command.args(["--resume", conversation]);
                }
                self.prompt.as_str()
            }
            Agent::Antigravity => {
                let mode = match self.access {
                    Access::Read => "plan",
                    Access::Edit => "accept-edits",
                };
                command.args(["--mode", mode]);
                if let Some(conversation) = &self.conversation {
                    command.args(["--conversation", conversation]);
                }
                command.args(["-p", &self.prompt]);
                ""
            }
        };
        Ok((command, input))
    }
}

/// An agent's answer, or what there is of it so far.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Answer {
    /// The text, in Markdown.
    pub text: String,
    /// What the agent is doing now, such as `Read main.rs`, or empty while it writes.
    pub activity: String,
    /// The agent's ID for the conversation, to continue it.
    pub conversation: Option<String>,
    /// Whether the agent said that it failed. The text says why.
    pub failed: bool,
    /// Whether it was stopped before it finished.
    pub stopped: bool,
    #[serde(skip)]
    finished: bool,
}

impl Answer {
    /// Reads one line of `claude --output-format stream-json`.
    fn claude(&mut self, line: &Value) {
        if let Some(id) = line["session_id"].as_str() {
            self.conversation = Some(id.to_owned());
        }
        // Lines from subagents have a parent. Only the main agent talks to the user.
        if !line["parent_tool_use_id"].is_null() {
            return;
        }
        match line["type"].as_str() {
            Some("stream_event") => {
                let event = &line["event"];
                if event["type"] == "content_block_start"
                    && event["content_block"]["type"] == "text"
                {
                    self.paragraph();
                }
                if let Some(text) = event["delta"]["text"].as_str() {
                    self.activity.clear();
                    self.text += text;
                }
            }
            Some("assistant") => {
                for part in line["message"]["content"].as_array().into_iter().flatten() {
                    if part["type"] == "tool_use" {
                        self.activity = activity(&part["name"], &part["input"]);
                    }
                }
            }
            Some("result") => {
                let failed = line["is_error"] == true;
                if self.text.is_empty() || failed {
                    if let Some(result) = line["result"].as_str() {
                        result.clone_into(&mut self.text);
                    }
                }
                self.failed = failed;
                self.finished = true;
            }
            _ => {}
        }
    }

    /// Reads one line of `agy --output-format stream-json`.
    fn antigravity(&mut self, line: &Value) {
        if let Some(id) = line["conversation_id"].as_str() {
            self.conversation = Some(id.to_owned());
        }
        let step = &line["step_update"];
        if step["step_type"] == "agent_response" {
            if let Some(text) = step["text_delta"].as_str() {
                self.activity.clear();
                self.text += text;
            }
        } else if let Some(kind) = step["step_type"]
            .as_str()
            .filter(|kind| *kind != "user_input")
        {
            self.activity = kind.replace('_', " ");
        }
        let result = &line["result"];
        if let Some(status) = result["status"].as_str() {
            if self.text.is_empty() {
                if let Some(text) = result["response"].as_str() {
                    text.clone_into(&mut self.text);
                }
            }
            self.failed = status != "SUCCESS";
            self.finished = true;
        }
    }

    fn paragraph(&mut self) {
        if !self.text.is_empty() {
            self.text.truncate(self.text.trim_end().len());
            self.text += "\n\n";
        }
    }
}

/// Describes a tool call, such as `Read main.rs`.
fn activity(name: &Value, input: &Value) -> String {
    let name = name.as_str().unwrap_or("Working");
    let path = input["file_path"].as_str().map(|path| {
        let name = Path::new(path).file_name();
        name.map_or_else(|| path.into(), |name| name.to_string_lossy())
    });
    let detail = path.or_else(|| {
        ["pattern", "description", "query", "command"]
            .iter()
            .find_map(|key| input[key].as_str().map(Into::into))
    });
    detail.map_or_else(|| name.to_owned(), |detail| format!("{name} {detail}"))
}

/// Asks an agent, and waits for its answer. This can take minutes, so do it in a
/// [`Task`](rexkit_block::task::Task).
///
/// `progress` gets the answer so far, about ten times a second. Return [`ControlFlow::Break`] to
/// stop the agent.
///
/// ```no_run
/// use rexkit_agents::{ask, Agent, Question};
/// use std::ops::ControlFlow;
///
/// let question = Question::new(Agent::Claude, "What does this project do?", "/src/app");
/// let answer = ask(&question, |so_far| {
///     println!("{} {}", so_far.activity, so_far.text);
///     ControlFlow::Continue(())
/// })?;
/// # Ok::<(), rexkit_agents::Error>(())
/// ```
pub fn ask(
    question: &Question,
    mut progress: impl FnMut(&Answer) -> ControlFlow<()>,
) -> Result<Answer> {
    let (mut command, input) = question.command()?;
    let program = question.agent.program();
    let failed = |err: io::Error| Error::from(format!("can't run {program}: {err}"));
    let mut child = command
        .current_dir(&question.directory)
        // Set inside Claude Code, which refuses to start within itself.
        .env_remove("CLAUDECODE")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(failed)?;
    if let Some(mut stdin) = child.stdin.take() {
        // If the agent ended already, its error says more than this one.
        let _ = stdin.write_all(input.as_bytes());
    }
    let (Some(stdout), Some(mut stderr)) = (child.stdout.take(), child.stderr.take()) else {
        return Err(format!("{program} has no output").into());
    };
    let errors = thread::spawn(move || {
        let mut text = String::new();
        let _ = stderr.read_to_string(&mut text);
        text
    });
    let (sender, lines) = channel();
    thread::spawn(move || {
        for line in BufReader::new(stdout).lines().map_while(io::Result::ok) {
            if sender.send(line).is_err() {
                break;
            }
        }
    });

    let mut answer = Answer::default();
    let mut shown = Instant::now();
    loop {
        match lines.recv_timeout(EVERY) {
            Ok(line) => {
                if let Ok(line) = serde_json::from_str(&line) {
                    match question.agent {
                        Agent::Claude => answer.claude(&line),
                        Agent::Antigravity => answer.antigravity(&line),
                    }
                }
            }
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => break,
        }
        if shown.elapsed() < EVERY {
            continue;
        }
        shown = Instant::now();
        if progress(&answer).is_break() {
            child.kill().map_err(failed)?;
            child.wait().map_err(failed)?;
            answer.stopped = true;
            return Ok(answer);
        }
    }
    child.wait().map_err(failed)?;
    if !answer.finished {
        let errors = errors.join().unwrap_or_default();
        let last = errors.lines().rfind(|line| !line.trim().is_empty());
        return Err(last.unwrap_or("the agent stopped without an answer").into());
    }
    Ok(answer)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    // Shortened from Claude Code 2.1.358.
    #[test]
    fn follows_claude() {
        let mut answer = Answer::default();
        for line in [
            json!({"type":"system","subtype":"init","session_id":"s1"}),
            json!({"type":"assistant","message":{"content":[
                {"type":"tool_use","name":"Read","input":{"file_path":"/x/note.txt"}}]}}),
        ] {
            answer.claude(&line);
        }
        assert_eq!(answer.activity, "Read note.txt");
        for line in [
            json!({"type":"stream_event","event":{"type":"content_block_start","content_block":{"type":"text"}}}),
            json!({"type":"stream_event","event":{"type":"content_block_delta","delta":{"type":"text_delta","text":"**hi"}}}),
            json!({"type":"stream_event","parent_tool_use_id":"t","event":{"delta":{"text":"subagent"}}}),
            json!({"type":"stream_event","event":{"type":"content_block_delta","delta":{"type":"text_delta","text":"**"}}}),
            json!({"type":"result","subtype":"success","is_error":false,"result":"**hi**","session_id":"s1"}),
        ] {
            answer.claude(&line);
        }
        let expected = Answer {
            text: "**hi**".to_owned(),
            activity: String::new(),
            conversation: Some("s1".to_owned()),
            finished: true,
            ..Answer::default()
        };
        assert_eq!(answer, expected);
    }

    #[test]
    fn follows_antigravity() {
        let mut answer = Answer::default();
        for line in [
            json!({"event":"init","conversation_id":"c1"}),
            json!({"event":"step_update","step_update":{"state":"DONE","step_type":"user_input"}}),
            json!({"event":"step_update","step_update":{"step_type":"agent_response","text_delta":"ok\n"}}),
            json!({"event":"result","result":{"status":"SUCCESS","response":"ok\n"}}),
        ] {
            answer.antigravity(&line);
        }
        assert_eq!(answer.text, "ok\n");
        assert_eq!(answer.conversation.as_deref(), Some("c1"));
        assert!(answer.finished && !answer.failed);
    }
}
