-- Uses everything in rexkit.lua. The live test opens it, and reads what it prints.
local kit = require("block_kit.rexkit")
local PLACE = "/" -- something to drag that every system has
local AGENTS = false -- the test of the runtime changes this
local WINDOWS = package.config:sub(1, 1) == "\\"
-- Most programs, such as findstr, hold their output back until their input ends.
local ECHO = "while ($null -ne ($line = [Console]::In.ReadLine())) { [Console]::Out.WriteLine($line) }"
-- More than Rex lets a block do or hand over at once.
local HEAVY = [[
  print("began")
  local start, n = os.clock(), 0
  while os.clock() - start < rex.args.seconds do n = n + 1 end
  for _ = 1, 3000 do print(("x"):rep(999)) end
]]
local PNG = "\137\80\78\71\13\10\26\10\0\0\0\13\73\72\68\82\0\0\0\1\0\0\0\1\8\2\0\0\0\144\119\83\222"
  .. "\0\0\0\12\73\68\65\84\120\156\99\248\207\192\0\0\3\1\1\0\201\254\146\239\0\0\0\0\73\69"
  .. "\78\68\174\66\96\130"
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
  opens = { "text/csv", "application/vnd.x+y" },
  drops = { "file" },
  drags = function(_, at) return at.x == 5 and PLACE or nil end,
  on_open = function(self, items, at)
    if items[items.index].name:find("no.csv", 1, true) then return false end
    local where = at and at.x .. "x" .. at.y or "opened"
    self.cache.opened = (self.cache.opened or "") .. " " .. items[items.index].name .. " " .. where
  end,
  accepts = {
    ["kit.opened"] = { title = "Opened", run = function(self) return { text = self.cache.opened } end },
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
    local work = self.cache.work or {}
    frame:print(1, 17, "work: " .. tostring(work.heavy) .. ", " .. tostring(work.progress))
    frame:print(1, 18, "late: " .. tostring(work.late))
    frame:print(1, 19, "failed: " .. tostring(work.failed) .. ", canceled: " .. tostring(work.canceled))
    if self.cache.png then
      local columns, rows = kit.image(self, frame, self.cache.png, { x = 60, y = 12, width = 6, height = 2 })
      frame:print(1, 22, "inside: " .. tostring(columns) .. " " .. tostring(rows))
    end
    frame:print(1, 24, "sound: " .. tostring(self.cache.sound))
    frame:print(1, 21, "file: " .. tostring(self.cache.file))
    frame:print_right(23, "kit " .. kit.version)
    frame:print(1, 23, "with: " .. tostring(self.cache.openers))
    frame:print(1, 20, "image: " .. tostring(self.cache.image))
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
    work = {
      title = "Work", description = "Run slow work.", keys = "k",
      run = function(self)
        local work = { canceled = "never called" }
        self.cache.work = work
        kit.work(self, {
          lua = HEAVY, args = { seconds = 2 },
          progress = function(_, text) work.progress = work.progress or text:match("^%w+") end,
        }, function(_, result)
          work.heavy = #result.text .. " " .. result.code .. " " .. tostring(result.error)
        end)
        local slow = shell("sleep 60", "ping -n 60 127.0.0.1 >nul")
        kit.work(self, { command = slow, timeout = 1 }, function(_, result) work.late = result.error end)
        kit.work(self, { command = shell("echo no >&2; exit 4", "echo no>&2& exit 4") }, function(_, result)
          work.failed = result.code .. " " .. result.error:match("%w+")
        end)
        local job = kit.work(self, { command = slow }, function() work.canceled = "called" end)
        self:after(1.5, function()
          job.cancel()
          work.canceled = work.canceled .. " " .. tostring(job.running())
        end)
      end,
    },
    file = {
      title = "File", description = "Open files as the file browser does.", keys = "f",
      run = function(self)
        local dir = os.tmpname()
        os.remove(dir)
        local function open(name)
          local path = dir .. name
          local file = io.open(path, "wb")
          file:write("a,b\n1,2\n")
          file:close()
          local item = { kind = "file", path = path, name = name }
          local reply, err = rex.call("session.open_items", {
            session_id = self.cache.session, opener = self.id, items = { item },
          })
          os.remove(path)
          if not reply then return tostring(err) end
          return reply.flavor:match("%w+%.%w+$"), reply.block_id, item
        end
        self.cache.session = kit.receivers(self, "kit.opened")[1].session_id
        local flavor, block_id, item = open("yes.csv")
        local _, with = kit.open(self, os.getenv("REXKIT_IMAGES") or os.getenv("TEMP"), {
          with = "com.superlogical.viewer.file",
        })
        local openers = {}
        for i, one in ipairs(kit.openers("text/csv")) do openers[i] = one.flavor:match("%w+%.%w+$") end
        self.cache.openers = tostring(with):match("%w+%.%w+$") .. " of " .. table.concat(openers, ", ")
        self.cache.file = flavor .. ", " .. open("no.csv")
        if flavor ~= "kit.block" then return end
        for _, one in ipairs(kit.receivers(self, "kit.opened")) do
          if one.block_id == block_id then
            rex.call("block.method", {
              session_id = one.session_id, block_id = block_id, method = "drop",
              args = { items = { item }, at = { x = 4, y = 7 } },
            })
            local dragged = rex.call("block.method", {
              session_id = one.session_id, block_id = block_id, method = "drag", args = { at = { x = 4, y = 0 } },
            })
            local drag = (dragged.result or dragged).items[1]
            self.cache.file = self.cache.file .. ", " .. drag.kind .. " " .. drag.path
            local text = kit.ask(self, one).text:gsub("%S*yes", "yes")
            self.cache.file = self.cache.file .. "," .. text
          end
        end
      end,
    },
    image = {
      title = "Image", description = "Show a picture.", keys = "i",
      run = function(self)
        local inside = os.tmpname()
        local png = io.open(inside, "wb")
        png:write(PNG)
        png:close()
        self.cache.png = inside
        local path = os.tmpname() .. ".bmp"
        local file = io.open(path, "wb")
        -- One red pixel.
        file:write("BM\58\0\0\0\0\0\0\0\54\0\0\0\40\0\0\0\1\0\0\0\1\0\0\0\1\0\24\0",
          ("\0"):rep(24), "\0\0\255\0")
        file:close()
        local first, err = kit.show_image(self, path)
        local again = kit.show_image(self, { path, path }, { index = 2 })
        local _, missing = kit.show_image(self, path .. "none")
        local _, relative = kit.show_image(self, "a.png")
        self.cache.image = tostring(err) .. " " .. tostring(first ~= nil and first == again) .. " "
          .. tostring(missing ~= nil) .. " " .. relative:match("^[%w ]+")
        -- Rex draws a block that nobody is looking at once it gets a key.
        for _, session in ipairs(rex.call("session.list", {}).sessions) do
          rex.call("block.event", {
            session_id = session.session_id, block_id = first,
            event = { type = "key", payload = { key = "f12", action = "press" } },
          })
        end
        self:after(1, function()
          for _, session in ipairs(rex.call("session.list", {}).sessions) do
            local shown, problem = rex.call("block.method", {
              session_id = session.session_id, block_id = first, method = "show_view", args = { view = "image" },
            })
            self.cache.image = self.cache.image .. (shown and " shown" or " " .. tostring(problem))
          end
          os.remove(path)
        end)
      end,
    },
    tell = {
      title = "Write", description = "Write to the program.", keys = "w",
      run = function(self)
        kit.write(self, "echo", "hello\n")
        local path = os.tmpname()
        io.open(path, "wb"):close()
        local _, off = kit.sound({ options = { sound = false } }, "done")
        self.cache.sound = table.concat({
          tostring(kit.sound(self, "done")), tostring(kit.sound(self, path)), off:match("%w+$"),
          tostring(kit.sound(self, "no-such-sound")), tostring(kit.sound(self, path .. "none")),
        }, " ")
        os.remove(path)
      end,
    },
    second = {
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
