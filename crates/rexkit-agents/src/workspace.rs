//! Several repositories that agents work in together, with one memory.

use crate::Agent;
use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value};
use std::{
    collections::BTreeMap,
    fs, io,
    path::{Path, PathBuf},
};

/// Repositories that belong together, and the memory that all agents in them share.
///
/// Every agent has its own way to get more directories and instructions. This knows them, so a
/// block can start any agent the same way. It changes no agent's settings.
///
/// ```no_run
/// use rexkit_agents::{Agent, Workspace};
///
/// let shop = Workspace::new("Shop", ["/src/api".into(), "/src/web".into()], "/notes/shop");
/// shop.save()?;
/// let launch = shop.launch(Agent::Codex, "/src/api".as_ref(), None);
/// // Run launch.command in /src/api, with launch.env.
/// # Ok::<(), std::io::Error>(())
/// ```
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Workspace {
    /// Its name, for people and agents.
    pub name: String,
    /// The repositories, or other directories.
    pub directories: Vec<PathBuf>,
    /// The directory with the memory. It should have nothing else in it.
    pub home: PathBuf,
}

/// How to start an agent.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Launch {
    /// The program and its arguments.
    pub command: Vec<String>,
    /// Environment variables to set for it.
    pub env: BTreeMap<String, String>,
}

/// Where agents look for instructions in a directory that they are given. The last is Copilot's.
const RULES: [&str; 3] = [
    "AGENTS.md",
    "GEMINI.md",
    ".github/instructions/project.instructions.md",
];

impl Workspace {
    /// A workspace whose memory is in the directory `home`. Call [`save`](Self::save) before
    /// starting an agent in it.
    pub fn new(
        name: impl Into<String>,
        directories: impl IntoIterator<Item = PathBuf>,
        home: impl Into<PathBuf>,
    ) -> Self {
        Self {
            name: name.into(),
            directories: directories.into_iter().collect(),
            home: home.into(),
        }
    }

    /// The file with the memory, which is Markdown.
    pub fn memory(&self) -> PathBuf {
        self.home.join("MEMORY.md")
    }

    /// Writes the instructions for the agents, and an empty memory if there is none.
    pub fn save(&self) -> io::Result<()> {
        for file in RULES {
            let path = self.home.join(file);
            fs::create_dir_all(path.parent().unwrap_or(&self.home))?;
            let head = if file.starts_with(".github") {
                "---\napplyTo: \"**\"\n---\n"
            } else {
                ""
            };
            fs::write(path, format!("{head}{}", self.instructions()))?;
        }
        let memory = self.memory();
        if !memory.exists() {
            fs::write(memory, format!("# {}: shared memory\n\n", self.name))?;
        }
        Ok(())
    }

    /// What an agent has to know about the workspace.
    pub fn instructions(&self) -> String {
        let directories = self
            .directories
            .iter()
            .map(|d| format!("- {}", d.display()));
        let directories = directories.collect::<Vec<_>>().join("\n");
        format!(
            "# The project {}\n\n\
             This project has these directories, and you may work in all of them:\n{directories}\n\n\
             Other coding agents work in it too. You all share one memory:\n{}\n\n\
             - Read it before you start on a task.\n\
             - When you learn something that the others will need, add it in one short line: \
             a decision and its reason, how the parts fit together, or what didn't work.\n\
             - Read it again right before you change it. Correct what is wrong, and leave the rest.\n\
             - Never write passwords, keys, or other secrets in it.\n",
            self.name,
            self.memory().display()
        )
    }

    /// How to start `agent` in `directory`, or continue the conversation with this ID there.
    pub fn launch(&self, agent: Agent, directory: &Path, conversation: Option<&str>) -> Launch {
        let mut command = agent.resume(conversation);
        let mut env = BTreeMap::new();
        let others = self.directories.iter().filter(|other| *other != directory);
        let others: Vec<String> = others
            .chain([&self.home])
            .map(|other| other.display().to_string())
            .collect();
        let option = match agent {
            Agent::Gemini => "--include-directories",
            _ => "--add-dir",
        };
        // Codex takes the option only for a new conversation.
        let continues = conversation.is_some();
        if agent != Agent::OpenCode && !(agent == Agent::Codex && continues) {
            for other in &others {
                command.extend([option.to_owned(), other.clone()]);
            }
        }
        match agent {
            Agent::Claude => {
                command.extend(["--append-system-prompt".to_owned(), self.instructions()]);
                if cfg!(unix) {
                    // Two slashes are for an absolute path.
                    let memory = format!("Edit(/{})", self.memory().display());
                    command.extend(["--allowedTools".to_owned(), memory]);
                }
            }
            Agent::Codex => {
                if continues {
                    let roots = format!("sandbox_workspace_write.writable_roots={}", json!(others));
                    command.extend(["-c".to_owned(), roots]);
                }
                // A JSON string is a TOML string too.
                let text = json!(self.instructions());
                command.extend(["-c".to_owned(), format!("developer_instructions={text}")]);
            }
            Agent::OpenCode => {
                let allowed: Map<String, Value> = others
                    .iter()
                    .map(|other| {
                        (
                            Path::new(other).join("**").display().to_string(),
                            json!("allow"),
                        )
                    })
                    .collect();
                let config = json!({
                    "instructions": [self.home.join(RULES[0])],
                    "permission": { "external_directory": allowed },
                });
                env.insert("OPENCODE_CONFIG_CONTENT".to_owned(), config.to_string());
            }
            Agent::Copilot => {
                let home = self.home.display().to_string();
                env.insert("COPILOT_CUSTOM_INSTRUCTIONS_DIRS".to_owned(), home);
            }
            // These read the instructions in the directories that they are given.
            Agent::Antigravity | Agent::Gemini => {}
        }
        Launch { command, env }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_agent_gets_the_directories_and_the_memory() {
        let work = Workspace::new("Shop", ["/api".into(), "/web".into()], "/notes");
        for &agent in Agent::EVERY {
            let launch = work.launch(agent, "/api".as_ref(), Some("id-1"));
            let all = format!("{:?} {:?}", launch.command, launch.env);
            assert_eq!(launch.command[0], agent.program());
            for part in ["/web", "/notes", "id-1"] {
                assert!(all.contains(part), "{agent:?} has no {part}: {all}");
            }
            let new = work.launch(agent, "/api".as_ref(), None);
            assert!(!format!("{new:?}").contains("id-1"));
        }
    }

    #[test]
    fn saving_again_keeps_the_memory() {
        let home = std::env::temp_dir().join(format!("rexkit-workspace-{}", std::process::id()));
        let mut work = Workspace::new("Shop", ["/api".into()], &home);
        work.save().unwrap();
        fs::write(work.memory(), "The API is on port 1.").unwrap();
        work.directories.push("/web".into());
        work.save().unwrap();
        assert_eq!(
            fs::read_to_string(work.memory()).unwrap(),
            "The API is on port 1."
        );
        for file in RULES {
            assert!(fs::read_to_string(home.join(file))
                .unwrap()
                .contains("- /web\n"));
        }
        fs::remove_dir_all(home).unwrap();
    }
}
