//! How much of each plan's limits is used. Neither command calls a model or uses tokens.

use crate::{Agent, Error, Result};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{
    env,
    io::{self, Read},
    process::{Command, Stdio},
    thread,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

/// Models that share limits.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Limits {
    /// Whose limits these are.
    pub agent: Agent,
    /// Which of its models they are for, if the agent has more than one set of limits.
    pub models: Option<String>,
    /// The limits.
    pub limits: Vec<Limit>,
}

/// One limit of a plan.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Limit {
    /// What it covers: `5 hours`, `week`, or a model's name for its own weekly limit.
    pub name: String,
    /// `None` if the limit isn't in effect. Only a limit that is used up reads 100.
    pub used_percent: Option<u8>,
    /// Unix time when the limit resets, if the agent says.
    pub resets_at: Option<u64>,
}

const TIMEOUT: Duration = Duration::from_secs(40);

/// Asks an agent for its limits. This takes a few seconds, so do it in a
/// [`Task`](rexkit_block::task::Task).
pub fn usage(agent: Agent) -> Result<Vec<Limits>> {
    match agent {
        Agent::Claude => {
            let args = [
                "-p",
                "/usage",
                "--output-format",
                "json",
                "--no-session-persistence",
            ];
            claude(&output(agent, &args)?, now())
        }
        Agent::Antigravity => antigravity(&output(agent, &["usage", "--json"])?),
        _ => Err(format!("{} doesn't tell its limits", agent.name()).into()),
    }
}

/// Asks every agent for its limits, all at once. See [`usage()`].
pub fn all_usage() -> Vec<(Agent, Result<Vec<Limits>>)> {
    let threads = Agent::ALL.map(|agent| (agent, thread::spawn(move || usage(agent))));
    threads
        .into_iter()
        .map(|(agent, thread)| {
            let limits = thread.join();
            (
                agent,
                limits.unwrap_or_else(|_| Err("couldn't read usage".into())),
            )
        })
        .collect()
}

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |time| time.as_secs())
}

fn output(agent: Agent, args: &[&str]) -> Result<String> {
    let program = agent.program();
    let file = agent.require()?;
    let failed = |err: io::Error| Error::from(format!("can't run {program}: {err}"));
    let mut child = Command::new(file)
        .args(args)
        // Not a project, so that no project's settings apply.
        .current_dir(env::temp_dir())
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(failed)?;
    let Some(mut stdout) = child.stdout.take() else {
        return Err(format!("{program} has no output").into());
    };
    let reader = thread::spawn(move || {
        let mut text = String::new();
        stdout.read_to_string(&mut text).map(|_| text)
    });
    let deadline = Instant::now() + TIMEOUT;
    let status = loop {
        if let Some(status) = child.try_wait().map_err(failed)? {
            break status;
        }
        if Instant::now() > deadline {
            let _ = child.kill();
            let _ = child.wait();
            return Err(format!("{program} took too long").into());
        }
        thread::sleep(Duration::from_millis(50));
    };
    if !status.success() {
        return Err(format!("{program} failed. Is it signed in?").into());
    }
    match reader.join() {
        Ok(Ok(text)) => Ok(text),
        _ => Err(format!("can't read {program}'s output").into()),
    }
}

/// Parses `claude -p /usage --output-format json`. Its limits are lines of text, such as
/// `Current session: 7% used · 33m of 5h · resets Dec 27 at 5:40pm (America/New_York)`.
fn claude(text: &str, now: u64) -> Result<Vec<Limits>> {
    let reply: Value = serde_json::from_str(text).map_err(|_| "unexpected output from claude")?;
    let limits: Vec<Limit> = reply["result"]
        .as_str()
        .unwrap_or_default()
        .lines()
        .filter_map(|line| claude_limit(line, now))
        .collect();
    if limits.is_empty() {
        return Err("no plan limits. They need a Claude subscription".into());
    }
    Ok(vec![Limits {
        agent: Agent::Claude,
        models: None,
        limits,
    }])
}

fn claude_limit(line: &str, now: u64) -> Option<Limit> {
    let (name, rest) = line.strip_prefix("Current ")?.split_once(": ")?;
    let mut parts = rest.split(" · ");
    let used = parts.next()?.strip_suffix("% used")?.parse().ok()?;
    let name = match name {
        "session" => "5 hours",
        "week (all models)" => "week",
        other => other
            .strip_prefix("week (")
            .and_then(|model| model.strip_suffix(')'))
            .unwrap_or(other),
    };
    // The reset time has no year or offset, but the session's window gives the time left.
    let resets_at = parts
        .next()
        .and_then(|window| window.split_once(" of "))
        .and_then(|(spent, total)| Some(now + duration(total)?.checked_sub(duration(spent)?)?));
    Some(Limit {
        name: name.to_owned(),
        used_percent: Some(used),
        resets_at,
    })
}

