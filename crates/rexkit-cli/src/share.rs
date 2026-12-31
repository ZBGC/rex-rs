//! `rexkit share`, `pack` and `add`: ready-built blocks as downloads of a GitHub release.
//!
//! `share` writes a workflow that runs `pack` on each system, and `add` installs what it made.

#![allow(clippy::redundant_pub_crate)] // `unreachable_pub` asks for `pub(crate)`.

use crate::{
    activate, build, build_all, check_block, install_lua, lua_flavor, lua_init, lua_name, module,
    needs_runtime, restart_blocks, run, shared_version, valid_name, Result, KIT_FILE,
};
use rexkit_block::process::home_dir;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    env, fs,
    path::{Path, PathBuf},
    process::Command,
};

/// The first line of the workflow, which says that `share` may replace it.
const MARK: &str = "# Written by `rexkit share`. Run it again to update this file.";

/// Checks each block, and writes the workflow that builds and releases them.
pub(crate) fn share(dirs: &[&str]) -> Result<()> {
    let top = run("git", &["rev-parse", "--show-toplevel"])
        .map_err(|_| "this isn't a Git repository. Start one with: git init")?;
    let top = fs::canonicalize(top.trim())?;
    let start = env::current_dir()?;
    let dirs = if dirs.is_empty() { &["."][..] } else { dirs };
    let mut names = Vec::new();
    let mut recipes = Vec::new();
    let mut paths = Vec::new();
    let mut compiled = false;
    for dir in dirs {
        env::set_current_dir(start.join(dir)).map_err(|err| format!("{dir}: {err}"))?;
        check_block().map_err(|err| format!("{dir}: {err}"))?;
        let here = fs::canonicalize(".")?;
        let path = here.strip_prefix(&top)?.to_string_lossy().into_owned();
        // These go into a shell command of the workflow.
        let plain = |c: char| c.is_ascii_alphanumeric() || "/._-\\".contains(c);
        if path.starts_with('-') || !path.chars().all(plain) {
            return Err(format!("rename {path} to letters, digits, dots and dashes").into());
        }
        let path = path.replace('\\', "/");
        paths.push(if path.is_empty() { ".".into() } else { path });
        let name = name()?;
        recipes.push((name.clone(), recipe(&name)?));
        names.push(name);
        compiled |= !Path::new("block.lua").exists();
    }

    let file = top.join(".github/workflows/release-blocks.yml");
    if fs::read_to_string(&file).is_ok_and(|old| !old.starts_with(MARK)) {
        return Err(format!("{} exists, and isn't from `rexkit share`", file.display()).into());
    }
    fs::create_dir_all(file.parent().unwrap_or(&top))?;
    fs::write(&file, workflow(&paths.join(" "), compiled))?;
    fs::create_dir_all(top.join("recipes"))?;
    for (name, recipe) in recipes {
        let file = top.join("recipes").join(format!("{name}.json"));
        // Its notes are the author's to change.
        if !file.exists() {
            fs::write(&file, format!("{recipe:#}\n"))?;
        }
    }

    let remote = run("git", &["remote", "get-url", "origin"]).unwrap_or_default();
    let repo = github_repo(remote.trim()).unwrap_or_else(|| "OWNER/REPO".to_owned());
    println!(
        "\nWrote {}. Nothing has been sent anywhere. To release:\n\n  \
         git add .github recipes && git commit -m \"Release blocks\" && git push\n  \
         git tag v0.1.0 && git push origin v0.1.0\n\n\
         GitHub then builds the downloads. After that, others can install with:\n",
        file.display()
    );
    let own = repo.rsplit('/').next().unwrap_or_default().to_owned();
    for name in names {
        let end = if name == own {
            String::new()
        } else {
            format!("/{name}")
        };
        println!("  rexkit add {repo}{end}");
    }
    println!(
        "\nTo make `rexpkg install` work too, list the block in the plugin registry with its file \
         from {}:\n\n  https://github.com/bedirhangull/rex-plugin-registry",
        top.join("recipes").display()
    );
    Ok(())
}

