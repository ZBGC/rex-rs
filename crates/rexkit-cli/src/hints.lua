---@meta
-- Editor hints for Rex blocks, from RexKit. Nothing runs this file: editors with the Lua language
-- server read it. `rexkit kit` updates it, so don't edit it.
--
-- Learned from Rex 1.1.0-preview.4, and unofficial. It has what works in a block, and in the
-- configuration that loads it. https://github.com/ZBGC/rexkit/blob/main/docs/rex-blocks.md

---------------------------------------------------------------------------------------------------
-- Blocks

---@class rex
---@field settings table What `settings` in `rex.plugin` gave this plugin.
---@field args? table In a script: what `--args` gave it.
rex = {}

---A pane of your block type.
---@class rex.Block
---@field id string Its block ID.
---@field state any Saved with the pane. Assign a whole new table to it.
---@field cache table Kept in memory only. For timers, and what you can work out again.
---@field options table What it was opened with: `rex block new FLAVOR '{"dir":"/src"}'`.
local Block = {}

---Calls `fn(self)` again and again.
---@param seconds number
---@param fn fun(self: rex.Block)
---@return rex.Timer
function Block:every(seconds, fn) end

---Calls `fn(self)` once. With 0, right after this callback.
---@param seconds number
---@param fn fun(self: rex.Block)
---@return rex.Timer
function Block:after(seconds, fn) end

---Asks the user for one line of text, and waits. Only in a method that has `keys`.
---@param options { title: string, text?: string }
---@return string? text nil if they pressed esc
function Block:input(options) end

---Sends an event that scripts can hear. Declare it in `events` of the block type.
---@param name string
---@param fields? table
function Block:emit(name, fields) end

---Draws again soon. Rex does this itself after a callback.
function Block:redraw() end

---Closes the pane.
function Block:close() end

---@class rex.Timer
local Timer = {}
function Timer:stop() end

---@class rex.KeyEvent
---@field key string Lowercase, such as `a`, `enter`, `esc`, `space` or `ctrl+a`.
---@field text? string What was typed, such as `A` or `!`.

---@class rex.MouseEvent
---@field kind "press"|"move"|"release"|"wheel" It only moves while a button is held.
---@field x integer From 1.
---@field y integer From 1.
---@field button? "left"|"right"|"middle" Not for the wheel.
---@field dy? integer For the wheel.
---@field mods? string Such as `shift`.

---@class rex.Method
---@field title? string Needed if it has `keys`.
---@field description string
---@field keys? string|string[] Such as `space` or `ctrl+r`.
---@field args? table<string, string> Such as `{ text = "string", count = "integer?" }`.
---@field run fun(self: rex.Block, args: table): any What scripts get from `rex block call`.

---@class rex.BlockType
---@field name string Such as `com.example.counter.pane`. Only one plugin can have what is before the last dot.
---@field title string
---@field description string
---@field draw fun(self: rex.Block, frame: rex.Frame) It can't run programs or wait.
---@field create? fun(self: rex.Block) Runs once, and not for a pane that Rex restores.
---@field key? fun(self: rex.Block, event: rex.KeyEvent) Gets the keys that no method has.
---@field on? rex.BlockEvents
---@field methods? table<string, rex.Method> What keys, scripts and agents can call.
---@field events? table<string, table<string, string>> What `self:emit` can send.

---@class rex.BlockEvents
---@field mouse? fun(self: rex.Block, event: rex.MouseEvent)
---@field paste? fun(self: rex.Block, event: { text: string })
---@field focus? fun(self: rex.Block, event: { focused: boolean })
---@field [string] fun(self: rex.Block, event: table)

---Declares a block. Only while the file loads.
---@param spec rex.BlockType
function rex.block_type(spec) end

---------------------------------------------------------------------------------------------------
-- Drawing. Cells count from 1.

---@class rex.Style
---@overload fun(text: string|number): rex.Span
---@class rex.Span
---@alias rex.Text string|number|rex.Span

---@class rex.Frame
---@field width integer
---@field height integer
local Frame = {}

---Prints text, and returns the next free `x`.
---@param x integer
---@param y integer
---@param ... rex.Text
---@return integer
function Frame:print(x, y, ...) end

---Prints at the right edge.
---@param y integer
---@param ... rex.Text
---@return integer
function Frame:print_right(y, ...) end

---One row, as a frame.
---@param y integer
---@return rex.Frame
function Frame:row(y) end

---Splits it. The top one comes first.
---@param rows integer
---@return rex.Frame top
---@return rex.Frame rest
function Frame:cut_top(rows) end

---Splits it. The top one comes first: `local body, foot = frame:cut_bottom(1)`
---@param rows integer
---@return rex.Frame rest
---@return rex.Frame bottom
function Frame:cut_bottom(rows) end

