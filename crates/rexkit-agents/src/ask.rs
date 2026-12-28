//! Asks an agent something, and follows its answer.

use crate::{Agent, Error, Result};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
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

/// What an agent may do.
///
/// With [`ask_with`], Claude Code asks you about everything else. With [`ask()`] nobody answers, so
/// it can't do anything else.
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
    /// Read files, and ask before anything else, apart from what the user's own settings allow.
    /// Only Claude Code can ask. For the others, this is the same as [`Read`](Self::Read).
    #[serde(rename = "ask")]
    Ask,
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

    /// The command line, and what to write to its input. With `host`, the agent asks this program
    /// for permission.
    fn command(&self, host: bool) -> Result<(Command, String)> {
        let mut command = Command::new(self.agent.require()?);
        let input = match self.agent {
            Agent::Claude => {
                command.args(["-p", "--verbose", "--include-partial-messages"]);
                command.args(["--output-format", "stream-json"]);
                match self.access {
                    Access::Read => {
                        command.args(["--tools", "Read,Glob,Grep", "--strict-mcp-config"])
                    }
                    Access::Edit => command.args(["--permission-mode", "acceptEdits"]),
                    // Also when the user's own settings say to ask less.
                    Access::Ask => command.args(["--permission-mode", "default"]),
                };
                if let Some(conversation) = &self.conversation {
                    command.args(["--resume", conversation]);
                }
                if host {
                    command.args(["--input-format", "stream-json"]);
                    command.args(["--permission-prompt-tool", "stdio"]);
                    // It then asks in its answer instead.
                    command.args(["--disallowedTools", "AskUserQuestion"]);
                    let message = json!({ "role": "user", "content": self.prompt });
                    format!("{}\n", json!({ "type": "user", "message": message }))
                } else {
                    self.prompt.clone()
                }
            }
            Agent::Codex => {
                let sandbox = match self.access {
                    Access::Edit => "workspace-write",
                    _ => "read-only",
                };
                command.args(["exec", "--json", "--skip-git-repo-check"]);
                command.args(["--sandbox", sandbox]);
                if let Some(model) = &self.model {
                    command.args(["--model", model]);
                }
                if let Some(conversation) = &self.conversation {
                    command.args(["resume", conversation]);
                }
                command.arg("-");
                return Ok((command, self.prompt.clone()));
            }
            Agent::Antigravity => {
                command.args(["--output-format", "stream-json"]);
                let mode = match self.access {
                    Access::Edit => "accept-edits",
                    _ => "plan",
                };
                command.args(["--mode", mode]);
                if let Some(conversation) = &self.conversation {
                    command.args(["--conversation", conversation]);
                }
                String::new()
            }
            _ => return Err(format!("can't ask {} yet", self.agent.name()).into()),
        };
        if let Some(model) = &self.model {
            command.args(["--model", model]);
        }
        if self.agent == Agent::Antigravity {
            command.args(["-p", &self.prompt]);
        }
        Ok((command, input))
    }
}

/// How far a [`Step`] is.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
#[non_exhaustive]
pub enum StepState {
    /// The agent does it now.
    #[default]
    Running,
    /// The agent waits until you allow or deny it, with [`Next`].
    Waiting,
    /// It worked.
    Done,
    /// It failed, or wasn't allowed.
    Failed,
}

/// Something that an agent did on the way to its answer, such as a command it ran.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct Step {
    /// The agent's ID for it.
    pub id: String,
    /// The agent's name for the tool, such as `Bash`.
    pub tool: String,
    /// A short description, such as `Read main.rs`. It can be the agent's own words, so show
    /// [`detail`](Self::detail) before a person allows it.
    pub title: String,
    /// Exactly what it does, such as the whole command, or the changes to a file.
    pub detail: String,
    /// The language of `detail`, such as `diff` or `bash`, or empty.
    pub language: String,
    /// The start of what came out of it.
    pub output: String,
    /// How far it is.
    pub state: StepState,
}

/// The most of a step's output to keep, in characters.
const OUTPUT: usize = 4000;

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
    /// What the agent did on the way, from Claude Code and Codex.
    #[serde(default)]
    pub steps: Vec<Step>,
    #[serde(skip)]
    finished: bool,
    /// The questions behind the steps that wait: the step's ID, the question's ID, and the input.
    #[serde(skip)]
    questions: Vec<(String, String, Value)>,
}

impl Answer {
    fn step(&mut self, id: &str) -> Option<&mut Step> {
        self.steps.iter_mut().rfind(|step| step.id == id)
    }

