# Ready-made parts

Cards, lists, charts, buttons and more, so that you don't draw them yourself.

![A block with rings, a large number, bars, a chart, a list and buttons](images/parts.webp)

In place of `draw`, return them from `ui`:

```lua
local kit = require("block_my_block.rexkit")
local ui = kit.ui

kit.block{
  name = "com.example.build.block",
  title = "Build",
  description = "Shows the last builds.",

  ui = function(self)
    return ui.column{
      ui.row{
        ui.title{ "Builds", grow = true },
        ui.button{ "Run", kind = "primary", on_press = function(self) start(self) end },
      },
      ui.grid{
        ui.card{ ui.ring{ "Passed", value = 0.92, color = "green" } },
        ui.card{ ui.stat{ "Today", value = 14, note = "+3" } },
      },
      ui.card{
        title = "Latest", grow = true,
        ui.list{
          grow = true, items = self.cache.builds, selected = self.cache.row,
          row = function(build) return { text = build.name, value = build.time, dot = build.ok and "green" or "red" } end,
          on_select = function(self, i) self.cache.row = i end,
        },
      },
    }
  end,
}
```

`rexkit install` and `rexkit dev` set the rest up. You need `rexkit` 0.2.13 or later for all of them.

## What you get

- **It fits.** The parts share the space of the block, also on a phone. What is too tall scrolls.
- **The mouse and keys work.** Clicks and the wheel do. Tab and shift+tab go from part to part, enter and space press one, and the arrows move in a list. The kit draws the block again after each.
- **It's readable without pictures.** On Windows, where only [`kit.image`](lua-kit.md#pictures) shows pictures, or where Rex can't show any, the same parts are lines of text, with the same clicks and keys. Agents and scripts get that text from the block's method `block_text`, and in Lua from `kit.text(self)`.
- **One set of colors** for all blocks. [More below](#colors).

`ui` also gets the `size` of the block, with `width` and `height` in points, and `columns` and `rows`. Leave a part out with `condition and ui.text{ ... }`.

Keys that a method of your block has in `keys` go to that method first, except [while the user types](#type-in-the-block). Your own `key` and `on.mouse` get what no part took.

## All parts

| Part | |
| --- | --- |
| `column` | Parts below each other, with `gap` points between them |
| `row` | Parts beside each other. Below `stack` points of width, they go below each other. What doesn't fit goes on in the next line |
| `grid` | Parts of the same size, as many beside each other as fit with `min` points each |
| `card` | A box around parts, with a `title` and a `note`. `selected` gives it a border, and `on_press` makes it a button |
| `text`, `title` | Text with `size`, `weight`, `color` and `align`. `wrap = true` uses several lines |
| `badge` | A short text in a colored shape |
| `button` | `on_press`, and `kind`: `"primary"` or `"danger"`. `off = true` for one that can't be used now |
| `switch` | `on`, and `on_change(self, on)` |
| `tabs` | `items`, `selected`, and `on_select(self, index)` |
| `slider` | A number, with `value`, `min`, `max`, `step` and `unit`. `on_change(self, value)` comes with each step, and `on_done` once the user lets go |
| `select` | One of `items`, in a list that opens. `selected`, and `on_select(self, index, item)` |
| `menu` | A button that opens [things to do](#menus) |
| `input` | A text with `title` and `value`, and `on_change(self, text)`. It's typed in Rex's own line |
| `textarea` | Several lines, [typed in the block](#type-in-the-block) |
| `ring`, `bar` | A `value` from 0 to 1. `label` replaces the percent. `smooth = true` moves it to a new value |
| `stat` | A large number with a name and a `note` |
| `chart` | `values`, or several `series`. `kind = "bars"` for bars. `count` says how many values fit, `labels` go below, and `format` writes a number |
| `list` | `items`, and `row`, which turns an item into a text or a table. It scrolls |
| `table` | The same with cells, a `header`, and `columns` with `width` and `align` |
| `markdown` | A text with headings, lists, code, tables and links. `on_link(self, link)` makes the links work |
| `terminal` | [A live terminal](#a-terminal-inside) |
| `dialog` | [On top of all others](#dialogs) |
| `line`, `space` | A thin line, and nothing. `space{ grow = true }` pushes the others apart |
| `draw` | Your own drawing: `draw(page, x, y, width, height, colors)` gets [a canvas](lua-kit.md#any-font-and-free-layouts). Say the same in text with `say` |

Every part can have:

| | |
| --- | --- |
| `grow` | Takes the space that is left |
| `share` | How much of a row it takes, compared with the others |
| `width`, `height` | A size in points. A cell is 8 points wide and usually 16 tall |
| `pad` | Empty space around it |
| `tip` | Explains it. It shows while the part has the keyboard focus, or after a right-click: Rex doesn't tell a block where the mouse is until a button is pressed |
| `menu`, `on_menu` | [Things to do](#menus) after a right-click, or shift+f10 |
| `drag`, `on_drop` | [Can be dragged](#drag-things-around), or takes what is |
| `id` | A name. Give one to a list or a button if what comes before it can change, so that it keeps the focus and its place |

The table that `row` returns for a list can have `text`, `note` for a second line, `value` on the right, `bar` from 0 to 1, `dot` with a color, and `letter` or `icon`, which is a PNG file in base64.

[All options, with their types](kit-functions.md).

![A dialog, a menu of a row, and a text that is being typed](images/more-parts.webp)

## Dialogs

```lua
self.cache.asking and ui.dialog{
  title = "Delete 3 files?",
  on_close = function(self) self.cache.asking = false end,
  ui.text{ "You can't undo this.", wrap = true },
  ui.row{
    ui.space{ grow = true },
    ui.button{ "Keep", on_press = function(self) self.cache.asking = false end },
    ui.button{ "Delete", kind = "danger", on_press = delete },
  },
}
```

Put it anywhere in the tree. It's there as long as you return it, and what is below gets no keys or clicks. `on_close` comes with esc, the cross, and a click beside it. Leave `on_close` out if the user has to choose.

To ask on the user's phone too, use [`kit.prompt`](talk.md#ask-on-any-device).

## Menus

```lua
ui.menu{
  "File",
  items = {
    { text = "Open", note = "o", on_press = open },
    "-",
    { text = "Delete", danger = true, on_press = delete },
  },
}
```

`"-"` is a line, and `off = true` is for what can't be chosen now. In place of an `on_press` for each, `on_select(self, index, item)` gets them all.

Any part can have the same list as its `menu`, for the right mouse button. In a list, the click first selects the row, so `on_menu` can use the selected one:

```lua
ui.list{
  items = files, selected = self.cache.row, on_select = select,
  menu = { "Rename", "Copy" },
  on_menu = function(self, _, what) act(self, what, files[self.cache.row]) end,
}
```

## Drag things around

With `on_move`, the user can sort a list with the mouse, or with alt+up and alt+down:

```lua
ui.list{
  items = self.state.tasks, selected = self.cache.row, on_select = select,
  on_move = function(self, from, to)
    table.insert(self.state.tasks, to, table.remove(self.state.tasks, from))
    self.state = self.state
  end,
}
```

Between parts, one has `drag`, which can be any value, and another has `on_drop`, which gets it:

```lua
ui.card{ drag = task, drag_label = task.name, ui.text{ task.name } },
ui.card{ title = "Done", on_drop = function(self, task) finish(self, task) end },
```

Offer the same in another way, such as in a `menu`, because not everybody can drag. For files to and from other programs, see [`drops` and `drags`](lua-kit.md#opening-files).

## Type in the block

```lua
ui.textarea{
  title = "Message", value = self.cache.message, rows = 5, placeholder = "Ctrl+enter sends",
  on_change = function(self, text) self.cache.message = text end,
  on_submit = function(self, text) send(self, text) end,
}
```

A click or tab starts it, and esc or tab leaves. Pasting works, and so do the usual keys: home and end, alt+left for a word, ctrl+u and ctrl+k to delete a line.

While the user types, all keys go to the text, also those of your methods. The kit finds `ui.textarea` and `ui.terminal` in the file that calls `kit.block`. If yours are in another file, say `types = true` in `kit.block`.

## A terminal inside

```lua
ui.terminal{ title = "Tests", command = { "npm", "test", "--", "--watch" }, cwd = self.state.dir, rows = 14 }
```

This is a real Rex terminal, with its colors, that you can type in. Without `command`, it's the user's shell. A click or enter starts typing, and ctrl+] leaves. `read_only = true` only shows it, and `on_exit(self, code)` comes when the program ends.

It goes on while the block doesn't show it, such as in another tab, and closes when the block does. The kit keeps a small program running for that, and Rex lists the terminal as a detached block.

`of` shows a terminal that is already there, such as [an agent's](lua-kit.md#coding-agents): `ui.terminal{ of = agent, read_only = true }`. Without `read_only`, what the user types goes to the agent.

What it can't do yet: scroll back, and give clicks to the program.

## Colors

Give a color as a name: `accent`, `blue`, `green`, `amber`, `violet`, `red`, or `ink` and `soft` for text. `#ff6f5e` works too, but then the user can't change it.

Cards and lines are a little white on top of what is behind them, so Rex's own background shows. The user can change the colors of all blocks at once:

```bash
rexkit colors light                 # for a light background
rexkit colors accent=#ff6f5e        # other buttons, rings and bars
rexkit colors reset
```

`kit.colors()` returns them for your own drawing. Rex doesn't tell a block which theme it has, so the kit can't choose `light` by itself.

Don't let a color say something alone. The kit's own blue, green, amber, violet and red are apart enough for most color-blind people in this order, but a word is clearer.

## In a part of a block

If your block draws the rest itself, `kit.show` puts parts in one place of it:

```lua
draw = function(self, frame)
  frame:print(1, 1, "My block")
  kit.show(self, frame, ui.card{ ui.text{ "Hello" } }, { y = 3 })
end,
key = function(self, event) kit.press(self, event) end,
on = {
  mouse = function(self, event) kit.mouse(self, event) end,
  paste = function(self, event) kit.paste(self, event) end,
},
```

A block can do this once.
