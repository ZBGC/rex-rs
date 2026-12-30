-- A block with parts, settings, samples and saved data, which `live.rs` tests with `rexkit test`.
local kit = require("block_kit.rexkit")
local ui = kit.ui

-- As if another version of this block had saved `state`.
local function restore(state)
  return function(self)
    self.state = state
    self.cache.rexkit_refresh, self.cache.rexkit_stuck = nil, nil
    self:redraw()
  end
end

kit.block{
  name = "local.kit.block",
  title = "Kit",
  description = "Every part.",
  version = 3,
  upgrade = {
    [2] = function(state) state.count, state.n = state.n, nil return state end,
    [3] = function(state)
      if state.count == 13 then error("bad luck") end
      state.count = state.count * 10
    end,
  },
  settings = {
    { key = "loud", title = "Loud", value = false },
    { key = "every", title = "Every", value = 5, min = 1, max = 6, unit = "s" },
    { key = "sort", title = "Sort", value = "name", choices = { "name", "date" }, names = { "Name", "Date" } },
    { key = "folder", title = "Folder", value = "", placeholder = "a folder" },
  },
  on_settings = function(self, now) self.cache.told = now.sort end,
  live = { load = { command = { "echo", "real" }, every = 1 } },
  on_live = function(self, key, data) self.cache[key] = data.error or data.text end,
  methods = {
    old = { title = "Old", description = "Old data.", keys = "o", run = restore({ n = 4 }) },
    bad = { title = "Bad", description = "Bad data.", keys = "b", run = restore({ n = 13 }) },
    same = { title = "Same", description = "Today's data.", keys = "s", run = restore({ count = 7, rexkit_version = 3 }) },
  },
  ui = function(self, size)
    local state, now, cache = self.state or {}, kit.settings(self), self.cache
    local function count() state.count = (state.count or 0) + 1 self.state = state end
    return ui.column{
      ui.row{ ui.title{ "Kit" }, ui.badge{ "fine", color = "green" }, ui.space{ grow = true }, ui.tabs{
        items = { "One", "Two" }, selected = cache.tab, on_select = function(self, i) self.cache.tab = i end,
      } },
      "load " .. tostring(cache.load),
      ui.text{ string.format("loud %s, every %d, by %s, told %s", tostring(now.loud), now.every, now.sort, tostring(cache.told)) },
      false,
      ui.row{ ui.button{ "Count", on_press = count }, ui.button{ "Never", off = true, on_press = count },
        "count " .. (state.count or 0) .. " of version " .. tostring(state.rexkit_version) },
      ui.grid{
        ui.card{ ui.ring{ "Ring", value = 0.42, note = "a note" } },
        ui.card{ ui.stat{ "Stat", value = "1,204" } },
        ui.card{ ui.bar{ "Bar", value = 0.3, label = "3 of 10" } },
      },
      ui.line(),
      ui.chart{ name = "Chart", values = { 1, 2.5, 2 }, height = 60 },
      ui.chart{ kind = "bars", height = 60, series = { { name = "in", values = { 3, 1000 } }, { name = "out", values = { 0, 4 } } } },
      ui.list{
        items = { "a", "b", "c" }, selected = cache.row, row = function(one) return { text = one, value = one .. one } end,
        on_select = function(self, i) self.cache.row = i end, on_open = function(self, _, one) self.cache.load = "opened " .. one end,
      },
      ui.table{ header = { "Name", "Size" }, items = { { "x.txt", "2 KB" } }, columns = { false, { align = "right" } } },
      ui.list{ items = {}, empty = "No rows" },
      ui.switch{ "Switch", on = cache.on, on_change = function(self, on) self.cache.on = on end },
      ui.input{ title = "Input", value = cache.typed, on_change = function(self, text) self.cache.typed = text end },
      ui.draw{ height = 10, say = "Drawn", draw = function(page, x, y, width, height) page:rect(x, y, width, height, { fill = "#ffffff" }) end },
      ui.text{ string.format("%d by %d", size.columns, size.rows), wrap = true },
    }
  end,
}
