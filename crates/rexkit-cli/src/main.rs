//! `rexkit`: create, install, and live-reload Rex blocks written in Rust.

use serde_json::Value;
use std::{
    env,
    error::Error,
    fs,
    path::{Path, PathBuf},
    process::{Command, ExitCode, Stdio},
    thread,
    time::{Duration, SystemTime},
};

type Result<T> = std::result::Result<T, Box<dyn Error>>;

const USAGE: &str = "\
Create, install, and live-reload Rex blocks written in Rust.

Usage:
  rexkit new NAME   Create a block in the directory NAME
  rexkit dev        Open the block in this directory, and rebuild it when its source changes
  rexkit install    Build the block in this directory for release, and install it";

/// The crates are released together, so a new block uses the version of this command.
const VERSION: &str = env!("CARGO_PKG_VERSION");

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let words: Vec<&str> = args.iter().map(String::as_str).collect();
    let result = match words[..] {
        ["new", name] => new(name),
        ["dev"] => dev(),
        ["install"] => install(),
        ["help" | "--help" | "-h"] => {
            println!("{USAGE}");
            Ok(())
        }
        _ => Err(USAGE.into()),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("{err}");
            ExitCode::FAILURE
        }
    }
}

/// Names become a crate, a Lua module, and part of a flavor, so only allow what fits all three.
fn valid_name(name: &str) -> bool {
    name.starts_with(|c: char| c.is_ascii_lowercase())
        && name
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

/// The new block's files, as paths and contents.
fn scaffold(name: &str) -> [(&'static str, String); 3] {
    let manifest = format!(
        "[package]\nname = \"{name}\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n\
         [dependencies]\n\
         rexkit = {{ version = \"{VERSION}\", default-features = false, features = [\"block\"] }}\n\
         serde = {{ version = \"1\", features = [\"derive\"] }}\nserde_json = \"1\"\n\n\
         # Keeps this block separate from any workspace around it.\n[workspace]\n"
    );
    let main = include_str!("template.rs.txt")
        .replace("{{name}}", name)
        .replace("{{module}}", &format!("block_{}", name.replace('-', "_")));
    [
        ("Cargo.toml", manifest),
        ("src/main.rs", main),
        (".gitignore", "/target\n".to_owned()),
    ]
}

fn new(name: &str) -> Result<()> {
    if !valid_name(name) {
        return Err(
            "NAME must be lowercase letters, digits and dashes, and start with a letter".into(),
        );
    }
    let dir = Path::new(name);
    if dir.exists() {
        return Err(format!("{name} already exists").into());
    }
    fs::create_dir_all(dir.join("src"))?;
    for (path, contents) in scaffold(name) {
        fs::write(dir.join(path), contents)?;
    }
    println!("Created {name}. Next:\n\n  cd {name}\n  rexkit dev");
    Ok(())
}

/// Builds the block in this directory and returns the path of its binary.
fn build(release: bool) -> Result<PathBuf> {
    let mut cargo = Command::new("cargo");
    cargo.args(["build", "--message-format=json-render-diagnostics"]);
    if release {
        cargo.arg("--release");
    }
    let output = cargo.stderr(Stdio::inherit()).output()?;
    if !output.status.success() {
        return Err("the build failed".into());
    }
    executable(&String::from_utf8_lossy(&output.stdout))
        .ok_or_else(|| "this directory's crate has no binary".into())
}

/// Finds the last binary in Cargo's JSON messages.
fn executable(messages: &str) -> Option<PathBuf> {
    messages
        .lines()
        .filter_map(|line| serde_json::from_str::<Value>(line).ok())
        .filter_map(|message| message["executable"].as_str().map(PathBuf::from))
        .next_back()
}

fn run(program: impl AsRef<std::ffi::OsStr>, args: &[&str]) -> Result<String> {
    let program = program.as_ref();
    let output = Command::new(program)
        .args(args)
        .output()
        .map_err(|err| format!("can't run {}: {err}", program.to_string_lossy()))?;
    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr)
            .trim()
            .to_owned()
            .into());
    }
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

/// Installs the block, makes Rex load it, and returns its flavor.
fn load(binary: &Path) -> Result<String> {
    print!("{}", run(binary, &["install"])?);
    let spec: Value = serde_json::from_str(&run(binary, &["spec"])?)?;
    let flavor = spec["flavor"].as_str().ok_or("the block has no flavor")?;
    run("rex", &["config", "reload"])?;
    // Rex starts plugins in the background.
    for _ in 0..50 {
        if run("rex", &["block", "types", "--json"])?.contains(&format!("\"{flavor}\"")) {
            return Ok(flavor.to_owned());
        }
        thread::sleep(Duration::from_millis(100));
    }
    Err(format!("Rex didn't load {flavor}. See: rex server logs").into())
}

fn install() -> Result<()> {
    let flavor = load(&build(true)?)?;
    println!("Open it with: rex block new {flavor}");
    Ok(())
}

fn dev() -> Result<()> {
    let mut seen = last_change(Path::new("."))?;
    let flavor = load(&build(false)?)?;
    run("rex", &["block", "new", "--focus=false", &flavor])?;
    println!("Opened {flavor}. Watching for changes. Press ctrl+c to stop.");
    loop {
        thread::sleep(Duration::from_millis(300));
        let changed = last_change(Path::new("."))?;
        if changed == seen {
            continue;
        }
        seen = changed;
        // Keep watching after an error, so that the next save can fix it.
        match build(false).and_then(|binary| load(&binary)) {
            Ok(_) => println!("Reloaded."),
            Err(err) => eprintln!("{err}"),
        }
    }
}

/// When a file of the crate in `dir` last changed.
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
    for path in ["Cargo.toml", "src"] {
        // An editor can replace a file while this looks, and the next pass sees the new one.
        let _ = visit(&dir.join(path), &mut latest);
    }
    latest.map_or_else(
        || Err("there is no crate here. Create one with: rexkit new NAME".into()),
        |time| Ok(Some(time)),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_fit_a_crate_a_lua_module_and_a_flavor() {
        assert!(valid_name("my-block2"));
        for name in ["", "2x", "My", "a_b", "a/b", "../a", "a.b"] {
            assert!(!valid_name(name), "{name}");
        }
    }

    #[test]
    fn scaffold_fills_in_every_placeholder() {
        let files = scaffold("my-block");
        assert!(files.iter().all(|(_, contents)| !contents.contains("{{")));
        assert!(files[1].1.contains("\"block_my_block\""));
    }

    #[test]
    fn executable_skips_libraries() {
        let messages = "{\"executable\":null}\n{\"executable\":\"/t/a\"}\n{\"reason\":\"x\"}";
        assert_eq!(executable(messages), Some(PathBuf::from("/t/a")));
    }
}
