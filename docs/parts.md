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

`rexkit install` and `rexkit dev` set the rest up. You need `rexkit` 0.2.12 or later.

## What you get

- **It fits.** The parts share the space of the block, also on a phone. What is too tall scrolls.
- **The mouse and keys work.** Clicks and the wheel do. Tab and shift+tab go from part to part, enter and space press one, and the arrows move in a list. The kit draws the block again after each.
- **It's readable without pictures.** On Windows, or where Rex can't show pictures, the same parts are lines of text, with the same clicks and keys. Agents and scripts get that text from the block's method `block_text`, and in Lua from `kit.text(self)`.
- **One set of colors** for all blocks. [More below](#colors).

`ui` also gets the `size` of the block, with `width` and `height` in points, and `columns` and `rows`. Leave a part out with `condition and ui.text{ ... }`.

Keys that a method of your block has in `keys` go to that method first. Your own `key` and `on.mouse` get what no part took.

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
| `input` | A text with `title` and `value`, and `on_change(self, text)`. It's typed in Rex's own line |
| `ring`, `bar` | A `value` from 0 to 1. `label` replaces the percent. `smooth = true` moves it to a new value |
| `stat` | A large number with a name and a `note` |
| `chart` | `values`, or several `series`. `kind = "bars"` for bars. `count` says how many values fit, `labels` go below, and `format` writes a number |
| `list` | `items`, and `row`, which turns an item into a text or a table. It scrolls |
| `table` | The same with cells, a `header`, and `columns` with `width` and `align` |
| `line`, `space` | A thin line, and nothing. `space{ grow = true }` pushes the others apart |
| `draw` | Your own drawing: `draw(page, x, y, width, height, colors)` gets [a canvas](lua-kit.md#any-font-and-free-layouts). Say the same in text with `say` |

Every part can have:

| | |
| --- | --- |
| `grow` | Takes the space that is left |
| `share` | How much of a row it takes, compared with the others |
| `width`, `height` | A size in points. A cell is 8 points wide and usually 16 tall |
| `pad` | Empty space around it |
| `id` | A name. Give one to a list or a button if what comes before it can change, so that it keeps the focus and its place |

The table that `row` returns for a list can have `text`, `note` for a second line, `value` on the right, `bar` from 0 to 1, `dot` with a color, and `letter` or `icon`, which is a PNG file in base64.

[All options, with their types](kit-functions.md).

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
on = { mouse = function(self, event) kit.mouse(self, event) end },
```

A block can do this once.
