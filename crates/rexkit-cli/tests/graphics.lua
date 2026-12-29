-- A canvas, a GIF and a video. The test clicks on its button, and reads what it shows as text.
local kit = require("block_graphics.rexkit")

kit.block{
  name = "local.graphics.block",
  title = "Graphics",
  description = "Tries kit.canvas and kit.play.",
  on = {
    mouse = function(self, event)
      if kit.click(self, event) then return end
      if event.kind == "press" then self.cache.missed = (self.cache.missed or 0) + 1 end
    end,
  },
  draw = function(self, frame)
    local behind = kit.background(self, frame, '<svg xmlns="http://www.w3.org/2000/svg" width="9" height="9"><rect width="9" height="9"/></svg>')
    local page = kit.canvas(self, frame, { width = 20, height = 5 })
    page:rect(0, 0, page.width, page.height, { fill = "#222222", radius = 8 })
    page:text(8, 30, "Hi & <you> é", { font = "Nope, Georgia", italic = true, weight = 700, size = 20, fill = "#fff" })
    page:button(80, 0, 80, page.height, function(block, x) block.cache.clicked = math.floor(x) end)
    local columns, rows = page:show()
    local narrow = page:measure("ii", { size = 20 })
    frame:print(1, 7, "canvas: " .. tostring(columns) .. " " .. tostring(rows))
    frame:print(1, 8, "size: " .. page.width .. " " .. (page.height > 60 and "tall" or "flat"))
    frame:print(1, 9, "letters: " .. tostring(narrow < page:measure("WW", { size = 20 })))
    frame:print(1, 10, "clicked: " .. tostring(self.cache.clicked) .. ", missed: " .. tostring(self.cache.missed))
    for i, path in ipairs{ "CLIP_GIF", "CLIP_MP4" } do
      local wide, tall = kit.play(self, frame, path, { x = 22, y = i * 4 - 3, width = 12, height = 3 })
      frame:print(1, 10 + i, "clip " .. i .. ": " .. tostring(wide) .. " " .. tostring(tall))
    end
    frame:print(1, 15, "behind: " .. tostring(behind))
    -- How many frames each clip has, and that the time goes on.
    local counts, moved = {}, true
    for _, clip in pairs(self.cache.rexkit_clips or {}) do
      counts[#counts + 1], moved = #clip.times, moved and (clip.at > 0 or #clip.times == 0)
    end
    table.sort(counts)
    frame:print(1, 13, "frames: " .. table.concat(counts, " ") .. " " .. tostring(moved))
    local _, missing = kit.play(self, frame, "/none.gif", { x = 60, y = 1, width = 4, height = 2 })
    frame:print(1, 14, "missing: " .. (missing == "loading" and missing or "an error"))
  end,
}
