# RexKit's functions

Everything in `rexkit.lua`, the file beside your block. For examples, read [The Lua kit](lua-kit.md).

```lua
local kit = require("block_my_block.rexkit")
```

A `?` marks what you can leave out. In a type, `|` means "or", and `string[]` is a list of strings.

### `rexkit`

| | | |
| --- | --- | --- |
| `version` | `integer` |  |

### `rexkit.Source`

| | | |
| --- | --- | --- |
| `command?` | `string[]` | The program and its arguments. |
| `every?` | `number` | Run it again after this many seconds. |
| `timeout?` | `number` | With `every`: the most seconds one run can take. |
| `events?` | `string[]` | Rex events to hear, from every session. |
| `agents?` | `boolean` | Follow every coding agent. This needs the runtime. |
| `stdin?` | `boolean` | Lets you write to it with `kit.write`. |
| `cwd?` | `string` |  |
| `env?` | `table<string, string>` |  |
| `restart?` | `number\|false` | Seconds until a program that ended starts again. |
| `pace?` | `number` | Seconds between two reports. |

### `rexkit.Data`

| | | |
| --- | --- | --- |
| `text?` | `string` | What the program printed. |
| `code?` | `integer` | With `every`: the exit code. |
| `ended?` | `integer` | The program ended, with this exit code. |
| `error?` | `string` |  |
| `agents?` | `rexkit.Agent[]` | Those that need the user come first. |
| `event?` | `string` |  |
| `fields?` | `table` |  |
| `block_id?` | `string` |  |
| `session_id?` | `string` |  |

### `rexkit.Agent`

| | | |
| --- | --- | --- |
| `app?` | `string` | Such as `claude-code` or `codex`. |
| `state` | `"blocked"\|"error"\|"working"\|"done"\|"idle"\|string` |  |
| `kind?` | `"permission"\|"question"\|"auth"\|string` | What a blocked agent waits for. |
| `message?` | `string` |  |
| `since` | `number` | Unix seconds. |
| `directory?` | `string` |  |
| `title?` | `string` |  |
| `label?` | `string` |  |
| `block_id` | `string` |  |
| `session_id` | `string` |  |

### `rexkit.Accept`

| | | |
| --- | --- | --- |
| `title` | `string` | For people, such as `Save to notes`. |
| `run` | `fun(self: rex.Block, data: table, from?: string): any` | What it returns answers `kit.ask`. |

### `rexkit.Receiver`

| | | |
| --- | --- | --- |
| `block_id` | `string` |  |
| `session_id` | `string` |  |
| `topic` | `string` |  |
| `title` | `string` |  |
| `label?` | `string` |  |
| `flavor?` | `string` |  |

### `rexkit.Work`

| | | |
| --- | --- | --- |
| `command?` | `string[]` | The program and its arguments. |
| `lua?` | `string` | Or Lua code, as text. What it prints is the result. |
| `args?` | `table` | What `lua` gets as `rex.args`. |
| `cwd?` | `string` |  |
| `env?` | `table<string, string>` |  |
| `timeout?` | `number` | The most seconds it can take. Without it, there is no limit. |
| `progress?` | `fun(self: rex.Block, text: string)` | Gets the lines that it prints, meanwhile. |

### `rexkit.Result`

| | | |
| --- | --- | --- |
| `text?` | `string` | Everything that it printed. |
| `code` | `integer` | 0 if it worked, and -1 if it couldn't run or took too long. |
| `error?` | `string` | Set if it failed. |

### `rexkit.Job`

| | | |
| --- | --- | --- |
| `cancel` | `fun()` | Stops it. `done` isn't called. |
| `running` | `fun(): boolean` |  |

### `rexkit.ShowImage`

| | | |
| --- | --- | --- |
| `side?` | `"right"\|"left"\|"above"\|"below"` |  |
| `ratio?` | `number` | The picture's share of the space. 0.5 without it. |
| `index?` | `integer` | Which of several to show first. |
| `focus?` | `boolean` | Go to the picture. |

### `rexkit.BlockType`

Everything in `rex.BlockType`, and:

| | | |
| --- | --- | --- |
| `live?` | `table<string, rexkit.Source>\|fun(self: rex.Block): table<string, rexkit.Source>` |  |
| `on_live?` | `fun(self: rex.Block, key: string, data: rexkit.Data)` |  |
| `accepts?` | `table<string, rexkit.Accept>` | What other blocks can send, by topic. |
| `requires_runtime?` | `boolean` |  |
| `opens?` | `string[]` | File types that open in this block, such as `text/csv` or `image/*`. |
| `drops?` | `string[]` | What can be dropped on it: `file`, `directory`, or a type such as `text/plain`. |
| `drags?` | `fun(self: rex.Block, at: { x: integer, y: integer }): string\|string[]\|nil` | The paths that the user drags from this cell. |
| `on_open?` | `fun(self: rex.Block, items: rexkit.Items, at?: { x: integer, y: integer }): boolean?` | Gets both. Return false to let another block open it. |

