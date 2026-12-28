-- Uses everything in rexkit.lua. The live test opens it, and reads what it prints.
local kit = require("block_kit.rexkit")
local AGENTS = false -- the test of the runtime changes this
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
    agents = AGENTS and { agents = true } or nil,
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
    if data.agents then
      local agent = data.agents[1]
      seen.agent = agent and agent.app .. " " .. agent.state .. " " .. tostring(agent.message)
      self.cache.agent = agent
      return
    end
    if data.event then seen[key] = data.event
    elseif data.ended then seen[key] = "ended " .. data.ended .. " " .. tostring(data.error ~= nil)
    elseif key ~= "stream" or not seen.stream then seen[key] = data.text:gsub("%s+", " ") end
    if key == "stream" and data.text and not seen.stream:find("two") then
      seen.stream = seen.stream .. data.text:gsub("%s+", " ")
    end
  end,
  accepts = {
    ["kit.ping"] = { title = "Ping", run = function(self, data) self.cache.ping = data.text end },
    ["kit.double"] = { title = "Double", run = function(_, data) return { twice = (data.number or 0) * 2 } end },
  },
  draw = function(self, frame)
    local seen, y = self.cache.seen or {}, 1
    for _, key in ipairs{ "stream", "again", "count", "fails", "ends", "echo", "heard", "agent" } do
      frame:print(1, y, key .. ": " .. tostring(seen[key]))
      y = y + 1
    end
    local live = (self.cache.rexkit_live or {}).stream or {}
    frame:print(1, y + 1, "shared: " .. tostring(live.shared) .. ", reply: " .. tostring(self.cache.reply))
    y = y + 1
    for i, line in ipairs(rex.text.wrap("problem: " .. tostring(self.cache.problem), 60)) do
      frame:print(1, y + i, line)
    end
    frame:print(1, y - 1, "sent: " .. tostring(self.cache.sent) .. ", asked: " .. tostring(self.cache.asked))
  end,
  methods = {
    agent = {
      title = "Agent", description = "Open a program that says it waits for approval.", keys = "a",
      run = function(self)
        for _, session in ipairs(rex.call("session.list", {}).sessions) do
          rex.call("session.new_window", {
            session_id = session.session_id,
            focus = false,
            layout = { block = { flavor = "com.superlogical.terminal.shell", options = {
              command = shell("printf '\\033]7501;state=blocked:app=fake:msg=T2s/\\033\\\\'; sleep 60", ""),
            } } },
          })
        end
      end,
    },
    reply = {
      title = "Reply", description = "Try to answer it.", keys = "r",
      run = function(self)
        local _, err = kit.reply(self.cache.agent, "yes")
        self.cache.reply = err
      end,
    },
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
        local double = kit.receivers(self, "kit.double")[1]
        local answer, err = kit.ask(self, double, { number = 21 })
        local nothing, why = kit.ask(self, found[1], { text = "hi" })
        self.cache.asked = tostring(answer and answer.twice or err) .. " " .. tostring(nothing) .. " " .. tostring(why)
      end,
    },
  },
}
