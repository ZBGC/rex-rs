# Rex's functions

Everything that Rex gives a block, with or without RexKit. For what to do with it, read [How Rex blocks work](rex-blocks.md).

Rex's own docs don't list these for blocks yet. We learned them from Rex 1.1.0-preview.4, and a test checks that they exist. A `?` marks what you can leave out. In a type, `|` means "or", and `string[]` is a list of strings.

## Blocks

### `rex`

| | | |
| --- | --- | --- |
| `rex.settings` | `table` | What `settings` in `rex.plugin` gave this plugin. |
| `rex.args?` | `table` | In a script: what `--args` gave it. |

### `rex.Block`

A pane of your block type.

| | | |
| --- | --- | --- |
| `id` | `string` | Its block ID. |
| `state` | `any` | Saved with the pane. Assign a whole new table to it. |
| `cache` | `table` | Kept in memory only. For timers, and what you can work out again. |
| `options` | `table` | What it was opened with: `rex block new FLAVOR '{"dir":"/src"}'`. |

### `self:every(seconds, fn)`

Calls `fn(self)` again and again.

| | | |
| --- | --- | --- |
| `seconds` | `number` |  |
| `fn` | `fun(self: rex.Block)` |  |

Returns `rex.Timer`.

### `self:after(seconds, fn)`

Calls `fn(self)` once. With 0, right after this callback.

| | | |
| --- | --- | --- |
| `seconds` | `number` |  |
| `fn` | `fun(self: rex.Block)` |  |

Returns `rex.Timer`.

### `self:input(options)`

Asks the user for one line of text, and waits. Only in a method that has `keys`.

| | | |
| --- | --- | --- |
| `options` | `{ title: string, text?: string }` |  |

Returns `string?` (text, nil if they pressed esc).

### `self:emit(name, fields)`

Sends an event that scripts can hear. Declare it in `events` of the block type.

| | | |
| --- | --- | --- |
| `name` | `string` |  |
| `fields?` | `table` |  |

### `self:redraw()`

Draws again soon. Rex does this itself after a callback.

### `self:close()`

Closes the pane.

### `timer:stop()`

### `rex.KeyEvent`

| | | |
| --- | --- | --- |
| `key` | `string` | Lowercase, such as `a`, `enter`, `esc`, `space` or `ctrl+a`. |
| `text?` | `string` | What was typed, such as `A` or `!`. |

### `rex.MouseEvent`

| | | |
| --- | --- | --- |
| `kind` | `"press"\|"move"\|"release"\|"wheel"` | It only moves while a button is held. |
| `x` | `integer` | From 1. |
| `y` | `integer` | From 1. |
| `button?` | `"left"\|"right"\|"middle"` | Not for the wheel. |
| `dy?` | `integer` | For the wheel. |
| `mods?` | `string` | Such as `shift`. |

### `rex.Method`

| | | |
| --- | --- | --- |
| `title?` | `string` | Needed if it has `keys`. |
| `description` | `string` |  |
| `keys?` | `string\|string[]` | Such as `space` or `ctrl+r`. |
| `args?` | `table<string, string>` | Such as `{ text = "string", count = "integer?" }`. |
| `run` | `fun(self: rex.Block, args: table): any` | What scripts get from `rex block call`. |

### `rex.BlockType`

| | | |
| --- | --- | --- |
| `name` | `string` | Such as `com.example.counter.pane`. Only one plugin can have what is before the last dot. |
| `title` | `string` |  |
| `description` | `string` |  |
| `draw` | `fun(self: rex.Block, frame: rex.Frame)` | It can't run programs or wait. |
| `create?` | `fun(self: rex.Block)` | Runs once, and not for a pane that Rex restores. |
| `key?` | `fun(self: rex.Block, event: rex.KeyEvent)` | Gets the keys that no method has. |
| `on?` | `rex.BlockEvents` |  |
| `methods?` | `table<string, rex.Method>` | What keys, scripts and agents can call. |
| `events?` | `table<string, table<string, string>>` | What `self:emit` can send. |

### `rex.BlockEvents`

| | | |
| --- | --- | --- |
| `mouse?` | `fun(self: rex.Block, event: rex.MouseEvent)` |  |
| `paste?` | `fun(self: rex.Block, event: { text: string })` |  |
| `focus?` | `fun(self: rex.Block, event: { focused: boolean })` |  |
| `[string]` | `fun(self: rex.Block, event: table)` |  |