### `rexkit.Item`

| | | |
| --- | --- | --- |
| `kind` | `"file"\|"directory"\|"data"\|string` |  |
| `path?` | `string` |  |
| `name?` | `string` |  |
| `mime?` | `string` |  |
| `size?` | `integer` |  |
| `data?` | `string` | Small content that isn't a file, such as dropped text, in base64. |

### `rexkit.Items`

| | | |
| --- | --- | --- |
| `[integer]` | `rexkit.Item` |  |
| `index` | `integer` | The one that the user chose. |

### `kit.block(spec)`

Declares a block, like `rex.block_type`, that can have live data and take messages.

| | | |
| --- | --- | --- |
| `spec` | `rexkit.BlockType` |  |

### `kit.refresh(self)`

Looks at `live` again now.

### `kit.write(self, key, text)`

Writes to a live program that has `stdin = true`.

| | | |
| --- | --- | --- |
| `key` | `string` |  |
| `text` | `string` |  |

### `kit.work(self, job, done)`

Runs slow work outside the block, and calls `done` once it ends. Not in `draw`.

| | | |
| --- | --- | --- |
| `job` | `rexkit.Work` |  |
| `done?` | `fun(self: rex.Block, result: rexkit.Result)` |  |

Returns `rexkit.Job`.

### `kit.show_image(self, images, options)`

Shows a picture beside the block, or several to step through. Not in `draw`.

| | | |
| --- | --- | --- |
| `images` | `string\|string[]` | Whole paths, or from `~`. |
| `options?` | `rexkit.ShowImage` |  |

Returns `string?` (block_id), then `string?` (error).

### `kit.receivers(self, topic)`

The other blocks in this session that take `topic`. Not in `draw`.

| | | |
| --- | --- | --- |
| `topic?` | `string` |  |

Returns `rexkit.Receiver[]`.

### `kit.send(self, receiver, data)`

| | | |
| --- | --- | --- |
| `receiver` | `rexkit.Receiver` |  |
| `data` | `table` |  |

Returns `true?`, then `string?` (error).

### `kit.ask(self, receiver, data)`

Sends it, and returns the other block's answer. Not in `draw`, and not in `run` of `accepts`.

| | | |
| --- | --- | --- |
| `receiver` | `rexkit.Receiver` |  |
| `data?` | `table` |  |

Returns `any` (answer), then `string?` (error).

### `kit.sound(self, sound)`

Plays a short sound, on a phone that listens through Rex, or else on the computer. Not in `draw`.

| | | |
| --- | --- | --- |
| `sound?` | `"done"\|"error"\|"message"\|"attention"\|string` | One of these, or the whole path of a sound file. |

