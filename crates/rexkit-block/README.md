# rexkit-block

Write [Rex](https://www.superlogical.com/rex) blocks in Rust. Implement `RexBlock`, and call `rexkit_block::run` from `main`.

Rex runs your program once per event: it restores your state with `on_init`, handles the event, draws, and saves with `save_state`. So keep everything the block must remember in that state.

See [`examples/pet.rs`](https://github.com/ZBGC/rexkit/blob/main/crates/rexkit-block/examples/pet.rs), or start with `rexkit new` from [`rexkit-cli`](https://crates.io/crates/rexkit-cli). Blocks need Rex 1.1.0-preview.4 or later.