---Splits it. The left one comes first.
---@param columns integer
---@return rex.Frame left
---@return rex.Frame rest
function Frame:cut_left(columns) end

---Splits it. The left one comes first.
---@param columns integer
---@return rex.Frame rest
---@return rex.Frame right
function Frame:cut_right(columns) end

---@param style rex.Style
function Frame:fill(style) end

---@param style rex.Style
function Frame:apply(style) end

---A row of key hints.
---@param hints { key: string, label: string }[]
function Frame:hints(hints) end

---@class rex.ListOptions
---@field items any[]
---@field selected? integer
---@field last? rex.List The list from the last draw, which keeps the scroll position.
---@field row? fun(item: any): (rex.Text|rex.Text[]) The text of an item. A table has one part for each column.
---@field columns? { width?: integer, align?: "left"|"right" }[]

---A list that scrolls to its selected item. Keep what it returns for keys and clicks.
---@param options rex.ListOptions
---@return rex.List
function Frame:list(options) end

---@param field rex.Field
function Frame:field(field) end

---@param view rex.TextView
function Frame:text_view(view) end

---@class rex.List
---@field selected integer
---@field top integer
---@field height integer
local List = {}

---The number of the item at a cell, for a click.
---@param x integer
---@param y integer
---@return integer?
function List:at(x, y) end

---The number that is `by` items after `selected`, without leaving the list.
---@param selected integer
---@param by integer
---@return integer
function List:move(selected, by) end

---Scrolls, and returns whether it moved.
---@param rows integer
---@return boolean
function List:scroll(rows) end

---A text field. Make it once, keep it in `self.cache`, and draw it with `frame:field`.
---@class rex.Field
---@field text string
local Field = {}

---@param event rex.KeyEvent
---@return boolean used Whether the field took the key.
function Field:key(event) end

---@param text string
function Field:insert(text) end

---Scrolling text. Make it once, keep it in `self.cache`, and draw it with `frame:text_view`.
---@class rex.TextView
---@field text string
---@field first integer The first line on the screen.
---@field last integer
---@field wrap boolean
local TextView = {}

---@param event rex.KeyEvent
---@return boolean used Whether the view took the key.
function TextView:key(event) end

---@param rows integer
function TextView:scroll(rows) end

rex.tui = {}

---Makes a style, which you call with text: `local bold = rex.tui.style{ bold = true }; bold("Hi")`
---@param options { fg?: string, bg?: string, bold?: boolean, dim?: boolean, italic?: boolean, underline?: boolean, reverse?: boolean, strikethrough?: boolean }
---@return rex.Style
function rex.tui.style(options) end

---@param options? { text?: string }
---@return rex.Field
function rex.tui.field(options) end

---@param options { text: string, wrap?: boolean }
---@return rex.TextView
function rex.tui.text_view(options) end

---Text, by its width in cells.
rex.text = {}

---@param text string
---@return integer
function rex.text.width(text) end

---@param text string
---@param cells integer
---@return string
function rex.text.truncate(text, cells) end

---Keeps the end.
---@param text string
---@param cells integer
---@return string
function rex.text.truncate_left(text, cells) end

---@param text string
---@param cells integer
---@return string
function rex.text.pad(text, cells) end

---@param text string
---@param cells integer
---@return string[]
function rex.text.wrap(text, cells) end

---------------------------------------------------------------------------------------------------
-- Work. None of this works in `draw`.

---@class rex.ExecOptions
---@field cwd? string
---@field env? table<string, string|false> `false` removes one.
---@field clear_env? boolean
---@field stdin? string|boolean
---@field timeout? number Seconds. Without it, a program that hangs also stops the block.
---@field stdout? boolean|fun(text: string)
---@field stderr? boolean|fun(text: string)
---@field detach? boolean Not in a block.

---@class rex.ExecResult
---@field ok boolean Whether `code` is 0, and it didn't time out.
---@field code integer
---@field stdout string
---@field stderr string
---@field signal? string
---@field timed_out? boolean

---@class rex.exec
---@overload fun(argv: string[], options?: rex.ExecOptions): rex.ExecResult?, string?
rex.exec = {}

---Starts a program. In a block, Rex stops it when the callback ends. Use `live` of the kit instead.
---@param argv string[]
---@param options? rex.ExecOptions
---@return rex.Process?
---@return string? error
function rex.exec.start(argv, options) end

---The `PATH` of the user's shell: `env = { PATH = rex.exec.login_path() }`
---@return string
function rex.exec.login_path() end

