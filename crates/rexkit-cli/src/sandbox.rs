//! A hidden Rex server with its own configuration, so trying a block never touches the user's.

#![allow(clippy::redundant_pub_crate)] // `unreachable_pub` asks for `pub(crate)`.

use crate::{rex, Result};
use serde_json::{json, Value};
use std::{
    env,
    ffi::OsStr,
    fs,
    path::PathBuf,
    process::{Child, Command, Stdio},
    thread::sleep,
    time::{Duration, Instant},
};

pub(crate) struct Sandbox {
    server: Child,
    dir: PathBuf,
    endpoint: String,
}

impl Drop for Sandbox {
    fn drop(&mut self) {
        let _ = self.server.kill();
        let _ = self.server.wait();
        let _ = fs::remove_dir_all(&self.dir);
    }
}

/// A new, empty directory for a sandbox.
pub(crate) fn new_dir() -> Result<PathBuf> {
    // Socket paths have a limit of about 100 bytes, which macOS's own temp directory nears.
    let temp = if cfg!(windows) {
        env::temp_dir()
    } else {
        "/tmp".into()
    };
    let dir = temp.join(format!("rexkit-try-{}", std::process::id()));
    fs::create_dir(&dir)?;
    Ok(dir)
}

/// Where `program` is, for a process that gets another `PATH`.
fn whole_path(program: &OsStr) -> PathBuf {
    let path = env::var_os("PATH").unwrap_or_default();
    env::split_paths(&path)
        .map(|dir| dir.join(program))
        .find(|file| file.is_file())
        .unwrap_or_else(|| program.into())
}

impl Sandbox {
    /// Starts Rex with the configuration in `dir`, which this then owns.
    pub(crate) fn start(dir: PathBuf) -> Result<Self> {
        let endpoint = if cfg!(windows) {
            format!("npipe:////./pipe/rexkit-try-{}", std::process::id())
        } else {
            format!("unix://{}/s", dir.display())
        };
        let log = fs::File::create(dir.join("log"))?;
        let server = Command::new(whole_path(&rex()))
            .args(["server", "run", "--restore=false", "--listen", &endpoint])
            .arg("--state-dir")
            .arg(dir.join("state"))
            .arg("--config")
            .arg(dir.join("init.lua"))
            // For programs that the configuration starts, which would find the user's Rex.
            .env("REX_SERVER", &endpoint)
            // Trying a block shouldn't make a sound.
            .env("REXKIT_SILENT", "1")
            .env_remove("REX_BLOCK")
            .env_remove("REX_SESSION")
            // A terminal in Rex has these, but the app starts its server without them.
            .env_remove("REX_BIN_DIR")
            .envs(cfg!(target_os = "macos").then_some(("PATH", "/usr/bin:/bin:/usr/sbin:/sbin")))
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(log)
            .spawn()
            .map_err(|err| format!("can't start Rex: {err}"))?;
        Ok(Self {
            server,
            dir,
            endpoint,
        })
    }

    pub(crate) fn log(&self) -> String {
        fs::read_to_string(self.dir.join("log")).unwrap_or_default()
    }

    /// Runs a `rex` command on the hidden server.
    pub(crate) fn rex(&self, args: &[&str]) -> Result<String> {
        let output = Command::new(rex())
            // Or `rex` starts a server of its own if this one isn't ready yet.
            .arg("--autostart=false")
            .args(args)
            .env("REX_SERVER", &self.endpoint)
            .env_remove("REX_BLOCK")
            .env_remove("REX_SESSION")
            .stdin(Stdio::null())
            .output()?;
        if output.status.success() {
            Ok(String::from_utf8_lossy(&output.stdout)
                .trim_end()
                .to_owned())
        } else {
            let error = String::from_utf8_lossy(&output.stderr);
            Err(error.trim().to_owned().into())
        }
    }

