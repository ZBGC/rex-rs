//! The conversations that each agent has saved on this computer.

use crate::Agent;
use rexkit_block::process::home_dir;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{
    collections::HashMap,
    env,
    fs::{self, File},
    io::{BufRead, BufReader, Read, Seek, SeekFrom},
    path::{Path, PathBuf},
    process::{Command, Stdio},
    time::UNIX_EPOCH,
};

/// How much of each end of a file to read. Files can have hundreds of megabytes.
const PART: u64 = 1024 * 1024;
/// The longest title, in characters.
const TITLE: usize = 200;

/// A conversation that an agent has saved.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Conversation {
    /// Whose it is.
    pub agent: Agent,
    /// The agent's ID for it. [`Question::conversation`](crate::Question::conversation) takes it too.
    pub id: String,
    /// The name that the user or the agent gave it, or else its first message.
    pub title: String,
    /// Where the agent started, if the agent says.
    pub directory: Option<PathBuf>,
    /// The project that the directory belongs to: the top of its Git repository, or the directory
    /// itself. The worktrees of a repository are one project.
    pub project: Option<PathBuf>,
    /// When it last changed, in Unix milliseconds.
    pub updated: u64,
    /// Whether a terminal has it open. Claude Code tells. Of the others, those
    /// that were started with [`command`](Self::command) are found. Neither works on Windows.
    #[serde(default)]
    pub open: bool,
    /// The block ID of that terminal, if it's in Rex.
    #[serde(default)]
    pub pane: Option<String>,
}

impl Conversation {
    /// The command that continues it in a terminal. Run it in its
    /// [`directory`](Self::directory), because some agents find it only there.
    pub fn command(&self) -> Vec<String> {
        self.agent.resume(Some(&self.id))
    }
}

/// Lists the conversations that agents have saved, newest first. Those that a program had, and not
/// a person, are left out.
///
/// Pass what this returned last time as `known`, or an empty list. Those that haven't changed since
/// aren't read again. Even so, with many conversations this can take a while, so do it in a
/// [`Task`](rexkit_block::task::Task).
///
/// It reads files that the agents write for themselves, which an update of an agent can change.
/// What it can't read is left out.
pub fn conversations(known: &[Conversation]) -> Vec<Conversation> {
    let known: HashMap<&str, &Conversation> = known.iter().map(|c| (c.id.as_str(), c)).collect();
    let Some(home) = home_dir() else {
        return Vec::new();
    };
    let claude_dir = env::var_os("CLAUDE_CONFIG_DIR").filter(|dir| !dir.is_empty());
    let claude_dir = claude_dir.map_or_else(|| home.join(".claude"), PathBuf::from);
    let mut list = claude(&claude_dir, &known);
    let open = open(&claude_dir);
    for conversation in &mut list {
        let pane = open.get(&conversation.id);
        conversation.open = pane.is_some();
        conversation.pane = pane.cloned().flatten();
    }
    let dir = |variable: &str, usual: &str| {
        let set = env::var_os(variable).filter(|dir| !dir.is_empty());
        set.map_or_else(|| home.join(usual), PathBuf::from)
    };
    let mut others = antigravity(&home.join(".gemini/antigravity-cli"));
    others.extend(codex(&dir("CODEX_HOME", ".codex"), &known));
    others.extend(gemini(&dir("GEMINI_CLI_HOME", "").join(".gemini"), &known));
    others.extend(opencode(
        &dir("XDG_DATA_HOME", ".local/share").join("opencode"),
    ));
    others.extend(copilot(&dir("COPILOT_HOME", ".copilot")));
    for conversation in &mut others {
        (conversation.open, conversation.pane) = (false, None);
    }
    find_resumed(&mut others, &processes());
    list.append(&mut others);
    list.sort_by(|a, b| b.updated.cmp(&a.updated).then_with(|| a.id.cmp(&b.id)));
    list
}

