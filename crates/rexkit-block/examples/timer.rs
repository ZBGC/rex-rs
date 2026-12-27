//! A timer that keeps going in the background. Press space to start it, and esc to stop it.
//!
//! ```bash
//! cargo run -p rexkit-block --example timer -- install
//! rex config reload
//! rex block new dev.rexkit.timer.bar '{"seconds":60}'
//! ```

use rexkit_block::{
    task::{self, Task, TaskState, Worker},
    widgets::bar,
    BlockLuaOptions, BlockSpec, Frame, KeyEvent, RexBlock, RexCall, Style,
};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{error::Error, thread::sleep, time::Duration};

#[derive(Default, Serialize, Deserialize)]
struct Timer {
    seconds: u32,
    /// The flavor of the blocks to tell when time is up. Without one, every block hears it.
    tell: Option<String>,
    at: u32,
    task: Option<Task>,
    message: String,
    #[serde(skip)]
    calls: Vec<RexCall>,
}

impl RexBlock for Timer {
    fn spec(&self) -> BlockSpec {
        BlockSpec {
            flavor: "dev.rexkit.timer.bar".to_owned(),
            plugin_name: "rex_timer".to_owned(),
            action_name: "rex_timer_open".to_owned(),
            title: "Timer".to_owned(),
            category: "Tools".to_owned(),
            keywords: "timer".to_owned(),
            description: "A timer.".to_owned(),
            binary_name: "timer".to_owned(),
            daemon_args: Vec::new(),
            methods: Vec::new(),
        }
    }

    fn on_init(&mut self, state: Option<Value>) {
        *self = state
            .and_then(|state| serde_json::from_value(state).ok())
            .unwrap_or_default();
    }

    fn on_options(&mut self, options: Value) {
        self.tell = options["tell"].as_str().map(ToOwned::to_owned);
        let seconds = options["seconds"].as_u64().unwrap_or(60);
        self.seconds = u32::try_from(seconds).unwrap_or(u32::MAX).max(1);
    }

    fn on_key(&mut self, event: KeyEvent) {
        match (event.key.as_str(), &self.task) {
            ("Space", None) => match Task::start("wait", &self.seconds) {
                Ok(task) => {
                    self.task = Some(task);
                    self.at = 0;
                    self.message.clear();
                }
                Err(err) => self.message = err.to_string(),
            },
            ("Esc", Some(task)) => {
                let _ = task.stop();
            }
            _ => {}
        }
    }

    fn on_tick(&mut self, _elapsed_ms: u64) {
        let Some(task) = &mut self.task else {
            return;
        };
        self.message = match task.poll() {
            TaskState::Running(at) => {
                let at = at.and_then(|at| at.as_u64()).unwrap_or(0);
                self.at = u32::try_from(at).unwrap_or(0);
                return;
            }
            TaskState::Done(_) => {
                self.at = self.seconds;
                let data = json!({ "seconds": self.seconds });
                self.calls
                    .push(RexCall::message(self.tell.as_deref(), "timer.done", &data));
                "Time's up".to_owned()
            }
            TaskState::Failed(error) => error,
            _ => return,
        };
        self.task = None;
    }

    fn take_calls(&mut self) -> Vec<RexCall> {
        std::mem::take(&mut self.calls)
    }

    fn on_call_failed(&mut self, _method: &str, error: &str) {
        // Nobody listens, which is fine for a timer.
        self.message = format!("Time's up ({error})");
    }

    fn render(&self, frame: &mut Frame) {
        let ratio = f64::from(self.at) / f64::from(self.seconds.max(1));
        frame.print(2, 2, bar(ratio, 40, Style::plain().fg("#6fc28b")));
        frame.print_text(2, 3, format!("{} of {} s", self.at, self.seconds));
        frame.print_text(2, 5, &self.message);
    }

    fn save_state(&self) -> Option<Value> {
        serde_json::to_value(self).ok()
    }
}

/// Runs in a process of its own, for as long as it takes.
fn work(work: &str, input: &Value, worker: &Worker) -> Result<Value, String> {
    if work != "wait" {
        return Err(format!("unknown work: {work}"));
    }
    for second in 1..=input.as_u64().unwrap_or(0) {
        sleep(Duration::from_secs(1));
        if worker.stopped() {
            return Err("Stopped".to_owned());
        }
        worker.update(&second).map_err(|err| err.to_string())?;
    }
    Ok(json!(null))
}

fn main() -> Result<(), Box<dyn Error>> {
    if task::serve(|name, input, worker| work(name, &input, worker)) {
        return Ok(());
    }
    let options = BlockLuaOptions::default().tick_interval(Duration::from_millis(500));
    Ok(rexkit_block::run(Timer::default(), &options)?)
}