fn workflow(dirs: &str, compiled: bool) -> String {
    let systems = if compiled {
        include_str!("release.systems.txt")
    } else {
        "          - { os: ubuntu-22.04, target: \"\" }\n"
    };
    include_str!("release.yml.txt")
        .replace("{{mark}}", MARK)
        .replace("{{systems}}", systems)
        .replace("{{dirs}}", dirs)
        .replace("{{version}}", crate::VERSION)
}

/// What tells rexpkg, a plugin manager for Rex, how to install the block in this directory from its
/// release. The plugin registry keeps these in `recipes`.
fn recipe(name: &str) -> Result<Value> {
    let mut recipe = json!({
        "$schema": "https://bedirhangull.github.io/rex-plugin-registry/recipe.schema.json",
        "release": { "checksums": "checksums.txt" },
    });
    let flavor;
    let mut notes = Vec::new();
    if let Ok(source) = fs::read_to_string("block.lua") {
        flavor = lua_flavor(&source)
            .ok_or("block.lua has no `name = \"...\"` for its block")?
            .to_owned();
        let module = module(name);
        let mut files = json!({});
        for file in ["init.lua", "block.lua", KIT_FILE] {
            if file != KIT_FILE || Path::new(KIT_FILE).exists() {
                files[file] = format!("lua/{module}/{file}").into();
            }
        }
        recipe["files"] = files;
        recipe["module"] = module.into();
        recipe["release"]["asset"] = format!("{name}-any.tar.gz").into();
        if needs_runtime(&source) {
            notes.push(format!(
                "It also needs the RexKit runtime. Get rexkit from {}, then run: rexkit runtime",
                env!("CARGO_PKG_REPOSITORY")
            ));
        }
    } else {
        let programs = build_all(false, None)?;
        let binary = programs.main;
        let spec: Value = serde_json::from_str(&run(&binary, &["spec"])?)?;
        flavor = spec["flavor"]
            .as_str()
            .ok_or("the block has no flavor")?
            .to_owned();
        let temp = env::temp_dir().join(format!("rexkit-recipe-{}", std::process::id()));
        let module = write_lua(&binary, &temp);
        let _ = fs::remove_dir_all(&temp);
        recipe["module"] = module?.into();
        let mut files = json!({ name: format!("bin/{name}"), "lua": "lua" });
        for other in stems(&programs.others) {
            files[&other] = format!("bin/{other}").into();
        }
        recipe["files"] = files;
        recipe["options"] = format!("{{ binary = \"{{bin}}/{name}\" }}").into();
        recipe["release"]["asset"] = format!("{name}-{{os}}-{{arch}}.tar.gz").into();
    }
    notes.insert(0, format!("Open it with: rex block new {flavor}"));
    recipe["notes"] = notes.into();
    Ok(recipe)
}

/// The names of programs, without `.exe`.
fn stems(programs: &[PathBuf]) -> Vec<String> {
    let stem = |path: &PathBuf| {
        path.file_stem()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned()
    };
    programs.iter().map(stem).collect()
}

/// Writes the Lua of a compiled block in `dir`, as `MODULE/init.lua` and `MODULE/block.lua`. Returns
/// the module.
fn write_lua(binary: &Path, dir: &Path) -> Result<String> {
    fs::create_dir_all(dir)?;
    run(
        binary,
        &["install", dir.to_str().ok_or("the path isn't UTF-8")?],
    )?;
    // The configuration that loads it, which isn't part of the block.
    fs::remove_file(dir.join("init.lua"))?;
    let module = fs::read_dir(dir)?.next().ok_or("the block has no Lua")??;
    Ok(module.file_name().to_string_lossy().into_owned())
}

/// The name of a compiled block's download for rexpkg, which isn't for Windows.
fn rexpkg_archive(name: &str, system: &str) -> Option<String> {
    let (os, arch) = system.split_once('-')?;
    let os = match os {
        "macos" => "darwin",
        "linux" => "linux",
        _ => return None,
    };
    let arch = match arch {
        "aarch64" => "arm64",
        "x86_64" => "amd64",
        other => other,
    };
    Some(format!("{name}-{os}-{arch}.tar.gz"))
}