/// The project that a directory belongs to. See [`Conversation::project`].
pub fn project(directory: &Path) -> PathBuf {
    for dir in directory.ancestors() {
        let git = dir.join(".git");
        if git.is_dir() {
            return dir.to_owned();
        }
        // In a worktree, it's a file with the path of REPOSITORY/.git/worktrees/NAME.
        let Ok(text) = fs::read_to_string(&git) else {
            continue;
        };
        let main = text
            .strip_prefix("gitdir: ")
            .map(|path| Path::new(path.trim()))
            .and_then(|path| path.ancestors().nth(2))
            .filter(|path| path.is_absolute() && path.ends_with(".git"))
            .and_then(Path::parent);
        return main.unwrap_or(dir).to_owned();
    }
    directory.to_owned()
}

fn modified(path: &Path) -> Option<u64> {
    let time = fs::metadata(path).and_then(|meta| meta.modified()).ok()?;
    let time = time.duration_since(UNIX_EPOCH).ok()?;
    u64::try_from(time.as_millis()).ok()
}

/// The first line of a text, without control characters, for use as a title.
fn title(text: &str) -> Option<String> {
    let line = text.lines().map(str::trim).find(|line| !line.is_empty())?;
    let line = line.chars().filter(|c| !c.is_control());
    Some(line.take(TITLE).collect())
}

