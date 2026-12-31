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
| `host?` | `string\|string[]\|true` | With `command` and `every`: run it on another computer of `rex hosts`, on several, or with `true` on this one and all others. |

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
| `host?` | `string` | The other computer that it comes from. |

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

### `rexkit.Size`

| | | |
| --- | --- | --- |
| `width` | `number` | In points. |
| `height` | `number` | In points. |
| `columns` | `integer` |  |
| `rows` | `integer` |  |

### `rexkit.Setting`

| | | |
| --- | --- | --- |
| `key` | `string` | Its name in `kit.settings(self)`. |
| `title?` | `string` |  |
| `value` | `boolean\|number\|string` | What it is until the user changes it. |
| `choices?` | `any[]` | One of these. |
| `names?` | `string[]` | What the choices are called. |
| `min?` | `number` |  |
| `max?` | `number` |  |
| `step?` | `number` |  |
| `unit?` | `string` |  |
| `placeholder?` | `string` |  |
| `note?` | `string` | A line below it. |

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

### `rexkit.Question`

| | | |
| --- | --- | --- |
| `title` | `string` |  |
| `items?` | `(string\|{ id: string, title?: string, subtitle?: string, icon?: string, detail?: string, selected?: boolean })[]` | To choose from. Without them, the user types. |
| `multiple?` | `boolean` | Several of the items. |
| `allow_other?` | `boolean` | A text in place of an item. The answer is then `{ text = "..." }`. |
| `placeholder?` | `string` |  |
| `value?` | `string` | The text to start with. |
| `confirm?` | `string` | What the button says. |
| `timeout?` | `number` | Seconds: 300, and 3600 at most. |

### `kit.prompt(self, question, done)`

Asks the user in the Rex app on every device they have open. The first answer counts. Not in `draw`.

| | | |
| --- | --- | --- |
| `question` | `string\|rexkit.Question` |  |
| `done` | `fun(self: rex.Block, answer: any, why?: "cancelled"\|"timeout"\|"no_client"\|"unsupported"\|"busy"\|"failed", detail?: string)` | The text, the item's `id`, or a list of them. |

Returns `rexkit.Job`.

### `rexkit.Speech`

| | | |
| --- | --- | --- |
| `voice?` | `string` | One that the computer has: `say -v '?'` lists those of a Mac. |
| `rate?` | `number` | Words in a minute. |
| `done?` | `fun(self: rex.Block, err?: string)` |  |

### `kit.say(self, text, options)`

Says a text, on a phone that listens through Rex, or else on the computer. Not in `draw`.

| | | |
| --- | --- | --- |
| `text` | `string` |  |
| `options?` | `rexkit.Speech` |  |

