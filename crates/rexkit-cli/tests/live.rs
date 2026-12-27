//! Runs `rexkit check` and `rexkit try` with real Rex.
//!
//! ```bash
//! REXKIT_LIVE=1 cargo test -p rexkit-cli --test live
//! ```
#![allow(clippy::unwrap_used)]

use std::{
    env, fs,
    path::Path,
    process::{Command, Output},
};

fn rexkit(dir: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_rexkit"))
        .args(args)
        .current_dir(dir)
        // Keep the blocks installed on this machine out of it.
        .env("REX_CONFIG", dir.join("none/init.lua"))
        .output()
        .unwrap()
}

#[test]
fn a_new_block_passes_and_a_broken_one_is_explained() {
    if env::var_os("REXKIT_LIVE").is_none() {
        eprintln!("skipped: set REXKIT_LIVE=1 to run against Rex");
        return;
    }
    let temp = env::temp_dir().join(format!("rexkit-cli-{}", std::process::id()));
    fs::create_dir_all(&temp).unwrap();
    assert!(rexkit(&temp, &["new", "one", "--lua"]).status.success());
    let block = temp.join("one");
    assert!(block.join("AGENTS.md").exists());

    let checked = rexkit(&block, &["check"]);
    assert!(checked.status.success(), "{checked:?}");
    let tried = rexkit(&block, &["try", "space", "click:2,2"]);
    let screen = String::from_utf8_lossy(&tried.stdout);
    assert!(screen.contains("clicks: 2"), "{tried:?}");

    let path = block.join("block.lua");
    let source = fs::read_to_string(&path).unwrap();
    let place = source.replace(
        "if event.kind == \"press\" then click(self) end",
        "self.state = { clicks = event.x .. \"x\" .. event.y }",
    );
    fs::write(&path, place).unwrap();
    let tried = rexkit(&block, &["try", "click:3,24"]);
    let screen = String::from_utf8_lossy(&tried.stdout);
    assert!(screen.contains("clicks: 3x24"), "{tried:?}");

    for (from, to, expected) in [
        ("title = \"Click\",", "", "add title"),
        ("create = start,", "create = = start,", "correct the syntax"),
        ("start(self) --", "self.nope.x() --", "draw failed"),
    ] {
        assert!(source.contains(from), "{from}");
        fs::write(&path, source.replacen(from, to, 1)).unwrap();
        let checked = rexkit(&block, &["check"]);
        let errors = String::from_utf8_lossy(&checked.stderr);
        assert!(
            !checked.status.success() && errors.contains(expected),
            "{errors}"
        );
    }
    fs::remove_dir_all(temp).unwrap();
}
