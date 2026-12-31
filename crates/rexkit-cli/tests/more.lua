-- A block with the parts that open, are typed in and are dragged, which `live.rs` tests with `rexkit test`.
local kit = require("block_kit.rexkit")
local ui = kit.ui

-- Notes what a part said, as text.
local function said(what)
  return function(self, ...)
    local all = {}
    for i = 1, select("#", ...) do all[i] = tostring((select(i, ...))) end
    self.cache.said = what .. " " .. table.concat(all, ",")
  end
end

kit.block{
  name = "local.kit.block",
  title = "Kit",
  description = "Parts that open, are typed in and are dragged.",
  settings = { { key = "loud", title = "Loud", value = false } },
  methods = {
    x = { title = "X", description = "A key that is also typed.", keys = { "x", "ctrl+x" }, run = said("pressed x") },
    ask = {
      title = "Ask", description = "Ask.", keys = "ctrl+p",
      run = function(self) kit.prompt(self, { title = "Color?", items = { { id = "r", title = "Red" }, "Blue" } }, said("asked")) end,
    },
    hear = {
      title = "Hear", description = "Listen.", keys = "ctrl+l",
      run = function(self) kit.listen(self, { language = "en-US" }, said("heard")) end,
    },
    say = { title = "Say", description = "Speak.", keys = "ctrl+s", run = function(self) kit.say(self, "hi", { done = said("spoke") }) end },
  },
  ui = function(self)
    local c = self.cache
    c.list = c.list or { "a", "b", "c" }
    local function close(block) block.cache.open = nil end
    return ui.column{
      ui.row{
        ui.menu{
          "File", on_select = said("menu"),
          items = { { text = "Open", note = "o", on_press = said("open") }, "-", { text = "Gone", off = true }, { text = "Delete", danger = true } },
        },
        ui.select{
          items = { "Red", "Green", "Blue" }, selected = c.color, width = 160, tip = "A color you like",
          on_select = function(block, i, item) block.cache.color = i said("color")(block, i, item) end,
        },
        ui.button{ "Dialog", on_press = function(block) block.cache.open = true end },
        ui.row{ ui.text{ "a row" }, ui.text{ "in a row" } },
      },
      ui.text{ "said: " .. tostring(c.said) },
      ui.slider{
        "Volume", value = c.volume or 40, min = 0, max = 100, step = 5, unit = "%",
        on_change = function(block, value) block.cache.volume = value end, on_done = said("done"),
      },
      ui.list{
        items = c.list, selected = c.row, menu = { "Copy", "Remove" }, on_menu = said("row"),
        on_select = function(block, i) block.cache.row = i end,
        on_move = function(block, from, to)
          table.insert(block.cache.list, to, table.remove(block.cache.list, from))
          said("moved")(block, from, to)
        end,
      },
      ui.row{
        ui.card{ drag = "ticket 7", grow = true, ui.text{ "Drag me" } },
        ui.card{ on_drop = said("dropped"), grow = true, ui.text{ "Drop here" } },
      },
      ui.textarea{
        title = "Notes", value = c.notes, placeholder = "type here", rows = 3,
        on_change = function(block, text) block.cache.notes = text end, on_submit = said("submit"),
      },
      ui.markdown{
        "# Hello\nSome **bold**, *it* and `a*b`, a_b_c, a [link](https://a.b).\n\n- one\n  1. [x] two\n\n> said\n\n```\nlocal x = 1\n```\n"
          .. "| a | b |\n|---|---|\n| 1 | 2 |\n\n---",
        on_link = said("link"),
      },
      SHELL and ui.terminal{ title = "Shell", id = "shell", command = SHELL, rows = 5, on_exit = said("exit") },
      c.open and ui.dialog{
        title = "Sure?", on_close = close,
        ui.text{ "This deletes 3 files.", wrap = true },
        ui.row{
          ui.space{ grow = true },
          ui.button{ "Cancel", on_press = close },
          ui.button{ "Remove all", kind = "primary", on_press = function(block) close(block) said("removed")(block) end },
        },
      },
    }
  end,
}
