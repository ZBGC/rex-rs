# Gallery

Blocks made with RexKit. To install one, [get `rexkit`](install.md) first, and then paste its lines. **A block runs programs as you**, so look at its `block.lua` before you install it.

These are [our examples](https://github.com/ZBGC/rexkit-examples). They aren't part of RexKit. If you don't have them yet:

```bash
git clone https://github.com/ZBGC/rexkit-examples
cd rexkit-examples/lua
```

## Vitals

How busy your Mac is, and which apps are to blame. It's made of [ready-made parts](parts.md). For macOS.

![Vitals: rings for the processor, memory, disk and battery, two charts, and a list of apps](https://raw.githubusercontent.com/ZBGC/rexkit-examples/main/demo/vitals.webp)

```bash
(cd vitals && rexkit install) && rex block new local.vitals.block
```

## Player

Plays the music in a folder, with a GIF, video or picture as the cover. For macOS.

![Player: a moving cover, a title and buttons](https://raw.githubusercontent.com/ZBGC/rexkit-examples/main/demo/player.gif)

```bash
(cd player && rexkit install) && rex block new local.player.block
```

## Chat

A chat with Claude that looks like an app. It can read your files and search the web, and changes nothing. For macOS, with Claude Code.

![Chat: a question in a blue bubble, and Claude's answer](https://raw.githubusercontent.com/ZBGC/rexkit-examples/main/demo/lua-chat.webp)

```bash
(cd chat && rexkit install) && rex block new local.chat.block
```

## Git panel

`git status` with a mouse. [This guide](first-gui.md) makes it step by step. Change `FOLDER` in its `block.lua` first.

![Git panel: a branch name, changed files with colored badges, and a button](https://raw.githubusercontent.com/ZBGC/rexkit-examples/main/demo/git-panel.webp)

```bash
(cd git-panel && rexkit install) && rex block new local.git-panel.block
```

## Agents

Every coding agent that is open, with those that need you first.

![Agents: one asks for permission and moves to the top, and another gets a reply](https://raw.githubusercontent.com/ZBGC/rexkit-examples/main/demo/agents.gif)

```bash
(cd agents && rexkit install) && rex block new local.agents.block
```

## More

Photo Desk, Feed and Notes are [in the same place](https://github.com/ZBGC/rexkit-examples#in-lua), and so are three blocks in Rust.

Made a block with RexKit? [Tell us](https://github.com/ZBGC/rexkit/issues), and we add it here.