---@class rex.Process
---@field pid integer
local Process = {}
---@param seconds? number
---@return rex.ExecResult?
---@return string? error
function Process:wait(seconds) end
---@param data string
---@return true?
---@return string? error
function Process:write(data) end
function Process:close_stdin() end
---@param signal? string|integer
function Process:kill(signal) end
---@return boolean
function Process:running() end

---Calls a method of Rex's server. `rex api list` prints them all.
---@param method string Such as `session.list`.
---@param args? table
---@return any result
---@return string? error
function rex.call(method, args) end

---@param seconds number
function rex.sleep(seconds) end

---Writes to the server's log, which `rexkit check` reads.
---@param level "debug"|"info"|"warn"|"error"|string The level, or the message.
---@param message? string
function rex.log(level, message) end

---Files. What fails returns nil and an error.
rex.fs = {}

---@param path string
---@return string? text
---@return string? error
function rex.fs.read(path) end

---@param path string
---@param text string
---@return true?
---@return string? error
function rex.fs.write(path, text) end

---@param path string
---@return { name: string, kind: "file"|"directory"|string }[]?
---@return string? error
function rex.fs.list(path) end

---@param path string
---@return { kind: string, size: integer, mtime: number, executable: boolean }?
---@return string? error
function rex.fs.stat(path) end

---@param path string
---@return boolean
function rex.fs.exists(path) end

---@param path string
---@return true?
---@return string? error
function rex.fs.mkdir(path) end

---@param path string
---@return true?
---@return string? error
function rex.fs.remove(path) end

---@param path string
---@return string?
---@return string? error
function rex.fs.realpath(path) end

---@return string
function rex.fs.home_dir() end

rex.json = {}
---Stands for `null`.
rex.json.null = nil

---An empty table becomes `{}`. For `[]`, use `rex.json.array`.
---@param value any
---@param options? { indent?: boolean }
---@return string? text
---@return string? error
function rex.json.encode(value, options) end

---@param text string
---@return any value
---@return string? error
function rex.json.decode(text) end

---@param list table
---@return table
function rex.json.array(list) end

rex.time = {}

---Unix seconds, with a fraction.
---@return number
function rex.time.now() end

---Seconds that never jump, to measure with.
---@return number
function rex.time.monotonic() end

---Such as `1970-01-01T00:00:00Z`. For another form, use `os.date`.
---@param seconds number
---@return string
function rex.time.format(seconds) end

---@param text string
---@return number? seconds
---@return string? error
function rex.time.parse(text) end

---------------------------------------------------------------------------------------------------
-- In init.lua

---Loads a block's module in a process of its own.
---@param options { name: string, module: string, settings?: table }
function rex.plugin(options) end

---@param options { name: string, title: string, run: (fun(ctx: table, args: table): any), description?: string, category?: string, keywords?: string, args?: table, repeats?: boolean }
function rex.action(options) end

---@param key string Such as `ctrl+shift+a`.
---@param action string|function The name of an action, or a method such as `local.agents.block.reply`.
---@param args? table
function rex.bind(key, action, args) end

---------------------------------------------------------------------------------------------------
-- rexkit.lua. https://github.com/ZBGC/rexkit/blob/main/docs/lua-kit.md

---@class rexkit
---@field version integer
local kit = {}

---@class rexkit.Source
---@field command? string[] The program and its arguments.
---@field every? number Run it again after this many seconds.
---@field timeout? number With `every`: the most seconds one run can take.
---@field events? string[] Rex events to hear, from every session.
---@field agents? boolean Follow every coding agent. This needs the runtime.
---@field stdin? boolean Lets you write to it with `kit.write`.
---@field cwd? string
---@field env? table<string, string>
---@field restart? number|false Seconds until a program that ended starts again.
---@field pace? number Seconds between two reports.
---@field host? string|string[]|true With `command` and `every`: run it on another computer of `rex hosts`, on several, or with `true` on this one and all others.

---@class rexkit.Data
---@field text? string What the program printed.
---@field code? integer With `every`: the exit code.
---@field ended? integer The program ended, with this exit code.
---@field error? string
---@field agents? rexkit.Agent[] Those that need the user come first.
---@field event? string
---@field fields? table
---@field block_id? string
---@field session_id? string
---@field host? string The other computer that it comes from.

---@class rexkit.Agent
---@field app? string Such as `claude-code` or `codex`.
---@field state "blocked"|"error"|"working"|"done"|"idle"|string
---@field kind? "permission"|"question"|"auth"|string What a blocked agent waits for.
---@field message? string
---@field since number Unix seconds.
---@field directory? string
---@field title? string
---@field label? string
---@field block_id string
---@field session_id string

---@class rexkit.Accept
---@field title string For people, such as `Save to notes`.
---@field run fun(self: rex.Block, data: table, from?: string): any What it returns answers `kit.ask`.