/// Parses a duration such as `33m`, `5h` or `1h 20m` into seconds.
fn duration(text: &str) -> Option<u64> {
    text.split_whitespace()
        .map(|part| {
            let (number, unit) = part.split_at_checked(part.len().checked_sub(1)?)?;
            let seconds = match unit {
                "s" => 1,
                "m" => 60,
                "h" => 3600,
                "d" => 86_400,
                _ => return None,
            };
            Some(number.parse::<u64>().ok()? * seconds)
        })
        .sum()
}

/// Parses `agy usage --json`.
fn antigravity(text: &str) -> Result<Vec<Limits>> {
    let reply: Value = serde_json::from_str(text).map_err(|_| "unexpected output from agy")?;
    let groups = reply["command"]["data"]["groups"].as_array();
    let groups: Vec<Limits> = groups
        .into_iter()
        .flatten()
        .map(|group| Limits {
            agent: Agent::Antigravity,
            models: group["name"].as_str().map(ToOwned::to_owned),
            limits: group["buckets"]
                .as_array()
                .into_iter()
                .flatten()
                .map(antigravity_limit)
                .collect(),
        })
        .collect();
    if groups.is_empty() {
        return Err("no limits reported".into());
    }
    Ok(groups)
}

fn antigravity_limit(bucket: &Value) -> Limit {
    let name = match bucket["window"].as_str() {
        Some("5h") => "5 hours",
        Some("weekly") => "week",
        other => other.unwrap_or("limit"),
    };
    let used = if bucket["disabled"] == true {
        None
    } else {
        bucket["remaining_fraction"]
            .as_f64()
            .map(|remaining| percent(1.0 - remaining))
    };
    Limit {
        name: name.to_owned(),
        used_percent: used,
        resets_at: bucket["reset_time"].as_str().and_then(unix_time),
    }
}

/// Rounds down, so that only a used-up limit reads 100%.
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
fn percent(fraction: f64) -> u8 {
    fraction.clamp(0.0, 1.0).mul_add(100.0, 1e-9) as u8
}

/// Parses a UTC time such as `2026-12-28T16:35:17Z`.
fn unix_time(text: &str) -> Option<u64> {
    let (date, time) = text.strip_suffix('Z')?.split_once('T')?;
    let numbers = |text: &str, separator| -> Option<[u64; 3]> {
        let parts: Option<Vec<u64>> = text.split(separator).map(|n| n.parse().ok()).collect();
        parts?.try_into().ok()
    };
    let [year, month, day] = numbers(date, '-')?;
    let [hour, minute, second] = numbers(time.split('.').next()?, ':')?;
    if year < 1970 || !(1..=12).contains(&month) || day == 0 {
        return None;
    }
    // Counting years from March puts the leap day last.
    let (y, m) = if month > 2 {
        (year, month - 3)
    } else {
        (year - 1, month + 9)
    };
    let days = y * 365 + y / 4 - y / 100 + y / 400 + (m * 153 + 2) / 5 + day - 1 - 719_468;
    Some(days * 86_400 + hour * 3600 + minute * 60 + second)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn reads_claude_limits() {
        let text = "You are using your subscription\n\n\
            Current session: 7% used · 33m of 5h · resets Dec 27 at 5:40pm (America/New_York)\n\
            Current week (all models): 1% used · day 1 of 7 · resets Jan 3, 2027 at 1am (UTC)\n\
            Current week (Fable): 40% used\n\nLast 24h · 54 requests";
        let groups = claude(&json!({ "result": text }).to_string(), 1000).expect("groups");
        let limits: Vec<_> = groups[0]
            .limits
            .iter()
            .map(|l| (l.name.as_str(), l.used_percent, l.resets_at))
            .collect();
        assert_eq!(
            limits,
            [
                ("5 hours", Some(7), Some(1000 + 267 * 60)),
                ("week", Some(1), None),
                ("Fable", Some(40), None),
            ]
        );
        assert!(claude(r#"{"result":"API key"}"#, 0).is_err());
    }

    #[test]
    fn reads_antigravity_limits() {
        let text = json!({ "command": { "data": { "groups": [{ "name": "Gemini Models", "buckets": [
            { "window": "weekly", "remaining_fraction": 0.0603, "reset_time": "2026-12-28T16:35:17Z" },
            { "window": "5h", "remaining_fraction": 1, "disabled": true },
        ]}]}}});
        let groups = antigravity(&text.to_string()).expect("groups");
        assert_eq!(groups[0].models.as_deref(), Some("Gemini Models"));
        assert_eq!(groups[0].limits[0].used_percent, Some(93));
        assert_eq!(groups[0].limits[0].resets_at, Some(1_798_475_717));
        assert_eq!(groups[0].limits[1].used_percent, None);
    }

    #[test]
    fn parses_times() {
        assert_eq!(unix_time("1970-01-01T00:00:00Z"), Some(0));
        assert_eq!(unix_time("2024-02-29T12:00:00.5Z"), Some(1_709_208_000));
        assert_eq!(unix_time("yesterday"), None);
        assert_eq!(duration("1h 20m"), Some(4800));
    }

    #[test]
    fn only_a_used_up_limit_reads_full() {
        assert_eq!(percent(0.999), 99);
        assert_eq!(percent(1.0), 100);
    }
}