/// Gets `OWNER/REPO` from the address of a Git remote.
fn github_repo(remote: &str) -> Option<String> {
    let rest = remote.split_once("github.com")?.1;
    let repo = rest.trim_start_matches([':', '/']).trim_end_matches('/');
    let repo = repo.strip_suffix(".git").unwrap_or(repo);
    (repo.split('/').count() == 2).then(|| repo.to_owned())
}

/// The block's name in downloads: its program, or its directory if it's in Lua.
fn name() -> Result<String> {
    if Path::new("block.lua").exists() {
        return lua_name();
    }
    let binary = build(false, None)?;
    let name = binary.file_stem().unwrap_or_default().to_string_lossy();
    let name = name.into_owned();
    if !valid_name(&name) {
        return Err(format!("rename {name} to lowercase letters, digits and dashes").into());
    }
    Ok(name)
}

/// This system in the names of downloads, such as `macos-aarch64`.
fn system(target: Option<&str>) -> String {
    let Some(target) = target else {
        return format!("{}-{}", env::consts::OS, env::consts::ARCH);
    };
    let arch = target.split('-').next().unwrap_or_default();
    let os = match target {
        target if target.contains("apple") => "macos",
        target if target.contains("windows") => "windows",
        _ => "linux",
    };
    format!("{os}-{arch}")
}

/// Builds the block in this directory, and puts its download and checksum in `out`.
pub(crate) fn pack(target: Option<&str>, out: &Path) -> Result<()> {
    // `tar` reads a Windows path such as C:\x as a host, so run it where the files are.
    let temp = env::temp_dir().join(format!("rexkit-pack-{}", std::process::id()));
    fs::create_dir_all(&temp)?;
    let result = pack_in(&temp, target, out);
    let _ = fs::remove_dir_all(temp);
    result
}

fn pack_in(temp: &Path, target: Option<&str>, out: &Path) -> Result<()> {
    let (archive, files, copy) = if Path::new("block.lua").exists() {
        let name = name()?;
        let kit = Path::new(KIT_FILE).exists();
        let mut files = vec!["block.lua".to_owned()];
        if kit {
            files.push(KIT_FILE.to_owned());
        }
        for file in &files {
            fs::copy(file, temp.join(file))?;
        }
        // `rexkit add` writes its own. This one is for rexpkg.
        let source = fs::read_to_string("block.lua")?;
        fs::write(
            temp.join("init.lua"),
            lua_init(&source, &module(&name), kit),
        )?;
        files.push("init.lua".to_owned());
        (format!("{name}-any.tar.gz"), files, None)
    } else {
        let programs = build_all(true, target)?;
        let binary = programs.main;
        let stem = binary.file_stem().unwrap_or_default().to_string_lossy();
        let mut files = Vec::new();
        for program in std::iter::once(&binary).chain(&programs.others) {
            let file = program.file_name().unwrap_or_default().to_string_lossy();
            fs::copy(program, temp.join(&*file))?;
            files.push(file.into_owned());
        }
        if !programs.others.is_empty() {
            let names = stems(&programs.others);
            fs::write(
                temp.join(CONTENTS),
                json!({ "programs": names }).to_string(),
            )?;
            files.push(CONTENTS.to_owned());
        }
        let system = system(target);
        let copy = rexpkg_archive(&stem, &system);
        if copy.is_some() {
            // The program for another system may not run here, but its Lua is the same.
            let lua = temp.join("lua");
            if write_lua(&binary, &lua).is_err() {
                let _ = fs::remove_dir_all(&lua);
                write_lua(&build(false, None)?, &lua)?;
            }
            files.push("lua".to_owned());
        }
        (format!("{stem}-{system}.tar.gz"), files, copy)
    };
    let mut args = vec!["-czf", &archive];
    args.extend(files.iter().map(String::as_str));
    tar(temp, &args)?;
    fs::create_dir_all(out)?;
    let packed = out.join(&archive);
    fs::copy(temp.join(&archive), &packed)?;
    let sum = checksum(&packed)?;
    let mut sums = vec![format!("{sum}  {archive}\n")];
    if let Some(copy) = copy {
        fs::copy(&packed, out.join(&copy))?;
        sums.push(format!("{sum}  {copy}\n"));
    }
    fs::write(out.join(format!("{archive}.sha256")), sums.concat())?;
    println!("Packed {}", packed.display());
    Ok(())
}