/// An ID goes into a command, where a dash in front would make it an option.
fn valid_id(id: &str) -> bool {
    !id.is_empty()
        && !id.starts_with('-')
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

fn claude(dir: &Path, known: &HashMap<&str, &Conversation>) -> Vec<Conversation> {
    let entries = |dir: &Path| fs::read_dir(dir).into_iter().flatten().flatten();
    let files = entries(&dir.join("projects")).flat_map(|project| entries(&project.path()));
    files
        .filter_map(|file| {
            let path = file.path();
            let id = path.file_stem()?.to_str().filter(|id| valid_id(id))?;
            if path.extension()? != "jsonl" {
                return None;
            }
            let updated = modified(&path)?;
            match known.get(id) {
                Some(same) if same.updated == updated => Some((*same).clone()),
                _ => claude_file(&path, id, updated),
            }
        })
        .collect()
}

/// Reads one of Claude Code's files, which have a JSON object on each line.
fn claude_file(path: &Path, id: &str, updated: u64) -> Option<Conversation> {
    let mut file = File::open(path).ok()?;
    let mut directory = None;
    let mut prompt = None;
    for line in BufReader::new((&mut file).take(PART)).split(b'\n') {
        let Ok(line) = serde_json::from_slice::<Value>(&line.ok()?) else {
            continue;
        };
        if line["entrypoint"]
            .as_str()
            .is_some_and(|by| by.starts_with("sdk"))
        {
            return None;
        }
        if directory.is_none() {
            directory = line["cwd"].as_str().map(PathBuf::from);
        }
        if line["type"] == "user" && line["isMeta"] != true && line["isSidechain"] != true {
            prompt = prompt.or_else(|| said(&line["message"]["content"]));
        }
        if directory.is_some() && prompt.is_some() {
            break;
        }
    }

    // Claude Code repeats the names as the file grows.
    let size = file.metadata().ok()?.len();
    file.seek(SeekFrom::Start(size.saturating_sub(PART))).ok()?;
    let mut end = Vec::new();
    file.take(PART).read_to_end(&mut end).ok()?;
    let (mut custom, mut generated) = (None, None);
    for line in end.split(|&b| b == b'\n') {
        if !line.starts_with(b"{") || !line.windows(6).any(|part| part == b"-title") {
            continue;
        }
        let line: Value = serde_json::from_slice(line).unwrap_or_default();
        match line["type"].as_str() {
            Some("custom-title") => custom = line["customTitle"].as_str().and_then(title),
            Some("ai-title") => generated = line["aiTitle"].as_str().and_then(title),
            _ => {}
        }
    }
    Some(Conversation {
        agent: Agent::Claude,
        id: id.to_owned(),
        // Without any, nobody has said anything yet.
        title: custom.or(generated).or(prompt)?,
        project: directory.as_deref().map(project),
        directory,
        updated,
        open: false,
        pane: None,
    })
}

/// What the user typed in a message, if anything. Claude Code adds its own notes in tags.
fn said(content: &Value) -> Option<String> {
    let parts = content.as_array().into_iter().flatten();
    let texts = parts.filter_map(|part| part["text"].as_str());
    content
        .as_str()
        .into_iter()
        .chain(texts)
        .find(|text| !text.trim_start().starts_with('<'))
        .and_then(title)
}

/// The conversations that a terminal has open, each with its block if it's in Rex. Claude Code
/// keeps a file for each of its processes.
fn open(dir: &Path) -> HashMap<String, Option<String>> {
    let files = fs::read_dir(dir.join("sessions")).into_iter().flatten();
    let ids: HashMap<u64, String> = files
        .flatten()
        .filter(|file| file.path().extension().is_some_and(|end| end == "json"))
        .filter_map(|file| {
            let text = fs::read(file.path()).ok()?;
            let process: Value = serde_json::from_slice(&text).ok()?;
            let id = process["sessionId"].as_str()?.to_owned();
            Some((process["pid"].as_u64()?, id))
        })
        .collect();
    let mut open = HashMap::new();
    for (pid, id) in ids {
        if let Some(pane) = pane(pid) {
            open.insert(id, pane);
        }
    }
    open
}

/// The Rex block that a `claude` process runs in, or `None` if there is no such process. Rex sets
/// it in the environment. Nothing else is kept of that.
#[allow(clippy::option_option)] // No process, and a process outside Rex, are different.
fn pane(pid: u64) -> Option<Option<String>> {
    let text = if cfg!(target_os = "linux") {
        let read = |name: &str| fs::read(format!("/proc/{pid}/{name}")).ok();
        let command = String::from_utf8_lossy(&read("cmdline")?).replace('\0', " ");
        let variables = read("environ").unwrap_or_default();
        command + &String::from_utf8_lossy(&variables).replace('\0', " ")
    } else if cfg!(unix) {
        let output = Command::new("/bin/ps")
            .args(["eww", "-o", "command=", "-p", &pid.to_string()])
            .stdin(Stdio::null())
            .output()
            .ok()?;
        String::from_utf8_lossy(&output.stdout).into_owned()
    } else {
        return None;
    };
    find_pane(&text)
}

#[allow(clippy::option_option)] // No process, and a process outside Rex, are different.
fn find_pane(text: &str) -> Option<Option<String>> {
    // The number may belong to another program by now.
    let mut words = text.split_whitespace();
    if !words.clone().take(2).any(|word| word.contains("claude")) {
        return None;
    }
    let pane = words.find_map(|word| word.strip_prefix("REX_BLOCK="));
    Some(pane.map(ToOwned::to_owned))
}

/// The command and environment of each of the user's processes.
fn processes() -> Vec<String> {
    if cfg!(target_os = "linux") {
        let entries = fs::read_dir("/proc").into_iter().flatten().flatten();
        let read =
            |path: PathBuf| Some(String::from_utf8_lossy(&fs::read(path).ok()?).into_owned());
        return entries
            .filter_map(|entry| {
                let command = read(entry.path().join("cmdline"))?;
                let variables = read(entry.path().join("environ"))?;
                Some((command + "\0" + &variables).replace('\0', " "))
            })
            .collect();
    } else if !cfg!(unix) {
        return Vec::new();
    }
    let output = Command::new("/bin/ps")
        .args(["eww", "-x", "-o", "command="])
        .stdin(Stdio::null())
        .output();
    let text = output.map(|output| output.stdout).unwrap_or_default();
    let text = String::from_utf8_lossy(&text);
    text.lines().map(ToOwned::to_owned).collect()
}

/// Finds the conversations that a process was started with. Only the block is kept of its
/// environment.
fn find_resumed(list: &mut [Conversation], processes: &[String]) {
    for process in processes {
        // The program itself, or what runs it, such as `node`.
        let mut start = process.split_whitespace().take(3);
        let Some(agent) = start.find_map(|word| {
            let name = Path::new(word).file_stem()?.to_str()?;
            Agent::EVERY.iter().find(|agent| agent.program() == name)
        }) else {
            continue;
        };
        for word in process.split_whitespace() {
            let id = word.strip_prefix("--resume=").unwrap_or(word);
            let found = list.iter_mut().find(|c| c.agent == *agent && c.id == id);
            if let Some(conversation) = found {
                let mut words = process.split_whitespace();
                conversation.open = true;
                conversation.pane = words
                    .find_map(|word| word.strip_prefix("REX_BLOCK="))
                    .map(ToOwned::to_owned);
                break;
            }
        }
    }
}

/// The JSON objects in the first or last part of a file that has one on each line.
fn objects(path: &Path, last: bool) -> Vec<Value> {
    let mut bytes = Vec::new();
    if let Ok(mut file) = File::open(path) {
        let size = file.metadata().map_or(0, |meta| meta.len());
        let start = if last { size.saturating_sub(PART) } else { 0 };
        let _ = file.seek(SeekFrom::Start(start));
        let _ = file.take(PART).read_to_end(&mut bytes);
    }
    let lines = bytes.split(|&b| b == b'\n');
    lines
        .filter_map(|line| serde_json::from_slice(line).ok())
        .collect()
}

fn entries(dir: &Path) -> impl Iterator<Item = PathBuf> {
    let entries = fs::read_dir(dir).into_iter().flatten().flatten();
    entries.map(|entry| entry.path())
}

fn saved(
    agent: Agent,
    id: &str,
    title: String,
    dir: Option<PathBuf>,
    updated: u64,
) -> Conversation {
    Conversation {
        agent,
        id: id.to_owned(),
        title,
        project: dir.as_deref().map(project),
        directory: dir,
        updated,
        open: false,
        pane: None,
    }
}

/// Codex has a file for each conversation, in `sessions/YEAR/MONTH/DAY`, with its ID at the end of
/// the name.
fn codex(dir: &Path, known: &HashMap<&str, &Conversation>) -> Vec<Conversation> {
    let days = entries(&dir.join("sessions")).flat_map(|year| entries(&year));
    let files = days
        .flat_map(|month| entries(&month))
        .flat_map(|day| entries(&day));
    files
        .filter_map(|path| {
            let name = path.file_stem()?.to_str()?;
            let id = name.get(name.len().checked_sub(36)?..)?;
            if !valid_id(id) || path.extension()? != "jsonl" {
                return None;
            }
            let updated = modified(&path)?;
            match known.get(id) {
                Some(same) if same.updated == updated => return Some((*same).clone()),
                _ => {}
            }
            let (mut directory, mut prompt) = (None, None);
            for line in objects(&path, false) {
                let part = &line["payload"];
                if line["type"] == "session_meta" {
                    // A program, or another agent, had the rest.
                    if !matches!(part["source"].as_str(), Some("cli" | "vscode")) {
                        return None;
                    }
                    directory = part["cwd"].as_str().map(PathBuf::from);
                } else if part["type"] == "message" && part["role"] == "user" {
                    prompt = said(&part["content"]).filter(|text| !text.starts_with("# AGENTS.md"));
                }
                if prompt.is_some() {
                    break;
                }
            }
            Some(saved(Agent::Codex, id, prompt?, directory, updated))
        })
        .collect()
}

/// Gemini CLI has a directory for each project, with a file for each conversation.
fn gemini(dir: &Path, known: &HashMap<&str, &Conversation>) -> Vec<Conversation> {
    let mut list = Vec::new();
    for place in entries(&dir.join("tmp")) {
        let directory = fs::read_to_string(place.join(".project_root")).ok();
        let directory = directory.map(|text| PathBuf::from(text.trim()));
        list.extend(entries(&place.join("chats")).filter_map(|path| {
            let mut first = String::new();
            let mut file = BufReader::new(File::open(&path).ok()?.take(PART));
            file.read_line(&mut first).ok()?;
            let first: Value = serde_json::from_str(&first).ok()?;
            let id = first["sessionId"].as_str().filter(|id| valid_id(id))?;
            if first["kind"].as_str().is_some_and(|kind| kind != "main") {
                return None;
            }
            let updated = modified(&path)?;
            match known.get(id) {
                Some(same) if same.updated == updated => return Some((*same).clone()),
                _ => {}
            }
            let summary = |line: Value| line["$set"]["summary"].as_str().and_then(title);
            let summary = objects(&path, true).into_iter().rev().find_map(summary);
            let mut users = objects(&path, false)
                .into_iter()
                .filter(|line| line["type"] == "user");
            let title = summary.or_else(|| users.find_map(|line| said(&line["content"])))?;
            Some(saved(Agent::Gemini, id, title, directory.clone(), updated))
        }));
    }
    list
}

/// `OpenCode` has a database, which it can read for us.
fn opencode(dir: &Path) -> Vec<Conversation> {
    let database = dir.join("opencode.db");
    let Some(program) = Agent::OpenCode.find().filter(|_| database.is_file()) else {
        return Vec::new();
    };
    let query = "select id, directory, title, time_updated from session \
                 where parent_id is null and time_archived is null";
    let output = Command::new(program)
        .args(["db", query, "--format", "json"])
        .stdin(Stdio::null())
        .output();
    opencode_list(&output.map(|output| output.stdout).unwrap_or_default())
}

fn opencode_list(json: &[u8]) -> Vec<Conversation> {
    let rows: Vec<Value> = serde_json::from_slice(json).unwrap_or_default();
    let row = |row: &Value| {
        let id = row["id"].as_str().filter(|id| valid_id(id))?;
        let directory = row["directory"].as_str().map(PathBuf::from);
        let updated = row["time_updated"].as_u64()?;
        let title = title(row["title"].as_str()?)?;
        Some(saved(Agent::OpenCode, id, title, directory, updated))
    };
    rows.iter().filter_map(row).collect()
}

/// Copilot has a directory for each conversation, named by its ID, with a small YAML file.
fn copilot(dir: &Path) -> Vec<Conversation> {
    entries(&dir.join("session-state"))
        .filter_map(|path| {
            let id = path.file_name()?.to_str().filter(|id| valid_id(id))?;
            let text = fs::read_to_string(path.join("workspace.yaml")).ok()?;
            let value = |name: &str| {
                let mut lines = text.lines();
                let value = lines.find_map(|line| line.strip_prefix(name)?.strip_prefix(": "))?;
                // YAML puts some strings in quotes.
                let bare = value.strip_prefix('\'').and_then(|v| v.strip_suffix('\''));
                let bare = bare.map(|value| value.replace("''", "'"));
                Some(
                    bare.or_else(|| serde_json::from_str::<String>(value).ok())
                        .unwrap_or_else(|| value.to_owned()),
                )
            };
            // Without a name, nobody has said anything yet.
            let title = title(&value("name")?)?;
            let updated = modified(&path.join("events.jsonl"))?;
            let directory = value("cwd").map(PathBuf::from);
            Some(saved(Agent::Copilot, id, title, directory, updated))
        })
        .collect()
}

/// Antigravity lists its conversations itself, but says only in its history where they were.
fn antigravity(dir: &Path) -> Vec<Conversation> {
    let Some(program) = Agent::Antigravity.find().filter(|_| dir.is_dir()) else {
        return Vec::new();
    };
    let output = Command::new(program)
        .args(["conversations", "list", "--limit", "0"])
        .stdin(Stdio::null())
        .output();
    let list = output.map(|output| output.stdout).unwrap_or_default();
    let history = fs::read_to_string(dir.join("history.jsonl")).unwrap_or_default();
    let mut directories: HashMap<String, PathBuf> = HashMap::new();
    for line in history.lines() {
        let line: Value = serde_json::from_str(line).unwrap_or_default();
        if let (Some(id), Some(at)) = (line["conversationId"].as_str(), line["workspace"].as_str())
        {
            // Where it started.
            directories
                .entry(id.to_owned())
                .or_insert_with(|| at.into());
        }
    }
    antigravity_list(&String::from_utf8_lossy(&list))
        .into_iter()
        .filter_map(|(id, title)| {
            let directory = directories.remove(&id);
            Some(Conversation {
                agent: Agent::Antigravity,
                updated: modified(&dir.join("conversations").join(format!("{id}.db")))?,
                id,
                title,
                project: directory.as_deref().map(project),
                directory,
                open: false,
                pane: None,
            })
        })
        .collect()
}

/// Reads the table of `agy conversations list` into IDs and titles.
fn antigravity_list(text: &str) -> Vec<(String, String)> {
    let mut lines = text.lines().skip_while(|line| !line.starts_with("ID "));
    let Some(at) = lines.next().and_then(|header| header.find("TITLE")) else {
        return Vec::new();
    };
    lines
        .filter_map(|line| {
            let id = line.split_whitespace().next().filter(|id| valid_id(id))?;
            Some((id.to_owned(), title(line.get(at..)?)?))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    struct Temp(PathBuf);

    impl Temp {
        fn new(name: &str) -> Self {
            let name = format!("rexkit-conversations-{}-{name}", std::process::id());
            let dir = env::temp_dir().join(name);
            fs::create_dir_all(&dir).unwrap();
            Self(dir)
        }

        fn write(&self, path: &str, lines: &[Value]) -> PathBuf {
            let path = self.0.join(path);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            let lines: Vec<String> = lines.iter().map(ToString::to_string).collect();
            fs::write(&path, lines.join("\n")).unwrap();
            path
        }
    }

    impl Drop for Temp {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    // Shortened from Claude Code 2.1.358.
    #[test]
    fn reads_claudes_files() {
        let temp = Temp::new("claude");
        let user = |text: &str| json!({ "type": "user", "cwd": "/src/app", "entrypoint": "cli", "message": { "content": text } });
        let note = user("<command-name>/clear</command-name>");
        let long = json!({ "type": "assistant", "text": "x".repeat(3 * 1024 * 1024) });
        let named = json!({ "type": "ai-title", "aiTitle": "Fix the build", "sessionId": "a" });
        temp.write(
            "projects/p/a.jsonl",
            &[
                note.clone(),
                user("why does\nit fail"),
                long.clone(),
                named.clone(),
            ],
        );
        let renamed = json!({ "type": "custom-title", "customTitle": "Build", "sessionId": "b" });
        temp.write(
            "projects/p/b.jsonl",
            &[user("x"), long, renamed.clone(), named],
        );
        temp.write("projects/p/c.jsonl", &[note, user("\n why does\nit fail")]);
        let asked =
            json!({ "type": "user", "entrypoint": "sdk-cli", "message": { "content": "x" } });
        temp.write("projects/p/program.jsonl", &[asked]);
        temp.write("projects/p/empty.jsonl", &[renamed["none"].clone()]);

        let mut list = claude(&temp.0, &HashMap::new());
        list.sort_by(|a, b| a.id.cmp(&b.id));
        let titles: Vec<_> = list.iter().map(|c| (&*c.id, &*c.title)).collect();
        assert_eq!(
            titles,
            [("a", "Fix the build"), ("b", "Build"), ("c", "why does")]
        );
        assert_eq!(list[0].directory.as_deref(), Some(Path::new("/src/app")));
        assert_eq!(list[0].command(), ["claude", "--resume", "a"]);

        // One that hasn't changed isn't read again.
        list[0].title = "known".to_owned();
        let known = HashMap::from([("a", &list[0])]);
        let again = claude(&temp.0, &known);
        assert!(again.iter().any(|c| c.title == "known"));
    }

    // Shortened from Codex 0.180.0, Gemini CLI 0.74.1, OpenCode 1.19.6 and Copilot CLI 1.0.129.
    #[test]
    fn reads_the_files_of_the_other_agents() {
        let temp = Temp::new("others");
        let none = HashMap::new();
        let id = "01a2be8a-9645-71a1-88a3-2a416cfc53ba";
        let meta = |source: &str| json!({ "type": "session_meta", "payload": { "id": id, "cwd": "/src/app", "source": source } });
        let user = |text: &str| {
            let content = json!([{ "type": "input_text", "text": text }]);
            json!({ "type": "response_item", "payload": { "type": "message", "role": "user", "content": content } })
        };
        let context = user("<environment_context>");
        let rules = user("# AGENTS.md instructions for /src/app");
        let lines = [meta("cli"), rules, context, user("Fix the build")];
        temp.write(&format!("sessions/2026/12/28/rollout-1-{id}.jsonl"), &lines);
        let other = id.replace("01a2", "01a3");
        let lines = [meta("exec"), user("From a program")];
        temp.write(
            &format!("sessions/2026/12/28/rollout-2-{other}.jsonl"),
            &lines,
        );
        let list = codex(&temp.0, &none);
        assert_eq!(list.len(), 1);
        assert_eq!((&*list[0].id, &*list[0].title), (id, "Fix the build"));
        assert_eq!(list[0].command(), ["codex", "resume", id]);

        let user = |text: &str| json!({ "type": "user", "content": [{ "text": text }] });
        let start = |id: &str| json!({ "sessionId": id, "kind": "main" });
        let context = user("<session_context>");
        let lines = [start("g1"), context.clone(), user("Hi there")];
        temp.write("tmp/app/chats/session-1.jsonl", &lines);
        let named = json!({ "$set": { "summary": "Greeting" } });
        temp.write(
            "tmp/app/chats/session-2.jsonl",
            &[start("g2"), user("Hi"), named],
        );
        temp.write("tmp/app/chats/session-3.jsonl", &[start("g3"), context]);
        fs::write(temp.0.join("tmp/app/.project_root"), "/src/app").unwrap();
        let mut list = gemini(&temp.0, &none);
        list.sort_by(|a, b| a.id.cmp(&b.id));
        let titles: Vec<_> = list.iter().map(|c| (&*c.id, &*c.title)).collect();
        assert_eq!(titles, [("g1", "Hi there"), ("g2", "Greeting")]);
        assert_eq!(list[0].directory.as_deref(), Some(Path::new("/src/app")));

        temp.write("session-state/c1/events.jsonl", &[]);
        let yaml = "id: c1\ncwd: /src/app\nname: 'It''s: done'\nuser_named: false\n";
        fs::write(temp.0.join("session-state/c1/workspace.yaml"), yaml).unwrap();
        let list = copilot(&temp.0);
        assert_eq!(list[0].title, "It's: done");
        assert_eq!(list[0].command(), ["copilot", "--resume=c1"]);

        let row =
            json!([{ "id": "ses_1", "directory": "/src/app", "title": "Hi", "time_updated": 5 }]);
        let list = opencode_list(row.to_string().as_bytes());
        assert_eq!(list[0].command(), ["opencode", "--session", "ses_1"]);
        assert_eq!(opencode_list(b"error"), []);
    }

    #[test]
    fn finds_conversations_by_how_they_were_started() {
        let new = |agent, id: &str| saved(agent, id, "x".to_owned(), None, 1);
        let mut list = [
            new(Agent::Codex, "a"),
            new(Agent::Copilot, "b"),
            new(Agent::Antigravity, "c"),
        ];
        let processes = [
            "node /x/codex resume a HOME=/x REX_BLOCK=block:1".to_owned(),
            "/x/copilot --resume=b HOME=/x".to_owned(),
            "vim c REX_BLOCK=block:2".to_owned(),
        ];
        find_resumed(&mut list, &processes);
        assert_eq!(list[0].pane.as_deref(), Some("block:1"));
        assert_eq!((list[1].open, &list[1].pane), (true, &None));
        assert!(!list[2].open);
    }

    #[test]
    fn worktrees_belong_to_their_repository() {
        let temp = Temp::new("worktree");
        let root = temp.0.join("app");
        fs::create_dir_all(root.join(".git/worktrees/fix")).unwrap();
        fs::create_dir_all(root.join("src/deep")).unwrap();
        fs::create_dir_all(temp.0.join("fix/src")).unwrap();
        let link = format!("gitdir: {}\n", root.join(".git/worktrees/fix").display());
        fs::write(temp.0.join("fix/.git"), link).unwrap();
        assert_eq!(project(&root.join("src/deep")), root);
        assert_eq!(project(&temp.0.join("fix/src")), root);
        // It may be gone.
        assert_eq!(project(&root.join("gone/dir")), root);
    }

    #[test]
    fn finds_the_pane_of_a_process() {
        let text = "/x/claude --resume a TOKEN=secret REX_BLOCK=block:1 HOME=/x";
        assert_eq!(find_pane(text), Some(Some("block:1".to_owned())));
        assert_eq!(find_pane("claude HOME=/x"), Some(None));
        assert_eq!(find_pane("vim notes REX_BLOCK=block:1"), None);
        assert_eq!(find_pane(""), None);
    }

    #[test]
    fn reads_antigravitys_list() {
        let text = "Saved conversations: 2 (total 1.5 MB)\n\n\
            ID       SIZE      MODIFIED          STATUS  TITLE\n\
            f5db-1   896.0 KB  2026-12-27 12:45  idle    Turn on turbo\n\
            --bad    1.0 KB    2026-12-27 13:48  idle    No\n";
        let list = antigravity_list(text);
        assert_eq!(list, [("f5db-1".to_owned(), "Turn on turbo".to_owned())]);
        assert_eq!(antigravity_list("No conversations"), []);
    }
}
