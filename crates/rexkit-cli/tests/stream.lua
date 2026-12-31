-- A picture that a program keeps drawing. The test looks at its color, and reads what the block shows as text.
local kit = require("block_stream.rexkit")

-- As a program should: to another file first.
local ONE = 'cp "FOLDER/$1.png" FOLDER/now.new && mv FOLDER/now.new FOLDER/now.png'
local function run(self, script, ...)
  kit.work(self, { command = { "/bin/sh", "-c", script, "sh", ... } })
end

kit.block{
  name = "local.stream.block",
  title = "Stream",
  description = "Tries kit.stream.",
  key = function(self, event)
    if event.key == "r" then run(self, ONE, "red") end
    if event.key == "b" then run(self, ONE, "blue") end
    if event.key == "m" then
      for _, stream in pairs(self.cache.rexkit_streams) do self.cache.before = stream.number end
      run(self, 'for i in 1 2 3 4 5 6 7 8; do for one in red blue; do set -- $one; ' .. ONE .. "; sleep 0.15; done; done")
    end
    if event.key == "h" then self.cache.hidden = true end
    self:redraw()
  end,
  draw = function(self, frame)
    local cache = self.cache
    if cache.hidden then
      local left = 0
      for _ in pairs(cache.rexkit_streams) do left = left + 1 end
      frame:print(1, 1, "left: " .. left)
    else
      local columns, rows = kit.stream(self, frame, "FOLDER/now.png", { x = 1, y = 6, width = 10, height = 8, fps = 30 })
      cache.first = cache.first or tostring(columns) .. " " .. tostring(rows)
      cache.shown = tostring(columns) .. " " .. tostring(rows)
    end
    frame:print(1, 2, "none: " .. cache.first)
    frame:print(1, 3, "shown: " .. cache.shown)
    for _, stream in pairs(cache.rexkit_streams) do cache.came = cache.before and stream.number - cache.before end
    frame:print(1, 4, "came: " .. tostring(cache.came))
  end,
}
