//! Asks an agent a question about this directory: `cargo run -p rexkit-agents --example ask -- claude-code haiku "What is this?"`

use rexkit_agents::{ask, Agent, Question};
use std::{env, error::Error, ops::ControlFlow};

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = env::args().skip(1).collect();
    let [agent, model, prompt] = &args[..] else {
        return Err("usage: ask AGENT MODEL PROMPT".into());
    };
    let agent = Agent::from_name(agent).ok_or("AGENT is claude-code or antigravity")?;
    let question = Question::new(agent, prompt, env::current_dir()?).model(Some(model.clone()));
    let answer = ask(&question, |so_far| {
        if !so_far.activity.is_empty() {
            eprintln!("{}", so_far.activity);
        }
        ControlFlow::Continue(())
    })?;
    println!("{}", answer.text);
    Ok(())
}