Returns `rexkit.Job?` (job, also with `where`: "phone" or "computer"), then `string?` (why, why it's silent).

### `rexkit.Listen`

| | | |
| --- | --- | --- |
| `language?` | `string` | Such as `en-US`. Without it, the computer's. |
| `silence?` | `number` | The seconds of silence that end the turn: 1.5. |
| `timeout?` | `number` | The seconds after which it ends anyway: 60. |
| `from?` | `"phone"\|"computer"` | Which microphone. Without it, the phone's if one is connected. |
| `file?` | `string` | The path of a recording, in place of a microphone. |
| `progress?` | `fun(self: rex.Block, text: string)` | What it has so far. It's empty when it starts to listen. |

### `rexkit.Listening`

Everything in `rexkit.Job`, and:

| | | |
| --- | --- | --- |
| `stop` | `fun()` | Ends the turn, and keeps what was said. |
| `from` | `"phone"\|"computer"` |  |

### `kit.listen(self, options, done)`

Writes down what the user says. On a Mac with macOS 26 or later, or with your own program on Linux. Not in `draw`.

| | | |
| --- | --- | --- |
| `options?` | `rexkit.Listen` |  |
| `done?` | `fun(self: rex.Block, text?: string, err?: string)` |  |

Returns `rexkit.Listening`.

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

### `kit.settings(self)`

What the user chose in the block's `settings`, by `key`.

Returns `table`.

### `kit.hosts()`

The names of the other computers in `rex hosts`. Not in `draw`.

Returns `string[]`.

### `rexkit.Colors`

| | | |
| --- | --- | --- |
| `ink` | `string` | For text. |
| `soft` | `string` | For text that matters less. |
| `panel` | `string` | Behind what is on top of the rest, such as a dialog. |
| `accent` | `string` | For buttons, and what is on. |
| `blue` | `string` |  |
| `green` | `string` |  |
| `amber` | `string` |  |
| `violet` | `string` |  |
| `red` | `string` |  |
| `danger` | `string` | For a button that deletes something. |
| `on_accent` | `string` | For text on `accent`. |
| `shade` | `string` | For cards and lines, with the opacities `card`, `line` and `lit`. |
| `card` | `number` |  |
| `line` | `number` |  |
| `lit` | `number` |  |

### `kit.colors()`

The colors of all blocks. The user changes them with `rexkit colors`.

Returns `rexkit.Colors`.

### `kit.show(self, frame, tree, at)`

Draws parts in `draw`. `ui` in `kit.block` does it for you.

| | | |
| --- | --- | --- |
| `frame` | `rex.Frame` |  |
| `tree` | `rexkit.Part` |  |
| `at?` | `{ x?: integer, y?: integer, width?: integer, height?: integer, name?: string }` | In cells. The whole frame without it. |

Returns `integer?` (columns), then `integer|string` (rows).

### `kit.press(self, event)`

Gives a key to the parts of `kit.show`.

| | | |
| --- | --- | --- |
| `event` | `rex.KeyEvent` |  |

Returns `boolean` (taken).

### `kit.paste(self, event)`

Gives pasted text to the part of `kit.show` that is typed in.

| | | |
| --- | --- | --- |
| `event` | `{ text: string }` |  |

Returns `boolean` (taken).

### `kit.mouse(self, event)`

Gives a click, a drag or a turn of the wheel to the parts of `kit.show`.

| | | |
| --- | --- | --- |
| `event` | `rex.MouseEvent` |  |

Returns `boolean` (taken).

### `kit.text(self)`

What the parts show, as text.

Returns `string`.

### `rexkit.Part What all parts can have. A color is a name from `kit.colors`, or such as `#ff6f5e`.`

| | | |
| --- | --- | --- |
| `id?` | `string` | Keeps the focus and the place in a list, if what is around the part can change. |
| `width?` | `number` | In points. Without it, it's what the part needs, or a share of what is left. |
| `height?` | `number` |  |
| `share?` | `number` | How much of a row it takes, compared with the others. |
| `grow?` | `boolean` | Takes the space that is left, in a row or a column. |
| `pad?` | `number` | Empty space around it. |
| `tip?` | `string` | Explains it, while it has the keyboard focus, or after a right-click. |
| `menu?` | `(string\|rexkit.Entry)[]` | Opens with a right-click, or shift+f10. |
| `on_menu?` | `fun(self: rex.Block, index: integer, item: any)` | What was chosen in `menu`. |
| `drag?` | `any` | Can be dragged to a part with `on_drop`, which gets this. |
| `drag_label?` | `string` | What to show meanwhile. Without it, `drag` if that is a text. |
| `on_drop?` | `fun(self: rex.Block, value: any)` | Something with `drag` was dropped on it. |

### `rexkit.Entry One line of a menu. `"-"` in its place is a line between others.`

| | | |
| --- | --- | --- |
| `text` | `string` |  |
| `note?` | `string` | On the right, such as a key. |
| `danger?` | `boolean` |  |
| `off?` | `boolean` | It can't be chosen now. |
| `on_press?` | `fun(self: rex.Block)` |  |

### `kit.ui.column(part)`

Parts below each other.

| | | |
| --- | --- | --- |
| `part` | `{ gap?: number, [integer]: rexkit.Part\|string\|false }` |  |

Returns `rexkit.Part`.

### `kit.ui.row(part)`

Parts beside each other. Below `stack` points of width, they go below each other. What doesn't fit goes on in the next line.

| | | |
| --- | --- | --- |
| `part` | `{ gap?: number, stack?: number, [integer]: rexkit.Part\|string\|false }` |  |

Returns `rexkit.Part`.

### `kit.ui.grid(part)`

Parts of the same size, as many beside each other as fit with `min` points each.

| | | |
| --- | --- | --- |
| `part` | `{ min?: number, columns?: integer, gap?: number, [integer]: rexkit.Part\|false }` |  |

Returns `rexkit.Part`.

### `kit.ui.card(part)`

A box around parts.

| | | |
| --- | --- | --- |
| `part` | `{ title?: string, note?: string, gap?: number, selected?: boolean, color?: string, on_press?: fun(self: rex.Block), [integer]: rexkit.Part\|string\|false }` |  |

Returns `rexkit.Part`.

### `kit.ui.text(part)`

| | | |
| --- | --- | --- |
| `part` | `string\|{ [1]: string, size?: number, weight?: integer, italic?: boolean, font?: string, color?: string, align?: "left"\|"center"\|"right", wrap?: boolean }` |  |

Returns `rexkit.Part`.

### `kit.ui.title(node)`

A large text.

| | | |
| --- | --- | --- |
| `node` | `string\|{ [1]: string, size?: number, color?: string }` |  |

Returns `rexkit.Part`.

### `kit.ui.badge(part)`

A short text in a colored shape.

| | | |
| --- | --- | --- |
| `part` | `string\|{ [1]: string, color?: string }` |  |

Returns `rexkit.Part`.

### `kit.ui.button(part)`

| | | |
| --- | --- | --- |
| `part` | `{ [1]: string, kind?: "primary"\|"danger", off?: boolean, on_press?: fun(self: rex.Block) }` |  |

Returns `rexkit.Part`.

### `kit.ui.switch(part)`

| | | |
| --- | --- | --- |
| `part` | `{ [1]: string, on?: boolean, on_change?: fun(self: rex.Block, on: boolean) }` |  |

Returns `rexkit.Part`.

### `kit.ui.tabs(part)`

| | | |
| --- | --- | --- |
| `part` | `{ items: string[], selected?: integer, on_select?: fun(self: rex.Block, index: integer, item: string) }` |  |

Returns `rexkit.Part`.

### `kit.ui.input(part)`

A text that the user can change.

| | | |
| --- | --- | --- |
| `part` | `{ title?: string, value?: string, placeholder?: string, on_change?: fun(self: rex.Block, text: string) }` |  |

Returns `rexkit.Part`.

### `kit.ui.ring(part)`

A part of a whole, from 0 to 1, as a ring with a name. `smooth` moves it to a new value.

| | | |
| --- | --- | --- |
| `part` | `{ [1]: string, value?: number, label?: string, note?: string, color?: string, smooth?: boolean }` |  |

Returns `rexkit.Part`.

### `kit.ui.bar(part)`

The same as a bar.

| | | |
| --- | --- | --- |
| `part` | `{ [1]?: string, value?: number, label?: string, color?: string, smooth?: boolean }` |  |

Returns `rexkit.Part`.

### `kit.ui.stat(part)`

A large number with a name.

| | | |
| --- | --- | --- |
| `part` | `{ [1]: string, value?: string\|number, note?: string, color?: string }` |  |

Returns `rexkit.Part`.

### `kit.ui.chart(part)`

Lines or bars, with the newest value on the right. It finds `max` itself. `count` is how many values fit.

| | | |
| --- | --- | --- |
| `part` | `{ values?: number[], series?: { name: string, values: number[], label?: string, color?: string }[], kind?: "bars", name?: string, color?: string, min?: number, max?: number, count?: integer, labels?: string[], format?: fun(value: number): string }` |  |

Returns `rexkit.Part`.

### `kit.ui.list(part)`

Rows that scroll. With `on_move`, the user can drag them to another place. `row` turns an item into text, or a table with `text`, `note`, `value`, `bar` from 0 to 1, `dot` or `color`, `letter`, or `icon`, a PNG file in base64.

| | | |
| --- | --- | --- |
| `part` | `{ items: any[], row?: fun(item: any): string\|table, selected?: integer, empty?: string, color?: string, on_select?: fun(self: rex.Block, index: integer, item: any), on_open?: fun(self: rex.Block, index: integer, item: any), on_move?: fun(self: rex.Block, from: integer, to: integer) }` |  |

Returns `rexkit.Part`.

### `kit.ui.table(part)`

The same with cells. Each item, or what `row` returns, is a list of texts.

| | | |
| --- | --- | --- |
| `part` | `{ items: any[], header?: string[], columns?: { width?: number, align?: "right" }[], row?: fun(item: any): string[], selected?: integer, empty?: string, on_select?: fun(self: rex.Block, index: integer, item: any), on_open?: fun(self: rex.Block, index: integer, item: any), on_move?: fun(self: rex.Block, from: integer, to: integer) }` |  |

Returns `rexkit.Part`.

### `kit.ui.menu(part)`

A button that opens a list of things to do. Each can have its own `on_press`, or `on_select` gets them all.

| | | |
| --- | --- | --- |
| `part` | `{ [1]?: string, items: (string\|rexkit.Entry)[], off?: boolean, on_select?: fun(self: rex.Block, index: integer, item: any) }` |  |

Returns `rexkit.Part`.

### `kit.ui.select(part)`

One of several, in a list that opens. `row` is as for `list`.

| | | |
| --- | --- | --- |
| `part` | `{ items: any[], selected?: integer, title?: string, placeholder?: string, row?: fun(item: any): string\|table, on_select?: fun(self: rex.Block, index: integer, item: any) }` |  |

Returns `rexkit.Part`.

### `kit.ui.slider(part)`

A number between `min` (0) and `max` (1), in steps. `on_done` comes once, when the user lets go.

| | | |
| --- | --- | --- |
| `part` | `{ [1]?: string, value?: number, min?: number, max?: number, step?: number, unit?: string, label?: string, color?: string, on_change?: fun(self: rex.Block, value: number), on_done?: fun(self: rex.Block, value: number) }` |  |

Returns `rexkit.Part`.

### `kit.ui.textarea(part)`

Several lines to type in the block itself. Ctrl+enter calls `on_submit`, and esc leaves.

| | | |
| --- | --- | --- |
| `part` | `{ value?: string, title?: string, placeholder?: string, rows?: integer, on_change?: fun(self: rex.Block, text: string), on_submit?: fun(self: rex.Block, text: string) }` |  |

Returns `rexkit.Part`.

### `kit.ui.markdown(part)`

Text with headings, lists, code, tables and links.

| | | |
| --- | --- | --- |
| `part` | `string\|{ [1]: string, size?: number, color?: string, on_link?: fun(self: rex.Block, link: string) }` |  |

Returns `rexkit.Part`.

### `kit.ui.terminal(part)`

A terminal in the block: one of its own with `command`, or the shell without it, or the one of an agent with `of`. Its own closes with the block.

| | | |
| --- | --- | --- |
| `part` | `{ command?: string[], cwd?: string, env?: table<string, string>, of?: { session_id: string, block_id: string }, title?: string, rows?: integer, read_only?: boolean, on_exit?: fun(self: rex.Block, code: integer) }` |  |

Returns `rexkit.Part`.

### `kit.ui.dialog(part)`

On top of all other parts, which wait. Leave it out of the tree to close it. `on_close` comes with esc and a click beside it.

| | | |
| --- | --- | --- |
| `part` | `{ title?: string, width?: number, gap?: number, on_close?: fun(self: rex.Block), [integer]: rexkit.Part\|string\|false }` |  |

Returns `rexkit.Part`.

### `kit.ui.line(part)`

A thin line.

| | | |
| --- | --- | --- |
| `part?` | `table` |  |

Returns `rexkit.Part`.

### `kit.ui.space(part)`

Nothing. With `grow`, it pushes the others apart.

| | | |
| --- | --- | --- |
| `part?` | `table` |  |

Returns `rexkit.Part`.

### `kit.ui.draw(part)`

What has no part here. `say` is the same as text.

| | | |
| --- | --- | --- |
| `part` | `{ height?: number, say?: string, draw: fun(page: rexkit.Canvas, x: number, y: number, width: number, height: number, colors: rexkit.Colors) }` |  |

Returns `rexkit.Part`.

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

### `kit.stream(self, frame, path, at)`

Shows a picture that a program keeps drawing, such as a game or a camera. Only in `draw`. The program writes each one to another file, and renames that to `path`.

| | | |
| --- | --- | --- |
| `frame` | `rex.Frame` |  |
| `path` | `string` | The whole path of a PNG file. |
| `at?` | `{ x?: integer, y?: integer, width?: integer, height?: integer, fps?: number }` | It looks for a new one 15 times a second, unless you say so, and 30 at most. |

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

In init.lua, in place of `rex.plugin`, for a block with `opens`, `drops`, `drags`, `ui`, `settings`, `kit.image`, `kit.play`, `kit.stream` or `kit.canvas`. `rexkit install` does it.

| | | |
| --- | --- | --- |
| `options` | `{ name: string, module: string, env?: table<string, string>, settings?: table }` |  |

Returns `boolean` (can, whether this Rex can open files in it).

### `kit.setup()`

Call this in init.lua, after `rex.plugin`. `rexkit install` does it for you.

### `kit.setup_runtime()`

Offers the runtime. `rexkit runtime` does it for you.