---@class rexkit.Receiver
---@field block_id string
---@field session_id string
---@field topic string
---@field title string
---@field label? string
---@field flavor? string

---@class rexkit.Work
---@field command? string[] The program and its arguments.
---@field lua? string Or Lua code, as text. What it prints is the result.
---@field args? table What `lua` gets as `rex.args`.
---@field cwd? string
---@field env? table<string, string>
---@field timeout? number The most seconds it can take. Without it, there is no limit.
---@field progress? fun(self: rex.Block, text: string) Gets the lines that it prints, meanwhile.

---@class rexkit.Result
---@field text? string Everything that it printed.
---@field code integer 0 if it worked, and -1 if it couldn't run or took too long.
---@field error? string Set if it failed.

---@class rexkit.Job
---@field cancel fun() Stops it. `done` isn't called.
---@field running fun(): boolean

---@class rexkit.ShowImage
---@field side? "right"|"left"|"above"|"below"
---@field ratio? number The picture's share of the space. 0.5 without it.
---@field index? integer Which of several to show first.
---@field focus? boolean Go to the picture.

---@class rexkit.BlockType: rex.BlockType
---@field live? table<string, rexkit.Source>|fun(self: rex.Block): table<string, rexkit.Source>
---@field on_live? fun(self: rex.Block, key: string, data: rexkit.Data)
---@field accepts? table<string, rexkit.Accept> What other blocks can send, by topic.
---@field requires_runtime? boolean
---@field opens? string[] File types that open in this block, such as `text/csv` or `image/*`.
---@field drops? string[] What can be dropped on it: `file`, `directory`, or a type such as `text/plain`.
---@field drags? fun(self: rex.Block, at: { x: integer, y: integer }): string|string[]|nil The paths that the user drags from this cell.
---@field on_open? fun(self: rex.Block, items: rexkit.Items, at?: { x: integer, y: integer }): boolean? Gets both. Return false to let another block open it.

---@field ui? fun(self: rex.Block, size: rexkit.Size): rexkit.Part In place of `draw`: returns parts, such as `kit.ui.column{ ... }`.
---@field settings? rexkit.Setting[] What the user can change, on a page that `,` opens.
---@field on_settings? fun(self: rex.Block, settings: table) Called after a change.
---@field types? boolean The user types in a part, `textarea` or `terminal`, so the block's keys wait meanwhile. The kit sees it itself if the part is in the same file.
---@field version? integer The number of the format of `self.state`.
---@field upgrade? table<integer, fun(state: table): table?> How to get to each version from the one before.

---@class rexkit.Size
---@field width number In points.
---@field height number In points.
---@field columns integer
---@field rows integer

---@class rexkit.Setting
---@field key string Its name in `kit.settings(self)`.
---@field title? string
---@field value boolean|number|string What it is until the user changes it.
---@field choices? any[] One of these.
---@field names? string[] What the choices are called.
---@field min? number
---@field max? number
---@field step? number
---@field unit? string
---@field placeholder? string
---@field note? string A line below it.

---@class rexkit.Item
---@field kind "file"|"directory"|"data"|string
---@field path? string
---@field name? string
---@field mime? string
---@field size? integer
---@field data? string Small content that isn't a file, such as dropped text, in base64.

---@class rexkit.Items
---@field [integer] rexkit.Item
---@field index integer The one that the user chose.

---Declares a block, like `rex.block_type`, that can have live data and take messages.
---@param spec rexkit.BlockType
function kit.block(spec) end

---Looks at `live` again now.
---@param self rex.Block
function kit.refresh(self) end

---Writes to a live program that has `stdin = true`.
---@param self rex.Block
---@param key string
---@param text string
function kit.write(self, key, text) end

---Runs slow work outside the block, and calls `done` once it ends. Not in `draw`.
---@param self rex.Block
---@param job rexkit.Work
---@param done? fun(self: rex.Block, result: rexkit.Result)
---@return rexkit.Job
function kit.work(self, job, done) end

---Shows a picture beside the block, or several to step through. Not in `draw`.
---@param self rex.Block
---@param images string|string[] Whole paths, or from `~`.
---@param options? rexkit.ShowImage
---@return string? block_id
---@return string? error
function kit.show_image(self, images, options) end

---The other blocks in this session that take `topic`. Not in `draw`.
---@param self rex.Block
---@param topic? string
---@return rexkit.Receiver[]
function kit.receivers(self, topic) end

---@param self rex.Block
---@param receiver rexkit.Receiver
---@param data table
---@return true?
---@return string? error
function kit.send(self, receiver, data) end

