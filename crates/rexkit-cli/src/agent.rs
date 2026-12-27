//! `rexkit agent`: agent data for scripts, and for blocks in other languages.

#![allow(clippy::redundant_pub_crate)] // `unreachable_pub` asks for `pub(crate)`.

use crate::Result;
use rexkit_agents::{all_usage, conversations, models, Agent, Repo};
use serde_json::{json, Value};
use std::path::Path;

pub(crate) fn print(what: &[&str]) -> Result<()> {
    let data = match *what {
        ["turns"] => json!(repo(".")?.turns()?),
        ["turns", dir] => json!(repo(dir)?.turns()?),
        ["diff", id] => return diff(id, "."),
        ["diff", id, dir] => return diff(id, dir),
        ["conversations"] => json!(conversations(&[])),
        ["usage"] => usage(),
        ["models", name] => {
            let agent = Agent::from_name(name);
            json!(models(agent.ok_or("AGENT is claude-code or antigravity")?)?)
        }
        _ => {
            return Err(
                "usage: rexkit agent turns [DIR] | diff ID [DIR] | conversations | usage | models AGENT".into(),
            )
        }
    };
    println!("{data:#}");
    Ok(())
}

fn repo(dir: &str) -> Result<Repo> {
    Repo::find(Path::new(dir)).ok_or_else(|| format!("{dir} isn't in a Git repository").into())
}

fn diff(id: &str, dir: &str) -> Result<()> {
    let repo = repo(dir)?;
    let turn = repo
        .turns()?
        .into_iter()
        .find(|turn| turn.id.to_string() == id);
    println!("{}", repo.diff(&turn.ok_or("there is no such turn")?)?);
    Ok(())
}

/// An agent that can't say has an error in place of its limits.
fn usage() -> Value {
    all_usage()
        .into_iter()
        .flat_map(|(agent, result)| match result {
            Ok(limits) => limits.into_iter().map(|limits| json!(limits)).collect(),
            Err(err) => vec![json!({ "agent": agent, "error": err.to_string() })],
        })
        .collect()
}
