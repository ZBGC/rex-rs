//! `rexkit`: create, install, and live-reload Rex blocks written in Lua or Rust.

mod agent;
mod check;
mod colors;
mod dev;
#[cfg(unix)]
mod picture;
#[cfg(windows)]
mod picture_proxy;
mod sandbox;
#[cfg(any(windows, test))]
mod screen;
mod share;
mod sound;
mod tests;
#[cfg(unix)]
mod wallpaper;

use check::Problem;
use sandbox::Sandbox;
use serde_json::Value;
use std::{
    env,
    error::Error,
    ffi::OsString,
    fs,
    path::{Path, PathBuf},
    process::{Command, ExitCode, Stdio},
    thread,
    time::Duration,
};

type Result<T> = std::result::Result<T, Box<dyn Error>>;

const USAGE: &str = "\
Create, install, and live-reload Rex blocks written in Lua or Rust.

Usage:
  rexkit new NAME         Create a block in the directory NAME, in Lua
  rexkit new NAME --rust  The same, in Rust. It needs Rust's compiler
  rexkit kit              Update rexkit.lua in the Lua block in this directory, or add it: live
                          data from programs, and actions that other blocks can find
  rexkit runtime          Install the RexKit runtime, or update it: one helper that keeps all your
                          blocks live, and follows your coding agents. `install` and `add` do this
                          for a block that needs it
  rexkit dev [--test]     Open the block in this directory, and reload it when you save it. If it
                          doesn't work, the last version that does stays, and you see why.
                          --test runs its tests each time too
  rexkit install          Install the block in this directory
  rexkit check            Explain why the block doesn't load or draw, and how to fix it
  rexkit check --config DIR [--options JSON | --load] FLAVOR
                          Check any plugin, given a configuration directory that loads it.
                          --load doesn't open the block, for one that only works beside others
  rexkit try [STEP...]    Do each step in the block, then print what it shows
  rexkit test [--accept] [NAME...]
                          Run the block's tests: the files in `tests`, with a step on each line.
                          --accept keeps what the block looks like now as the right pictures
  rexkit preview          Make a page with pictures of the block, in a pane and on a phone
  rexkit share [DIR...]   Let others install your blocks without a compiler: writes a GitHub
                          workflow that builds them for macOS, Linux, and Windows, and a recipe for
                          each, with which `rexpkg install` can install it
  rexkit add OWNER/REPO   Install a block that was released that way. If the repository has
                          several: OWNER/REPO/NAME
  rexkit pack             Build this block's download in dist, as the workflow does
  rexkit agent WHAT       Print what coding agents did, for use in scripts:
                          turns [DIR], diff ID [DIR], usage, or models AGENT
  rexkit sound [WHAT]     Play a sound as a block would, and say where: done, error, message, attention,
                          or a file. `off` and `on` silence all blocks, or let them make sounds
  rexkit colors [dark | light | reset] [NAME=#RRGGBB...]
                          Show or change the colors of all blocks that use the kit's parts, such
                          as accent=#ff6f5e
  rexkit wallpaper PICTURE [--dim PERCENT] [--light] [-- PROGRAM...]
                          Put a picture behind your shell, or another program, in this pane.
                          --light is for a light theme

`check`, `try`, `test` and `preview` run the block in a hidden copy of Rex, and leave yours alone.

Steps for `try`:
  space, enter, ctrl+n, x   Press a key
  text:HELLO                Type text
  paste:HELLO               Paste text
  click:X,Y                 Click a cell. The top left is 1,1
  right:X,Y                 The same with the right mouse button
  drag:X,Y,X,Y              Hold the mouse button at the first cell, and let go at the second
  focus:in, focus:out       Give or take the keyboard focus
  wait:SECONDS              Wait
  screen                    Print the screen now, as well as at the end
  picture:FILE              Save what the block shows now as a PNG file, with its canvases, images and
                            colors, which the printed screen can't have. Not on Windows
  size:COLUMNS,ROWS         Give the block another size. It starts with 80,24. A phone has about 50,40

Steps only for `test`:
  see:TEXT, miss:TEXT       Wait until the block shows the text, or doesn't
  live:KEY:TEXT             Hand the text to `on_live`, in place of what a program would say
  press:TEXT                Press the part that says this, such as a button
  answer:TEXT               Answer what `kit.prompt` asks, or say it to `kit.listen`
  look:NAME                 Compare with the picture from the first time

Options for `try`:
  --options JSON            Open the block with these options";

/// The crates are released together, so a new block uses the version of this command.
const VERSION: &str = env!("CARGO_PKG_VERSION");

/// The library for blocks in Lua, and its name beside a block.
const KIT: &str = include_str!("rexkit.lua");
const KIT_FILE: &str = "rexkit.lua";

/// Editor hints for a block in Lua, and what tells the Lua language server where they are.
const HINTS: [(&str, &str); 2] = [
    (".rexkit/rex.lua", include_str!("hints.lua")),
    (".luarc.json", include_str!("luarc.json")),
];

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let words: Vec<&str> = args.iter().map(String::as_str).collect();
    #[cfg(unix)]
    if let ["wallpaper", ref options @ ..] = words[..] {
        return match wallpaper::run(options) {
            Ok(code) => code.into(),
            Err(err) => {
                eprintln!("{err}");
                ExitCode::FAILURE
            }
        };
    }
    let result = match words[..] {
        #[cfg(unix)]
        [wallpaper::INSIDE, ref program @ ..] => wallpaper::inside(program),
        #[cfg(not(unix))]
        ["wallpaper", ..] => Err("the wallpaper needs macOS or Linux".into()),
        ["new", name, "--rust"] | ["new", "--rust", name] => new(name, false),
        ["new", name] | ["new", name, "--lua"] | ["new", "--lua", name] => new(name, true),
        ["dev"] => dev::dev(false),
        ["dev", "--test"] => dev::dev(true),
        ["install"] => install(),
        ["check"] => check_block(),
        ["check", "--config", dir, "--load", flavor] => {
            check_plugin(Path::new(dir), flavor, &Open::No)
        }
        ["check", "--config", dir, "--options", options, flavor] => serde_json::from_str(options)
            .map_err(Into::into)
            .and_then(|options| check_plugin(Path::new(dir), flavor, &Open::With(options))),
        ["check", "--config", dir, flavor] => check_plugin(Path::new(dir), flavor, &Open::Plain),
        ["kit"] => add_kit(),
        ["runtime"] => add_runtime(),
        ["help" | "--help" | "-h"] | ["try", "--help" | "-h"] => {
            println!("{USAGE}");
            Ok(())
        }
        ["version" | "--version" | "-V"] => {
            println!("rexkit {VERSION}");
            Ok(())
        }
        ["share", ref dirs @ ..] => share::share(dirs),
        ["pack", ref options @ ..] => pack(options),
        ["add", from] => share::add(from, None),
        ["add", from, name] => share::add(from, Some(name)),
        ["agent", ref what @ ..] => agent::print(what),
        ["sound", ref words @ ..] => sound::sound(words),
        ["try", ref steps @ ..] => try_block(steps),
        #[cfg(windows)]
        ["__internal", "picture-proxy", ref words @ ..] => picture_proxy::run(words),
        ["test", ref words @ ..] => tests::test(words),
        ["preview"] => tests::preview(),
        ["colors", ref words @ ..] => colors::colors(words),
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

/// The `rex` command, or `REX_BIN`.
fn rex() -> OsString {
    env::var_os("REX_BIN").unwrap_or_else(|| "rex".into())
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
        let block = include_str!("template.lua.txt")
            .replace("{{name}}", name)
            .replace("{{module}}", &module(name));
        let agents = include_str!("template.agents.md")
            .replace("{{source}}", "`block.lua`")
            .replace("{{work}}", "Do that in `self:every` or `self:after`, keep the result in `self.cache`, and draw from there.");
        let mut files = vec![
            ("block.lua", block),
            (KIT_FILE, KIT.to_owned()),
            (
                "tests/click.txt",
                "# Run it with: rexkit test\nspace\nsee:clicks: 1\n".to_owned(),
            ),
            ("AGENTS.md", agents),
        ];
        files.extend(HINTS.map(|(path, text)| (path, text.to_owned())));
        return files;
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
        (
            "AGENTS.md",
            include_str!("template.agents.md")
                .replace("{{source}}", "the program in `src`")
                .replace("{{work}}", "`render` runs apart from it, so do that work in `on_tick`, `on_key` or another event, and save the result.")
                + "- Your program runs once for each event. Return everything it must remember from `save_state`, and restore it in `on_init`.\n- Rex stops a program after a few seconds. For slower work, such as a download, use `rexkit::block::task::Task`.\n- A panic shows in the block as `worker failed`.\n",
        ),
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

/// Reads the options of `rexkit pack`.
fn pack(mut options: &[&str]) -> Result<()> {
    let (mut target, mut out) = (None, "dist");
    while let ["--target" | "--out", value, rest @ ..] = options {
        if options[0] == "--out" {
            out = value;
        } else {
            target = Some(*value);
        }
        options = rest;
    }
    if !options.is_empty() {
        return Err("usage: rexkit pack [--target TARGET] [--out DIR]".into());
    }
    share::pack(target, Path::new(out))
}

/// The programs of a compiled block.
#[derive(Debug, PartialEq, Eq)]
struct Programs {
    /// The one that is the block.
    main: PathBuf,
    /// What it needs beside it, as its `Cargo.toml` says.
    others: Vec<PathBuf>,
}

/// Builds the block in this directory and returns the path of its binary.
fn build(release: bool, target: Option<&str>) -> Result<PathBuf> {
    Ok(build_all(release, target)?.main)
}

/// Builds the block in this directory, with the other programs that it needs.
fn build_all(release: bool, target: Option<&str>) -> Result<Programs> {
    let mut cargo = Command::new("cargo");
    cargo.args(["build", "--message-format=json-render-diagnostics"]);
    if release {
        cargo.arg("--release");
    }
    if let Some(target) = target {
        cargo.args(["--target", target]);
    }
    let output = cargo.stderr(Stdio::inherit()).output()?;
    if !output.status.success() {
        return Err("the build failed".into());
    }
    let messages = String::from_utf8_lossy(&output.stdout);
    let built = executables(&messages);
    if built.len() < 2 {
        let main = built.into_iter().next();
        let main = main.ok_or("this directory's crate has no binary")?.1;
        let others = Vec::new();
        return Ok(Programs { main, others });
    }
    let about = run("cargo", &["metadata", "--no-deps", "--format-version=1"])?;
    let about: Value = serde_json::from_str(&about)?;
    let manifest = fs::canonicalize("Cargo.toml")?;
    let package = about["packages"].as_array().and_then(|packages| {
        packages.iter().find(|package| {
            let path = package["manifest_path"].as_str().unwrap_or_default();
            fs::canonicalize(path).is_ok_and(|path| path == manifest)
        })
    });
    choose(&built, package)
}

/// The names and paths of the binaries in Cargo's JSON messages.
fn executables(messages: &str) -> Vec<(String, PathBuf)> {
    messages
        .lines()
        .filter_map(|line| serde_json::from_str::<Value>(line).ok())
        .filter_map(|message| {
            let path = PathBuf::from(message["executable"].as_str()?);
            Some((message["target"]["name"].as_str()?.to_owned(), path))
        })
        .collect()
}

/// Finds the block among several programs, whichever Cargo built last, and those that it needs.
/// `package` is what `cargo metadata` says about it.
fn choose(built: &[(String, PathBuf)], package: Option<&Value>) -> Result<Programs> {
    let find = |name: &str| {
        let found = built.iter().find(|(built, _)| built == name);
        found.map(|(_, path)| path.clone())
    };
    let Some(package) = package else {
        return Err("run this in the directory of the block's own crate".into());
    };
    let main = ["default_run", "name"]
        .iter()
        .find_map(|key| find(package[key].as_str()?));
    let main = main.ok_or_else(|| {
        let names: Vec<&str> = built.iter().map(|(name, _)| name.as_str()).collect();
        format!(
            "this crate has several programs: {}. Say which one is the block, with `default-run` \
             in Cargo.toml",
            names.join(", ")
        )
    })?;
    let mut others = Vec::new();
    let wanted = package["metadata"]["rexkit"]["programs"].as_array();
    for name in wanted.into_iter().flatten() {
        let name = name.as_str().unwrap_or_default();
        let path = find(name).filter(|path| valid_name(name) && *path != main);
        others.push(path.ok_or_else(|| {
            format!(
                "`programs` in Cargo.toml has {name:?}, which isn't another program of this \
                 crate, with a name of lowercase letters, digits and dashes"
            )
        })?);
    }
    Ok(Programs { main, others })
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

/// The name of the Lua block in this directory, which is the directory's.
fn lua_name() -> Result<String> {
    let dir = env::current_dir()?;
    let name = dir.file_name().unwrap_or_default().to_string_lossy();
    let name = name.replace('_', "-");
    if !valid_name(&name) {
        return Err("rename this directory to lowercase letters, digits and dashes".into());
    }
    Ok(name)
}

/// Writes the library beside the Lua block in this directory.
fn add_kit() -> Result<()> {
    if !Path::new("block.lua").exists() {
        return Err("there is no block.lua here. Create one with: rexkit new NAME".into());
    }
    let module = module(&lua_name()?);
    fs::write(KIT_FILE, KIT)?;
    fs::create_dir_all(".rexkit")?;
    for (path, text) in HINTS {
        // The settings can have the user's own changes. The hints are ours.
        if path.starts_with(".rexkit") || !Path::new(path).exists() {
            fs::write(path, text)?;
        }
    }
    println!(
        "Wrote {KIT_FILE}, and hints for your editor. Load it in block.lua with:\n\n  \
         ---@type rexkit\n  \
         local kit = require(\"{module}.rexkit\")\n\n\
         Then declare the block with kit.block in place of rex.block_type. How to use it:\n\
         https://github.com/ZBGC/rexkit/blob/main/docs/lua-kit.md"
    );
    Ok(())
}

/// Installs the runtime in the user's Rex, with the kit that all blocks share.
fn add_runtime() -> Result<()> {
    let config = rexkit_block::config_dir()?;
    let before = shared_version(&config);
    if install_runtime(&config)? {
        run(rex(), &["config", "reload"])?;
        restart_blocks(&config, before);
        println!("Installed the RexKit runtime {VERSION}. It starts when a block needs it.");
    } else {
        println!("The RexKit runtime is up to date.");
    }
    let kits = block_kits(&config);
    let (old, new): (Vec<_>, Vec<_>) = kits.iter().partition(|kit| kit.1 < FIRST_TO_SHARE);
    let names = |kits: &[&(String, u32)]| {
        let names: Vec<_> = kits.iter().map(|kit| kit.0.as_str()).collect();
        names.join(", ")
    };
    if !new.is_empty() {
        println!(
            "These blocks use its kit when it's later than theirs: {}",
            names(&new)
        );
    }
    if !old.is_empty() {
        println!(
            "These have an older kit that can't do that: {}\n\
             For your own, run in its directory: rexkit kit && rexkit install",
            names(&old)
        );
    }
    Ok(())
}

/// The first version of the library that looks for a later one to share.
const FIRST_TO_SHARE: u32 = 5;

/// The version of the library that the blocks in `config` share.
fn shared_version(config: &Path) -> Option<u32> {
    kit_version(&fs::read_to_string(config.join("rexkit").join(KIT_FILE)).ok()?)
}

/// The blocks in `config` that have the library, with the version of their own copy.
fn block_kits(config: &Path) -> Vec<(String, u32)> {
    let mut found: Vec<_> = fs::read_dir(config)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|entry| {
            let name = entry.file_name().into_string().ok()?;
            let kit = fs::read_to_string(entry.path().join(KIT_FILE)).ok()?;
            (name != "rexkit").then_some((name, kit_version(&kit)?))
        })
        .collect();
    found.sort();
    found
}

/// Restarts the blocks that share the library, if it was updated since it had the version `before`.
/// Rex only sees changes in a block's own directory.
fn restart_blocks(config: &Path, before: Option<u32>) {
    let now = shared_version(config);
    if now == before {
        return;
    }
    for (name, version) in block_kits(config) {
        if version >= FIRST_TO_SHARE && Some(version) < now {
            // One that has another name, or that isn't loaded, gets the update later.
            let name = serde_json::json!({ "name": name }).to_string();
            let _ = run(rex(), &["api", "call", "server.plugin_restart", &name]);
        }
    }
}

/// The version of the library in `source`, which is not the version of the packages.
fn kit_version(source: &str) -> Option<u32> {
    let (_, rest) = source.split_once("local kit = { version = ")?;
    rest.split_once(' ')?.0.parse().ok()
}

/// Puts the library that all blocks share in `config`, unless the same or a later one is there.
/// Returns whether it did.
fn share_kit(config: &Path) -> Result<bool> {
    let dir = config.join("rexkit");
    let file = dir.join(KIT_FILE);
    let found = fs::read_to_string(&file).ok();
    let newer = found.as_deref().and_then(kit_version) > kit_version(KIT);
    let changed = !newer && found.as_deref() != Some(KIT);
    if changed {
        fs::create_dir_all(&dir)?;
        fs::write(&file, KIT)?;
        fs::write(
            dir.join("init.lua"),
            "-- Made by `rexkit runtime`.\n\
             return { setup = function() require(\"rexkit.rexkit\").setup_runtime() end }\n",
        )?;
    }
    Ok(changed)
}

/// Puts the runtime in `config`, unless the same or a later one is there. Returns whether it did.
fn install_runtime(config: &Path) -> Result<bool> {
    let init = || fs::read_to_string(config.join("init.lua")).ok();
    let (changed, before) = (share_kit(config)?, init());
    rexkit_block::load_plugin(config, "rexkit")?;
    Ok(changed || init() != before)
}

/// Whether the block in `source` says that it needs the runtime.
fn needs_runtime(source: &str) -> bool {
    source.lines().any(|line| {
        let line: String = line.split_whitespace().collect();
        line.starts_with("requires_runtime=true")
    })
}

/// Whether the block in `source` has files or pictures, which need more than `rex.plugin`.
fn opens_files(source: &str) -> bool {
    source.lines().any(|line| {
        let line: String = line.split_whitespace().collect();
        ["opens={", "drops={", "drags=", "ui=", "settings={"]
            .iter()
            .any(|field| line.starts_with(field))
            || ([
                "kit.image(",
                "kit.play(",
                "kit.stream(",
                "kit.canvas(",
                "kit.show(",
            ]
            .iter()
            .any(|one| line.contains(one))
                && !line.starts_with("--"))
    })
}

/// The `init.lua` that loads the Lua block in `source` as `module`.
fn lua_init(source: &str, module: &str, kit: bool) -> String {
    // Only the configuration can start the kit's background work.
    let setup = if kit {
        format!("    require(\"{module}.rexkit\").setup()\n")
    } else {
        String::new()
    };
    let plugin = if kit && opens_files(source) {
        format!("require(\"{module}.rexkit\").plugin")
    } else {
        "rex.plugin".to_owned()
    };
    format!(
        "return {{\n  setup = function()\n    \
         {plugin}{{ name = \"{module}\", module = \"{module}.block\" }}\n{setup}  end,\n}}\n"
    )
}

/// Copies the Lua block in `file` to the configuration in `config`, and returns its flavor.
fn install_lua(file: &Path, name: &str, config: &Path) -> Result<String> {
    let source = fs::read_to_string(file)?;
    let flavor = lua_flavor(&source).ok_or("block.lua has no `name = \"...\"` for its block")?;
    let module = module(name);
    let target = config.join(&module);
    fs::create_dir_all(&target)?;
    let kit = fs::read(file.with_file_name(KIT_FILE)).ok();
    if kit.is_none() && source.contains(&format!("{module}.rexkit")) {
        return Err("block.lua needs rexkit.lua beside it. Add it with: rexkit kit".into());
    }
    fs::write(
        target.join("init.lua"),
        lua_init(&source, &module, kit.is_some()),
    )?;
    match kit {
        Some(kit) => {
            fs::write(target.join(KIT_FILE), kit)?;
            share_kit(config)?;
        }
        None => drop(fs::remove_file(target.join(KIT_FILE))),
    }
    fs::write(target.join("block.lua"), &source)?;
    rexkit_block::load_plugin(config, &module)?;
    if needs_runtime(&source) {
        install_runtime(config)?;
    }
    Ok(flavor.to_owned())
}

/// Finds the name of the first block type in Lua source.
fn lua_flavor(source: &str) -> Option<&str> {
    let start = |name| source.split_once(name);
    let (_, block) = start("rex.block_type").or_else(|| start("kit.block{"))?;
    block.lines().find_map(|line| {
        let value = line
            .trim_start_matches([' ', '\t', '{', '('])
            .strip_prefix("name")?;
        let value = value.trim_start().strip_prefix('=')?.trim_start();
        let quote = value.chars().next().filter(|c| matches!(c, '"' | '\''))?;
        value[1..].split(quote).next()
    })
}

/// Builds the block in this directory, installs it in `config`, and returns its flavor.
fn install_in(config: &Path, release: bool) -> Result<String> {
    if Path::new("block.lua").exists() {
        return install_lua(Path::new("block.lua"), &lua_name()?, config);
    }
    if !Path::new("Cargo.toml").exists() {
        return Err("there is no block here. Create one with: rexkit new NAME".into());
    }
    let binary = build(release, None)?;
    let config = config
        .to_str()
        .ok_or("the configuration's path isn't UTF-8")?;
    run(&binary, &["install", config])?;
    let spec: Value = serde_json::from_str(&run(&binary, &["spec"])?)?;
    let flavor = spec["flavor"].as_str().ok_or("the block has no flavor")?;
    Ok(flavor.to_owned())
}

/// The block in this directory, in a hidden Rex. Without a server if Rex can't read the block.
struct Trial {
    flavor: String,
    problems: Vec<Problem>,
    rex: Option<Sandbox>,
}

impl Trial {
    /// Tries the block in this directory.
    fn start() -> Result<Self> {
        Self::start_with(|dir| install_in(dir, false))
    }

    /// The same, where samples take the place of live data.
    fn start_test() -> Result<Self> {
        Self::start_as(|dir| install_in(dir, false), true)
    }

    /// Tries what `install` puts in a new configuration directory. It returns the flavor.
    fn start_with(install: impl FnOnce(&Path) -> Result<String>) -> Result<Self> {
        Self::start_as(install, false)
    }

    fn start_as(install: impl FnOnce(&Path) -> Result<String>, test: bool) -> Result<Self> {
        let dir = sandbox::new_dir()?;
        let result = install(&dir).and_then(|flavor| Self::start_in(&dir, flavor, test));
        if !matches!(result, Ok(Self { rex: Some(_), .. })) {
            let _ = fs::remove_dir_all(&dir);
        }
        result
    }

    fn start_in(dir: &Path, flavor: String, test: bool) -> Result<Self> {
        // A file that doesn't parse is only reported here, and not in the server's log.
        let output = Command::new(rex())
            .args(["config", "check", "--autostart=false"])
            .env("REX_CONFIG", dir.join("init.lua"))
            .output()
            .map_err(|err| format!("can't run rex: {err}"))?;
        let mut problems: Vec<Problem> = String::from_utf8_lossy(&output.stdout)
            .lines()
            .chain(String::from_utf8_lossy(&output.stderr).lines())
            .filter_map(|line| {
                line.strip_prefix("warning ")
                    .or_else(|| line.strip_prefix("error "))
            })
            .map(|line| Problem::new(true, line))
            .collect();
        let rex = if problems.is_empty() {
            let rex = Sandbox::start(dir.to_owned(), test)?;
            if !rex.wait_for_block(&flavor) {
                problems = check::problems(&rex.log());
                if problems.is_empty() {
                    let message = format!("Rex didn't load {flavor}, and didn't say why");
                    problems.push(Problem::new(true, message));
                }
            }
            Some(rex)
        } else {
            None
        };
        Ok(Self {
            flavor,
            problems,
            rex,
        })
    }

    /// Opens the block, unless something already went wrong.
    fn open(&self, options: Option<&Value>) -> Result<Option<sandbox::Block<'_>>> {
        match &self.rex {
            Some(rex) if self.problems.is_empty() => rex.open(&self.flavor, options).map(Some),
            _ => Ok(None),
        }
    }

    /// Everything that went wrong, given what the block showed last.
    fn finish(&self, screen: &str) -> Vec<Problem> {
        if !self.problems.is_empty() {
            return self.problems.clone();
        }
        let mut found = self
            .rex
            .as_ref()
            .map_or_else(Vec::new, |rex| check::problems(&rex.log()));
        // Blocks in Rust draw this themselves, so Rex doesn't log it.
        let worker = ["failed to start worker", "worker failed"];
        if let Some(at) = worker.iter().find_map(|text| screen.find(text)) {
            found.push(Problem::new(true, screen[at..].trim()));
        }
        found
    }
}

/// Prints `problems`, and fails if any is an error.
fn report(problems: &[Problem]) -> Result<()> {
    for problem in problems {
        eprintln!("{problem}");
    }
    if problems.iter().any(|problem| problem.error) {
        return Err("The block doesn't work yet.".into());
    }
    Ok(())
}

/// What is wrong with the block in this directory, in a hidden copy of Rex.
fn problems() -> Result<Vec<Problem>> {
    let trial = Trial::start()?;
    let screen = match trial.open(None)? {
        Some(block) => {
            block.settle()?;
            block.screen()?
        }
        None => String::new(),
    };
    Ok(trial.finish(&screen))
}

fn check_block() -> Result<()> {
    let trial = Trial::start()?;
    let clash = clash(&trial.flavor);
    check_trial(&trial, &Open::Plain, clash)
}

/// Checks a plugin that is set up in its own way, by the `init.lua` in `dir`.
fn check_plugin(dir: &Path, flavor: &str, open: &Open) -> Result<()> {
    if !dir.join("init.lua").exists() {
        return Err(format!("{} has no init.lua", dir.display()).into());
    }
    let trial = Trial::start_with(|new| {
        copy_dir(dir, new)?;
        Ok(flavor.to_owned())
    })?;
    check_trial(&trial, open, None)
}

/// How a check opens the block.
enum Open {
    /// Not at all: Rex only loads it.
    No,
    Plain,
    With(Value),
}

fn copy_dir(from: &Path, to: &Path) -> Result<()> {
    fs::create_dir_all(to)?;
    for entry in fs::read_dir(from)? {
        let (path, to) = {
            let entry = entry?;
            (entry.path(), to.join(entry.file_name()))
        };
        if entry_is_dir(&path)? {
            copy_dir(&path, &to)?;
        } else {
            fs::copy(path, to)?;
        }
    }
    Ok(())
}

/// Whether a path is a directory. A link to one isn't, so that a loop of links ends.
fn entry_is_dir(path: &Path) -> Result<bool> {
    Ok(fs::symlink_metadata(path)?.is_dir())
}

fn check_trial(trial: &Trial, open: &Open, clash: Option<Problem>) -> Result<()> {
    let opened = match open {
        Open::No => Ok(None),
        Open::Plain => trial.open(None),
        Open::With(options) => trial.open(Some(options)),
    };
    let screen = match opened {
        Ok(Some(block)) => {
            block.settle()?;
            block.screen()
        }
        Ok(None) => Ok(String::new()),
        Err(err) => Err(err),
    };
    let mut problems = trial.finish(screen.as_deref().unwrap_or(""));
    if let Err(err) = screen {
        problems.push(Problem::new(true, err.to_string()));
    }
    problems.extend(clash);
    report(&problems)?;
    let what = if matches!(open, Open::No) {
        "loads"
    } else {
        "loads and draws"
    };
    println!("{} {what} without errors.", trial.flavor);
    Ok(())
}

/// Looks for a plugin in the user's own Rex that this block couldn't be loaded with.
fn clash(flavor: &str) -> Option<Problem> {
    let mut sources = Vec::new();
    let entries = rexkit_block::config_dir().and_then(fs::read_dir);
    for entry in entries.into_iter().flatten().flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        if let Ok(source) = fs::read_to_string(entry.path().join("block.lua")) {
            sources.push((name, source));
        }
    }
    // This block may be installed too.
    sources.retain(|(_, source)| lua_flavor(source) != Some(flavor));
    check::clash(flavor, &sources).map(|(plugin, other)| {
        let message = format!(
            "{flavor} can't be loaded beside {other}, which the plugin {plugin} in your Rex \
             already offers a creator for"
        );
        Problem::new(true, message)
    })
}

fn try_block(steps: &[&str]) -> Result<()> {
    let (options, steps) = match steps {
        ["--options", options, steps @ ..] => (Some(serde_json::from_str(options)?), steps),
        _ => (None, steps),
    };
    let trial = Trial::start()?;
    let mut screen = String::new();
    if let Some(block) = trial.open(options.as_ref())? {
        for step in steps {
            if *step == "screen" {
                block.settle()?;
                println!("{}\n---", readable(&block.screen()?));
            } else {
                block.step(step)?;
            }
        }
        block.settle()?;
        screen = block.screen()?;
        println!("{}", readable(&screen));
        #[cfg(unix)]
        if picture::has_pictures(&screen) && !steps.iter().any(|step| step.starts_with("picture:"))
        {
            eprintln!("The block has pictures, which are left out above. To see them, add the step picture:block.png");
        }
    }
    report(&trial.finish(&screen))
}

/// A screen without the characters that stand for a picture.
fn readable(screen: &str) -> String {
    #[cfg(unix)]
    return picture::without_pictures(screen);
    #[cfg(windows)]
    return screen::without_pictures(screen);
    #[cfg(not(any(unix, windows)))]
    screen.to_owned()
}

/// Installs the block in this directory, makes the user's Rex load it, and returns its flavor.
fn load(release: bool) -> Result<String> {
    let config = rexkit_block::config_dir()?;
    let before = shared_version(&config);
    let flavor = install_in(&config, release)?;
    println!("Installed in {}", config.display());
    activate(&flavor)?;
    restart_blocks(&config, before);
    Ok(flavor)
}

/// Makes the user's Rex load a block that was just installed.
fn activate(flavor: &str) -> Result<()> {
    run(rex(), &["config", "reload"])?;
    // Rex starts plugins in the background.
    for _ in 0..50 {
        if run(rex(), &["block", "types", "--json"])?.contains(&format!("\"{flavor}\"")) {
            return Ok(());
        }
        thread::sleep(Duration::from_millis(100));
    }
    let prefix = flavor.rsplit_once('.').map_or("", |(prefix, _)| prefix);
    Err(format!(
        "Rex didn't load {flavor}. To see why, run: rexkit check\n\
         If another plugin has a block whose name starts with {prefix}, rename one of them."
    )
    .into())
}

fn install() -> Result<()> {
    let flavor = load(true)?;
    println!("Open it with: rex block new {flavor}");
    Ok(())
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod own_tests {
    use super::*;
    use serde_json::json;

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
    fn the_runtime_is_never_replaced_by_an_older_one() {
        let config = env::temp_dir().join(format!("rexkit-runtime-{}", std::process::id()));
        fs::create_dir_all(&config).unwrap();
        assert!(install_runtime(&config).unwrap());
        assert!(!install_runtime(&config).unwrap());
        let file = config.join("rexkit").join(KIT_FILE);
        fs::write(&file, "local kit = { version = 1 }").unwrap();
        assert!(install_runtime(&config).unwrap());
        fs::write(&file, "local kit = { version = 999 }").unwrap();
        assert!(!install_runtime(&config).unwrap());
        let init = fs::read_to_string(config.join("init.lua")).unwrap();
        assert_eq!(init.matches("require(\"rexkit\").setup()").count(), 1);
        fs::remove_dir_all(config).unwrap();
        assert!(needs_runtime("kit.block{\n  requires_runtime = true,\n}"));
        assert!(!needs_runtime("-- requires_runtime = true"));
        assert!(opens_files("kit.block{\n  opens = { \"text/csv\" },\n}"));
        assert!(!opens_files("-- opens = { \"text/csv\" }"));
    }

    /// Blocks get a later kit than they were written for, so these must stay.
    #[test]
    fn the_kit_has_all_it_ever_had() {
        for name in [
            "block",
            "setup",
            "setup_runtime",
            "plugin",
            "refresh",
            "write",
            "work",
            "image",
            "show_image",
            "open",
            "openers",
            "receivers",
            "send",
            "ask",
            "screen",
            "go_to",
            "reply",
            "play",
            "canvas",
            "background",
            "click",
            "sound",
            "show",
            "press",
            "mouse",
            "text",
            "colors",
            "settings",
            "hosts",
            "paste",
            "prompt",
            "say",
            "listen",
        ] {
            assert!(KIT.contains(&format!("\nfunction kit.{name}(")), "{name}");
        }
    }

    #[test]
    fn the_hints_have_everything_in_the_kit() {
        for line in KIT.lines().filter(|line| line.starts_with("function kit.")) {
            assert!(HINTS[0].1.contains(&format!("{line} end")), "{line}");
        }
    }

    #[test]
    fn executable_skips_libraries() {
        let messages = "{\"executable\":null}\n{\"executable\":\"/t/a\",\"target\":{\"name\":\"a\"}}\n{\"reason\":\"x\"}";
        assert_eq!(
            executables(messages),
            [("a".to_owned(), PathBuf::from("/t/a"))]
        );
    }

    #[test]
    fn finds_the_block_among_several_programs() {
        let built = |names: &[&str]| -> Vec<(String, PathBuf)> {
            let one = |name: &&str| ((*name).to_owned(), PathBuf::from(format!("/t/{name}")));
            names.iter().map(one).collect()
        };
        let package = json!({
            "name": "a", "default_run": null, "metadata": { "rexkit": { "programs": ["aw"] } },
        });
        // In either order.
        for names in [["a", "aw"], ["aw", "a"]] {
            let programs = choose(&built(&names), Some(&package)).unwrap();
            assert_eq!(programs.main, PathBuf::from("/t/a"));
            assert_eq!(programs.others, [PathBuf::from("/t/aw")]);
        }
        let other = json!({ "name": "x", "default_run": "aw", "metadata": null });
        let programs = choose(&built(&["a", "aw"]), Some(&other)).unwrap();
        assert_eq!(programs.main, PathBuf::from("/t/aw"));
        assert_eq!(programs.others, Vec::<PathBuf>::new());
        for wrong in [
            json!({ "name": "x" }),
            json!({ "name": "a", "metadata": { "rexkit": { "programs": ["a"] } } }),
            json!({ "name": "a", "metadata": { "rexkit": { "programs": ["none"] } } }),
        ] {
            assert!(
                choose(&built(&["a", "aw"]), Some(&wrong)).is_err(),
                "{wrong}"
            );
        }
        assert!(choose(&built(&["a", "aw"]), None).is_err());
    }
}