    /// Waits until Rex offers `flavor`. Returns whether it does before the log reports that a
    /// plugin failed, or time runs out.
    pub(crate) fn wait_for_block(&self, flavor: &str) -> bool {
        let quoted = format!("\"{flavor}\"");
        let deadline = Instant::now() + Duration::from_secs(10);
        while Instant::now() < deadline {
            if let Ok(types) = self.rex(&["block", "types", "--json"]) {
                if types.contains(&quoted) {
                    return true;
                }
            }
            let log = self.log();
            if log.contains("failed to start") || log.contains("leaving out") {
                return false;
            }
            sleep(Duration::from_millis(100));
        }
        false
    }

    /// Opens a block and returns it once it has drawn.
    pub(crate) fn open(&self, flavor: &str, options: Option<&Value>) -> Result<Block<'_>> {
        let mut block = json!({ "flavor": flavor });
        if let Some(options) = options {
            block["options"] = options.clone();
        }
        let request = json!({ "initial_windows": [{ "layout": { "block": block } }] });
        let reply = self.rex(&["api", "call", "session.create", &request.to_string()])?;
        let reply: Value = serde_json::from_str(&reply)?;
        let id = |value: &Value| value.as_str().map(str::to_owned).ok_or("no block ID");
        let block = Block {
            rex: self,
            session: id(&reply["session_id"])?,
            id: id(&reply["initial_windows"][0]["block_ids"][0])?,
        };
        // Rex draws a block that nobody is looking at only after it gets a key.
        block.key("f12")?;
        for _ in 0..50 {
            if !block.screen()?.trim().is_empty() {
                break;
            }
            sleep(Duration::from_millis(100));
        }
        Ok(block)
    }
}

pub(crate) struct Block<'a> {
    rex: &'a Sandbox,
    session: String,
    id: String,
}

impl Block<'_> {
    fn key(&self, key: &str) -> Result<()> {
        self.rex.rex(&["send-key", "-b", &self.id, key]).map(drop)
    }

    fn event(&self, kind: &str, payload: &Value) -> Result<()> {
        let request = json!({
            "session_id": self.session,
            "block_id": self.id,
            "event": { "type": kind, "payload": payload },
        });
        self.rex
            .rex(&["api", "call", "block.event", &request.to_string()])
            .map(drop)
    }

    /// What the block shows, without the empty rows below it.
    pub(crate) fn screen(&self) -> Result<String> {
        let screen = self.rex.rex(&["capture", "-b", &self.id])?;
        let rows: Vec<&str> = screen.lines().map(str::trim_end).collect();
        Ok(rows.join("\n").trim_end().to_owned())
    }

    /// Waits until the screen stops changing. A block that never stops gets two seconds.
    pub(crate) fn settle(&self) -> Result<()> {
        let mut last = self.screen()?;
        let mut same = 0;
        for _ in 0..20 {
            sleep(Duration::from_millis(100));
            let now = self.screen()?;
            same = if now == last { same + 1 } else { 0 };
            if same == 3 {
                break;
            }
            last = now;
        }
        Ok(())
    }

    /// Does one step, as [`crate::USAGE`] describes.
    pub(crate) fn step(&self, step: &str) -> Result<()> {
        match step.split_once(':') {
            Some(("text", text)) => self.rex.rex(&["send", "-b", &self.id, text]).map(drop),
            Some(("paste", text)) => self.event("paste", &json!({ "text": text })),
            Some(("focus", action @ ("in" | "out"))) => {
                self.event("focus", &json!({ "action": action }))
            }
            Some(("click", at)) => {
                // Rex counts the cells of this event from 0, and those it gives the block from 1.
                let parse = |cell: &str| cell.trim().parse::<u16>().ok()?.checked_sub(1);
                let cell = at.split_once(',');
                let (x, y) = cell
                    .and_then(|(x, y)| Some((parse(x)?, parse(y)?)))
                    .ok_or_else(|| format!("write a click as click:X,Y, not {step}"))?;
                for action in ["press", "release"] {
                    let payload = json!({ "action": action, "button": "left", "x": x, "y": y });
                    self.event("mouse", &payload)?;
                }
                Ok(())
            }
            Some(("wait", seconds)) => {
                let seconds: f32 = seconds.parse()?;
                sleep(Duration::try_from_secs_f32(seconds)?);
                Ok(())
            }
            // A key can be a colon.
            _ => self.key(step),
        }
    }
}