fn tar(dir: &Path, args: &[&str]) -> Result<()> {
    let output = Command::new("tar")
        .args(args)
        .current_dir(dir)
        // Or macOS adds hidden files such as `._block.lua`, which Rex then tries to load.
        .env("COPYFILE_DISABLE", "1")
        .output()?;
    if !output.status.success() {
        let error = String::from_utf8_lossy(&output.stderr);
        return Err(format!("tar failed: {}", error.trim()).into());
    }
    Ok(())
}

fn checksum(file: &Path) -> Result<String> {
    use std::fmt::Write as _;
    let digest = Sha256::digest(fs::read(file)?);
    Ok(digest.iter().fold(String::new(), |mut text, byte| {
        let _ = write!(text, "{byte:02x}");
        text
    }))
}

/// The file in a download that names the other programs of a block.
const CONTENTS: &str = "rexkit.json";

/// Where a block's downloads are, and its name.
#[derive(Debug, PartialEq, Eq)]
enum Source {
    /// The latest release of a GitHub repository.
    GitHub(String),
    /// What `pack` made on this computer.
    Directory(PathBuf),
}

/// Reads `OWNER/REPO`, `OWNER/REPO/NAME`, or `DIRECTORY NAME`.
fn source(from: &str, name: Option<&str>) -> Result<(Source, String)> {
    let part = |text: &str| {
        !text.is_empty()
            && !text.starts_with(['.', '-'])
            && text
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || "._-".contains(c))
    };
    let (source, name) = if let Some(name) = name {
        (Source::Directory(from.into()), name)
    } else {
        let parts: Vec<&str> = from.split('/').collect();
        let (owner, repo, name) = match parts[..] {
            [owner, repo] => (owner, repo, repo),
            [owner, repo, name] => (owner, repo, name),
            _ => return Err("give a GitHub repository, such as: rexkit add OWNER/REPO".into()),
        };
        if !part(owner) || !part(repo) {
            return Err(format!("{from} isn't a GitHub repository").into());
        }
        (Source::GitHub(format!("{owner}/{repo}")), name)
    };
    if !valid_name(name) {
        return Err(format!(
            "{name} isn't a block's name. If the repository has several, use OWNER/REPO/NAME"
        )
        .into());
    }
    Ok((source, name.to_owned()))
}

/// Gets a file into `dir`, or returns false if there is no such download.
fn fetch(source: &Source, file: &str, dir: &Path) -> Result<bool> {
    let to = dir.join(file);
    let repo = match source {
        Source::Directory(from) => {
            let from = from.join(file);
            return Ok(from.exists() && fs::copy(from, to).is_ok());
        }
        Source::GitHub(repo) => repo,
    };
    let url = format!("https://github.com/{repo}/releases/latest/download/{file}");
    let output = Command::new("curl")
        .args(["-sSL", "--proto", "=https", "--proto-redir", "=https"])
        .args(["--max-time", "300", "-w", "%{http_code}", "-o"])
        .arg(to)
        .arg(url)
        .output()
        .map_err(|err| format!("can't run curl: {err}"))?;
    if !output.status.success() {
        let error = String::from_utf8_lossy(&output.stderr);
        return Err(format!("the download failed: {}", error.trim()).into());
    }
    match String::from_utf8_lossy(&output.stdout).trim() {
        "200" => Ok(true),
        "404" => Ok(false),
        code => Err(format!("the download failed: GitHub answered {code}").into()),
    }
}

