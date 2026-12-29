//! `rexkit sound`: hear a sound of the kit, and turn the sounds of all blocks on or off.

#![allow(clippy::redundant_pub_crate)] // `unreachable_pub` asks for `pub(crate)`.

use crate::{rex, run, Result, KIT};
use std::{
    fs,
    io::ErrorKind,
    path::{Path, PathBuf},
};

/// Tells the kit to stay silent. It's in the directory that all blocks share.
const QUIET: &str = "quiet";

/// Where macOS looks for Rex Speaker, and where the Rex app has it. Rex's own command can miss it.
const DRIVER: &str = "/Library/Audio/Plug-Ins/HAL/Rex Microphone.driver";
const DRIVER_IN_APP: &str =
    "/Applications/Rex.app/Contents/Helpers/Rex Server.rex/Contents/Resources/Rex Microphone.driver";

/// Plays through the kit itself, so it goes where a block's sound would.
const PLAY: &str = r#"
local file = assert(io.open(PATH, "rb"))
local text = file:read("*a")
file:close()
local kit = assert(loadstring(text, "@" .. PATH))("rexkit.rexkit", { root = ROOT, version = 0 })
local where, why = kit.sound({}, SOUND)
print(where or "silent: " .. tostring(why))
"#;

pub(crate) fn sound(words: &[&str]) -> Result<()> {
    let shared = rexkit_block::config_dir()?.join("rexkit");
    match *words {
        ["off"] => {
            fs::create_dir_all(&shared)?;
            fs::write(shared.join(QUIET), "Made by `rexkit sound off`.\n")?;
            println!("Blocks made with RexKit are silent now. To undo this: rexkit sound on");
            Ok(())
        }
        ["on"] => {
            match fs::remove_file(shared.join(QUIET)) {
                Err(err) if err.kind() != ErrorKind::NotFound => return Err(err.into()),
                _ => println!("Blocks can make sounds."),
            }
            Ok(())
        }
        [] => play("done"),
        [what] => play(what),
        _ => Err("use: rexkit sound [on | off | done | error | message | attention | FILE]".into()),
    }
}

fn play(what: &str) -> Result<()> {
    let config = rexkit_block::config_dir()?;
    // A file can be given from here, but the kit wants its whole path.
    let what = fs::canonicalize(what)
        .ok()
        .filter(|path| path.is_file())
        .map_or_else(|| what.to_owned(), |path| path.display().to_string());
    let temp = TempFile::new(KIT)?;
    let script = format!(
        "local PATH, ROOT, SOUND = {}, {}, {}\n{PLAY}",
        quote(&temp.0.display().to_string()),
        quote(&config.display().to_string()),
        quote(&what),
    );
    let said = run(rex(), &["do", "--autostart=false", "-e", &script])?;
    match said.trim() {
        "phone" => println!("Playing on the phone that listens through Rex."),
        "computer" => println!("Playing on this computer.{}", phone_steps()),
        silent => return Err(silent.to_owned().into()),
    }
    Ok(())
}

/// What is missing for sound on a phone.
fn phone_steps() -> String {
    let listen = "In Rex on the phone, turn on Settings > Developer > Speaker, and keep Rex open.";
    if !cfg!(target_os = "macos") {
        return format!("\n\nTo hear it on a phone: {listen}");
    }
    if Path::new(DRIVER).exists() {
        return format!("\n\nTo hear it on your phone: {listen}");
    }
    let from = if Path::new(DRIVER_IN_APP).exists() {
        format!(" --from \"{DRIVER_IN_APP}\"")
    } else {
        String::new()
    };
    format!(
        "\n\nTo hear it on your phone:\n  \
         1. Install Rex's audio driver on this Mac: sudo rex microphone install{from}\n  \
         2. {listen}"
    )
}

/// Text as a Lua string.
fn quote(text: &str) -> String {
    let bytes: Vec<_> = text.bytes().map(|byte| format!("\\{byte:03}")).collect();
    format!("\"{}\"", bytes.concat())
}

struct TempFile(PathBuf);

impl TempFile {
    fn new(text: &str) -> Result<Self> {
        let dir = std::env::temp_dir().join(format!("rexkit-sound-{}", std::process::id()));
        // It fails if somebody else made it first.
        fs::create_dir(&dir)?;
        let file = Self(dir.join("rexkit.lua"));
        fs::write(&file.0, text)?;
        Ok(file)
    }
}

impl Drop for TempFile {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
        let _ = self.0.parent().map(fs::remove_dir);
    }
}

#[cfg(test)]
mod tests {
    use super::quote;

    #[test]
    fn quotes_any_text() {
        assert_eq!(quote("a\"\n1"), r#""\097\034\010\049""#);
    }
}