---Sends it, and returns the other block's answer. Not in `draw`, and not in `run` of `accepts`.
---@param self rex.Block
---@param receiver rexkit.Receiver
---@param data? table
---@return any answer
---@return string? error
function kit.ask(self, receiver, data) end

---Plays a short sound, on a phone that listens through Rex, or else on the computer. Not in `draw`.
---@param self rex.Block
---@param sound? "done"|"error"|"message"|"attention"|string One of these, or the whole path of a sound file.
---@return "phone"|"computer"|nil where
---@return string? why Why it's silent, such as `sound is off`.
function kit.sound(self, sound) end

---@class rexkit.Question
---@field title string
---@field items? (string|{ id: string, title?: string, subtitle?: string, icon?: string, detail?: string, selected?: boolean })[] To choose from. Without them, the user types.
---@field multiple? boolean Several of the items.
---@field allow_other? boolean A text in place of an item. The answer is then `{ text = "..." }`.
---@field placeholder? string
---@field value? string The text to start with.
---@field confirm? string What the button says.
---@field timeout? number Seconds: 300, and 3600 at most.

---Asks the user in the Rex app on every device they have open. The first answer counts. Not in `draw`.
---@param self rex.Block
---@param question string|rexkit.Question
---@param done fun(self: rex.Block, answer: any, why?: "cancelled"|"timeout"|"no_client"|"unsupported"|"busy"|"failed", detail?: string) The text, the item's `id`, or a list of them.
---@return rexkit.Job
function kit.prompt(self, question, done) end

---@class rexkit.Speech
---@field voice? string One that the computer has: `say -v '?'` lists those of a Mac.
---@field rate? number Words in a minute.
---@field done? fun(self: rex.Block, err?: string)

---Says a text, on a phone that listens through Rex, or else on the computer. Not in `draw`.
---@param self rex.Block
---@param text string
---@param options? rexkit.Speech
---@return rexkit.Job? job Also with `where`: "phone" or "computer".
---@return string? why Why it's silent.
function kit.say(self, text, options) end

---@class rexkit.Listen
---@field language? string Such as `en-US`. Without it, the computer's.
---@field silence? number The seconds of silence that end the turn: 1.5.
---@field timeout? number The seconds after which it ends anyway: 60.
---@field from? "phone"|"computer" Which microphone. Without it, the phone's if one is connected.
---@field file? string The path of a recording, in place of a microphone.
---@field progress? fun(self: rex.Block, text: string) What it has so far. It's empty when it starts to listen.

---@class rexkit.Listening: rexkit.Job
---@field stop fun() Ends the turn, and keeps what was said.
---@field from "phone"|"computer"

---Writes down what the user says. On a Mac with macOS 26 or later, or with your own program on Linux. Not in `draw`.
---@param self rex.Block
---@param options? rexkit.Listen
---@param done? fun(self: rex.Block, text?: string, err?: string)
---@return rexkit.Listening
function kit.listen(self, options, done) end

---What an agent's terminal shows now.
---@param agent rexkit.Agent
---@return string?
function kit.screen(agent) end

---Goes to an agent's terminal.
---@param agent rexkit.Agent
---@return true?
---@return string? error
function kit.go_to(agent) end

---Sends an agent a message. It refuses while the agent is blocked.
---@param agent rexkit.Agent
---@param text string
---@return true?
---@return string? error
function kit.reply(agent, text) end

---What the user chose in the block's `settings`, by `key`.
---@param self rex.Block
---@return table
function kit.settings(self) end

---The names of the other computers in `rex hosts`. Not in `draw`.
---@return string[]
function kit.hosts() end

---@class rexkit.Colors
---@field ink string For text.
---@field soft string For text that matters less.
---@field panel string Behind what is on top of the rest, such as a dialog.
---@field accent string For buttons, and what is on.
---@field blue string
---@field green string
---@field amber string
---@field violet string
---@field red string
---@field danger string For a button that deletes something.
---@field on_accent string For text on `accent`.
---@field shade string For cards and lines, with the opacities `card`, `line` and `lit`.
---@field card number
---@field line number
---@field lit number

---The colors of all blocks. The user changes them with `rexkit colors`.
---@return rexkit.Colors
function kit.colors() end

---Draws parts in `draw`. `ui` in `kit.block` does it for you.
---@param self rex.Block
---@param frame rex.Frame
---@param tree rexkit.Part
---@param at? { x?: integer, y?: integer, width?: integer, height?: integer, name?: string } In cells. The whole frame without it.
---@return integer? columns
---@return integer|string rows
function kit.show(self, frame, tree, at) end

---Gives a key to the parts of `kit.show`.
---@param self rex.Block
---@param event rex.KeyEvent
---@return boolean taken
function kit.press(self, event) end

