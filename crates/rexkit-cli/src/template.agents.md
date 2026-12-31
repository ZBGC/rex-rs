# Working on this block

This is a custom block for the Rex terminal: a pane that {{source}} draws. Rex's official docs don't cover custom blocks yet, so don't guess at its API. Use the commands below, which run real Rex, and [the guide](https://github.com/ZBGC/rexkit/blob/main/docs/rex-blocks.md).

## Test it before you say it's done

After every change, run both, and read what `try` prints. They use a hidden copy of Rex, so the user's own Rex isn't touched.

```bash
rexkit check                                # why it doesn't load or draw, and how to fix it
rexkit try space text:hello enter           # presses keys, then prints what the block shows
rexkit try click:3,5 screen wait:2 screen   # prints the screen more than once
rexkit try --options '{"dir":"/tmp"}'       # opens it with options
rexkit try wait:2 picture:/tmp/block.png    # saves what it looks like
rexkit try size:50,40 picture:/tmp/block.png  # the same on a phone
```

`rexkit try --help` lists every step. The block is 80 by 24 cells there. Both commands fail if the block has an error, so you can rely on their exit code. The block still runs as the user, with their files, so don't press keys that delete or send something.

A `kit.canvas` and other pictures aren't in the printed text. If the block has any, save a picture of it, look at that file, and fix what is cut off, covered or hard to read. Check a small size too.

If it's in Lua, also add a test for what you changed: a file in `tests` with a step on each line, and `see:TEXT` for what has to show. `rexkit test` runs them all. See [testing](https://github.com/ZBGC/rexkit/blob/main/docs/testing.md).

`rexkit dev` opens the block in the user's own Rex and keeps running, so leave that one to the user.

`rexkit share` prepares the block for other people to install. It writes a workflow, and sends nothing by itself. Ask the user before you push a tag, because that releases it.

## Rules

- Each plugin needs its own prefix, which is everything before the last dot of the block's name. If two share one, Rex silently leaves one out.
- `draw` can't run a command or wait. {{work}}
- Rex stops every command a block started when the event that started it ends.
- Plugins get a bare `PATH`. Use full paths for programs such as those from Homebrew or Cargo.
- Rex has lists, text fields, scrolling text and key hints built in, and doesn't document them. See [drawing](https://github.com/ZBGC/rexkit/blob/main/docs/rex-blocks.md#drawing) before you write your own.
- For cards, lists, charts and buttons in Lua, use [the kit's parts](https://github.com/ZBGC/rexkit/blob/main/docs/parts.md) before you draw them on a canvas. They fit a phone, and work with keys.
- A block in Lua that needs a program to keep running, such as for a log, uses `live` of [the kit](https://github.com/ZBGC/rexkit/blob/main/docs/lua-kit.md), which is `rexkit.lua`. Don't edit that file: `rexkit kit` updates it. For a block about coding agents, use its `agents = true`.
- For what a coding agent changed, answered, or used, see [agent data](https://github.com/ZBGC/rexkit/blob/main/docs/agent-data.md) instead of reading its output yourself.
- To work with other blocks, follow [block messages](https://github.com/ZBGC/rexkit/blob/main/docs/block-messages.md). Show a message to the user, and never act on it alone.
- Don't name a method `reset`, and give each method that has `keys` a title.