/// Installs a ready-built block, and makes the user's Rex load it.
pub(crate) fn add(from: &str, name: Option<&str>) -> Result<()> {
    let (source, name) = source(from, name)?;
    let base = if cfg!(windows) {
        env::var_os("LOCALAPPDATA").map(PathBuf::from)
    } else {
        let data = env::var_os("XDG_DATA_HOME").filter(|dir| !dir.is_empty());
        data.map(PathBuf::from)
            .or_else(|| home_dir().map(|home| home.join(".local/share")))
    };
    let blocks = base.ok_or("can't find the home directory")?;
    let dir = blocks.join("rexkit").join("blocks").join(&name);
    let new = dir.with_extension(format!("new-{}", std::process::id()));
    fs::create_dir_all(&new)?;
    let result = add_in(&source, &name, &dir, &new);
    let _ = fs::remove_dir_all(new);
    let flavor = result?;
    println!("Open it with: rex block new {flavor}");
    Ok(())
}

fn add_in(source: &Source, name: &str, dir: &Path, new: &Path) -> Result<String> {
    let program = format!("{name}{}", env::consts::EXE_SUFFIX);
    let choices = [
        (format!("{name}-{}.tar.gz", system(None)), program.as_str()),
        (format!("{name}-any.tar.gz"), "block.lua"),
    ];
    let mut found = None;
    for (archive, file) in choices {
        if fetch(source, &archive, new)? {
            found = Some((archive, file));
            break;
        }
    }
    let Some((archive, file)) = found else {
        return Err(format!(
            "{name} has no download for {}. Its author can make one with: rexkit share",
            system(None)
        )
        .into());
    };
    let sums = format!("{archive}.sha256");
    if !fetch(source, &sums, new)? {
        return Err(format!("{archive} has no checksum, so it wasn't installed").into());
    }
    let expected = fs::read_to_string(new.join(sums))?;
    if expected.split_whitespace().next() != Some(&checksum(&new.join(&archive))?) {
        return Err(format!("{archive} doesn't match its checksum, so it wasn't installed").into());
    }
    let files = unpack(new, &archive, name, file)?;
    fs::create_dir_all(dir)?;
    let _ = fs::remove_file(dir.join(KIT_FILE));
    for file in &files {
        fs::rename(new.join(file), dir.join(file))?;
    }

    let config = rexkit_block::config_dir()?;
    fs::create_dir_all(&config)?;
    let before = shared_version(&config);
    let flavor = if file == "block.lua" {
        install_lua(&dir.join(file), name, &config)?
    } else {
        let config = config.to_str().ok_or("the path isn't UTF-8")?;
        run(dir.join(file), &["install", config])?;
        let spec: Value = serde_json::from_str(&run(dir.join(file), &["spec"])?)?;
        let flavor = spec["flavor"].as_str().ok_or("the block has no flavor")?;
        flavor.to_owned()
    };
    println!("Installed {name} in {}", config.display());
    if file != "block.lua" && files.len() > 1 {
        println!("It has other programs too: {}", files[1..].join(", "));
    }
    activate(&flavor)?;
    restart_blocks(&config, before);
    Ok(flavor)
}