---Gives pasted text to the part of `kit.show` that is typed in.
---@param self rex.Block
---@param event { text: string }
---@return boolean taken
function kit.paste(self, event) end

---Gives a click, a drag or a turn of the wheel to the parts of `kit.show`.
---@param self rex.Block
---@param event rex.MouseEvent
---@return boolean taken
function kit.mouse(self, event) end

---What the parts show, as text.
---@param self rex.Block
---@return string
function kit.text(self) end

---@class rexkit.Part What all parts can have. A color is a name from `kit.colors`, or such as `#ff6f5e`.
---@field id? string Keeps the focus and the place in a list, if what is around the part can change.
---@field width? number In points. Without it, it's what the part needs, or a share of what is left.
---@field height? number
---@field share? number How much of a row it takes, compared with the others.
---@field grow? boolean Takes the space that is left, in a row or a column.
---@field pad? number Empty space around it.
---@field tip? string Explains it, while it has the keyboard focus, or after a right-click.
---@field menu? (string|rexkit.Entry)[] Opens with a right-click, or shift+f10.
---@field on_menu? fun(self: rex.Block, index: integer, item: any) What was chosen in `menu`.
---@field drag? any Can be dragged to a part with `on_drop`, which gets this.
---@field drag_label? string What to show meanwhile. Without it, `drag` if that is a text.
---@field on_drop? fun(self: rex.Block, value: any) Something with `drag` was dropped on it.

---@class rexkit.Entry One line of a menu. `"-"` in its place is a line between others.
---@field text string
---@field note? string On the right, such as a key.
---@field danger? boolean
---@field off? boolean It can't be chosen now.
---@field on_press? fun(self: rex.Block)

kit.ui = {}

---Parts below each other.
---@param part { gap?: number, [integer]: rexkit.Part|string|false }
---@return rexkit.Part
function kit.ui.column(part) end

---Parts beside each other. Below `stack` points of width, they go below each other. What doesn't fit goes on in the next line.
---@param part { gap?: number, stack?: number, [integer]: rexkit.Part|string|false }
---@return rexkit.Part
function kit.ui.row(part) end

---Parts of the same size, as many beside each other as fit with `min` points each.
---@param part { min?: number, columns?: integer, gap?: number, [integer]: rexkit.Part|false }
---@return rexkit.Part
function kit.ui.grid(part) end

---A box around parts.
---@param part { title?: string, note?: string, gap?: number, selected?: boolean, color?: string, on_press?: fun(self: rex.Block), [integer]: rexkit.Part|string|false }
---@return rexkit.Part
function kit.ui.card(part) end

---@param part string|{ [1]: string, size?: number, weight?: integer, italic?: boolean, font?: string, color?: string, align?: "left"|"center"|"right", wrap?: boolean }
---@return rexkit.Part
function kit.ui.text(part) end

---A large text.
---@param node string|{ [1]: string, size?: number, color?: string }
---@return rexkit.Part
function kit.ui.title(node) end

---A short text in a colored shape.
---@param part string|{ [1]: string, color?: string }
---@return rexkit.Part
function kit.ui.badge(part) end

---@param part { [1]: string, kind?: "primary"|"danger", off?: boolean, on_press?: fun(self: rex.Block) }
---@return rexkit.Part
function kit.ui.button(part) end

---@param part { [1]: string, on?: boolean, on_change?: fun(self: rex.Block, on: boolean) }
---@return rexkit.Part
function kit.ui.switch(part) end

---@param part { items: string[], selected?: integer, on_select?: fun(self: rex.Block, index: integer, item: string) }
---@return rexkit.Part
function kit.ui.tabs(part) end

---A text that the user can change.
---@param part { title?: string, value?: string, placeholder?: string, on_change?: fun(self: rex.Block, text: string) }
---@return rexkit.Part
function kit.ui.input(part) end

---A part of a whole, from 0 to 1, as a ring with a name. `smooth` moves it to a new value.
---@param part { [1]: string, value?: number, label?: string, note?: string, color?: string, smooth?: boolean }
---@return rexkit.Part
function kit.ui.ring(part) end

---The same as a bar.
---@param part { [1]?: string, value?: number, label?: string, color?: string, smooth?: boolean }
---@return rexkit.Part
function kit.ui.bar(part) end

---A large number with a name.
---@param part { [1]: string, value?: string|number, note?: string, color?: string }
---@return rexkit.Part
function kit.ui.stat(part) end

---Lines or bars, with the newest value on the right. It finds `max` itself. `count` is how many values fit.
---@param part { values?: number[], series?: { name: string, values: number[], label?: string, color?: string }[], kind?: "bars", name?: string, color?: string, min?: number, max?: number, count?: integer, labels?: string[], format?: fun(value: number): string }
---@return rexkit.Part
function kit.ui.chart(part) end

