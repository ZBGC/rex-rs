# The Lua kit

One file, [`rexkit.lua`](https://github.com/ZBGC/rexkit/blob/main/crates/rexkit-cli/src/rexkit.lua), that you copy beside a block written in Lua. It needs no compiler, and adds what Rex's own functions don't have:

- **Live data.** Rex stops every program a block started when the callback ends. The kit keeps programs running, and tells the block when they print something.
- **Slow work.** Rex stops a block that computes for more than a second. The kit runs the work outside the block, and hands back the result.
- **Pictures.** The kit shows them inside the block, or in a pane beside it. Rex's Lua functions can do neither.
- **Files.** A block can open file types, and take what is dropped on it. Rex can do this, but its Lua functions can't ask for it yet.
- **[Ready-made parts](parts.md).** Cards, lists, charts and buttons that fit any size.
- **Settings.** A page where the user can change your block, without any drawing.
- **Shared actions.** Blocks say what they can take, such as a selected line, so blocks by different people can work together.

**Never made a block?** Start with [Put a GUI on a terminal app](first-gui.md).

For lists, text fields and scrolling, use [what Rex has built in](rex-blocks.md#drawing).

## Add it

```bash
rexkit new my-block
```

A new block has it already. `rexkit kit` adds `rexkit.lua` to a block that you made without it, and updates it later. [Get `rexkit`](install.md). `rexkit dev`, `check`, `try`, `install` and `share` know about it.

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
| `agents` | `true` follows every coding agent. This needs [the runtime](#the-runtime) |
| `events` | [Rex events](https://www.superlogical.com/rex/docs/reference/events.md) to hear, from every session |
| `stdin` | `true` lets you write to the program with `kit.write(self, key, text)` |
| `cwd`, `env` | Its folder and environment variables |
| `host` | Another computer to run it on. [More below](#several-computers) |
| `restart` | Seconds until a program that ended starts again. 5 if you don't say, and `false` for never |
| `pace` | Seconds between two reports. 0.1 if you don't say |

`on_live` gets a table with some of these:

| Field | |
| --- | --- |
| `text` | What the program printed. Whole lines, or with `every` the whole answer |
| `code` | With `every`: the exit code |
| `ended` | The program ended, with this exit code. -1 if it couldn't start |
| `error` | What went wrong |
| `agents` | The agents that are open. [More below](#coding-agents) |
| `host` | The other computer that it comes from |
| `event`, `fields`, `block_id`, `session_id` | The Rex event, and where it happened |

Good to know:

- Without [the runtime](#the-runtime), each source is a small `rex do` program of its own, of about 30 MB. It stops when the block closes, within 10 seconds if it has nothing to say.
- Many programs hold their output back when they don't write to a terminal. Look for an option such as `grep --line-buffered` or `python3 -u`.
- If the kit can't find Rex's program, set `REX_BIN` to its path before you start Rex.
- `kit.refresh(self)` looks at `live` right away.
- At most 200,000 bytes arrive at once. A program that prints more than that in one go loses the oldest.

### Several computers

If Rex runs on your other computers too, and `rex hosts` lists them, a block can show them all:

```lua
live = {
  load = { command = { "uptime" }, every = 10, host = true },
},
on_live = function(self, key, data)
  self.cache[data.host or "here"] = data.error or data.text
end,
```

`host = true` runs the command on this computer and on every other one. `host = "studio"` or a list of names runs it only there. Each answer says where it comes from in `data.host`, which is nil for this computer. `kit.hosts()` returns the names, but not in `draw`.

To know:

- It needs `command` and `every`. A program that keeps running, such as `tail -f`, can't run on another computer yet.
- A session has to be open there, because Rex runs the command in it. The command finds the same programs as a shell there.
- You get at most 60,000 bytes of each answer, without the last line break, and errors are among the text.
- If a computer is off, you get `data.error` and `data.host`, and the kit tries again every 5 seconds, or as `restart` says.
- The block itself only has to be installed on this computer.

## Slow work

`kit.work` runs something outside the block, so its keys and timers don't wait. It has no limit for time, and we tried it with a 3 MB result:

```lua
kit.work(self, { command = { "git", "log", "--stat" }, cwd = self.cache.repo }, function(self, result)
  self.cache.log = result.error or result.text
  self:redraw()
end)
```

`result` has the `text` that it printed, its exit `code`, and an `error` if it failed. For heavy computing in Lua, pass the code as text. What it prints is the result:

```lua
kit.work(self, {
  lua = [[
    local sum = 0
    for i = 1, rex.args.n do sum = sum + i % 7 end
    print(sum)
  ]],
  args = { n = 1e9 },
}, function(self, result) self.cache.sum = result.text end)
```

| Option | |
| --- | --- |
| `cwd`, `env` | As in `rex.exec` |
| `timeout` | Seconds until it's stopped. `result.error` then says so |
| `progress` | A function(self, text) that gets the lines it prints, meanwhile |

`kit.work` returns a table. `job.cancel()` stops the work, and `job.running()` says whether it's still going.

If the block is closed or Rex restarts, the work stops within about 10 seconds. The kit never starts it again by itself, because it may have done half of what it does. Don't call `kit.work` in `draw`.

## Pictures

In `draw`, `kit.image` puts a picture inside the block, sharp and among the text:

```lua
draw = function(self, frame)
  frame:print(1, 1, self.state.title)
  local columns, rows = kit.image(self, frame, "/tmp/cover.png", { x = 1, y = 3, width = 20, height = 10 })
  if not columns then frame:print(1, 3, "(" .. rows .. ")") end -- such as "loading"
end,
```

The picture keeps its shape, and `kit.image` returns the columns and rows that it takes. The kit draws again when it's ready, and when the file changes. PNG works everywhere. Other kinds, such as JPEG and HEIC, are converted with `sips` on macOS, or ImageMagick on Linux. A picture can have up to 160 columns.

This is [experimental](#how-files-and-pictures-work). If Rex changes, you get nil and the reason.

On Windows, only `kit.image` works, with PNG files, and it needs the [`rexkit` command](#how-files-and-pictures-work).

### GIFs and videos

`kit.play` works like `kit.image`, and moves:

```lua
kit.play(self, frame, "/tmp/clip.mp4", { x = 1, y = 3, width = 40, height = 12, fps = 15, seconds = 20 })
```

It plays 12 frames a second of the first 10 seconds, again and again. `from` and `seconds` choose another part, `once = true` stops at the end, and `paused = true` holds it. There is no sound. It stands still while nobody looks at the block.

The kit takes the frames out first, so a video takes a moment to start, and about 5 MB of disk space for each second, until the block's plugin stops. It's for short clips, not films. On macOS it needs nothing else for GIF, MP4 and MOV files. For other videos, and on Linux, it needs `ffmpeg`.

### Live pictures from a program

`kit.stream` shows a picture that keeps changing, such as a game, a camera or a simulation. A program in any language draws it, and the block shows each new one:

```lua
live = { { key = "sea", command = { "python3", "/path/to/sea.py", "/tmp/sea.png" } } },
draw = function(self, frame)
  kit.stream(self, frame, "/tmp/sea.png", { fps = 20 })
end,
```

The program writes a PNG to another file beside it, and renames that to the path. So the block never sees half a picture:

```python
picture.save("/tmp/sea.png.new", "PNG", compress_level=1)
os.replace("/tmp/sea.png.new", "/tmp/sea.png")
```

`kit.stream` works like `kit.image`: the picture keeps its shape, and you get its columns and rows, or nil and the reason. It looks for a new one 15 times a second, or `fps` times, up to 30. Each picture is sent whole, so make them no larger than they are shown, above all for a phone or a remote computer. If several blocks run the same program, give each its own file.

### Any font, and free layouts

A canvas is a part of the block without the grid: any font and size, round corners, and buttons. [This guide](first-gui.md) makes this one step by step:

![A git panel with a large branch name, colored badges and a button](images/git-panel-button.webp)

The smallest one looks like this:

```lua
on = { mouse = kit.click },
draw = function(self, frame)
  local page = kit.canvas(self, frame)
  page:rect(0, 0, page.width, page.height, { fill = "#15141f", radius = 16 })
  page:text(24, 48, "Good morning", { font = "Avenir Next", size = 32, weight = 700, fill = "#fff" })
  page:rect(24, 70, 96, 32, { fill = "#ff6f5e", radius = 16 })
  page:text(72, 91, "Start", { size = 14, weight = 600, fill = "#fff", align = "center" })
  page:button(24, 70, 96, 32, function(self) self.cache.started = true end)
  page:show()
end,
```

Sizes are in points. A cell is 8 points wide and usually 16 tall, and `page.width` and `page.height` say how much there is. It grows with Rex's text.

| | |
| --- | --- |
| `rect`, `circle` | With `fill`, `radius`, `stroke`, `stroke_width`, `opacity` |
| `text(x, y, text, …)` | With `font`, `size`, `weight`, `italic`, `fill`, `align`, `opacity`. `width` cuts it off |
| `measure(text, …)` | How wide a text will be |
| `svg(text)` | Any other SVG, such as gradients and paths |
| `button(x, y, width, height, run)` | A place to click. `run` also gets where |

`kit.background(self, frame, picture)` puts a picture behind the whole block. Call it first in `draw`, and leave the canvas without a fill where it should show. `picture` is a file, which is cut to the block's shape, or SVG as text, which is stretched to it. Rex gets it only once, so a canvas on it stays as quick as without.

To know:

- Rex leaves a space around every block. A canvas whose first `rect` covers all of it with one color, such as `#15141f` without `radius` or `opacity`, also gives that color to the cells below. Rex's setting **Fill Padding with Program Colors** can then carry it to the edges of the pane. That setting is the user's, and a block can't change it.
- The canvas is a picture, so its text can't be selected, copied, or read by a screen reader or an agent. Also offer keys and methods, and use the grid for what people type or read a lot of.
- The kit draws it again when something on it changes, in about a twentieth of a second. Round a time to what you show, or it never rests.
- With several canvases in a block, give each a `name`, and let only those change that have to. They can't overlap each other, or a picture.
- A click is exact to one cell.
- On Linux it needs `rsvg-convert` or ImageMagick, and has the fonts that those find.

### Beside the block

This always works, also on Windows:

```lua
kit.show_image(self, "~/Pictures/cat.png")
kit.show_image(self, { "/tmp/before.png", "/tmp/after.png" }, { side = "below", ratio = 0.6, index = 2 })
```

This opens Rex's own viewer in a pane beside the block. The next picture goes into the same pane, and with several, the user can step through them. It returns the pane's block ID, or nil and an error.

`side` is `right`, `left`, `above` or `below`. `ratio` is the picture's share of the space. With `focus = true`, the user goes to it. A path has to be whole, or start with `~`.

It needs a Rex whose viewer has pictures, such as 1.1.0-preview.4. That one shows PNG, JPEG, GIF, BMP and TIFF files. It shows only the details of a HEIC file, and SVG as text. For a picture from the web, download it with `kit.work` first.

## Settings

Say what the user can change, and the kit makes the page for it:

```lua
kit.block{
  settings = {
    { key = "folder", title = "Folder", value = "", placeholder = "/Users/me/code" },
    { key = "every", title = "Look every", value = 30, min = 5, max = 300, step = 5, unit = "s" },
    { key = "sort", title = "Sort by", value = "name", choices = { "name", "date" }, names = { "Name", "Date" } },
    { key = "sound", title = "Play sounds", value = true, note = "When a build fails." },
  },
  on_settings = function(self, settings) ... end,
  ...
}
```

`kit.settings(self)` returns what they are now, such as `kit.settings(self).every`, also in `draw`. The type of `value` decides what the user gets: a switch, a number with − and +, a text, or tabs for `choices`.

The user opens the page with `,` or with **Settings…** in Rex's command palette. If your block uses `,` already, only the palette opens it. The settings are for all blocks of this type, and are kept in `rexkit/settings` in Rex's configuration. After a change, the kit calls `on_settings`, and looks at [`live`](#live-data) again.

## Saved data

Rex keeps `self.state` for a pane, also when a new version of your block opens it. If you change what is in it, say so:

```lua
kit.block{
  version = 3,
  upgrade = {
    [2] = function(state) state.items = { state.item } state.item = nil return state end,
    [3] = function(state) state.sort = state.sort or "name" return state end,
  },
  ...
}
```

Each function gets the data of the version before. The kit runs those that are needed, before anything else sees the data. Data from before you had a `version` counts as version 1. The kit keeps the number in `self.state.rexkit_version`.

If one of them fails, nothing is changed. The block then says so in place of what it normally shows, and does nothing with the data. Fix the function, and it's all there again.

## Sound

```lua
kit.sound(self, "done")
```

This plays a short sound: `done`, `error`, `message`, `attention`, or your own file by its whole path. Call it from a key, a timer, `on_live` or the end of `kit.work`, but not in `draw`.

It comes out of your phone if that listens through Rex, and otherwise out of the computer that the block runs on. `kit.sound` returns `"phone"` or `"computer"`, or nil and why it's silent. To hear it, and to see where it goes:

```bash
rexkit sound done
```

**On a phone.** This uses Rex Speaker, which is still among Rex's developer settings. We tried it with a Mac and an iPhone:

1. On the Mac, install Rex's audio driver. `rexkit sound` prints the command.
2. In Rex on the phone, turn on **Settings > Developer > Speaker**.

The phone only hears it while Rex is open and connected, so don't rely on it for something important. The Mac's own sound output stays as it is.

**Who decides.** `rexkit sound off` silences every block made with this kit, and `rexkit sound on` undoes that. A block that is opened with the option `sound = false` is silent too. `rexkit check` and `rexkit try` never make a sound.

To speak a text, see [Ask, talk and listen](talk.md).

To know:

- A sound stops after 10 seconds, also a longer file.
- The same sound twice within 0.3 seconds plays once.
- WAV files work everywhere. macOS also plays AIFF, MP3 and M4A.
- Linux needs `pw-play`, `paplay` or `aplay`. We haven't listened to it on Linux and Windows yet.

## Opening files

```lua
kit.block{
  name = "local.table.block",
  opens = { "text/csv" },
  drops = { "file" },
  on_open = function(self, items, at)
    self.state = { path = items[items.index].path }
  end,
  ...
}
```

A CSV file that you open in Rex's file browser now opens in this block, and you can drop files on it.

- `opens` has media types: `text/csv`, `image/*` for all images, or `inode/directory` for a folder. The most exact one wins, and Rex's viewer takes the rest.
- `drops` has `file`, `directory`, or a media type such as `text/plain`.
- `on_open` gets both. Each item has a `kind`, `name`, `mime`, `size` and `path`. Dropped text has `data` in base64 in place of a path. `items.index` is the one that the user chose, and `at` is the cell where something was dropped.
- Return false, and Rex tries another block.

To let the user drag files out of the block, such as into a terminal, return their paths:

```lua
drags = function(self, at) return self.cache.files[at.y] end,
```

Such a block takes the mouse, so that a drag doesn't select its text.

`kit.open(self, path)` opens a file beside the block, in the block that takes its type. `{ with = flavor }` chooses one, and `kit.openers("text/csv")` lists those that can. With the [runtime](#the-runtime), Rex also has the action **Open With…** for the file that is selected in the file browser.

After you add `opens`, `drops` or `drags` to a block, open it in a new pane. Rex decides what a pane can do when it opens.

### How files and pictures work

`rexkit install` and `rexkit add` set this up. If you install your plugin in your own way, use the kit in place of `rex.plugin`:

```lua
require("mine.rexkit").plugin{ name = "mine", module = "mine.block" }
require("mine.rexkit").setup()
```

**This is experimental.** Rex can do all of it, but has no public way to ask for it from Lua. So the kit starts the plugin itself, with a short Perl script that adds the file types to what the plugin tells Rex, and the pictures to what it draws. An update of Rex can break that. The kit checks each time whether Rex and Perl are there as it needs them. If not, the block loads as always, only without `opens`, `drops`, `drags`, `kit.image`, `kit.play` and `kit.canvas`. `kit.open`, `kit.openers` and `kit.show_image` use only what is public. It works for one block in a plugin, and we tried it with Rex 1.1.0-preview.4.

**On Windows**, `rexkit` does this in place of Perl, for pictures only, in about 6 MB of memory per block. `kit.plugin` looks for it in `REXKIT_BIN`, where `install.ps1` puts it, and on the `PATH`; without one that can, the block loads as always. After installing or updating it, run `rex config reload`.

## One kit for all blocks

Every block has its own copy of `rexkit.lua`, so it works on its own. But if `rexkit` has a later one, all blocks use that, also those by other people. When something breaks, such as after an update of Rex, one update fixes them all:

1. Update `rexkit`: install it again as you did the first time.
2. Run `rexkit runtime`. It puts the latest kit in `rexkit/rexkit.lua` in Rex's configuration, and restarts the blocks that use it.

`rexkit install` and `rexkit add` do the second step too. If the shared kit is missing, older, or doesn't load, a block uses its own copy.

- This works for blocks with a kit from RexKit 0.2.6 or later. For your own, run `rexkit kit` once, and install it again. `rexkit runtime` lists those that are too old.
- A later kit keeps the functions that earlier ones had, so your block doesn't have to change.
- `kit.version` is the version of the kit that the block got. It isn't RexKit's own version.

## The runtime

The runtime is one helper that does this work for the blocks of every plugin, in place of one for each source. With three live blocks we measured 36 MB in place of 190 MB. It also follows coding agents, so that a block doesn't have to.

```bash
rexkit runtime
```

Blocks with `kit.block` use it by themselves if it's there, and work without it if not. A block that is no use without it says so:

```lua
kit.block{
  requires_runtime = true,
  ...
}
```

`rexkit install` and `rexkit add` then install the runtime too. Without it, the block shows how to get it.

It starts when a block needs it, and stops 20 seconds after the last one is gone. If it crashes, the programs it ran are stopped, and blocks have their data back in about 10 seconds. An older `rexkit` never replaces a later runtime.

To remove it, delete the line `require("rexkit").setup()` from Rex's `init.lua`, and the directory `rexkit` beside it.

### Coding agents

```lua
requires_runtime = true,
live = { agents = { agents = true } },
on_live = function(self, _, data)
  if data.agents then self.cache.agents = data.agents end
end,
```

You get the whole list whenever something changes, with those that need the user first. It has every program that [reports its status](https://www.superlogical.com/rex/docs/build/program-status.md) to Rex, which most coding agents do. Each has:

| Field | |
| --- | --- |
| `app` | Such as `claude-code` or `codex` |
| `state` | `blocked`, `error`, `working`, `done` or `idle`. Rex can add more |
| `kind` | What a blocked agent waits for: `permission`, `question` or `auth` |
| `message` | What it says it's doing |
| `since` | When it got into this state, as far as the runtime saw, in Unix seconds |
| `directory`, `title`, `label` | Its folder, and its terminal's title and label |
| `block_id`, `session_id` | Its terminal |

Any of them can be missing except `state`, `since` and the IDs.

| Function | |
| --- | --- |
| `kit.go_to(agent)` | Goes to its terminal |
| `kit.screen(agent)` | What its terminal shows, as text |
| `kit.reply(agent, text)` | Sends it a message. It refuses while the agent is `blocked`, because enter could approve a command that nobody has read |

Use them in a key, a method or a timer, and not in `draw`.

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

### Asking another block

What `run` returns is an answer, which another block gets with `kit.ask`. So a block can use what others show, without knowing them:

```lua
-- In a list, a log, or an editor:
accepts = {
  ["selection.get"] = {
    title = "The selected line",
    run = function(self) return { text = self.cache.line } end,
  },
},

-- In the block that wants it:
local from = kit.receivers(self, "selection.get")[1]
local answer, err = kit.ask(self, from, {})
if answer then self.cache.quote = answer.text end
```

`kit.ask` waits for the answer, for about 10 seconds at most. It returns nil and an error if the block has none. Don't use it in `run` of `accepts`: if two blocks ask each other there, both wait for nothing.

Anything on the computer that can reach Rex can send a message, so show it to the user before anything happens with it.

## Editor hints

`rexkit new` and `rexkit kit` also write `.rexkit/rex.lua` and `.luarc.json`. With the [Lua language server](https://luals.github.io), which most editors have as an extension, you get completion, descriptions, and warnings for mistakes in Rex's functions and in the kit's. Mark the kit so that the editor knows it, as new blocks do:

```lua
---@type rexkit
local kit = require("block_my_block.rexkit")
```

Rex has no such file of its own, so this one is unofficial. A test loads real Rex and checks that every function in it exists. Neither file is needed to run the block.

## Blocks to learn from

They are in [rexkit-examples](https://github.com/ZBGC/rexkit-examples), and not part of RexKit.

| Block | |
| --- | --- |
| [Player](https://github.com/ZBGC/rexkit-examples/blob/main/lua/player/block.lua) | Any font, buttons, and a GIF or video as the cover |
| [Git panel](https://github.com/ZBGC/rexkit-examples/blob/main/lua/git-panel/block.lua) | A GUI for a command, in 75 lines. [Step by step](first-gui.md) |
| [Chat](https://github.com/ZBGC/rexkit-examples/blob/main/lua/chat/block.lua) | Text that flows, typing on a canvas, and an answer that arrives word by word |
| [Photo Desk](https://github.com/ZBGC/rexkit-examples/blob/main/lua/photos/block.lua) | Pictures, files that you drop in or drag out, and slow work |
| [Agents](https://github.com/ZBGC/rexkit-examples/blob/main/lua/agents/block.lua) | Every coding agent that is open, with the runtime |
| [Feed](https://github.com/ZBGC/rexkit-examples/blob/main/lua/feed/block.lua) | Live data from any program, and sending a line to another block |
| [Notes](https://github.com/ZBGC/rexkit-examples/blob/main/lua/notes/block.lua) | A text view, and taking lines from other blocks |
