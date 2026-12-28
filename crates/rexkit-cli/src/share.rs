//! `rexkit share`, `pack` and `add`: ready-built blocks as downloads of a GitHub release.
//!
//! `share` writes a workflow that runs `pack` on each system, and `add` installs what it made.

#![allow(clippy::redundant_pub_crate)] // `unreachable_pub` asks for `pub(crate)`.

use crate::{
    activate, build, check_block, install_lua, lua_name, restart_blocks, run, shared_version,
    valid_name, Result, KIT_FILE,
};
use rexkit_block::process::home_dir;
use serde_json::Value;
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
        names.push(name()?);
        compiled |= !Path::new("block.lua").exists();
    }

    let file = top.join(".github/workflows/release-blocks.yml");
    if fs::read_to_string(&file).is_ok_and(|old| !old.starts_with(MARK)) {
        return Err(format!("{} exists, and isn't from `rexkit share`", file.display()).into());
    }
    fs::create_dir_all(file.parent().unwrap_or(&top))?;
    fs::write(&file, workflow(&paths.join(" "), compiled))?;

    let remote = run("git", &["remote", "get-url", "origin"]).unwrap_or_default();
    let repo = github_repo(remote.trim()).unwrap_or_else(|| "OWNER/REPO".to_owned());
    println!(
        "\nWrote {}. Nothing has been sent anywhere. To release:\n\n  \
         git add .github && git commit -m \"Release blocks\" && git push\n  \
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
    fs::create_dir_all(out)?;
    let (archive, dir, file) = if Path::new("block.lua").exists() {
        let archive = format!("{}-any.tar.gz", name()?);
        (archive, PathBuf::from("."), "block.lua".to_owned())
    } else {
        let binary = build(true, target)?;
        let file = binary.file_name().unwrap_or_default().to_string_lossy();
        let stem = binary.file_stem().unwrap_or_default().to_string_lossy();
        let archive = format!("{stem}-{}.tar.gz", system(target));
        let dir = binary.parent().unwrap_or_else(|| Path::new("."));
        (archive, dir.to_owned(), file.into_owned())
    };
    // `tar` reads a Windows path such as C:\x as a host, so run it in the output directory.
    let dir = fs::canonicalize(dir)?;
    let mut files = vec![file.as_str()];
    if file == "block.lua" && dir.join(KIT_FILE).exists() {
        files.push(KIT_FILE);
    }
    for file in &files {
        fs::copy(dir.join(file), out.join(file))?;
    }
    tar(out, &[&["-czf", &archive], &files[..]].concat())?;
    for file in &files {
        fs::remove_file(out.join(file))?;
    }
    let sum = checksum(&out.join(&archive))?;
    fs::write(
        out.join(format!("{archive}.sha256")),
        format!("{sum}  {archive}\n"),
    )?;
    println!("Packed {}", out.join(archive).display());
    Ok(())
}

fn tar(dir: &Path, args: &[&str]) -> Result<()> {
    let output = Command::new("tar").args(args).current_dir(dir).output()?;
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
    // Only these files, whatever else is in the archive.
    tar(new, &["-xzf", &archive, file])?;
    let kit = file == "block.lua" && tar(new, &["-xzf", &archive, KIT_FILE]).is_ok();
    fs::create_dir_all(dir)?;
    let _ = fs::remove_file(dir.join(KIT_FILE));
    for file in [Some(file), kit.then_some(KIT_FILE)].into_iter().flatten() {
        if !fs::symlink_metadata(new.join(file))?.is_file() {
            return Err(format!("{file} in {archive} isn't a file").into());
        }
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
    activate(&flavor)?;
    restart_blocks(&config, before);
    Ok(flavor)
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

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
    fn the_workflow_has_no_placeholders_left() {
        for compiled in [true, false] {
            let text = workflow("chat usage", compiled);
            assert!(text.starts_with(MARK) && text.contains("for block in chat usage;"));
            assert!(!text.replace("${{", "").contains("{{"), "{text}");
        }
    }
}
