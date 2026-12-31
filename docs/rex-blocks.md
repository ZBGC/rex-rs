# Writing blocks for Rex

A block is a pane that isn't a terminal: a chart, a game, a list of what your agents are doing. Rex 1.1 previews can load your own, but the official docs don't cover this yet. This guide is what we learned by testing against **Rex 1.1.0-preview.4**. It is unofficial, and any preview could change it.

**Never made one?** Start with [Put a GUI on a terminal app](first-gui.md), and come back for the details.

## Start

[`rexkit`](install.md) creates a block, opens it in a pane, and reloads it whenever you save `block.lua`:

```bash
rexkit new my-block && cd my-block
rexkit dev
```

It also writes an `AGENTS.md`, so a [coding agent](with-an-agent.md) knows these rules and can test its own work. When you're happy with the block, `rexkit install` keeps it.

## A block by hand

This is what happens underneath, and how to do it without RexKit. A block needs two files in your Rex configuration folder: `~/.config/rex`, or `%AppData%\rex` on Windows. Rex runs Lua 5.1.

`init.lua` declares a plugin, and the module it lives in:

```lua
rex.plugin{ name = "counter", module = "counter.block" }
```

`counter/block.lua` defines the block:

```lua
local bold = rex.tui.style{ fg = "#6fc28b", bold = true }

local function add(self)
  self.state = { count = ((self.state or {}).count or 0) + 1 }
end

rex.block_type{
  name = "com.example.counter.pane",
  title = "Counter",
  description = "Counts key presses and clicks.",
  draw = function(self, frame)
    frame:print(2, 2, "Count: ", bold(tostring((self.state or {}).count or 0)))
  end,
  key = function(self, event)
    if event.key == "space" then add(self) end
  end,
  on = {
    mouse = function(self, event)
      if event.kind == "press" then add(self) end
    end,
  },
  methods = {
    zero = {
      title = "Start over",
      description = "Set the count to 0.",
      keys = "z",
      run = function(self)
        self.state = { count = 0 }
        return { count = 0 }
      end,
    },
  },
}
```

Reload the configuration and open it:

```bash
rex config reload
rex block new com.example.counter.pane
```

Rex runs each plugin in its own process, separate from `init.lua`. The two can't share variables. To pass values, add `settings = { ... }` to `rex.plugin`, and read `rex.settings` in the block.

## The parts

| Part | What it does |
| --- | --- |
| `self.state` | Saved with the block. Assign a whole new table to it. |
| `self.cache` | Kept in memory only. Use it for timers and anything you can work out again. |
| `self.options` | What the block was opened with: `rex block new FLAVOR '{"dir":"/src"}'` gives `self.options.dir`. |
| `create` | Runs once, when the block is made. |
| `draw(self, frame)` | Draws the block. `frame.width` and `frame.height` are in cells, and `frame:print(x, y, ...)` counts from 1. |
| `key(self, event)` | Gets keys that no method claims. `event.text` is what was typed, such as `A` or `!`. |
| `on.paste(self, event)` | Gets pasted text, in `event.text`. |
| `on.focus(self, event)` | Runs when the block gains or loses the keyboard focus. `event.focused` is true or false. |
| `on.mouse(self, event)` | Gets `press`, `move`, `release` and `wheel` events, with `x` and `y` from 1. `button` is `left`, `right` or `middle`, `mods` such as `shift`, and `dy` is for the wheel. `move` only comes while a button is held, so a block can't see the mouse pass over it. |
| `self:every(seconds, fn)` | Calls `fn(self)` again and again. |
| `self:after(seconds, fn)` | Calls `fn(self)` once. |
| `methods` | What scripts and agents can call: `rex block call -b BLOCK zero`. |

## Drawing

Rex has more to draw with than `frame:print`. Its docs don't cover this yet. We learned it from Rex 1.1.0-preview.4, so it can change.

| Function | |
| --- | --- |
| `frame:print(x, y, ...)` | Prints text and styled text, and returns the next `x` |
| `frame:print_right(y, ...)` | The same, at the right edge |
| `frame:row(y)` | One row, as a frame |
| `frame:cut_top(n)`, `cut_bottom`, `cut_left`, `cut_right` | Splits a frame in two. The top or left one comes first: `local body, foot = frame:cut_bottom(1)` |
| `frame:fill(style)`, `frame:apply(style)` | Styles a whole frame |
| `frame:hints{ { key = "q", label = "close" } }` | A row of key hints |
| `frame:list{ ... }` | A list that scrolls to its selected item |
| `frame:text_view(view)` | Scrolling text, from `rex.tui.text_view{ text = "...", wrap = true }`. It has `view:key(event)` and `view:scroll(n)` |
| `frame:field(field)` | A text field, from `rex.tui.field{}`. It has `field:key(event)`, `field:insert(text)` and `field.text` |

