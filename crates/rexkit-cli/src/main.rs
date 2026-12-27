//! `rexkit`: create, install, and live-reload Rex blocks written in Rust or Lua.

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
Create, install, and live-reload Rex blocks written in Rust or Lua.

Usage:
  rexkit new NAME         Create a block in the directory NAME, in Rust
  rexkit new NAME --lua   Create a small block that needs no compiler, in Lua
  rexkit dev              Open the block in this directory, and reload it when its source changes
  rexkit install          Install the block in this directory";

/// The crates are released together, so a new block uses the version of this command.
const VERSION: &str = env!("CARGO_PKG_VERSION");

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let words: Vec<&str> = args.iter().map(String::as_str).collect();
    let result = match words[..] {
        ["new", name] => new(name, false),
        ["new", name, "--lua"] | ["new", "--lua", name] => new(name, true),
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
fn scaffold(name: &str, lua: bool) -> Vec<(&'static str, String)> {
    if lua {
        let block = include_str!("template.lua.txt").replace("{{name}}", name);
        return vec![("block.lua", block)];
    }
    let manifest = format!(
        "[package]\nname = \"{name}\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n\
         [dependencies]\n\
         rexkit = {{ version = \"{VERSION}\", default-features = false, features = [\"block\"] }}\n\
         serde = {{ version = \"1\", features = [\"derive\"] }}\nserde_json = \"1\"\n\n\
         # Keeps this block separate from any workspace around it.\n[workspace]\n"
    );
    let main = include_str!("template.rs.txt")
        .replace("{{name}}", name)
        .replace("{{module}}", &module(name));
    vec![
        ("Cargo.toml", manifest),
        ("src/main.rs", main),
        (".gitignore", "/target\n".to_owned()),
    ]
}

/// The Lua module of the block `name`.
fn module(name: &str) -> String {
    format!("block_{}", name.replace('-', "_"))
}

fn new(name: &str, lua: bool) -> Result<()> {
    if !valid_name(name) {
        return Err(
            "NAME must be lowercase letters, digits and dashes, and start with a letter".into(),
        );
    }
    let dir = Path::new(name);
    if dir.exists() {
        return Err(format!("{name} already exists").into());
    }
    for (path, contents) in scaffold(name, lua) {
        let path = dir.join(path);
        fs::create_dir_all(path.parent().unwrap_or(dir))?;
        fs::write(path, contents)?;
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

/// Copies the Lua block in this directory to Rex's configuration, and returns its flavor.
fn install_lua() -> Result<String> {
    let source = fs::read_to_string("block.lua")?;
    let flavor = lua_flavor(&source).ok_or("block.lua has no `name = \"...\"` for its block")?;
    let dir = env::current_dir()?;
    let name = dir.file_name().unwrap_or_default().to_string_lossy();
    if !valid_name(&name) {
        return Err("rename this directory to lowercase letters, digits and dashes".into());
    }
    let module = module(&name);
    let config = rexkit_block::config_dir()?;
    let target = config.join(&module);
    fs::create_dir_all(&target)?;
    fs::write(
        target.join("init.lua"),
        format!(
            "return {{\n  setup = function()\n    \
             rex.plugin{{ name = \"{module}\", module = \"{module}.block\" }}\n  end,\n}}\n"
        ),
    )?;
    fs::write(target.join("block.lua"), &source)?;
    rexkit_block::load_plugin(&config, &module)?;
    println!("Installed in {}", target.display());
    Ok(flavor.to_owned())
}

/// Finds the name of the first block type in Lua source.
fn lua_flavor(source: &str) -> Option<&str> {
    let (_, block) = source.split_once("rex.block_type")?;
    block.lines().find_map(|line| {
        let value = line
            .trim_start_matches([' ', '\t', '{', '('])
            .strip_prefix("name")?;
        let value = value.trim_start().strip_prefix('=')?.trim_start();
        let quote = value.chars().next().filter(|c| matches!(c, '"' | '\''))?;
        value[1..].split(quote).next()
    })
}

/// Builds and installs the block in this directory, makes Rex load it, and returns its flavor.
fn load(release: bool) -> Result<String> {
    let flavor = if Path::new("block.lua").exists() {
        install_lua()?
    } else {
        let binary = build(release)?;
        print!("{}", run(&binary, &["install"])?);
        let spec: Value = serde_json::from_str(&run(&binary, &["spec"])?)?;
        let flavor = spec["flavor"].as_str().ok_or("the block has no flavor")?;
        flavor.to_owned()
    };
    run("rex", &["config", "reload"])?;
    // Rex starts plugins in the background.
    for _ in 0..50 {
        if run("rex", &["block", "types", "--json"])?.contains(&format!("\"{flavor}\"")) {
            return Ok(flavor);
        }
        thread::sleep(Duration::from_millis(100));
    }
    let prefix = flavor.rsplit_once('.').map_or("", |(prefix, _)| prefix);
    Err(format!(
        "Rex didn't load {flavor}. See: rex server logs\n\
         If another plugin has a block whose name starts with {prefix}, rename one of them."
    )
    .into())
}

fn install() -> Result<()> {
    let flavor = load(true)?;
    println!("Open it with: rex block new {flavor}");
    Ok(())
}

fn dev() -> Result<()> {
    let mut seen = last_change(Path::new("."))?;
    let flavor = load(false)?;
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
        match load(false) {
            Ok(_) => println!("Reloaded."),
            Err(err) => eprintln!("{err}"),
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
    for path in ["Cargo.toml", "src", "block.lua"] {
        // An editor can replace a file while this looks, and the next pass sees the new one.
        let _ = visit(&dir.join(path), &mut latest);
    }
    latest.map_or_else(
        || Err("there is no block here. Create one with: rexkit new NAME".into()),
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
        let files = scaffold("my-block", false);
        assert!(files.iter().all(|(_, contents)| !contents.contains("{{")));
        assert!(files[1].1.contains("\"block_my_block\""));
        let files = scaffold("my-block", true);
        assert!(files.iter().all(|(_, contents)| !contents.contains("{{")));
        assert_eq!(lua_flavor(&files[0].1), Some("local.my-block.block"));
    }

    #[test]
    fn executable_skips_libraries() {
        let messages = "{\"executable\":null}\n{\"executable\":\"/t/a\"}\n{\"reason\":\"x\"}";
        assert_eq!(executable(messages), Some(PathBuf::from("/t/a")));
    }
}
