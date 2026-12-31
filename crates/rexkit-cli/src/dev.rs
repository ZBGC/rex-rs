//! `rexkit dev`: opens the block, and follows what you save.

#![allow(clippy::redundant_pub_crate)] // `unreachable_pub` asks for `pub(crate)`.

use crate::{check, load, lua_name, module, problems, rex, run, tests, Result, KIT_FILE};
use std::{
    fs,
    io::{BufRead, BufReader},
    path::Path,
    process::{Child, Command, Stdio},
    sync::mpsc::{self, Receiver},
    thread,
    time::{Duration, SystemTime},
};

/// How often to look for changes.
const LOOK: Duration = Duration::from_millis(300);

pub(crate) fn dev(test: bool) -> Result<()> {
    let mut seen = last_change(Path::new("."))?;
    let flavor = load(false)?;
    run(rex(), &["block", "new", "--focus=false", &flavor])?;
    println!("Opened {flavor}. Watching for changes. Press ctrl+c to stop.");
    // Only what the block does from now on.
    let mut log = lua_name().ok().and_then(|name| Log::follow(&module(&name)));
    if test {
        run_tests();
    }
    loop {
        thread::sleep(LOOK);
        if let Some(log) = &mut log {
            log.report();
        }
        let changed = last_change(Path::new("."))?;
        if changed == seen {
            continue;
        }
        seen = changed;
        // Keep watching after an error, so that the next save can fix it.
        match reload() {
            Ok(true) => {
                println!("Reloaded.");
                if let Some(log) = &mut log {
                    log.said.clear();
                }
                if test {
                    run_tests();
                }
            }
            Ok(false) => eprintln!("Kept the last version that works."),
            Err(err) => eprintln!("{err}\nKept the last version that works."),
        }
    }
}

/// Installs the block if it works in a hidden copy of Rex. Returns whether it does.
fn reload() -> Result<bool> {
    let problems = problems()?;
    for problem in &problems {
        eprintln!("{problem}");
    }
    if problems.iter().any(|problem| problem.error) {
        return Ok(false);
    }
    load(false).map(|_| true)
}

fn run_tests() {
    if let Err(err) = tests::test(&[]) {
        eprintln!("{err}");
    }
}

/// What the user's Rex says about one plugin while it runs, such as an error after a click.
struct Log {
    rex: Child,
    lines: Receiver<String>,
    plugin: String,
    /// The last line was about this plugin, and a long reason goes on in the next ones.
    ours: bool,
    /// Each problem is only worth saying once: a block that can't draw tries it again and again.
    said: Vec<String>,
}

impl Drop for Log {
    fn drop(&mut self) {
        let _ = self.rex.kill();
        let _ = self.rex.wait();
    }
}

impl Log {
    /// None where Rex has no log that it can show, such as one that systemd starts.
    fn follow(plugin: &str) -> Option<Self> {
        let mut rex = Command::new(rex())
            .args(["server", "logs", "--follow", "--lines", "1"])
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .ok()?;
        let output = rex.stdout.take()?;
        let (give, lines) = mpsc::channel();
        thread::spawn(move || {
            for line in BufReader::new(output).lines() {
                if line.is_ok_and(|line| give.send(line).is_err()) {
                    break;
                }
            }
        });
        Some(Self {
            rex,
            lines,
            plugin: format!("plugin={plugin} "),
            ours: false,
            said: Vec::new(),
        })
    }

    fn report(&mut self) {
        let mut text = String::new();
        while let Ok(line) = self.lines.try_recv() {
            // A new entry starts with its time, and the rest of a long one doesn't.
            if line.starts_with(|first: char| first.is_ascii_digit()) {
                self.ours = format!("{line} ").contains(&self.plugin);
            }
            if self.ours {
                text.push_str(&line);
                text.push('\n');
            }
        }
        if text.is_empty() {
            return;
        }
        for problem in check::problems(&text) {
            let problem = problem.to_string();
            if !self.said.contains(&problem) {
                eprintln!("{problem}");
                self.said.push(problem);
            }
        }
    }
}

/// When a file of the block in `dir` last changed.
fn last_change(dir: &Path) -> Result<Option<SystemTime>> {
    fn visit(path: &Path, latest: &mut Option<SystemTime>) -> std::io::Result<()> {
        let meta = fs::metadata(path)?;
        *latest = (*latest).max(Some(meta.modified()?));
        if meta.is_dir() {
            for entry in fs::read_dir(path)? {
                visit(&entry?.path(), latest)?;
            }
        }
        Ok(())
    }
    let mut latest = None;
    for path in ["Cargo.toml", "src", "block.lua", KIT_FILE] {
        // An editor can replace a file while this looks, and the next pass sees the new one.
        let _ = visit(&dir.join(path), &mut latest);
    }
    latest.map_or_else(
        || Err("there is no block here. Create one with: rexkit new NAME".into()),
        |time| Ok(Some(time)),
    )
}
