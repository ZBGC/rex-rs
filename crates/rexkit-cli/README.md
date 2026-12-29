# rexkit-cli

Create, install, and live-reload [Rex](https://www.superlogical.com/rex) blocks written in Lua or Rust.

```bash
cargo install rexkit-cli
rexkit new my-block && cd my-block
rexkit dev       # opens the block, and reloads it when you save
rexkit install   # keeps it
```

You can also [install it without Rust](https://github.com/ZBGC/rexkit#make-a-block). For a block in Rust, use `rexkit new my-block --rust`.

It needs `rex` 1.1.0-preview.4 or later on your `PATH`.

## Share a block

```bash
rexkit share             # in your block's directory; writes a GitHub workflow
git push origin v0.1.0   # a tag; GitHub builds the downloads and releases them
rexkit add OWNER/REPO    # what others run, without a compiler
```

- For a repository with several blocks, name their directories: `rexkit share chat usage`. Each is installed as `OWNER/REPO/NAME`.
- `rexkit add` compares the download with its checksum. That finds a broken download, but doesn't show that a block is safe: it runs as you, so only add blocks from people you trust.
- `rexkit pack` builds the download for your own system in `dist`. To try it: `rexkit add dist NAME`.

## For coding agents

`rexkit new` writes an `AGENTS.md` that teaches an agent two commands. Both use a hidden copy of Rex, so your own isn't touched:

```bash
rexkit check                       # says why the block doesn't load or draw, and how to fix it
rexkit try space text:hello enter  # presses keys, then prints what the block shows
rexkit try picture:block.png       # saves what it looks like, with its canvases and images
```

So an agent can see what it made and fix it, without asking you what is on the screen.
