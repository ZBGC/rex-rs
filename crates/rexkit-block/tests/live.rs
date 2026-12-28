//! Runs the examples in a real Rex server, with its own config, state and socket.
//!
//! ```bash
//! cargo build -p rexkit-block --examples
//! REXKIT_LIVE=1 cargo test -p rexkit-block --test live
//! ```
//!
//! It needs `rex` 1.1.0-preview.4 or later on `PATH`, or its path in `REX_BIN`.
#![allow(clippy::expect_used, clippy::unwrap_used)]

use serde_json::{json, Value};
use std::{
    env, fs,
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    thread::sleep,
    time::{Duration, Instant},
};

struct Server {
    process: Child,
    dir: PathBuf,
}

impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.process.kill();
        let _ = self.process.wait();
        let _ = fs::remove_dir_all(&self.dir);
    }
}

fn rex() -> Command {
    Command::new(env::var_os("REX_BIN").unwrap_or_else(|| "rex".into()))
}

impl Server {
    fn start() -> Self {
        // Socket paths have a limit of about 100 bytes, which macOS's own temp directory nears.
        let temp = if cfg!(windows) {
            env::temp_dir()
        } else {
            "/tmp".into()
        };
        let dir = temp.join(format!("rexkit-{}", std::process::id()));
        fs::create_dir(&dir).expect("temp dir");

        // Cargo gives tests the path of `target/tmp`, but not of examples.
        for example in ["pet", "timer"] {
            let program = Path::new(env!("CARGO_TARGET_TMPDIR")).with_file_name(format!(
                "debug/examples/{example}{}",
                env::consts::EXE_SUFFIX
            ));
            let installed = Command::new(program).arg("install").arg(&dir).status();
            assert!(installed.expect("run the example").success());
        }

        let log = fs::File::create(dir.join("log")).expect("log");
        let process = rex()
            .args([
                "server",
                "run",
                "--restore=false",
                "--listen",
                &endpoint(&dir),
            ])
            .arg("--state-dir")
            .arg(dir.join("state"))
            .arg("--config")
            .arg(dir.join("init.lua"))
            .stdout(Stdio::null())
            .stderr(log)
            .spawn()
            .expect("start rex");
        let server = Self { process, dir };
        server.eventually("the plugin loads", || {
            let types = server.try_run(&["block", "types", "--json"])?;
            let loaded = |flavor: &&str| types.contains(*flavor);
            ["dev.rexkit.pet.cat", "dev.rexkit.timer.bar"]
                .iter()
                .all(loaded)
                .then_some(())
        });
        server
    }

    fn try_run(&self, args: &[&str]) -> Option<String> {
        let output = rex()
            // Or `rex` starts a server of its own if this one isn't ready yet.
            .arg("--autostart=false")
            .args(args)
            .env("REX_SERVER", endpoint(&self.dir))
            .env_remove("REX_BLOCK")
            .env_remove("REX_SESSION")
            .stdin(Stdio::null())
            .output()
            .expect("run rex");
        output
            .status
            .success()
            .then(|| String::from_utf8_lossy(&output.stdout).trim().to_owned())
    }

    fn run(&self, args: &[&str]) -> String {
        self.try_run(args)
            .unwrap_or_else(|| panic!("rex {args:?} failed\n{}", self.log()))
    }

    fn log(&self) -> String {
        let log = fs::read_to_string(self.dir.join("log")).unwrap_or_default();
        // One of these is written for every command the test runs.
        let noise = |line: &&str| line.contains("control ") || line.contains("request complete");
        let lines: Vec<&str> = log.lines().filter(|line| !noise(line)).collect();
        lines.join("\n")
    }

    fn eventually<T>(&self, what: &str, mut check: impl FnMut() -> Option<T>) -> T {
        let deadline = Instant::now() + Duration::from_secs(15);
        loop {
            if let Some(value) = check() {
                return value;
            }
            assert!(
                Instant::now() < deadline,
                "timed out: {what}\n{}",
                self.log()
            );
            sleep(Duration::from_millis(100));
        }
    }

    fn wait_for_text(&self, block: &str, text: &str) {
        let mut last = String::new();
        self.eventually(&format!("{block} shows {text:?}"), || {
            let screen = self.try_run(&["capture", "-b", block])?;
            if screen != last {
                // Cargo shows this if the test fails.
                println!("{block}: {}", screen.trim());
                last.clone_from(&screen);
            }
            screen.contains(text).then_some(())
        });
    }
}