---Rows that scroll. With `on_move`, the user can drag them to another place. `row` turns an item into text, or a table with `text`, `note`, `value`, `bar` from 0 to 1, `dot` or `color`, `letter`, or `icon`, a PNG file in base64.
---@param part { items: any[], row?: fun(item: any): string|table, selected?: integer, empty?: string, color?: string, on_select?: fun(self: rex.Block, index: integer, item: any), on_open?: fun(self: rex.Block, index: integer, item: any), on_move?: fun(self: rex.Block, from: integer, to: integer) }
---@return rexkit.Part
function kit.ui.list(part) end

---The same with cells. Each item, or what `row` returns, is a list of texts.
---@param part { items: any[], header?: string[], columns?: { width?: number, align?: "right" }[], row?: fun(item: any): string[], selected?: integer, empty?: string, on_select?: fun(self: rex.Block, index: integer, item: any), on_open?: fun(self: rex.Block, index: integer, item: any), on_move?: fun(self: rex.Block, from: integer, to: integer) }
---@return rexkit.Part
function kit.ui.table(part) end

---A button that opens a list of things to do. Each can have its own `on_press`, or `on_select` gets them all.
---@param part { [1]?: string, items: (string|rexkit.Entry)[], off?: boolean, on_select?: fun(self: rex.Block, index: integer, item: any) }
---@return rexkit.Part
function kit.ui.menu(part) end

---One of several, in a list that opens. `row` is as for `list`.
---@param part { items: any[], selected?: integer, title?: string, placeholder?: string, row?: fun(item: any): string|table, on_select?: fun(self: rex.Block, index: integer, item: any) }
---@return rexkit.Part
function kit.ui.select(part) end

---A number between `min` (0) and `max` (1), in steps. `on_done` comes once, when the user lets go.
---@param part { [1]?: string, value?: number, min?: number, max?: number, step?: number, unit?: string, label?: string, color?: string, on_change?: fun(self: rex.Block, value: number), on_done?: fun(self: rex.Block, value: number) }
---@return rexkit.Part
function kit.ui.slider(part) end

---Several lines to type in the block itself. Ctrl+enter calls `on_submit`, and esc leaves.
---@param part { value?: string, title?: string, placeholder?: string, rows?: integer, on_change?: fun(self: rex.Block, text: string), on_submit?: fun(self: rex.Block, text: string) }
---@return rexkit.Part
function kit.ui.textarea(part) end

---Text with headings, lists, code, tables and links.
---@param part string|{ [1]: string, size?: number, color?: string, on_link?: fun(self: rex.Block, link: string) }
---@return rexkit.Part
function kit.ui.markdown(part) end

---A terminal in the block: one of its own with `command`, or the shell without it, or the one of an agent with `of`. Its own closes with the block.
---@param part { command?: string[], cwd?: string, env?: table<string, string>, of?: { session_id: string, block_id: string }, title?: string, rows?: integer, read_only?: boolean, on_exit?: fun(self: rex.Block, code: integer) }
---@return rexkit.Part
function kit.ui.terminal(part) end

---On top of all other parts, which wait. Leave it out of the tree to close it. `on_close` comes with esc and a click beside it.
---@param part { title?: string, width?: number, gap?: number, on_close?: fun(self: rex.Block), [integer]: rexkit.Part|string|false }
---@return rexkit.Part
function kit.ui.dialog(part) end

---A thin line.
---@param part? table
---@return rexkit.Part
function kit.ui.line(part) end

---Nothing. With `grow`, it pushes the others apart.
---@param part? table
---@return rexkit.Part
function kit.ui.space(part) end

---What has no part here. `say` is the same as text.
---@param part { height?: number, say?: string, draw: fun(page: rexkit.Canvas, x: number, y: number, width: number, height: number, colors: rexkit.Colors) }
---@return rexkit.Part
function kit.ui.draw(part) end

---Draws a picture inside the block, in `draw`. It keeps its shape.
---@param self rex.Block
---@param frame rex.Frame
---@param path string A whole path.
---@param at? { x?: integer, y?: integer, width?: integer, height?: integer } In cells. The whole frame without it.
---@return integer? columns
---@return integer|string rows Or why there is none, such as `loading`.
function kit.image(self, frame, path, at) end

---Plays a GIF or a video inside the block, without its sound. Only in `draw`. It needs macOS, or `ffmpeg`.
---@param self rex.Block
---@param frame rex.Frame
---@param path string A whole path.
---@param at? { x?: integer, y?: integer, width?: integer, height?: integer, fps?: number, from?: number, seconds?: number, paused?: boolean, once?: boolean } 12 frames a second of the first 10 seconds, again and again, unless you say so.
---@return integer? columns
---@return integer|string rows Or why there is none, such as `loading`.
function kit.play(self, frame, path, at) end

