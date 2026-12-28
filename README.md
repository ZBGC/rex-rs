# RexKit

[![CI](https://github.com/ZBGC/rexkit/actions/workflows/ci.yml/badge.svg)](https://github.com/ZBGC/rexkit/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)

An idiomatic Rust SDK and custom block harness for **[Superlogical Rex](https://www.superlogical.com/rex)**.

Instead of every Rust tool in the Rex ecosystem shelling out to raw CLI strings, hand-encoding OSC 7501 escape sequences, and copy-pasting Lua glue, `rexkit` provides clean, strongly-typed building blocks:

| Crate | Purpose |
| --- | --- |
| **`rexkit-cli`** | The `rexkit` command: create, live-reload, check, try, and install blocks. |
| **`rexkit-osc`** | Zero-dependency encoder, parser, and TTY-safe emitter for Rex's **OSC 7501 Program Status Protocol** (`working`, `blocked`, `done`, `error`, `idle`). |
| **`rexkit-api`** | Async client for Rex's **Server API**, with 83 typed methods generated from Rex's own schemas, and the `rex events` stream. |
| **`rexkit-block`** | **`trait RexBlock`** harness, `Frame` / `Style` drawing, widgets (text input, list, bar, wrapping), and the generated Lua plugin that runs your binary. |
| **`rexkit-agents`** | Coding agents for blocks: what they changed each turn, their answers, models, and usage limits. One API for Claude Code and Antigravity, with an [open format](docs/agent-data.md). |
| **`rexkit`** | Umbrella crate re-exporting `osc`, `api`, `block`, and `agents` behind feature flags. |

## Make a Block

![An animated cat running in a Rex block](demo/pet.gif)

```bash
cargo install rexkit-cli
rexkit new my-block
cd my-block
rexkit dev
```

`rexkit dev` opens the block in a Rex pane and rebuilds it whenever you save. `rexkit install` builds it for release. Both need Rex 1.1.0-preview.4 or later.

For something small, `rexkit new my-block --lua` makes a single Lua file. It needs no compiler, and `rexkit dev` reloads it the same way.

### Live blocks in Lua

Rex stops every program that a block starts. [One Lua file](docs/lua-kit.md) keeps them running, for logs, build status, chats, and anything else that changes by itself. It works in any Lua block:

```lua
live = {
  log = { command = { "tail", "-f", "/tmp/app.log" } },
  ci = { command = { "gh", "run", "list" }, every = 30 },
},
on_live = function(self, key, data) self.cache[key] = data.text end,
```

`rexkit kit` adds it to your block. [Feed](blocks/feed) and [Notes](blocks/notes) use it.

[The runtime](docs/lua-kit.md#the-runtime) goes further: one helper for all your blocks, which also follows every coding agent. [Agents](blocks/agents) is built on it:

```bash
git clone https://github.com/ZBGC/rexkit
cd rexkit/blocks/agents && rexkit install && rex block new local.agents.block
```

### With a coding agent

`rexkit new` writes an `AGENTS.md`, so Claude Code, Codex, and others know how Rex blocks work and can test what they make. They use two commands, which run the block in a hidden copy of Rex:

```bash
rexkit check                       # says why the block doesn't load or draw, and how to fix it
rexkit try space text:hello enter  # presses keys, then prints what the block shows
```

### Blocks that work together

![Commenting on a line in the Review block, sending it to the Chat block, and getting an answer](https://raw.githubusercontent.com/ZBGC/rexkit-examples/main/demo/together.gif)

Here, the Review block sends a line to the Chat block. Blocks can [find each other and send messages](docs/block-messages.md), also when different people made them, and in Lua as well as Rust.

### Share it

`rexkit share` writes a GitHub workflow that builds your block for macOS, Linux, and Windows when you push a tag. Others can then install it without a compiler:

```bash
rexkit add OWNER/REPO
```

Every change is tested in real Rex on Linux and Windows.

### After a Rex update

Custom blocks are experimental in Rex, so an update can break them. [This table](https://github.com/ZBGC/rexkit/tree/compat) shows which public blocks work with which Rex. It's updated every day. [Add yours](compat/blocks.json).

The [guide to Rex blocks](docs/rex-blocks.md) covers how blocks work, in Lua or Rust, and what to watch out for.

## Built with RexKit

- [rexkit-examples](https://github.com/ZBGC/rexkit-examples): usage bars, a review of each agent turn, and a chat window for Claude Code and Antigravity. Read them to see how a larger block is made, or install them.
- [rex-wpm](https://github.com/ZBGC/rex-wpm): a typing test that watches your agents.

Made one? Open a pull request that adds it here.

## Quick Examples

### Emit an OSC 7501 Program Status
```rust
use rexkit::osc::{ProgramStatus, StatusState};

let _ = ProgramStatus::new(StatusState::Working)
    .with_app("my-tool")
    .with_progress(40)
    .with_message("Indexing workspace")
    .emit_to_stdout_if_tty();
```

### Call the Rex Server API & Stream Events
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

### Build a Custom Non-Terminal Rex Block in Rust
Implement `rexkit::block::RexBlock` and call `rexkit::block::run` from `main`. It handles events from Rex, and `install` adds the block to your Rex configuration. To animate a block, set `BlockLuaOptions::tick_interval`. To react to coding agents in any session, add `watch_agents` and implement `on_agents`. To pause when the user clicks away, implement `on_focus`. A block can also take options (`on_options`), pasted text (`on_paste`), and its size (`on_resize`), and call Rex's API by returning calls from `take_calls`.

Rex stops any command that outlives the Lua callback that started it, so your binary runs once per event. Return everything the block needs to remember from `save_state`, and restore it in `on_init`.

The cat above is [`examples/pet.rs`](crates/rexkit-block/examples/pet.rs). To try it:

```bash
cargo run -p rexkit-block --example pet -- install
rex config reload
rex block new dev.rexkit.pet.cat
```

`demo/record.sh` records the GIF with [VHS](https://github.com/charmbracelet/vhs).

See **[rex-wpm](https://github.com/ZBGC/rex-wpm)** for a complete dogfood example combining `rexkit-osc`, `rexkit-api`, and `rexkit-block`.

## Development

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features
cargo build -p rexkit-block --examples && REXKIT_LIVE=1 cargo test -p rexkit-block -p rexkit-api -p rexkit-cli --test live   # in a real, isolated Rex server
```

[`rex-preview.yml`](.github/workflows/rex-preview.yml) checks for a new Rex preview every 6 hours. When there is one, it runs the live tests against it and opens an issue with the result. Watch this repository to be notified.

## Contributing

Please read [CONTRIBUTING.md](CONTRIBUTING.md) and our [AI Usage Policy](AI_POLICY.md) before opening a pull request.