fn endpoint(dir: &Path) -> String {
    if cfg!(windows) {
        return format!("npipe:////./pipe/rexkit-block-{}", std::process::id());
    }
    format!("unix://{}/s", dir.display())
}

#[test]
fn a_generated_block_works_in_rex() {
    if env::var_os("REXKIT_LIVE").is_none() {
        eprintln!("skipped: set REXKIT_LIVE=1 to run against Rex");
        return;
    }
    let server = Server::start();
    let created: Value =
        serde_json::from_str(&server.run(&["new", "test", "--json"])).expect("session");
    let session = created["session_id"].as_str().expect("session ID");
    let first = server.run(&["block", "new", "--label", "first", "dev.rexkit.pet.cat"]);
    server.run(&["block", "new", "--label", "second", "dev.rexkit.pet.cat"]);

    // A key bound to a method.
    server.run(&["send-key", "-b", "first", "space"]);
    server.wait_for_text("first", "pets: 1");

    // A click.
    let click = json!({
        "session_id": session,
        "block_id": first,
        "event": { "type": "mouse", "payload": { "action": "press", "button": "left", "x": 1, "y": 1 } },
    });
    server.run(&["api", "call", "block.event", &click.to_string()]);
    server.wait_for_text("first", "pets: 2");

    // Ticks: the cat calms down, long after Rex would have stopped a lasting worker.
    server.wait_for_text("first", "°ω°");

    // One block asks another.
    server.run(&["send-key", "-b", "second", "enter"]);
    server.wait_for_text("second", "my friend's pets: 2");

    // Agents in another session, before and after they finish.
    let agent = "printf '\\033]7501;state=working:app=test\\033\\\\'; read _; \
                 printf '\\033]7501;state=done:app=test\\033\\\\'; sleep 60";
    let agent: Value = serde_json::from_str(&server.run(&[
        "new",
        "agent",
        "--json",
        "--shell=none",
        "--",
        "sh",
        "-c",
        agent,
    ]))
    .expect("session");
    let terminal = agent["initial_windows"][0]["block_ids"][0]
        .as_str()
        .expect("block ID");
    server.wait_for_text("first", "agents working: 1");
    server.run(&["send-key", "-b", terminal, "enter"]);
    server.wait_for_text("first", "agents working: 0");

    // Each pane has its own state.
    let reply = server.run(&["block", "call", "-b", "second", "pet", "{}"]);
    assert_eq!(
        serde_json::from_str::<Value>(&reply).expect("JSON"),
        json!({ "pets": 1 })
    );

    // Work in the background, for longer than Rex lets an event take.
    let options = r#"{"seconds":7,"tell":"dev.rexkit.pet.cat"}"#;
    server.run(&[
        "block",
        "new",
        "-s",
        session,
        "--label",
        "timer",
        "dev.rexkit.timer.bar",
        options,
    ]);
    server.run(&["send-key", "-b", "timer", "space"]);
    server.wait_for_text("timer", "2 of 7 s");
    server.wait_for_text("timer", "Time's up");
    // Its message pets both cats.
    server.wait_for_text("first", "pets: 3");
    server.run(&["send-key", "-b", "timer", "space"]);
    server.wait_for_text("timer", "1 of 7 s");
    server.run(&["send-key", "-b", "timer", "esc"]);
    server.wait_for_text("timer", "Stopped");

    // State survives a restart of the plugin.
    let lua = server.dir.join("rex_pet/block.lua");
    let source = fs::read_to_string(&lua).expect("block.lua");
    fs::write(&lua, source + "-- changed\n").expect("block.lua");
    server.run(&["config", "reload"]);
    let restarts = || server.log().matches("plugin is up").count();
    server.eventually("the plugin restarts", || (restarts() > 2).then_some(()));
    server.eventually("the pet count is kept", || {
        let reply = server.try_run(&["block", "call", "-b", "first", "pet", "{}"])?;
        assert_eq!(
            serde_json::from_str::<Value>(&reply).expect("JSON"),
            json!({ "pets": 4 })
        );
        Some(())
    });
}
