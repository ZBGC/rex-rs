-- A block that asks the user and listens for real, which `live.rs` tries. No app is connected.
local kit = require("block_kit.rexkit")

local function add(self, ...)
  local all = {}
  for i = 1, select("#", ...) do all[i] = tostring((select(i, ...))) end
  self.cache.lines = self.cache.lines or {}
  table.insert(self.cache.lines, table.concat(all, " "))
  self:redraw()
end

local function listen(self, done)
  kit.listen(self, { file = FILE, language = "en-US", progress = function(block) block.cache.progress = true end }, done)
end

kit.block{
  name = "local.kit.block",
  title = "Kit",
  description = "Asks and listens.",
  draw = function(self, frame)
    for i, line in ipairs(self.cache.lines or {}) do frame:print(1, i, line) end
  end,
  key = function(self, event)
    if event.key == "a" then
      kit.prompt(self, { title = "Delete?", items = { "Yes", "No" }, timeout = 5 }, function(block, answer, why) add(block, "asked:", answer, why) end)
      kit.prompt(self, "Name?", function(block, answer, why) add(block, "typed:", answer, why) end)
    elseif event.key == "l" then
      listen(self, function(block, text, err)
        -- Elsewhere than on a Mac, the user's own program writes down what was said. It says where it has to be.
        local program = (err or ""):match("at (/%S+/listen)%.")
        if not program then return add(block, "heard:", text, err, block.cache.progress) end
        rex.fs.write(program, "#!/bin/sh\necho \"Hello from $(basename \"$1\")\"\necho \"in $REXKIT_LANGUAGE\"\n")
        rex.exec({ "/bin/chmod", "+x", program })
        listen(block, function(_, now, problem) add(block, "heard:", now, problem) end)
      end)
    elseif event.key == "s" then
      local job = kit.say(self, "Hello", { done = function(block, err) add(block, "spoke:", err) end })
      add(self, "say:", job.where, job.running())
    end
  end,
}