    /// Adds a step, or replaces what an earlier line said about it.
    fn add(&mut self, step: Step) {
        match self.step(&step.id) {
            Some(old) => *old = step,
            None => self.steps.push(step),
        }
    }

    /// Answers the question behind a step. Returns the line for the agent, if it asked.
    fn decide(&mut self, id: &str, allow: bool) -> Option<Value> {
        let at = self.questions.iter().position(|(step, ..)| step == id)?;
        let (_, request, input) = self.questions.remove(at);
        if let Some(step) = self.step(id) {
            step.state = if allow {
                StepState::Running
            } else {
                StepState::Failed
            };
        }
        let answer = if allow {
            json!({ "behavior": "allow", "updatedInput": input })
        } else {
            json!({ "behavior": "deny", "message": "The user didn't allow this." })
        };
        let response = json!({ "subtype": "success", "request_id": request, "response": answer });
        Some(json!({ "type": "control_response", "response": response }))
    }

    /// Reads one line of `claude --output-format stream-json`.
    fn claude(&mut self, line: &Value) {
        if let Some(id) = line["session_id"].as_str() {
            self.conversation = Some(id.to_owned());
        }
        // Subagents ask too, so this comes before they are left out.
        let request = &line["request"];
        if line["type"] == "control_request" && request["subtype"] == "can_use_tool" {
            let text = |value: &Value| value.as_str().unwrap_or_default().to_owned();
            let question = text(&line["request_id"]);
            let id = request["tool_use_id"].as_str().unwrap_or(&question);
            let id = id.to_owned();
            let mut step = tool(&id, &request["tool_name"], &request["input"]);
            step.state = StepState::Waiting;
            self.add(step);
            self.questions
                .push((id, question, request["input"].clone()));
        } else if line["type"] == "control_cancel_request" {
            self.questions
                .retain(|(_, question, _)| line["request_id"] != question.as_str());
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
                        let id = part["id"].as_str().unwrap_or_default();
                        if self.step(id).is_none() {
                            self.add(tool(id, &part["name"], &part["input"]));
                        }
                    }
                }
            }
            Some("user") => {
                for part in line["message"]["content"].as_array().into_iter().flatten() {
                    let id = part["tool_use_id"].as_str().unwrap_or_default();
                    if let Some(step) = self.step(id) {
                        step.output = start_of(&words(&part["content"]));
                        step.state = if part["is_error"] == true {
                            StepState::Failed
                        } else {
                            StepState::Done
                        };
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

    /// Reads one line of `codex exec --json`.
    fn codex(&mut self, line: &Value) {
        let item = &line["item"];
        match line["type"].as_str() {
            Some("thread.started") => {
                self.conversation = line["thread_id"].as_str().map(ToOwned::to_owned);
            }
            Some("item.started" | "item.updated" | "item.completed") => match item["type"].as_str()
            {
                Some("agent_message") => {
                    if line["type"] == "item.completed" {
                        self.activity.clear();
                        self.paragraph();
                        self.text += item["text"].as_str().unwrap_or_default();
                    }
                }
                Some(kind) => {
                    if let Some(mut step) = codex_step(kind, item) {
                        if line["type"] != "item.completed" {
                            step.state = StepState::Running;
                            step.title.clone_into(&mut self.activity);
                        }
                        self.add(step);
                    }
                }
                None => {}
            },
            Some("turn.completed") => self.finished = true,
            Some("turn.failed") => {
                let error = line["error"]["message"].as_str();
                error.unwrap_or("Codex failed").clone_into(&mut self.text);
                self.failed = true;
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

/// The step for a tool that Claude Code uses.
fn tool(id: &str, name: &Value, input: &Value) -> Step {
    let text = |key: &str| input[key].as_str().unwrap_or_default();
    let (language, detail) = match name.as_str() {
        Some("Bash" | "PowerShell") => {
            let mut command = text("command").to_owned();
            // Whoever allows it has to know this as well.
            for (key, note) in [
                ("dangerouslyDisableSandbox", "\n# outside the sandbox"),
                ("run_in_background", "\n# in the background"),
            ] {
                if input[key] == true {
                    command += note;
                }
            }
            ("bash", command)
        }
        Some("Edit") => {
            let all = if input["replace_all"] == true {
                " (everywhere)"
            } else {
                ""
            };
            let changes = diff(text("old_string"), text("new_string"));
            ("diff", format!("{}{all}\n{changes}", text("file_path")))
        }
        Some("Write") => {
            let changes = diff("", text("content"));
            ("diff", format!("{}\n{changes}", text("file_path")))
        }
        Some("Read") => ("", text("file_path").to_owned()),
        _ => ("json", format!("{input:#}")),
    };
    Step {
        id: id.to_owned(),
        tool: name.as_str().unwrap_or_default().to_owned(),
        title: activity(name, input),
        detail,
        language: language.to_owned(),
        ..Step::default()
    }
}

/// The step for an item of Codex, unless it isn't one.
fn codex_step(kind: &str, item: &Value) -> Option<Step> {
    let text = |key: &str| item[key].as_str().unwrap_or_default().to_owned();
    let (title, detail, language) = match kind {
        "command_execution" => (format!("Run {}", text("command")), text("command"), "bash"),
        "file_change" => {
            let changes = item["changes"].as_array().into_iter().flatten();
            let files: Vec<String> = changes
                .map(|change| {
                    let word = |key: &str| change[key].as_str().unwrap_or_default().to_owned();
                    format!("{} {}", word("kind"), word("path"))
                })
                .collect();
            ("Change files".to_owned(), files.join("\n"), "")
        }
        "mcp_tool_call" => {
            let title = format!("{} {}", text("server"), text("tool"));
            (title, format!("{:#}", item["arguments"]), "json")
        }
        "web_search" => (format!("Search {}", text("query")), text("query"), ""),
        _ => return None,
    };
    let failed = item["status"] == "failed" || item["status"] == "declined";
    Some(Step {
        id: text("id"),
        tool: kind.to_owned(),
        title: title.replace('\n', " "),
        detail,
        language: language.to_owned(),
        output: start_of(&text("aggregated_output")),
        state: if failed {
            StepState::Failed
        } else {
            StepState::Done
        },
    })
}

/// The lines that change, with those around them that both have.
fn diff(old: &str, new: &str) -> String {
    let (old, new): (Vec<&str>, Vec<&str>) = (old.lines().collect(), new.lines().collect());
    let same = |pairs: &mut dyn Iterator<Item = (&&str, &&str)>| -> usize {
        pairs.take_while(|(a, b)| a == b).count()
    };
    let start = same(&mut old.iter().zip(&new));
    let end = same(&mut old[start..].iter().rev().zip(new[start..].iter().rev()));
    let mut rows = Vec::new();
    rows.extend(old[..start].iter().map(|line| format!(" {line}")));
    let (gone, came) = (&old[start..old.len() - end], &new[start..new.len() - end]);
    rows.extend(gone.iter().map(|line| format!("-{line}")));
    rows.extend(came.iter().map(|line| format!("+{line}")));
    rows.extend(old[old.len() - end..].iter().map(|line| format!(" {line}")));
    rows.join("\n")
}

/// The text of a tool's result, which is either text or a list of parts.
fn words(content: &Value) -> String {
    content.as_str().map_or_else(
        || {
            let parts = content.as_array().into_iter().flatten();
            let texts: Vec<&str> = parts.filter_map(|part| part["text"].as_str()).collect();
            texts.join("\n")
        },
        ToOwned::to_owned,
    )
}

fn start_of(text: &str) -> String {
    text.trim_end().chars().take(OUTPUT).collect()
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
    follow(question, false, |answer| match progress(answer) {
        ControlFlow::Continue(()) => Next::Continue,
        ControlFlow::Break(()) => Next::Stop,
    })
}

/// What to do after looking at the answer so far. See [`ask_with`].
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum Next {
    /// Go on.
    Continue,
    /// Stop the agent.
    Stop,
    /// Let the agent do the step with this ID, which is [waiting](StepState::Waiting).
    Allow(String),
    /// Don't let it. The agent hears that, and goes on without it.
    Deny(String),
}

/// Asks an agent like [`ask()`], and lets the user decide what it may do.
///
/// Claude Code asks before each step that [`Access`] and the user's own settings don't allow. The
/// step is then in [`Answer::steps`] as [`StepState::Waiting`], and the agent waits until you return
/// [`Next::Allow`] or [`Next::Deny`]. Show the person all of [`Step::detail`] first. The other agents
/// never ask.
///
/// ```no_run
/// use rexkit_agents::{ask_with, Access, Agent, Next, Question, StepState};
///
/// let question = Question::new(Agent::Claude, "Fix the build", "/src/app").access(Access::Ask);
/// let answer = ask_with(&question, |so_far| {
///     match so_far.steps.iter().find(|step| step.state == StepState::Waiting) {
///         Some(step) if step.tool == "Edit" => Next::Allow(step.id.clone()),
///         Some(step) => Next::Deny(step.id.clone()),
///         None => Next::Continue,
///     }
/// })?;
/// # Ok::<(), rexkit_agents::Error>(())
/// ```
pub fn ask_with(question: &Question, progress: impl FnMut(&Answer) -> Next) -> Result<Answer> {
    follow(question, question.agent == Agent::Claude, progress)
}

fn follow(
    question: &Question,
    host: bool,
    mut progress: impl FnMut(&Answer) -> Next,
) -> Result<Answer> {
    let (mut command, input) = question.command(host)?;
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
    let mut stdin = child.stdin.take();
    if let Some(stdin) = &mut stdin {
        // If the agent ended already, its error says more than this one.
        let _ = stdin.write_all(input.as_bytes());
    }
    // It stays open for answers to the agent's questions.
    stdin = stdin.filter(|_| host);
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
                        Agent::Codex => answer.codex(&line),
                        _ => answer.antigravity(&line),
                    }
                    if answer.finished {
                        stdin = None; // or it would wait for another message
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
        let (id, allow) = match progress(&answer) {
            Next::Continue => continue,
            Next::Allow(id) => (id, true),
            Next::Deny(id) => (id, false),
            Next::Stop => {
                child.kill().map_err(failed)?;
                child.wait().map_err(failed)?;
                answer.stopped = true;
                return Ok(answer);
            }
        };
        if let (Some(line), Some(stdin)) = (answer.decide(&id, allow), &mut stdin) {
            let _ = stdin.write_all(format!("{line}\n").as_bytes());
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
        assert_eq!(answer.steps.len(), 1);
        answer.steps.clear();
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
    fn claude_waits_for_an_answer() {
        let mut answer = Answer::default();
        let input =
            json!({"file_path":"/x/a.txt","old_string":"a\nold\nz","new_string":"a\nnew\nz"});
        for line in [
            json!({"type":"assistant","message":{"content":[
                {"type":"tool_use","id":"t1","name":"Edit","input":input}]}}),
            json!({"type":"control_request","request_id":"r1","request":{
                "subtype":"can_use_tool","tool_name":"Edit","input":input,"tool_use_id":"t1"}}),
        ] {
            answer.claude(&line);
        }
        assert_eq!(answer.steps.len(), 1);
        assert_eq!(answer.steps[0].state, StepState::Waiting);
        assert_eq!(answer.steps[0].detail, "/x/a.txt\n a\n-old\n+new\n z");
        assert_eq!(answer.decide("other", true), None);
        let line = answer.decide("t1", true).unwrap();
        let response = json!({"behavior":"allow","updatedInput":input});
        assert_eq!(line["response"]["request_id"], "r1");
        assert_eq!(line["response"]["response"], response);
        assert_eq!(answer.decide("t1", true), None, "only once");
        answer.claude(&json!({"type":"user","message":{"content":[
            {"type":"tool_result","tool_use_id":"t1","is_error":true,"content":[{"type":"text","text":"no"}]}]}}));
        assert_eq!(answer.steps[0].state, StepState::Failed);
        assert_eq!(answer.steps[0].output, "no");
    }

    #[test]
    fn a_command_shows_that_it_leaves_the_sandbox() {
        let input =
            json!({"command":"make","description":"Build","dangerouslyDisableSandbox":true});
        let step = tool("t", &json!("Bash"), &input);
        assert_eq!(step.detail, "make\n# outside the sandbox");
    }

    // The events in codex-rs/exec/src/exec_events.rs of Codex.
    #[test]
    fn follows_codex() {
        let mut answer = Answer::default();
        for line in [
            json!({"type":"thread.started","thread_id":"c1"}),
            json!({"type":"item.started","item":{"id":"i1","type":"command_execution","command":"ls","status":"in_progress"}}),
        ] {
            answer.codex(&line);
        }
        assert_eq!(answer.activity, "Run ls");
        assert_eq!(answer.steps[0].state, StepState::Running);
        for line in [
            json!({"type":"item.completed","item":{"id":"i1","type":"command_execution","command":"ls",
                "aggregated_output":"a.txt\n","exit_code":0,"status":"completed"}}),
            json!({"type":"item.completed","item":{"id":"i2","type":"reasoning","text":"hm"}}),
            json!({"type":"item.completed","item":{"id":"i3","type":"agent_message","text":"One file."}}),
            json!({"type":"turn.completed","usage":{}}),
        ] {
            answer.codex(&line);
        }
        assert_eq!((answer.steps.len(), answer.text.as_str()), (1, "One file."));
        assert_eq!(answer.steps[0].output, "a.txt");
        assert!(answer.finished && !answer.failed);
        assert_eq!(answer.conversation.as_deref(), Some("c1"));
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