Returns `"phone"|"computer"|nil` (where), then `string?` (why, why it's silent, such as `sound is off`).

### `kit.screen(agent)`

What an agent's terminal shows now.

| | | |
| --- | --- | --- |
| `agent` | `rexkit.Agent` |  |

Returns `string?`.

### `kit.go_to(agent)`

Goes to an agent's terminal.

| | | |
| --- | --- | --- |
| `agent` | `rexkit.Agent` |  |

Returns `true?`, then `string?` (error).

### `kit.reply(agent, text)`

Sends an agent a message. It refuses while the agent is blocked.

| | | |
| --- | --- | --- |
| `agent` | `rexkit.Agent` |  |
| `text` | `string` |  |

Returns `true?`, then `string?` (error).

### `kit.image(self, frame, path, at)`

Draws a picture inside the block, in `draw`. It keeps its shape.

| | | |
| --- | --- | --- |
| `frame` | `rex.Frame` |  |
| `path` | `string` | A whole path. |
| `at?` | `{ x?: integer, y?: integer, width?: integer, height?: integer }` | In cells. The whole frame without it. |

Returns `integer?` (columns), then `integer|string` (rows, or why there is none, such as `loading`).

### `kit.play(self, frame, path, at)`

Plays a GIF or a video inside the block, without its sound. Only in `draw`. It needs macOS, or `ffmpeg`.

| | | |
| --- | --- | --- |
| `frame` | `rex.Frame` |  |
| `path` | `string` | A whole path. |
| `at?` | `{ x?: integer, y?: integer, width?: integer, height?: integer, fps?: number, from?: number, seconds?: number, paused?: boolean, once?: boolean }` | 12 frames a second of the first 10 seconds, again and again, unless you say so. |

Returns `integer?` (columns), then `integer|string` (rows, or why there is none, such as `loading`).

### `rexkit.Shape`

| | | |
| --- | --- | --- |
| `fill?` | `string` | Such as `#ff6f5e`. |
| `radius?` | `number` | For round corners. |
| `stroke?` | `string` |  |
| `stroke_width?` | `number` |  |
| `opacity?` | `number` | From 0 to 1. |

### `rexkit.Letters`

| | | |
| --- | --- | --- |
| `font?` | `string` | Such as `Avenir Next`, or several with commas between them. The system's own without it. |
| `size?` | `number` | In points. 14 without it. |
| `weight?` | `integer` | From 100 to 900. Bold is 700. |
| `italic?` | `boolean` |  |
| `fill?` | `string` |  |
| `align?` | `"left"\|"center"\|"right"` |  |
| `width?` | `number` | Cuts the text off after this. |
| `opacity?` | `number` |  |

### `rexkit.Canvas`

| | | |
| --- | --- | --- |
| `width` | `number` | In points. A cell is 8 points wide. |
| `height` | `number` | In points. A cell is usually 16 points tall. |

### `page:rect(x, y, width, height, o)`

| | | |
| --- | --- | --- |
| `x` | `number` |  |
| `y` | `number` |  |
| `width` | `number` |  |
| `height` | `number` |  |
| `o?` | `rexkit.Shape` |  |

Returns `rexkit.Canvas`.

### `page:circle(x, y, radius, o)`

| | | |
| --- | --- | --- |
| `x` | `number` |  |
| `y` | `number` |  |
| `radius` | `number` |  |
| `o?` | `rexkit.Shape` |  |

Returns `rexkit.Canvas`.

### `page:text(x, y, text, o)`

| | | |
| --- | --- | --- |
| `x` | `number` |  |
| `y` | `number` | The line that the letters stand on. |
| `text` | `string\|number` |  |
| `o?` | `rexkit.Letters` |  |

Returns `rexkit.Canvas`.

### `page:measure(text, o)`

How wide a text will be. It's a guess until the font has been read.

| | | |
| --- | --- | --- |
| `text` | `string\|number` |  |
| `o?` | `rexkit.Letters` |  |

Returns `number`.

### `page:svg(text)`

Adds SVG as it is, such as a path or a gradient.

| | | |
| --- | --- | --- |
| `text` | `string` |  |

Returns `rexkit.Canvas`.

### `page:button(x, y, width, height, run)`

A place that can be clicked. It shows nothing itself.

| | | |
| --- | --- | --- |
| `x` | `number` |  |
| `y` | `number` |  |
| `width` | `number` |  |
| `height` | `number` |  |
| `run` | `fun(self: rex.Block, x: number, y: number)` | Gets where the click was, to within a cell. |

Returns `rexkit.Canvas`.

### `page:show()`

Puts it on the screen.

Returns `integer?` (columns), then `integer|string` (rows, or why there is none, such as `loading`).

### `kit.canvas(self, frame, at)`

A place to draw on freely, with any font. Only in `draw`. Finish with `canvas:show()`.

| | | |
| --- | --- | --- |
| `frame` | `rex.Frame` |  |
| `at?` | `{ x?: integer, y?: integer, width?: integer, height?: integer, name?: string }` | In cells. Each canvas of a block needs its own `name`. |

Returns `rexkit.Canvas`.

### `kit.background(self, frame, picture)`

Puts a picture behind the whole block. Only in `draw`, before anything else, with a canvas or picture on top.

| | | |
| --- | --- | --- |
| `frame` | `rex.Frame` |  |
| `picture` | `string?` | A whole path, or SVG as text. nil takes it away. |

Returns `boolean` (ready), then `string?` (why, such as `loading`).

### `kit.click(self, event)`

Runs the button of a canvas that was clicked: `on = { mouse = kit.click }`.

| | | |
| --- | --- | --- |
| `event` | `rex.MouseEvent` |  |

Returns `boolean` (clicked).

### `kit.open(self, paths, options)`

Opens files beside the block, in the block that takes their type. Not in `draw`.

| | | |
| --- | --- | --- |
| `paths` | `string\|string[]` |  |
| `options?` | `{ with?: string, index?: integer, direction?: "horizontal"\|"vertical" }` |  |

Returns `string?` (block_id), then `string?` (flavor, or the error).

### `kit.openers(mime)`

The blocks that can open a type of file, with the best one first. Not in `draw`.

| | | |
| --- | --- | --- |
| `mime` | `string` | Such as `text/csv`. |

Returns `{ flavor: string, title: string }[]`.

### `kit.plugin(options)`

In init.lua, in place of `rex.plugin`, for a block with `opens`, `drops`, `drags`, `kit.image`, `kit.play` or `kit.canvas`. `rexkit install` does it.

| | | |
| --- | --- | --- |
| `options` | `{ name: string, module: string, env?: table<string, string>, settings?: table }` |  |

Returns `boolean` (can, whether this Rex can open files in it).

### `kit.setup()`

Call this in init.lua, after `rex.plugin`. `rexkit install` does it for you.

### `kit.setup_runtime()`

Offers the runtime. `rexkit runtime` does it for you.