### `rex.block_type(spec)`

Declares a block. Only while the file loads.

| | | |
| --- | --- | --- |
| `spec` | `rex.BlockType` |  |

## Drawing

Cells count from 1.

### `rex.Style`

Call it: `(text: string|number): rex.Span`

### `rex.Frame`

| | | |
| --- | --- | --- |
| `width` | `integer` |  |
| `height` | `integer` |  |

### `frame:print(x, y, ...)`

Prints text, and returns the next free `x`.

| | | |
| --- | --- | --- |
| `x` | `integer` |  |
| `y` | `integer` |  |
| `...` | `rex.Text` |  |

Returns `integer`.

### `frame:print_right(y, ...)`

Prints at the right edge.

| | | |
| --- | --- | --- |
| `y` | `integer` |  |
| `...` | `rex.Text` |  |

Returns `integer`.

### `frame:row(y)`

One row, as a frame.

| | | |
| --- | --- | --- |
| `y` | `integer` |  |

Returns `rex.Frame`.

### `frame:cut_top(rows)`

Splits it. The top one comes first.

| | | |
| --- | --- | --- |
| `rows` | `integer` |  |

Returns `rex.Frame` (top), then `rex.Frame` (rest).

### `frame:cut_bottom(rows)`

Splits it. The top one comes first: `local body, foot = frame:cut_bottom(1)`

| | | |
| --- | --- | --- |
| `rows` | `integer` |  |

Returns `rex.Frame` (rest), then `rex.Frame` (bottom).

### `frame:cut_left(columns)`

Splits it. The left one comes first.

| | | |
| --- | --- | --- |
| `columns` | `integer` |  |

Returns `rex.Frame` (left), then `rex.Frame` (rest).

### `frame:cut_right(columns)`

Splits it. The left one comes first.

| | | |
| --- | --- | --- |
| `columns` | `integer` |  |

Returns `rex.Frame` (rest), then `rex.Frame` (right).

### `frame:fill(style)`

| | | |
| --- | --- | --- |
| `style` | `rex.Style` |  |

### `frame:apply(style)`

| | | |
| --- | --- | --- |
| `style` | `rex.Style` |  |

### `frame:hints(hints)`

A row of key hints.

| | | |
| --- | --- | --- |
| `hints` | `{ key: string, label: string }[]` |  |

### `rex.ListOptions`

| | | |
| --- | --- | --- |
| `items` | `any[]` |  |
| `selected?` | `integer` |  |
| `last?` | `rex.List` | The list from the last draw, which keeps the scroll position. |
| `row?` | `fun(item: any): (rex.Text\|rex.Text[])` | The text of an item. A table has one part for each column. |
| `columns?` | `{ width?: integer, align?: "left"\|"right" }[]` |  |

### `frame:list(options)`

A list that scrolls to its selected item. Keep what it returns for keys and clicks.

| | | |
| --- | --- | --- |
| `options` | `rex.ListOptions` |  |

Returns `rex.List`.

### `frame:field(field)`

| | | |
| --- | --- | --- |
| `field` | `rex.Field` |  |

### `frame:text_view(view)`

| | | |
| --- | --- | --- |
| `view` | `rex.TextView` |  |

### `rex.List`

| | | |
| --- | --- | --- |
| `selected` | `integer` |  |
| `top` | `integer` |  |
| `height` | `integer` |  |

### `list:at(x, y)`

The number of the item at a cell, for a click.

| | | |
| --- | --- | --- |
| `x` | `integer` |  |
| `y` | `integer` |  |

Returns `integer?`.

### `list:move(selected, by)`

The number that is `by` items after `selected`, without leaving the list.

| | | |
| --- | --- | --- |
| `selected` | `integer` |  |
| `by` | `integer` |  |

Returns `integer`.

### `list:scroll(rows)`

Scrolls, and returns whether it moved.

| | | |
| --- | --- | --- |
| `rows` | `integer` |  |

Returns `boolean`.

### `rex.Field`

A text field. Make it once, keep it in `self.cache`, and draw it with `frame:field`.

| | | |
| --- | --- | --- |
| `text` | `string` |  |

