# RexKit in Rust

Most blocks don't need this: [Lua](rex-blocks.md) is what Rex runs, and it needs no compiler. Rust helps once a block has a lot of logic, needs tests, or uses a crate. RexKit then writes the Lua for you, and runs your program for each event.

The same crates let any Rust tool work with Rex, also without a block.

| Crate | Purpose |
| --- | --- |
| **`rexkit-cli`** | The `rexkit` command: create, live-reload, check, try, and install blocks. |
| **`rexkit-osc`** | Zero-dependency encoder, parser, and TTY-safe emitter for Rex's **OSC 7501 Program Status Protocol** (`working`, `blocked`, `done`, `error`, `idle`). |
| **`rexkit-api`** | Async client for Rex's **Server API**, with 83 typed methods generated from Rex's own schemas, and the `rex events` stream. |
| **`rexkit-block`** | **`trait RexBlock`** harness, `Frame` / `Style` drawing, widgets (text input, list, bar, wrapping), and the generated Lua plugin that runs your binary. |
| **`rexkit-agents`** | Coding agents for blocks: what they changed each turn, their answers, models, and usage limits. One API for Claude Code and Antigravity, with an [open format](agent-data.md). |
| **`rexkit`** | Umbrella crate re-exporting `osc`, `api`, `block`, and `agents` behind feature flags. |

## Make a block

```bash
rexkit new my-block --rust && cd my-block
rexkit dev
```

Implement `rexkit::block::RexBlock` and call `rexkit::block::run` from `main`. It handles events from Rex, and `install` adds the block to your Rex configuration. To animate a block, set `BlockLuaOptions::tick_interval`. To react to coding agents in any session, add `watch_agents` and implement `on_agents`. To pause when the user clicks away, implement `on_focus`. A block can also take options (`on_options`), pasted text (`on_paste`), and its size (`on_resize`), and call Rex's API by returning calls from `take_calls`.

Rex stops any command that outlives the Lua callback that started it, so your binary runs once per event. Return everything the block needs to remember from `save_state`, and restore it in `on_init`.

![An animated cat running in a Rex block](https://raw.githubusercontent.com/ZBGC/rexkit/main/demo/pet.gif)

This cat is [`examples/pet.rs`](https://github.com/ZBGC/rexkit/blob/main/crates/rexkit-block/examples/pet.rs). To try it:

```bash
cargo run -p rexkit-block --example pet -- install
rex config reload
rex block new dev.rexkit.pet.cat
```

`demo/record.sh` records the GIF with [VHS](https://github.com/charmbracelet/vhs).

See **[rex-wpm](https://github.com/ZBGC/rex-wpm)** for a complete dogfood example combining `rexkit-osc`, `rexkit-api`, and `rexkit-block`.

## Report a status

A command-line tool can tell Rex that it works, waits, or is done:

```rust
use rexkit::osc::{ProgramStatus, StatusState};

let _ = ProgramStatus::new(StatusState::Working)
    .with_app("my-tool")
    .with_progress(40)
    .with_message("Indexing workspace")
    .emit_to_stdout_if_tty();
```

## Call Rex's API

```rust
use rexkit::api::{methods::SessionCreateRequest, RexClient};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = RexClient::from_env();
    let rex = client.methods();
    let created = rex
        .session_create(&SessionCreateRequest {
            label: Some("work".to_owned()),
            ..Default::default()
        })
        .await?;
    println!("Created {}", created.session_id);

    let mut events = client.subscribe_events()?;
    while let Some(ev) = events.recv().await {
        if let Some(att) = ev.as_pane_attention() {
            println!("{} -> {} ({:?})", att.block_id, att.state, att.message);
        }
    }
    Ok(())
}
```
