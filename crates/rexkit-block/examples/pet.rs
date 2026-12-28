//! An animated cat for a Rex pane. Click it or press space to pet it.
//!
//! ```bash
//! cargo run -p rexkit-block --example pet -- install
//! rex config reload
//! rex block new dev.rexkit.pet.cat
//! ```

use rexkit_block::{
    AgentStatus, BlockLuaOptions, BlockMethodSpec, BlockSpec, Frame, KeyEvent, Message, MouseEvent,
    MouseKind, RexBlock, RexCall, Span, Style,
};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{collections::BTreeMap, error::Error, time::Duration};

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
    working: usize,
    friend: Option<u64>,
    #[serde(skip)]
    calls: Vec<RexCall>,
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
            flavor: "dev.rexkit.pet.cat".to_owned(),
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
        let count = Span::styled(
            format!("pets: {} · agents working: {}", self.pets, self.working),
            Style::plain().dim(),
        );
        frame.print(4, 8, vec![count]);
        if let Some(pets) = self.friend {
            frame.print_text(4, 9, format!("my friend's pets: {pets}"));
        }
    }

    fn on_mouse(&mut self, event: MouseEvent) {
        if event.kind == MouseKind::Down {
            self.pet();
        }
    }

    fn on_agents(&mut self, agents: &[AgentStatus]) {
        self.working = agents.iter().filter(|a| a.state == "working").count();
    }

    fn on_tick(&mut self, _elapsed_ms: u64) {
        self.ticks += 1;
    }

    // Any timer that finishes in this session cheers up the cat.
    fn on_message(&mut self, message: &Message) {
        if message.topic == "timer.done" {
            self.pet();
        }
    }

    // Enter asks another cat how often it was petted.
    fn on_key(&mut self, event: KeyEvent) {
        if event.key == "Enter" {
            let ask = RexCall::ask(Some("dev.rexkit.pet.cat"), "pet.count", &json!(null));
            self.calls.push(ask);
        }
    }

    fn take_calls(&mut self) -> Vec<RexCall> {
        std::mem::take(&mut self.calls)
    }

    fn answer(&mut self, message: &Message) -> Option<Value> {
        self.on_message(message);
        (message.topic == "pet.count").then(|| json!(self.pets))
    }

    fn on_answer(&mut self, answer: &Message) {
        self.friend = answer.data.as_u64();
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

fn main() -> Result<(), Box<dyn Error>> {
    let options = BlockLuaOptions::default()
        .tick_interval(Duration::from_millis(500))
        .watch_agents()
        .receive_messages();
    Ok(rexkit_block::run(Pet::default(), &options)?)
}