### `field:key(event)`

| | | |
| --- | --- | --- |
| `event` | `rex.KeyEvent` |  |

Returns `boolean` (used, whether the field took the key).

### `field:insert(text)`

| | | |
| --- | --- | --- |
| `text` | `string` |  |

### `rex.TextView`

Scrolling text. Make it once, keep it in `self.cache`, and draw it with `frame:text_view`.

| | | |
| --- | --- | --- |
| `text` | `string` |  |
| `first` | `integer` | The first line on the screen. |
| `last` | `integer` |  |
| `wrap` | `boolean` |  |

### `view:key(event)`

| | | |
| --- | --- | --- |
| `event` | `rex.KeyEvent` |  |

Returns `boolean` (used, whether the view took the key).

### `view:scroll(rows)`

| | | |
| --- | --- | --- |
| `rows` | `integer` |  |

### `rex.tui.style(options)`

Makes a style, which you call with text: `local bold = rex.tui.style{ bold = true }; bold("Hi")`

| | | |
| --- | --- | --- |
| `options` | `{ fg?: string, bg?: string, bold?: boolean, dim?: boolean, italic?: boolean, underline?: boolean, reverse?: boolean, strikethrough?: boolean }` |  |

Returns `rex.Style`.

### `rex.tui.field(options)`

| | | |
| --- | --- | --- |
| `options?` | `{ text?: string }` |  |

Returns `rex.Field`.

### `rex.tui.text_view(options)`

| | | |
| --- | --- | --- |
| `options` | `{ text: string, wrap?: boolean }` |  |

Returns `rex.TextView`.

### `rex.text.width(text)`

| | | |
| --- | --- | --- |
| `text` | `string` |  |

Returns `integer`.

### `rex.text.truncate(text, cells)`

| | | |
| --- | --- | --- |
| `text` | `string` |  |
| `cells` | `integer` |  |

Returns `string`.

### `rex.text.truncate_left(text, cells)`

Keeps the end.

| | | |
| --- | --- | --- |
| `text` | `string` |  |
| `cells` | `integer` |  |

Returns `string`.

### `rex.text.pad(text, cells)`

| | | |
| --- | --- | --- |
| `text` | `string` |  |
| `cells` | `integer` |  |

Returns `string`.

### `rex.text.wrap(text, cells)`

| | | |
| --- | --- | --- |
| `text` | `string` |  |
| `cells` | `integer` |  |

Returns `string[]`.

## Work

None of this works in `draw`.

### `rex.ExecOptions`

| | | |
| --- | --- | --- |
| `cwd?` | `string` |  |
| `env?` | `table<string, string\|false>` | `false` removes one. |
| `clear_env?` | `boolean` |  |
| `stdin?` | `string\|boolean` |  |
| `timeout?` | `number` | Seconds. Without it, a program that hangs also stops the block. |
| `stdout?` | `boolean\|fun(text: string)` |  |
| `stderr?` | `boolean\|fun(text: string)` |  |
| `detach?` | `boolean` | Not in a block. |

### `rex.ExecResult`

| | | |
| --- | --- | --- |
| `ok` | `boolean` | Whether `code` is 0, and it didn't time out. |
| `code` | `integer` |  |
| `stdout` | `string` |  |
| `stderr` | `string` |  |
| `signal?` | `string` |  |
| `timed_out?` | `boolean` |  |

### `rex.exec(argv, options?)`

Runs a program, and waits until it ends.

| | | |
| --- | --- | --- |
| `argv` | `string[]` | The program and its arguments. |
| `options?` | `rex.ExecOptions` |  |

Returns `rex.ExecResult?`, then `string?` (error).

### `rex.exec.start(argv, options)`

Starts a program. In a block, Rex stops it when the callback ends. Use `live` of the kit instead.

| | | |
| --- | --- | --- |
| `argv` | `string[]` |  |
| `options?` | `rex.ExecOptions` |  |

Returns `rex.Process?`, then `string?` (error).

### `rex.exec.login_path()`

The `PATH` of the user's shell: `env = { PATH = rex.exec.login_path() }`

Returns `string`.

### `rex.Process`

| | | |
| --- | --- | --- |
| `pid` | `integer` |  |

### `process:wait(seconds)`

| | | |
| --- | --- | --- |
| `seconds?` | `number` |  |

