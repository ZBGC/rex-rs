# rexkit-cli

Create, install, and live-reload [Rex](https://www.superlogical.com/rex) blocks written in Rust.

```bash
cargo install rexkit-cli
rexkit new my-block && cd my-block
rexkit dev       # opens the block, and rebuilds it when you save
rexkit install   # builds it for release
```

It needs `rex` 1.1.0-preview.4 or later on your `PATH`.
