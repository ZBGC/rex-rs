---
name: rex-blocks
description: Build, fix, test and share custom blocks (panes, plugins, widgets) for the Superlogical Rex terminal, in Lua. Use when someone wants something in a Rex pane that isn't a terminal, such as a dashboard, a log, a list of their coding agents or a game, or when a file uses rex.block_type, rex.plugin or kit.block.
---

# Rex blocks

A custom block is a pane in the Rex terminal that a Lua file draws. Rex's official docs don't cover them yet, so don't guess at the API: use `rexkit`, which runs real Rex, and the guides below.

**Test the block before you say it's done.** Without `rexkit`, you can't see whether it even loads. With it, you can, in a hidden copy of Rex that leaves the user's alone:

```bash
rexkit check             # does it load and draw? If not: why, and how to fix it
rexkit try enter wait:2  # presses keys, then prints what the block shows
rexkit try wait:2 picture:/tmp/block.png  # saves what it looks like
```

This works for every block, also one that doesn't use RexKit's library.

## Start

Check for the tool with `rexkit --version`. If it's missing, ask the user before you install it, with one of:

```bash
curl -fsSL https://raw.githubusercontent.com/ZBGC/rexkit/main/install.sh | sh   # macOS, Linux
cargo install rexkit-cli                                                        # with Rust
```

On Windows: `irm https://raw.githubusercontent.com/ZBGC/rexkit/main/install.ps1 | iex`

```bash
rexkit new my-block   # block.lua, rexkit.lua, and AGENTS.md. Read AGENTS.md first
```

Write Lua unless the user asks for Rust (`--rust`). In a block that exists, `rexkit kit` adds `rexkit.lua`. `.rexkit/rex.lua` then lists every function that a block can use, with its arguments: look there before you guess one.

## Test every change

Run `rexkit check`, then `rexkit try` with the keys that use what you changed, such as `rexkit try space text:hello enter wait:2`. Both fail if the block has an error. Look at what `try` prints: a block can load and still show the wrong thing. A `kit.canvas` isn't in that text, so save it with `picture:FILE.png` and look at the file, also after `size:50,40`, which is about a phone. The block runs as the user, so don't press keys that delete or send something. `rexkit dev` keeps running, so leave it to the user. When it's done, `rexkit install` puts it in their Rex.

## Feed it

Rex stops every program that a callback started when the callback ends. For a log, a build, an API or coding agents, declare it, and don't poll by yourself:

```lua
local kit = require("block_my_block.rexkit")
kit.block{
  name = "local.my-block.block",
  title = "My block",
  description = "What it shows.",
  live = {
    log = { command = { "tail", "-f", "/tmp/app.log" } },
    ci = { command = { "gh", "run", "list" }, every = 30 },
  },
  on_live = function(self, key, data) self.cache[key] = data.text end,
  draw = function(self, frame) frame:print(1, 1, self.cache.log or "Waiting") end,
}
```

For every open coding agent, add `requires_runtime = true` and `live = { agents = { agents = true } }`. `data.agents` then has their state, folder and message, with those that need the user first.

## Show it

Return ready-made parts from `ui` in place of `draw`, unless the block is only a few lines of text. They fit any size, take keys and the mouse, and show as text where there are no pictures:

```lua
ui = function(self)
  return kit.ui.column{
    kit.ui.title{ "Builds" },
    kit.ui.list{ items = self.cache.builds or {}, selected = self.cache.row, on_select = function(self, i) self.cache.row = i end },
    kit.ui.button{ "Run", kind = "primary", on_press = run },
  }
end,
```

There are also `row`, `grid`, `card`, `text`, `badge`, `tabs`, `switch`, `slider`, `select`, `menu`, `input`, `textarea`, `markdown`, `ring`, `bar`, `stat`, `chart`, `table`, `terminal` and `dialog`. Read [parts](https://raw.githubusercontent.com/ZBGC/rexkit/main/docs/parts.md) for their options.

To test them, put steps such as `press:Run` and `see:Done` in `tests/NAME.txt`, and run [`rexkit test`](https://raw.githubusercontent.com/ZBGC/rexkit/main/docs/testing.md).

## What goes wrong most

- `draw` can't run a program or wait. Keep results in `self.cache`, and draw from there.
- `self.state` is saved with the pane. Assign a whole new table to it.
- Everything before the last dot of a block's name must be its own. If two plugins share it, Rex silently leaves one out.
- Rex has lists, text fields, scrolling text and key hints built in: `frame:list`, `frame:field`, `frame:text_view`, `frame:hints`. Read [drawing](https://raw.githubusercontent.com/ZBGC/rexkit/main/docs/rex-blocks.md) before you write your own.
- A callback can compute for 1 second. For more, use `kit.work(self, { command = ... }, function(self, result) end)`, or `lua = "..."` in place of `command`.
- For a picture inside the block, call `kit.image(self, frame, path, { x = 1, y = 3, width = 20, height = 10 })` in `draw`. It returns nil and a reason where it can't. `kit.show_image(self, path)` opens one beside the block, everywhere. A block can't show web pages.
- For a sound when something ends or fails, call `kit.sound(self, "done")`, or `"error"`, `"message"`, `"attention"`, or a file's whole path. Not in `draw`. Use it rarely, and only for what the user waits for.
- To ask the user on every device they have open, use `kit.prompt(self, { title = "Deploy?", items = { "Yes", "No" } }, function(self, answer, why) end)`. Without an answer, `answer` is nil: treat that as a no. `kit.say` speaks, and `kit.listen` writes down what the user says. Only listen after the user asked for it, such as with a button. See [ask, talk and listen](https://raw.githubusercontent.com/ZBGC/rexkit/main/docs/talk.md).
- To open file types in a block or take dropped files, use `opens = { "text/csv" }`, `drops = { "file" }` and `on_open = function(self, items, at) end` in `kit.block`. `drags = function(self, at) end` returns paths to drag out. This is experimental, and not on Windows, so give the block an option for the path too.

## Read more when you need it

- [How blocks work](https://raw.githubusercontent.com/ZBGC/rexkit/main/docs/rex-blocks.md): events, drawing, and what to watch out for
- [The kit](https://raw.githubusercontent.com/ZBGC/rexkit/main/docs/lua-kit.md): live data, slow work, pictures, files, the runtime, and coding agents
- [Block messages](https://raw.githubusercontent.com/ZBGC/rexkit/main/docs/block-messages.md): blocks that send to each other, and ask each other
- [Agents](https://raw.githubusercontent.com/ZBGC/rexkit-examples/main/lua/agents/block.lua): a whole block to learn from

To let others install it, use `rexkit share`. It writes a workflow, and a recipe for the plugin registry, and sends nothing. Ask the user before you push a tag, because that releases it.
