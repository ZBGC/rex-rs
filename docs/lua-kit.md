# The Lua kit

One file, [`rexkit.lua`](../crates/rexkit-cli/src/rexkit.lua), that you copy beside a block written in Lua. It needs no compiler, and adds the two things that Rex's own functions don't have:

- **Live data.** Rex stops every program a block started when the callback ends. The kit keeps programs running, and tells the block when they print something.
- **Shared actions.** Blocks say what they can take, such as a selected line, so blocks by different people can work together.

For lists, text fields and scrolling, use [what Rex has built in](rex-blocks.md#drawing).

## Add it

```bash
cargo install rexkit-cli
rexkit new my-block --lua
cd my-block
rexkit kit
```

`rexkit kit` writes `rexkit.lua`, and updates it later. `rexkit dev`, `check`, `try`, `install` and `share` know about it.

If you install your plugin in your own way, copy the file into its folder, and call its setup from your `init.lua`. Only the configuration can start a program that keeps running:

```lua
rex.plugin{ name = "mine", module = "mine.block" }
require("mine.rexkit").setup()
```

## Live data

Declare the block with `kit.block`, which takes everything that `rex.block_type` does. `live` says what feeds it:

```lua
local kit = require("block_my_block.rexkit")

kit.block{
  name = "com.example.log.block",
  title = "Log",
  description = "Shows a log as it grows.",

  live = {
    log = { command = { "tail", "-f", "/tmp/app.log" } },
    ci = { command = { "gh", "run", "list", "--limit", "5" }, every = 30, cwd = "/src/app" },
    bells = { events = { "terminal.bell" } },
  },
  on_live = function(self, key, data)
    self.cache[key] = data.text or data.event
  end,

  draw = function(self, frame)
    frame:print(1, 1, tostring(self.cache.log))
  end,
}
```

`live` can also be a `function(self)` that returns the table, for example to use `self.options`. It's asked again every second, and a source that changed is started again.

| Source | |
| --- | --- |
| `command` | The program and its arguments. It finds the same programs as your shell |
| `every` | Run it again after this many seconds, and only report an answer that is new |
| `timeout` | With `every`: the most seconds one run can take. 60 if you don't say |
| `events` | [Rex events](https://www.superlogical.com/rex/docs/reference/events.md) to hear, from every session |
| `stdin` | `true` lets you write to the program with `kit.write(self, key, text)` |
| `cwd`, `env` | Its folder and environment variables |
| `restart` | Seconds until a program that ended starts again. 5 if you don't say, and `false` for never |
| `pace` | Seconds between two reports. 0.1 if you don't say |

`on_live` gets a table with some of these:

| Field | |
| --- | --- |
| `text` | What the program printed. Whole lines, or with `every` the whole answer |
| `code` | With `every`: the exit code |
| `ended` | The program ended, with this exit code. -1 if it couldn't start |
| `error` | What went wrong |
| `event`, `fields`, `block_id`, `session_id` | The Rex event, and where it happened |

Good to know:

- Each source is a small `rex do` program of its own, of about 30 MB. It stops when the block closes, within 10 seconds if it has nothing to say.
- Many programs hold their output back when they don't write to a terminal. Look for an option such as `grep --line-buffered` or `python3 -u`.
- If the kit can't find Rex's program, set `REX_BIN` to its path before you start Rex.
- `kit.refresh(self)` looks at `live` right away.
- At most 200,000 bytes arrive at once. A program that prints more than that in one go loses the oldest.

## Shared actions

A block lists what it takes in `accepts`. The [convention](block-messages.md) has the shared topics:

```lua
accepts = {
  selection = {
    title = "Save to notes",
    run = function(self, data, from)
      self.cache.draft = data.text
    end,
  },
},
```

Another block finds and uses it without knowing the block's name:

```lua
for _, to in ipairs(kit.receivers(self, "selection")) do
  print(to.title, to.label)            -- Save to notes, my notes
end
kit.send(self, receiver, { text = line })
```

Ask for receivers in a key, a method or a timer, and not in `draw`. If there are several, let the user choose.

Anything on the computer that can reach Rex can send a message, so show it to the user before anything happens with it.

## Two blocks to learn from

| Block | |
| --- | --- |
| [Feed](../blocks/feed/block.lua) | Follows any program, such as a log or a build. You can filter it, and send a line to another block |
| [Notes](../blocks/notes/block.lua) | Your Obsidian vault, or a folder of Markdown files. It takes lines from other blocks |

```bash
git clone https://github.com/ZBGC/rexkit
cd rexkit/blocks/notes && rexkit install && rex block new local.notes.block
```
