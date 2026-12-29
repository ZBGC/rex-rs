//! The models that each agent offers.

use crate::{Agent, Error, Result};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::process::{Command, Stdio};

/// Claude Code's own names for the latest model of each kind. It has no command that lists them.
const CLAUDE: [(&str, &str); 4] = [
    ("opus", "Opus"),
    ("sonnet", "Sonnet"),
    ("haiku", "Haiku"),
    ("fable", "Fable"),
];

/// A model that an agent can use.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Model {
    /// What the agent calls it. Give this to [`Question::model`](crate::Question::model).
    pub id: String,
    /// The name for people.
    pub name: String,
}

impl Model {
    fn new(id: &str, name: &str) -> Self {
        Self {
            id: id.trim().to_owned(),
            name: name.trim().to_owned(),
        }
    }
}

/// Lists the models that an agent offers.
///
/// Claude Code's list is part of this crate. The others are asked for their own, which can take a few
/// seconds, so do that in a [`Task`](rexkit_block::task::Task) and keep the list.
pub fn models(agent: Agent) -> Result<Vec<Model>> {
    match agent {
        Agent::Claude => Ok(CLAUDE
            .iter()
            .map(|(id, name)| Model::new(id, name))
            .collect()),
        Agent::Codex => {
            let output = Command::new(agent.require()?)
                .args(["debug", "models"])
                .stdin(Stdio::null())
                .output()
                .map_err(|err| Error::from(format!("can't run codex: {err}")))?;
            let models = codex(&String::from_utf8_lossy(&output.stdout));
            if models.is_empty() {
                return Err("codex listed no models".into());
            }
            Ok(models)
        }
        Agent::Antigravity => {
            let output = Command::new(agent.require()?)
                .arg("models")
                .stdin(Stdio::null())
                .output()
                .map_err(|err| Error::from(format!("can't run agy: {err}")))?;
            let models = parse(&String::from_utf8_lossy(&output.stdout));
            if models.is_empty() {
                return Err("agy listed no models. Is it signed in?".into());
            }
            Ok(models)
        }
        _ => Err(format!("can't list the models of {} yet", agent.name()).into()),
    }
}

/// Reads the catalog of `codex debug models`, without the models that Codex hides.
fn codex(text: &str) -> Vec<Model> {
    let catalog: Value = serde_json::from_str(text).unwrap_or_default();
    let models = catalog["models"].as_array().into_iter().flatten();
    models
        .filter(|model| model["visibility"] == "list")
        .filter_map(|model| {
            let id = model["slug"].as_str()?;
            Some(Model::new(id, model["display_name"].as_str().unwrap_or(id)))
        })
        .collect()
}

/// Reads lines such as `gemini-x-high<tab>Gemini X (High)`.
fn parse(text: &str) -> Vec<Model> {
    text.lines()
        .filter_map(|line| line.split_once('\t'))
        .map(|(id, name)| Model::new(id, name))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_codexs_list() {
        let list = r#"{"models":[{"slug":"a","display_name":"A","visibility":"list"},
            {"slug":"b","display_name":"B","visibility":"hide"}]}"#;
        assert_eq!(codex(list), [Model::new("a", "A")]);
        assert_eq!(codex("error"), []);
    }

    #[test]
    fn reads_antigravitys_list() {
        let models = parse("Fetching available models...\ngemini-a-low\tGemini A (Low)\n");
        assert_eq!(models, [Model::new("gemini-a-low", "Gemini A (Low)")]);
        let claude = super::models(Agent::Claude).unwrap();
        assert!(claude.iter().any(|model| model.id == "opus"));
    }
}
