//! Command line shared by block binaries: serve Rex, or install the block's plugin.

use crate::{
    generate_block_lua_with, generate_init_lua, BlockLuaOptions, BlockRuntime, BlockRuntimeError,
    BlockSpec, RexBlock,
};
use std::{
    env, fs, io,
    path::{Path, PathBuf},
};

/// Runs a block binary's command line.
///
/// - No arguments: handles one event for Rex over stdio. The plugin's Lua does this.
/// - `install [DIR]`: installs the plugin in `DIR`, or in [`config_dir`].
/// - `spec`: prints the block's [`BlockSpec`] as JSON.
///
/// Arguments in [`BlockSpec::daemon_args`] also select the first mode.
pub fn run<B: RexBlock>(block: B, options: &BlockLuaOptions) -> Result<(), BlockRuntimeError> {
    let spec = block.spec();
    let args: Vec<String> = env::args().skip(1).collect();
    let words: Vec<&str> = args.iter().map(String::as_str).collect();
    if words.is_empty() || args == spec.daemon_args {
        return BlockRuntime::new(block).run_stdio();
    }
    match words[..] {
        ["spec"] => println!("{}", serde_json::to_string(&spec)?),
        ["install"] => report(&install(&spec, options, &config_dir()?)?),
        ["install", dir] => report(&install(&spec, options, Path::new(dir))?),
        _ => {
            let usage = format!("usage: {} [install [DIR] | spec]", spec.binary_name);
            return Err(io::Error::new(io::ErrorKind::InvalidInput, usage).into());
        }
    }
    Ok(())
}

fn report(dir: &Path) {
    println!("Installed in {}", dir.display());
}

/// The directory of Rex's configuration file: that of `REX_CONFIG` when set, else `rex` in the
/// user's configuration directory.
pub fn config_dir() -> io::Result<PathBuf> {
    let var = |name| {
        env::var_os(name)
            .filter(|v| !v.is_empty())
            .map(PathBuf::from)
    };
    if let Some(dir) = var("REX_CONFIG").and_then(|file| file.parent().map(Path::to_owned)) {
        return Ok(dir);
    }
    let base = if cfg!(windows) {
        var("APPDATA")
    } else {
        var("XDG_CONFIG_HOME").or_else(|| var("HOME").map(|home| home.join(".config")))
    };
    base.map(|dir| dir.join("rex")).ok_or_else(|| {
        io::Error::new(
            io::ErrorKind::NotFound,
            "can't find the configuration directory",
        )
    })
}

/// Writes the block's plugin below `config_dir`, with the running binary as its worker, and
/// loads it from `init.lua` unless that file already mentions it. Returns the plugin's directory.
pub fn install(
    spec: &BlockSpec,
    options: &BlockLuaOptions,
    config_dir: &Path,
) -> io::Result<PathBuf> {
    let mut spec = spec.clone();
    spec.binary_name = env::current_exe()?.display().to_string();

    let dir = config_dir.join(&spec.plugin_name);
    fs::create_dir_all(&dir)?;
    fs::write(dir.join("init.lua"), generate_init_lua(&spec))?;
    fs::write(
        dir.join("block.lua"),
        generate_block_lua_with(&spec, options),
    )?;

    load_plugin(config_dir, &spec.plugin_name)?;
    Ok(dir)
}

/// Makes `init.lua` in `config_dir` load the Lua module `plugin`, unless it already mentions it.
pub fn load_plugin(config_dir: &Path, plugin: &str) -> io::Result<()> {
    let init = config_dir.join("init.lua");
    let config = match fs::read_to_string(&init) {
        Err(err) if err.kind() == io::ErrorKind::NotFound => String::new(),
        config => config?,
    };
    if let Some(config) = with_plugin(&config, plugin) {
        fs::write(init, config)?;
    }
    Ok(())
}

/// Adds the line that loads `plugin` to `config`, or returns `None` if it's already there.
fn with_plugin(config: &str, plugin: &str) -> Option<String> {
    let require = format!("require(\"{plugin}\")");
    if config.contains(&require) {
        return None;
    }
    let newline = if config.is_empty() || config.ends_with('\n') {
        ""
    } else {
        "\n"
    };
    Some(format!("{config}{newline}{require}.setup()\n"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plugin_is_loaded_once_and_existing_config_is_kept() {
        let first = with_plugin("rex.bind(\"a\", \"b\")", "rex_pet").expect("changed");
        assert_eq!(
            first,
            "rex.bind(\"a\", \"b\")\nrequire(\"rex_pet\").setup()\n"
        );
        assert_eq!(with_plugin(&first, "rex_pet"), None);
        assert_eq!(
            with_plugin("require(\"rex_pet\").setup{ binary = \"x\" }", "rex_pet"),
            None
        );
    }
}
