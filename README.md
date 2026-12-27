# rex-rs

[![CI](https://github.com/ZBGC/rex-rs/actions/workflows/ci.yml/badge.svg)](https://github.com/ZBGC/rex-rs/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)

An idiomatic Rust SDK and custom block harness for **[Superlogical Rex](https://www.superlogical.com/rex)**.

Instead of every Rust tool in the Rex ecosystem shelling out to raw CLI strings, hand-encoding OSC 7501 escape sequences, and copy-pasting Lua glue, `rex-rs` provides clean, strongly-typed building blocks:

| Crate | Purpose |
| --- | --- |
| **`rex-osc`** | Zero-dependency encoder, parser, and TTY-safe emitter for Rex's **OSC 7501 Program Status Protocol** (`working`, `blocked`, `done`, `error`, `idle`). |
| **`rex-api`** | Typed async client for Rex's self-documenting **Server API**, `rex events` stream, and JSON-Schema-to-Rust struct codegen. |
| **`rex-block`** | **`trait RexBlock`** harness, virtual `Frame` / `Style` drawing primitives, JSON-lines worker runtime, and automatic `1.1.0-preview.2+` Lua plugin shim generation. |
| **`rex-rs`** | Umbrella crate re-exporting `osc`, `api`, and `block` behind feature flags. |

## Quick Examples

### Emit an OSC 7501 Program Status
```rust
use rex_rs::osc::{ProgramStatus, StatusState};

let _ = ProgramStatus::new(StatusState::Working)
    .with_app("my-tool")
    .with_progress(40)
    .with_message("Indexing workspace")
    .emit_to_stdout_if_tty();
```

### Call the Rex Server API & Stream Events
```rust
use rex_rs::api::RexClient;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = RexClient::from_env();
    let version = client.server_version().await?;
    println!("Connected to Rex {}", version.rex_version);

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
![An animated cat running in a Rex block](demo/pet.gif)

Implement `rex_rs::block::RexBlock`, run `BlockRuntime::new(my_block).run_stdio()`, and generate the companion `init.lua` and `block.lua` files via `generate_init_lua` / `generate_block_lua`. To animate a block, use `generate_block_lua_with` and set `BlockLuaOptions::tick_interval`.

Rex stops any command that outlives the Lua callback that started it, so your binary runs once per event. Return everything the block needs to remember from `save_state`, and restore it in `on_init`.

The cat above is [`examples/pet.rs`](crates/rex-block/examples/pet.rs). To try it:

```bash
cargo run -p rex-block --example pet -- install ~/.config/rex
echo 'require("rex_pet").setup()' >> ~/.config/rex/init.lua
rex config reload
rex block new dev.rexrs.pet
```

`demo/record.sh` records the GIF with [VHS](https://github.com/charmbracelet/vhs).

See **[rex-wpm](https://github.com/ZBGC/rex-wpm)** for a complete dogfood example combining `rex-osc`, `rex-api`, and `rex-block`.

## Development

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features
```

## Contributing

Please read [CONTRIBUTING.md](CONTRIBUTING.md) and our [AI Usage Policy](AI_POLICY.md) before opening a pull request.