A list takes `items`, the `selected` one, and `row`, a function that returns an item's text. For several styled parts in a row, return a table and add `columns`, with a `width` or `align = "right"` for each if you want:

```lua
self.cache.list = frame:list{
  items = files,
  selected = self.cache.at or 1,
  last = self.cache.list, -- keeps the scroll position
  columns = { {}, { align = "right" } },
  row = function(file) return { file.name, dim(file.size) } end,
}
```

It returns the list. `list:at(x, y)` gives the number of the item at a cell, `list:move(selected, n)` the number `n` items further, and `list:scroll(n)` scrolls.

To ask for one line of text, call `self:input{ title = "Name: ", text = "" }` in a method that has `keys`. It waits for the user, and returns the text, or nil after `esc`.

These help too:

- `rex.text.width`, `truncate`, `truncate_left`, `pad` and `wrap` know how wide characters are.
- `rex.fs.list`, `read`, `write`, `stat` and others work with files.
- `rex.exec.login_path()` returns the `PATH` of your shell. Pass it as `env = { PATH = ... }`.
- `self:emit(name, fields)` sends an event that scripts can hear. Declare it in the block type: `events = { saved = { path = "string" } }`.

## What to watch out for

- **Programs don't outlive their callback.** When a callback returns, Rex stops every command it started, along with that command's children. `detach = true` isn't supported here. So run a helper once per event and save what it needs in `self.state`. For long work, the helper can start a copy of itself in a new process group, which Rex leaves alone, and write its progress to a file that a timer reads. In Lua, the [kit](lua-kit.md) does this for you, and tells the block about every new line. In Rust, RexKit's [`Task`](https://github.com/ZBGC/rexkit/blob/main/crates/rexkit-block/src/task.rs) does all of that, on macOS, Linux, and Windows. The [timer example](https://github.com/ZBGC/rexkit/blob/main/crates/rexkit-block/examples/timer.rs) uses it.
- **Your `PATH` is missing.** Plugins get only the system folders, so `rex.exec` doesn't find programs from Homebrew, Cargo or `~/.local/bin`. Use full paths, or `rex.exec.login_path()`.
- **Escape Windows paths.** `"C:\new"` in Lua has a line break in it, and `"C:\Users"` loses its backslash, both without an error. Write `"C:\\new"`.
- **`draw` can't wait.** `rex.exec` and `rex.sleep` fail in it. Do the work in a timer or an input callback, put the result in `self.cache`, and draw from there. To start work from `draw`, use `self:after(0, fn)`.
- **`draw` only runs when someone is looking.** A block that nobody has viewed may never have drawn, so don't start anything important there alone.
- **One callback runs at a time.** While a slow command runs, the block's keys and timers wait. Give `rex.exec` a `timeout`.
- **Start timers in both `create` and `draw`.** That covers a block that was restored without `create`. Remember the timer in `self.cache` so you only start one.
- **A method with `keys` needs a `title`.** Without one, the plugin doesn't load.
- **Give each plugin its own prefix.** Everything before the last dot of a block's name is its creator, and only one plugin can offer a creator. If `com.example.counter` and `com.example.notes` come from two plugins, Rex leaves one out, and only the server's log says so. Name them `com.example.counter.pane` and `com.example.notes.pane`, or put both blocks in one plugin.
- **Some method names are taken.** A block that draws already has methods named `reset` and `write`, for example. If you define one, the plugin doesn't load.
- **Key names are lowercase:** `enter`, `esc`, `space`, `ctrl+a`.
- **Empty lists turn into `{}`.** Lua has one kind of table, so decoding `[]` and encoding it again gives you `{}`. If another program reads your state, keep it as a string of JSON.

## Following coding agents

Claude Code, Antigravity and other programs can report whether they are working, blocked or done with the [Program Status Protocol](https://www.superlogical.com/rex/docs/build/program-status). A block can hear about changes in its own session:

```lua
on = {
  ["terminal.program_status_changed"] = function(self, event)
    self.cache.agent = event.record and event.record.state
  end,
}
```

To see every session, ask each terminal from a timer: call `session.list`, then `session.list_blocks`, then `block.method` with `method = "program_status"`, all through `rex.call`. An agent has no status until it reports one, and not every program does.

## Working with other blocks

Blocks can send each other messages, such as a selected line of a diff. [Block messages](block-messages.md) describes the convention, which works in Lua and Rust.

[Agent data](agent-data.md) describes what a coding agent changed, answered, and used.

## Limits

Measured with Rex 1.1.0-preview.4 on a Mac. Rex documents only the timers.

| What | Limit |
| --- | --- |
| Computing in one callback | 1 second. Then Rex stops it, and after a few times the pane fails |
| Waiting in a method, such as for a program | 10 seconds, until the caller gives up |
| What a method returns | 1 MiB |
| Panes in one window | 64 |
| Timers in a plugin | 1,024. One can run 200 times a second |
| Memory | None found: 500 MB in `self.cache` worked |

All panes of a plugin share one process, so one that computes for long holds up the others. Programs that a block starts, or a source in `live`, run outside of it, and none of this applies to them. [`kit.work`](lua-kit.md#slow-work) runs one slow job that way.

## Testing

[`rexkit`](install.md) can check a block, and try it in a hidden copy of Rex:

```bash
rexkit check                      # says why it doesn't load or draw, and how to fix it
rexkit try space click:3,5        # presses space, clicks, and prints what the block shows
rexkit try wait:2 picture:a.png   # saves what it looks like, with its canvases and images
rexkit try size:50,40 picture:b.png  # the same at another size, such as a phone's
```

The picture is put together from what the block sends to Rex. Its own fonts and colors for text can look a little different in the app.

Rex itself says little when a block fails. It writes most errors to the server's log, and only `rex config check` reports a file that doesn't parse.

### By hand

Don't test in the Rex you work in. Start a second server with its own configuration:

```bash
mkdir /tmp/rex-test
export REX_SERVER=unix:///tmp/rex-test/s
rex server run --listen "$REX_SERVER" --state-dir /tmp/rex-test/state --restore=false --config ./init.lua
```

In another terminal, set `REX_SERVER` the same way and unset `REX_BLOCK`. Then `rex block new` opens your block, `rex send-key` presses keys, and `rex capture` prints what it drew. Keep the socket's path short, because the system limits it to about 100 bytes. The server's log shows why a plugin didn't load.

On Windows, use a named pipe instead of a socket, such as `npipe:////./pipe/rex-test`.

`rex capture` sees a block as 80 by 24 cells unless the app is showing it.

## In Rust

RexKit handles the points above for you. You implement one trait, and it generates the Lua, runs your program for each event, and keeps your state:

```bash
rexkit new my-block --rust && cd my-block
rexkit dev
```

Lua is a good choice for a small block. Rust helps once a block has real logic, needs tests, or uses a crate. For larger examples, see the [review](https://github.com/ZBGC/rexkit-examples/tree/main/review) and [chat](https://github.com/ZBGC/rexkit-examples/tree/main/chat) blocks.

## When it doesn't work

Run `rexkit check` first. It says what is wrong, and mostly how to fix it. If that doesn't help:

| What you see | Look at |
| --- | --- |
| The pane doesn't open, or Rex doesn't know the block | Another plugin may have the same prefix. [Give each its own](#what-to-watch-out-for) |
| The pane stays empty | Did `draw` print anything? Errors in `on_live` and timers are in the server's log. `rex server status` says where that is |
| A program isn't found | Rex gives plugins a short `PATH`. In `live` and `kit.work`, RexKit finds the programs that your shell has. In `rex.exec`, use the whole path |
| The program stops at once | Rex ends what a callback started. Use [`live`](lua-kit.md#live-data) or [`kit.work`](lua-kit.md#slow-work) |
| Nothing new appears | Call `self:redraw()` after you change `self.cache` in the callback of `kit.work` |
| A canvas says "this Rex can't show pictures in a block" | Pictures need macOS or Linux, and [`kit.plugin`](lua-kit.md#how-files-and-pictures-work) in `init.lua`. `rexkit install` and `dev` set that up |
| Buttons don't react | The block needs `on = { mouse = kit.click }` |
| Dropped files do nothing | Open the block in a new pane. Rex decides what a pane can do when it opens |

Still stuck, or something here is wrong?

[Open an issue](https://github.com/ZBGC/rexkit/issues), and paste what `rexkit check` says. Corrections are welcome, above all from people who know Rex better than we do.
