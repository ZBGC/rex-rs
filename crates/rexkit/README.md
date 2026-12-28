# RexKit

Build custom blocks for [Superlogical Rex](https://www.superlogical.com/rex) in Rust.

```bash
cargo install rexkit-cli
rexkit new my-block --rust && cd my-block
rexkit dev
```

This crate re-exports the others behind features, all on by default:

- `block` ([`rexkit-block`](https://crates.io/crates/rexkit-block)): the `RexBlock` trait, drawing, input, timers, and agent status.
- `osc` ([`rexkit-osc`](https://crates.io/crates/rexkit-osc)): the OSC 7501 Program Status Protocol.
- `api` ([`rexkit-api`](https://crates.io/crates/rexkit-api)): a client for the Rex server API, through the `rex` command.

Blocks need Rex 1.1.0-preview.4 or later. RexKit isn't affiliated with Superlogical.
