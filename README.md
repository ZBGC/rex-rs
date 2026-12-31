# RexKit

**The framework for Rex blocks.**

![Photo Desk in a Rex pane: browsing sharp photos, giving stars, getting a caption from Claude, and copying the best ones to a folder](demo/photo-desk.webp)

This is [Photo Desk](https://github.com/ZBGC/rexkit-examples/blob/main/lua/photos/block.lua), one Lua file made with RexKit. The wait for Claude is shortened. Photos from Unsplash, by Alexey Topolyanskiy, Andrew Coelho, Christian Joudrey, Marat Gilyadzinov, Matthew Wiebe, Philippe Wuyts, veeterzy.

[![CI](https://github.com/ZBGC/rexkit/actions/workflows/ci.yml/badge.svg)](https://github.com/ZBGC/rexkit/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)

RexKit makes custom blocks in **[Superlogical Rex](https://www.superlogical.com/rex)** better. It's made by the community, not by Superlogical. A block is a pane that isn't a terminal: a dashboard, a log, a game, a list of your agents. You write it in Lua.

On its own, a Lua block has text, keys, and clicks. **RexKit adds sharp pictures inside it, files you drop in and drag out, and live data, so it feels like an app instead of a terminal.**

- **Pictures and files**, as in Photo Desk above. This is new and [experimental](docs/lua-kit.md#how-files-and-pictures-work), for macOS and Linux.
- **Your own look.** [Any font and free layouts](docs/lua-kit.md#any-font-and-free-layouts), with buttons, a background, and [GIFs and videos](docs/lua-kit.md#gifs-and-videos). Also experimental.
- **Sound.** [One line](docs/lua-kit.md#sound) plays a sound, on your iPhone too if it has Rex open.
- **Live data.** Rex stops the programs that a block starts. RexKit keeps them running.
- **Your coding agents.** One line gives a block every open agent, and which ones need you.
- **Blocks that work together**, also when different people made them.
- **Tools** to create, reload, test, and share a block.

![The Agents block: an agent asks for permission and moves to the top, and another one gets a reply](https://raw.githubusercontent.com/ZBGC/rexkit-examples/main/demo/agents.gif)

This is [Agents](https://github.com/ZBGC/rexkit-examples/blob/main/lua/agents/block.lua), one Lua file made with RexKit. The agents in the recording are made up.

## Make a block

macOS and Linux:

```bash
curl -fsSL https://raw.githubusercontent.com/ZBGC/rexkit/main/install.sh | sh
```

Windows, in PowerShell:

```powershell
irm https://raw.githubusercontent.com/ZBGC/rexkit/main/install.ps1 | iex
```

Or with Rust: `cargo install rexkit-cli`. Then:

```bash
rexkit new my-block
cd my-block
rexkit dev
```

`rexkit dev` opens the block in a Rex pane, and reloads it whenever you save `block.lua`. If a change doesn't work, the last version that does stays open, and you see why. `rexkit install` keeps it. You need Rex 1.1.0-preview.4 or later.

**New to this? [Put a GUI on a terminal app](docs/first-gui.md)** builds your first block step by step.

![A git panel in a Rex pane, with a large branch name, colored badges and a Stage all button](docs/images/git-panel-button.webp)

**[All docs for Rex blocks](https://zbgc.github.io/rexkit/)** are in one place, with a search: how blocks work, every function, and how to use, make and share them. Rex's own docs don't cover this yet.

### Ready-made parts

Return what you want to show, and it fits any size, from a wide pane to a phone:

```lua
ui = function(self)
  return ui.column{
    ui.title{ "Deploy" },
    ui.select{ items = { "staging", "production" }, selected = self.cache.target, on_select = choose },
    ui.terminal{ title = "Log", command = { "tail", "-f", "/tmp/deploy.log" }, rows = 8 },
    ui.button{ "Deploy", kind = "primary", on_press = deploy },
  }
end,
```

There are [cards, lists, charts, menus, dialogs, sliders, text fields, Markdown and a live terminal](docs/parts.md). Rows can be dragged, and every part can have a menu for the right mouse button.

![A dialog, a menu of a row, and a text that is being typed](docs/images/more-parts.webp)

### Ask, talk and listen

```lua
kit.prompt(self, { title = "Deploy now?", items = { "Yes", "No" } }, function(self, answer) ... end)
kit.say(self, "The build is done.")
kit.listen(self, {}, function(self, text) ... end)
```

`kit.prompt` asks in the Rex app on all your devices, and the first answer counts. `kit.say` and `kit.listen` also work [through your phone](docs/talk.md).

### Live data

Say what feeds the block, and it hears about every change:

```lua
live = {
  log = { command = { "tail", "-f", "/tmp/app.log" } },
  ci = { command = { "gh", "run", "list" }, every = 30 },
  agents = { agents = true },
},
on_live = function(self, key, data) self.cache[key] = data.agents or data.text end,
```

When Rex changes, you don't have to fix each block: [one update of RexKit](docs/lua-kit.md#one-kit-for-all-blocks) updates the kit for all of them.

[The kit](docs/lua-kit.md) is one file beside your block, `rexkit.lua`, so it also works in a block you already have: run `rexkit kit` there. It comes with [hints for your editor](docs/lua-kit.md#editor-hints), so Rex's functions complete as you type. It also runs [slow work](docs/lua-kit.md#slow-work) outside your block, shows [pictures](docs/lua-kit.md#pictures) in it, and lets it [open files](docs/lua-kit.md#opening-files).

### A wallpaper

`rexkit wallpaper photo.jpg` puts [a picture behind your shell](docs/wallpaper.md) in a Rex pane, on macOS and Linux. It works with `vim` and other programs too.

### The runtime

`rexkit runtime` installs [one helper for all your blocks](docs/lua-kit.md#the-runtime), in place of one for each. It also follows your coding agents. A block that needs it says `requires_runtime = true`, and is then installed with it.

### With a coding agent

`rexkit new` writes an `AGENTS.md`, so Claude Code, Codex, and others know how Rex blocks work and can test what they make, in a hidden copy of Rex:

```bash
rexkit check                       # says why the block doesn't load or draw, and how to fix it
rexkit try space text:hello enter  # presses keys, then prints what the block shows
rexkit try picture:block.png       # saves what it looks like, with its canvases and images
```

[Prompts to start with](docs/with-an-agent.md). To teach your agent this everywhere, add [the skill](skills/rex-blocks/SKILL.md):

```bash
npx skills add ZBGC/rexkit
```

### Blocks that work together

![Commenting on a line in the Review block, sending it to the Chat block, and getting an answer](https://raw.githubusercontent.com/ZBGC/rexkit-examples/main/demo/together.gif)

Here, the Review block sends a line to the Chat block. Blocks can [find each other and send messages](docs/block-messages.md), also when different people made them.

### Share it

`rexkit share` writes a GitHub workflow that releases your block when you push a tag. Others then install it with:

```bash
rexkit add OWNER/REPO
```

It also writes a recipe for each block in `recipes`. Add that file when you list your block in the [plugin registry](https://github.com/bedirhangull/rex-plugin-registry), and `rexpkg install` works too, without RexKit.

### After a Rex update

Custom blocks are experimental in Rex, so an update can break them. [This table](https://github.com/ZBGC/rexkit/tree/compat) shows which public blocks work with which Rex. It's updated every day. [Add yours](compat/blocks.json).

## Made with RexKit

| | |
| --- | --- |
| [rexkit-examples](https://github.com/ZBGC/rexkit-examples) | Blocks to learn from or install. In Lua: a music player, a photo desk, your coding agents, any log, and an Obsidian vault. In Rust: a chat window, a review of each agent turn, and usage bars |
| [rex-wpm](https://github.com/ZBGC/rex-wpm) | A typing test that watches your agents |

They are separate, so installing RexKit adds none of them.

Made one? Open a pull request that adds it here.

## In Rust

`rexkit new my-block --rust` makes a block in Rust, for one with a lot of logic. There are also crates for Rex's API, its status protocol, and what coding agents did. See [RexKit in Rust](docs/rust.md).

## Development

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features
cargo build -p rexkit-block --examples && REXKIT_LIVE=1 cargo test -p rexkit-block -p rexkit-api -p rexkit-cli --test live   # in a real, isolated Rex server
```

[`rex-preview.yml`](.github/workflows/rex-preview.yml) checks for a new Rex preview every 6 hours. When there is one, it runs the live tests against it and opens an issue with the result. The issue is closed right away if they pass, so an open one means that something needs a fix. Watch this repository to be notified.

## Contributing

Please read [CONTRIBUTING.md](CONTRIBUTING.md) and our [AI Usage Policy](AI_POLICY.md) before opening a pull request.
