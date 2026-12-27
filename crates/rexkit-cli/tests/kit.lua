-- Uses everything in rexkit.lua. The live test opens it, and reads what it prints.
local kit = require("block_kit.rexkit")
local WINDOWS = package.config:sub(1, 1) == "\\"
-- Most programs, such as findstr, hold their output back until their input ends.
local ECHO = "while ($null -ne ($line = [Console]::In.ReadLine())) { [Console]::Out.WriteLine($line) }"
local function shell(unix, windows)
  return WINDOWS and { "cmd", "/c", windows } or { "/bin/sh", "-c", unix }
end

kit.block{
  name = "local.kit.block",
  title = "Kit",
  description = "Tests the kit.",
  live = {
    stream = { command = shell("echo one; echo two; sleep 60", "echo one& echo two& ping -n 60 127.0.0.1 >nul") },
    again = { command = shell("echo same", "echo same"), every = 1 },
    fails = { command = { "no-such-program-here" }, restart = false },
    ends = { command = shell("echo bad >&2; exit 3", "echo bad>&2& exit 3"), restart = false },
    echo = { command = WINDOWS and { "powershell", "-NoProfile", "-Command", ECHO } or { "cat" }, stdin = true },
    heard = { events = { "block_created" } },
  },
  on_live = function(self, key, data)
    local seen = self.cache.seen or {}
    self.cache.seen = seen
    if key == "again" then seen.count = (seen.count or 0) + 1 end
    if key == "heard" and data.error then self.cache.problem = data.error end
    if data.event then seen[key] = data.event
    elseif data.ended then seen[key] = "ended " .. data.ended .. " " .. tostring(data.error ~= nil)
    elseif key ~= "stream" or not seen.stream then seen[key] = data.text:gsub("%s+", " ") end
    if key == "stream" and data.text and not seen.stream:find("two") then
      seen.stream = seen.stream .. data.text:gsub("%s+", " ")
    end
  end,
  accepts = {
    ["kit.ping"] = { title = "Ping", run = function(self, data) self.cache.ping = data.text end },
  },
  draw = function(self, frame)
    local seen, y = self.cache.seen or {}, 1
    for _, key in ipairs{ "stream", "again", "count", "fails", "ends", "echo", "heard" } do
      frame:print(1, y, key .. ": " .. tostring(seen[key]))
      y = y + 1
    end
    for i, line in ipairs(rex.text.wrap("problem: " .. tostring(self.cache.problem), 60)) do
      frame:print(1, y + i, line)
    end
    frame:print(1, y, "sent: " .. tostring(self.cache.sent))
  end,
  methods = {
    tell = {
      title = "Write", description = "Write to the program.", keys = "w",
      run = function(self) kit.write(self, "echo", "hello\n") end,
    },
    open = {
      title = "Open", description = "Open a second block.", keys = "o",
      run = function(self)
        for _, session in ipairs(rex.call("session.list", {}).sessions) do
          rex.call("session.new_window", {
            session_id = session.session_id,
            layout = { block = { flavor = "local.kit.block", label = "second" } },
          })
        end
      end,
    },
    send = {
      title = "Send", description = "Send to the second block.", keys = "s",
      run = function(self)
        local found = kit.receivers(self, "kit.ping")
        local ok = found[1] and kit.send(self, found[1], { text = "hi" })
        self.cache.sent = #found .. " " .. tostring(found[1] and found[1].title) .. " " .. tostring(ok)
          .. " " .. #kit.receivers(self, "other")
      end,
    },
  },
}