/// Takes the block `file` out of an archive in `dir`, with the files that belong to it, and nothing
/// else that may be in there. Returns their names.
fn unpack(dir: &Path, archive: &str, name: &str, file: &str) -> Result<Vec<String>> {
    let take = |file: &str| -> Result<()> {
        tar(dir, &["-xzf", archive, file])?;
        // Not a link to somewhere else.
        if !fs::symlink_metadata(dir.join(file))?.is_file() {
            return Err(format!("{file} in {archive} isn't a file").into());
        }
        Ok(())
    };
    take(file)?;
    let mut files = vec![file.to_owned()];
    let has = |file: &str| -> Result<bool> {
        let listed = Command::new("tar")
            .args(["-tzf", archive])
            .current_dir(dir)
            .output()?;
        let listed = String::from_utf8_lossy(&listed.stdout);
        Ok(listed.lines().any(|line| line == file))
    };
    if file == "block.lua" {
        if has(KIT_FILE)? {
            take(KIT_FILE)?;
            files.push(KIT_FILE.to_owned());
        }
    } else if has(CONTENTS)? {
        take(CONTENTS)?;
        let contents: Value = serde_json::from_str(&fs::read_to_string(dir.join(CONTENTS))?)?;
        for other in contents["programs"].as_array().into_iter().flatten() {
            let other = other.as_str().unwrap_or_default();
            // A name can't be a path, or take the place of the block.
            if !valid_name(other) || other == name {
                return Err(format!("{archive} has a program with a bad name: {other:?}").into());
            }
            let program = format!("{other}{}", env::consts::EXE_SUFFIX);
            take(&program)?;
            files.push(program);
        }
    }
    Ok(files)
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn unpacks_only_what_belongs_to_the_block() {
        let exe = |name: &str| format!("{name}{}", env::consts::EXE_SUFFIX);
        let temp = env::temp_dir().join(format!("rexkit-unpack-{}", std::process::id()));
        let try_one = |programs: Value| {
            let _ = fs::remove_dir_all(&temp);
            let (from, to) = (temp.join("from"), temp.join("to"));
            fs::create_dir_all(&from).unwrap();
            fs::create_dir_all(&to).unwrap();
            for file in [exe("one"), exe("onew"), "extra.txt".to_owned()] {
                fs::write(from.join(file), "x").unwrap();
            }
            fs::write(
                from.join(CONTENTS),
                json!({ "programs": programs }).to_string(),
            )
            .unwrap();
            let files = [exe("one"), exe("onew"), "extra.txt".into(), CONTENTS.into()];
            let mut args = vec!["-czf", "one.tar.gz"];
            args.extend(files.iter().map(String::as_str));
            tar(&from, &args).unwrap();
            fs::copy(from.join("one.tar.gz"), to.join("one.tar.gz")).unwrap();
            let files = unpack(&to, "one.tar.gz", "one", &exe("one"));
            assert!(!to.join("extra.txt").exists());
            files
        };
        assert_eq!(try_one(json!(["onew"])).unwrap(), [exe("one"), exe("onew")]);
        assert_eq!(try_one(json!([])).unwrap(), [exe("one")]);
        for bad in [
            "../onew",
            "/tmp/onew",
            "one",
            "-x",
            "",
            "missing",
            "extra.txt",
        ] {
            assert!(try_one(json!([bad])).is_err(), "{bad}");
        }
        fs::remove_dir_all(temp).unwrap();
    }

    #[test]
    fn reads_what_to_add() {
        let github = |repo: &str, name: &str| (Source::GitHub(repo.into()), name.to_owned());
        assert_eq!(source("a/b", None).unwrap(), github("a/b", "b"));
        assert_eq!(source("a/B.c/d", None).unwrap(), github("a/B.c", "d"));
        for bad in ["a", "a/b/c/d", "../x", "a/../b", "a/b?x", "a/B", "-a/b"] {
            assert!(source(bad, None).is_err(), "{bad}");
        }
        let (from, _) = source("./dist", Some("b")).unwrap();
        assert_eq!(from, Source::Directory("./dist".into()));
    }

    #[test]
    fn finds_the_repository_and_system() {
        for remote in [
            "https://github.com/a/b.git",
            "git@github.com:a/b.git",
            "https://github.com/a/b/",
        ] {
            assert_eq!(github_repo(remote).as_deref(), Some("a/b"));
        }
        assert_eq!(github_repo("https://example.com/a/b"), None);
        assert_eq!(system(Some("x86_64-apple-darwin")), "macos-x86_64");
        assert_eq!(system(Some("aarch64-pc-windows-msvc")), "windows-aarch64");
    }

    #[test]
    fn names_downloads_as_rexpkg_does() {
        let name = |system| rexpkg_archive("a", system);
        assert_eq!(
            name("macos-aarch64").as_deref(),
            Some("a-darwin-arm64.tar.gz")
        );
        assert_eq!(
            name("linux-x86_64").as_deref(),
            Some("a-linux-amd64.tar.gz")
        );
        assert_eq!(name("windows-x86_64"), None);
    }

    #[test]
    fn the_workflow_has_no_placeholders_left() {
        for compiled in [true, false] {
            let text = workflow("chat usage", compiled);
            assert!(text.starts_with(MARK) && text.contains("for block in chat usage;"));
            assert!(!text.replace("${{", "").contains("{{"), "{text}");
        }
    }
}