---Shows a picture that a program keeps drawing, such as a game or a camera. Only in `draw`. The program writes each one to another file, and renames that to `path`.
---@param self rex.Block
---@param frame rex.Frame
---@param path string The whole path of a PNG file.
---@param at? { x?: integer, y?: integer, width?: integer, height?: integer, fps?: number } It looks for a new one 15 times a second, unless you say so, and 30 at most.
---@return integer? columns
---@return integer|string rows Or why there is none, such as `loading`.
function kit.stream(self, frame, path, at) end

---@class rexkit.Shape
---@field fill? string Such as `#ff6f5e`.
---@field radius? number For round corners.
---@field stroke? string
---@field stroke_width? number
---@field opacity? number From 0 to 1.

---@class rexkit.Letters
---@field font? string Such as `Avenir Next`, or several with commas between them. The system's own without it.
---@field size? number In points. 14 without it.
---@field weight? integer From 100 to 900. Bold is 700.
---@field italic? boolean
---@field fill? string
---@field align? "left"|"center"|"right"
---@field width? number Cuts the text off after this.
---@field opacity? number

---@class rexkit.Canvas
---@field width number In points. A cell is 8 points wide.
---@field height number In points. A cell is usually 16 points tall.
local Canvas = {}
---@param x number
---@param y number
---@param width number
---@param height number
---@param o? rexkit.Shape
---@return rexkit.Canvas
function Canvas:rect(x, y, width, height, o) end
---@param x number
---@param y number
---@param radius number
---@param o? rexkit.Shape
---@return rexkit.Canvas
function Canvas:circle(x, y, radius, o) end
---@param x number
---@param y number The line that the letters stand on.
---@param text string|number
---@param o? rexkit.Letters
---@return rexkit.Canvas
function Canvas:text(x, y, text, o) end
---How wide a text will be. It's a guess until the font has been read.
---@param text string|number
---@param o? rexkit.Letters
---@return number
function Canvas:measure(text, o) end
---Adds SVG as it is, such as a path or a gradient.
---@param text string
---@return rexkit.Canvas
function Canvas:svg(text) end
---A place that can be clicked. It shows nothing itself.
---@param x number
---@param y number
---@param width number
---@param height number
---@param run fun(self: rex.Block, x: number, y: number) Gets where the click was, to within a cell.
---@return rexkit.Canvas
function Canvas:button(x, y, width, height, run) end
---Puts it on the screen.
---@return integer? columns
---@return integer|string rows Or why there is none, such as `loading`.
function Canvas:show() end

---A place to draw on freely, with any font. Only in `draw`. Finish with `canvas:show()`.
---@param self rex.Block
---@param frame rex.Frame
---@param at? { x?: integer, y?: integer, width?: integer, height?: integer, name?: string } In cells. Each canvas of a block needs its own `name`.
---@return rexkit.Canvas
function kit.canvas(self, frame, at) end

---Puts a picture behind the whole block. Only in `draw`, before anything else, with a canvas or picture on top.
---@param self rex.Block
---@param frame rex.Frame
---@param picture string? A whole path, or SVG as text. nil takes it away.
---@return boolean ready
---@return string? why Such as `loading`.
function kit.background(self, frame, picture) end

---Runs the button of a canvas that was clicked: `on = { mouse = kit.click }`.
---@param self rex.Block
---@param event rex.MouseEvent
---@return boolean clicked
function kit.click(self, event) end

---Opens files beside the block, in the block that takes their type. Not in `draw`.
---@param self rex.Block
---@param paths string|string[]
---@param options? { with?: string, index?: integer, direction?: "horizontal"|"vertical" }
---@return string? block_id
---@return string? flavor Or the error.
function kit.open(self, paths, options) end

---The blocks that can open a type of file, with the best one first. Not in `draw`.
---@param mime string Such as `text/csv`.
---@return { flavor: string, title: string }[]
function kit.openers(mime) end

---In init.lua, in place of `rex.plugin`, for a block with `opens`, `drops`, `drags`, `ui`, `settings`, `kit.image`, `kit.play`, `kit.stream` or `kit.canvas`. `rexkit install` does it.
---@param options { name: string, module: string, env?: table<string, string>, settings?: table }
---@return boolean can Whether this Rex can open files in it.
function kit.plugin(options) end

---Call this in init.lua, after `rex.plugin`. `rexkit install` does it for you.
function kit.setup() end

---Offers the runtime. `rexkit runtime` does it for you.
function kit.setup_runtime() end
