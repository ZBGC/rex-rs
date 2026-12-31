//! `rexkit colors`: one set of colors for all blocks that use the kit's parts.

#![allow(clippy::redundant_pub_crate)] // `unreachable_pub` asks for `pub(crate)`.

use crate::{block_kits, rex, run, Result};
use serde_json::{Map, Value};
use std::fs;

/// The first version of the library that has colors.
const FIRST: u32 = 9;
const NAMES: [&str; 12] = [
    "accent",
    "ink",
    "soft",
    "panel",
    "shade",
    "on_accent",
    "blue",
    "green",
    "amber",
    "violet",
    "red",
    "danger",
];

/// Changes `colors` as `word` says.
fn change(colors: &mut Map<String, Value>, word: &str) -> Result<()> {
    match word.split_once('=') {
        None if word == "reset" => colors.clear(),
        None if word == "light" || word == "dark" => {
            colors.insert("base".into(), word.into());
        }
        Some((name, color)) if NAMES.contains(&name) => {
            let digits = color.strip_prefix('#').unwrap_or(color);
            if digits.len() != 6 || !digits.chars().all(|c| c.is_ascii_hexdigit()) {
                return Err(format!("write a color as {name}=#ff6f5e, not {word}").into());
            }
            colors.insert(name.into(), format!("#{}", digits.to_lowercase()).into());
        }
        _ => {
            return Err(format!(
                "usage: rexkit colors [dark | light | reset] [NAME=#RRGGBB...]\nNames: {}",
                NAMES.join(", ")
            )
            .into())
        }
    }
    Ok(())
}

pub(crate) fn colors(words: &[&str]) -> Result<()> {
    let config = rexkit_block::config_dir()?;
    let file = config.join("rexkit").join("colors.json");
    let mut colors: Map<String, Value> = fs::read_to_string(&file)
        .ok()
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default();
    for word in words {
        change(&mut colors, word)?;
    }
    if colors.is_empty() {
        println!("Blocks have RexKit's own colors, for a dark background.");
    }
    for (name, color) in &colors {
        println!("{name}: {}", color.as_str().unwrap_or_default());
    }
    if words.is_empty() {
        return Ok(());
    }
    fs::create_dir_all(config.join("rexkit"))?;
    if colors.is_empty() {
        let _ = fs::remove_file(file);
    } else {
        fs::write(file, serde_json::to_string_pretty(&colors)?)?;
    }
    // A block reads them when it starts. One that isn't loaded gets them later.
    for (name, _) in block_kits(&config).iter().filter(|kit| kit.1 >= FIRST) {
        let name = serde_json::json!({ "name": name }).to_string();
        let _ = run(rex(), &["api", "call", "server.plugin_restart", &name]);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn takes_only_colors_that_the_kit_has() {
        let mut colors = Map::new();
        for word in ["light", "accent=FF6F5E", "ink=#000000"] {
            assert!(change(&mut colors, word).is_ok(), "{word}");
        }
        assert_eq!(
            Value::Object(colors.clone()),
            serde_json::json!({ "base": "light", "accent": "#ff6f5e", "ink": "#000000" })
        );
        for word in ["pink", "accent=red", "card=#ffffff", "accent=#ééé"] {
            assert!(change(&mut colors, word).is_err(), "{word}");
        }
        assert!(change(&mut colors, "reset").is_ok() && colors.is_empty());
    }
}
