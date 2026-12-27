//! An animated cat for a Rex pane. Click it or press space to pet it.
//!
//! ```bash
//! cargo run -p rex-block --example pet -- install ~/.config/rex
//! echo 'require("rex_pet").setup()' >> ~/.config/rex/init.lua
//! rex config reload
//! rex block new dev.rexrs.pet
//! ```

use rex_block::{
    generate_block_lua_with, generate_init_lua, BlockLuaOptions, BlockMethodSpec, BlockRuntime,
    BlockSpec, Frame, MouseEvent, MouseKind, RexBlock, Span, Style,
};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{collections::BTreeMap, env, error::Error, fs, path::Path, time::Duration};

const LINES: [&str; 4] = [
    "purrrr",
    "mrrp?",
    "did the tests pass?",
    "five more minutes",
];

/// Everything here is saved after each event, because each event runs in a new process.
#[derive(Default, Serialize, Deserialize)]
struct Pet {
    ticks: u64,
    happy_until: u64,
    pets: usize,
}

impl Pet {
    const fn pet(&mut self) {
        self.pets += 1;
        self.happy_until = self.ticks + 6;
    }
}

impl RexBlock for Pet {
    fn spec(&self) -> BlockSpec {
        BlockSpec {
            flavor: "dev.rexrs.pet".to_owned(),
            plugin_name: "rex_pet".to_owned(),
            action_name: "rex_pet_open".to_owned(),
            title: "Rex Pet".to_owned(),
            category: "Fun".to_owned(),
            keywords: "pet cat".to_owned(),
            description: "A cat that lives in a pane.".to_owned(),
            binary_name: "pet".to_owned(),
            daemon_args: Vec::new(),
            methods: vec![BlockMethodSpec {
                name: "pet".to_owned(),
                description: "Pet the cat.".to_owned(),
                args: BTreeMap::new(),
                keys: Some("space".to_owned()),
            }],
        }
    }

    fn on_init(&mut self, state: Option<Value>) {
        *self = state
            .and_then(|s| serde_json::from_value(s).ok())
            .unwrap_or_default();
    }

    fn render(&self, frame: &mut Frame) {
        let happy = self.ticks < self.happy_until;
        let eye = match (happy, self.ticks % 9) {
            (true, _) => '^',
            (false, 8) => '-',
            (false, _) => '°',
        };
        let tail = if self.ticks % 4 < 2 { "~~" } else { "__" };
        let fur = Style::plain().fg("#e0a070").bold();
        let rows = [
            r" /\_/\".to_owned(),
            format!(" ={eye}ω{eye}="),
            r" /   \".to_owned(),
            format!("(\")_(\"){tail}"),
        ];
        for (y, row) in (3..).zip(rows) {
            frame.print(4, y, vec![Span::styled(row, fur.clone())]);
        }
        if happy {
            let heart = Style::plain().fg("#ff6b8b").bold();
            frame.print(6, 2, vec![Span::styled("♥ ♥", heart)]);
            let line = LINES[self.pets.saturating_sub(1) % LINES.len()];
            frame.print_text(14, 4, format!("< {line}"));
        }
        let count = Span::styled(format!("pets: {}", self.pets), Style::plain().dim());
        frame.print(4, 8, vec![count]);
    }

    fn on_mouse(&mut self, event: MouseEvent) {
        if event.kind == MouseKind::Down {
            self.pet();
        }
    }

    fn on_tick(&mut self, _elapsed_ms: u64) {
        self.ticks += 1;
    }

    fn on_method(&mut self, name: &str, _args: Value) -> Result<Value, String> {
        match name {
            "pet" => {
                self.pet();
                Ok(json!({ "pets": self.pets }))
            }
            _ => Err(format!("unknown method: {name}")),
        }
    }

    fn save_state(&self) -> Option<Value> {
        serde_json::to_value(self).ok()
    }
}

/// Writes the plugin to `config_dir`, with this binary as its worker.
fn install(config_dir: &Path) -> Result<(), Box<dyn Error>> {
    let mut spec = Pet::default().spec();
    spec.binary_name = env::current_exe()?.display().to_string();
    let options = BlockLuaOptions::default().tick_interval(Duration::from_millis(500));

    let dir = config_dir.join(&spec.plugin_name);
    fs::create_dir_all(&dir)?;
    fs::write(dir.join("init.lua"), generate_init_lua(&spec))?;
    fs::write(
        dir.join("block.lua"),
        generate_block_lua_with(&spec, &options),
    )?;
    println!("Installed. Add this to init.lua: require(\"rex_pet\").setup()");
    Ok(())
}

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = env::args().skip(1).collect();
    match args.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        [] => Ok(BlockRuntime::new(Pet::default()).run_stdio()?),
        ["install", dir] => install(Path::new(dir)),
        _ => Err("usage: pet [install CONFIG_DIR]".into()),
    }
}