Returns `rex.ExecResult?`, then `string?` (error).

### `process:write(data)`

| | | |
| --- | --- | --- |
| `data` | `string` |  |

Returns `true?`, then `string?` (error).

### `process:close_stdin()`

### `process:kill(signal)`

| | | |
| --- | --- | --- |
| `signal?` | `string\|integer` |  |

### `process:running()`

Returns `boolean`.

### `rex.call(method, args)`

Calls a method of Rex's server. `rex api list` prints them all.

| | | |
| --- | --- | --- |
| `method` | `string` | Such as `session.list`. |
| `args?` | `table` |  |

Returns `any` (result), then `string?` (error).

### `rex.sleep(seconds)`

| | | |
| --- | --- | --- |
| `seconds` | `number` |  |

### `rex.log(level, message)`

Writes to the server's log, which `rexkit check` reads.

| | | |
| --- | --- | --- |
| `level` | `"debug"\|"info"\|"warn"\|"error"\|string` | The level, or the message. |
| `message?` | `string` |  |

### `rex.fs.read(path)`

| | | |
| --- | --- | --- |
| `path` | `string` |  |

Returns `string?` (text), then `string?` (error).

### `rex.fs.write(path, text)`

| | | |
| --- | --- | --- |
| `path` | `string` |  |
| `text` | `string` |  |

Returns `true?`, then `string?` (error).

### `rex.fs.list(path)`

| | | |
| --- | --- | --- |
| `path` | `string` |  |

Returns `{ name: string, kind: "file"|"directory"|string }[]?`, then `string?` (error).

### `rex.fs.stat(path)`

| | | |
| --- | --- | --- |
| `path` | `string` |  |

Returns `{ kind: string, size: integer, mtime: number, executable: boolean }?`, then `string?` (error).

### `rex.fs.exists(path)`

| | | |
| --- | --- | --- |
| `path` | `string` |  |

Returns `boolean`.

### `rex.fs.mkdir(path)`

| | | |
| --- | --- | --- |
| `path` | `string` |  |

Returns `true?`, then `string?` (error).

### `rex.fs.remove(path)`

| | | |
| --- | --- | --- |
| `path` | `string` |  |

Returns `true?`, then `string?` (error).

### `rex.fs.realpath(path)`

| | | |
| --- | --- | --- |
| `path` | `string` |  |

Returns `string?`, then `string?` (error).

### `rex.fs.home_dir()`

Returns `string`.

### `rex.json.encode(value, options)`

An empty table becomes `{}`. For `[]`, use `rex.json.array`.

| | | |
| --- | --- | --- |
| `value` | `any` |  |
| `options?` | `{ indent?: boolean }` |  |

Returns `string?` (text), then `string?` (error).

### `rex.json.decode(text)`

| | | |
| --- | --- | --- |
| `text` | `string` |  |

Returns `any` (value), then `string?` (error).

### `rex.json.array(list)`

| | | |
| --- | --- | --- |
| `list` | `table` |  |

Returns `table`.

### `rex.time.now()`

Unix seconds, with a fraction.

Returns `number`.

### `rex.time.monotonic()`

Seconds that never jump, to measure with.

Returns `number`.

### `rex.time.format(seconds)`

Such as `1970-01-01T00:00:00Z`. For another form, use `os.date`.

| | | |
| --- | --- | --- |
| `seconds` | `number` |  |

Returns `string`.

### `rex.time.parse(text)`

| | | |
| --- | --- | --- |
| `text` | `string` |  |

Returns `number?` (seconds), then `string?` (error).

## In init.lua

### `rex.plugin(options)`

Loads a block's module in a process of its own.

| | | |
| --- | --- | --- |
| `options` | `{ name: string, module: string, settings?: table }` |  |

### `rex.action(options)`

| | | |
| --- | --- | --- |
| `options` | `{ name: string, title: string, run: (fun(ctx: table, args: table): any), description?: string, category?: string, keywords?: string, args?: table, repeats?: boolean }` |  |

### `rex.bind(key, action, args)`

| | | |
| --- | --- | --- |
| `key` | `string` | Such as `ctrl+shift+a`. |
| `action` | `string\|function` | The name of an action, or a method such as `local.agents.block.reply`. |
| `args?` | `table` |  |
