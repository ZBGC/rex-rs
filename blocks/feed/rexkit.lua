-- RexKit for blocks written in Lua. Version 1.
-- https://github.com/ZBGC/rexkit/blob/main/docs/lua-kit.md (MIT license)
--
-- Copy this file beside your block. It adds what Rex's own functions don't have: programs that
-- keep running and feed the block, and actions that blocks can find in each other.
--
-- It runs in three places: in the block's plugin, in the configuration file, which has to start
-- the background work, and with `rex do`, as that background work.

local kit = { version = 1 }
local MODULE = (...) or ""
local ACTION = "rexkit_live_" .. MODULE:gsub("%.rexkit$", ""):gsub("[^%w_]", "_")
local THIS_FILE = debug.getinfo(1, "S").source:gsub("^@", "")

-- Seconds between two signs of life, and until a helper without them counts as gone.
local BEAT, GONE = 10, 35
-- The most text to hand over at once. A program that prints more loses the oldest.
local MOST = 200000

---------------------------------------------------------------------------------------------------
-- In the background: `rex do rexkit.lua --args JOB`

local function find_session(block_id)
  local sessions = rex.call("session.list", {})
  for _, session in ipairs(sessions and sessions.sessions or {}) do
    -- A script hears only from sessions that it has attached to. A block needs no attaching.
    if rex.args then rex.call("session.attach", { session_id = session.session_id }) end
    local listed = rex.call("session.list_blocks", { session_id = session.session_id })
    for _, block in ipairs(listed and listed.blocks or {}) do
      if block.block_id == block_id then return session.session_id, listed.blocks end
    end
  end
end

local function work(job)
  local source = job.source
  local session
  -- A block that is just being made isn't in the list yet.
  for _ = 1, 50 do
    session = find_session(job.block)
    if session then break end
    rex.sleep(0.1)
  end
  if not session then rex.stop(0) end

  local function call(data)
    return rex.call("block.method", {
      session_id = session,
      block_id = job.block,
      method = "rexkit_live",
      args = { token = job.token, data = rex.json.encode(data) },
    })
  end
  -- Stops when the block is closed, or has started another helper in place of this one.
  local function give(data)
    local reply = call(data)
    if not reply then
      session = find_session(job.block) -- its window may have moved to another session
      reply = session and call(data)
    end
    if not reply or (reply.result or reply).stop then rex.stop(0) end
  end

  local options = { cwd = source.cwd, env = source.env or {}, stdin = source.stdin or nil }
  if not options.env.PATH and rex.exec.login_path then
    options.env.PATH = rex.exec.login_path()
  end
  rex.every(BEAT, function() give({}) end)
  for _, event in ipairs(source.events or {}) do
    rex.on(event, function(ctx, ev)
      give({ event = event, fields = ev, block_id = ctx.block_id, session_id = ctx.session_id })
    end)
  end
  if not source.command then return end

  if source.every then
    local last
    local function look()
      options.timeout = source.timeout or 60
      local result, err = rex.exec(source.command, options)
      local text = result and result.stdout or ""
      local code = result and result.code or -1
      local problem = result and result.stderr or tostring(err)
      if last == code .. text then return end
      last = code .. text
      give({ text = text:sub(-MOST), code = code, error = code ~= 0 and problem or nil })
    end
    look()
    rex.every(source.every, look)
    return
  end

  local pending, errors = "", ""
  options.stdout = function(text) pending = (pending .. text):sub(-MOST) end
  options.stderr = function(text) errors = (errors .. text):sub(-2000) end
  local program, err = rex.exec.start(source.command, options)
  if not program then
    give({ ended = -1, error = tostring(err) })
    rex.stop(0)
  end
  if source.stdin then
    rex.on("block_event", function(ctx, ev)
      local fields = ev.payload or ev.data or ev
      if ctx.block_id == job.block and fields.token == job.token then
        program:write(fields.text)
      end
    end)
  end
  -- Several lines at once, because each call makes the block draw.
  rex.every(source.pace or 0.1, function()
    local running = program:running()
    local whole, rest = pending:match("^(.*\n)(.*)$")
    if not running then whole, rest = pending, "" end
    if whole and whole ~= "" then
      pending = rest
      give({ text = whole })
    end
    if not running then
      local result = program:wait(2)
      give({ ended = result and result.code or -1, error = errors ~= "" and errors or nil })
      rex.stop(0)
    end
  end)
end

if rex.args and rex.args.rexkit_job then
  work(rex.args.rexkit_job)
  return
end

---------------------------------------------------------------------------------------------------
-- In the configuration file

-- Call this once from your plugin's init.lua, after `rex.plugin`: only the configuration can
-- start a program that keeps running.
function kit.setup()
  rex.action{
    name = ACTION,
    title = "RexKit: Work in the Background for " .. MODULE:gsub("%.rexkit$", ""),
    description = "A block does this itself when it needs live data.",
    args = { job = "string" },
    run = function(_, args)
      local dir = os.getenv("REX_BIN_DIR")
      local on_windows = package.config:sub(1, 1) == "\\"
      local program = on_windows and "rex.exe" or "rex"
      if dir then program = dir .. package.config:sub(1, 1) .. program end
      program = os.getenv("REX_BIN") or program
      local job = rex.json.encode({ rexkit_job = rex.json.decode(args.job) })
      local started, err = rex.exec.start(
        { program, "do", "--all", "--autostart=false", THIS_FILE, "--args", job },
        { detach = true }
      )
      if not started then error(err .. ". Set REX_BIN to the path of Rex's program", 0) end
    end,
  }
end

---------------------------------------------------------------------------------------------------
-- In the block

-- Text that is the same for the same table. JSON's order of keys can change.
local function describe(value)
  if type(value) ~= "table" then return type(value) .. ":" .. tostring(value) end
  local parts = {}
  for key, item in pairs(value) do
    parts[#parts + 1] = tostring(key) .. "=" .. describe(item)
  end
  table.sort(parts)
  return "{" .. table.concat(parts, ",") .. "}"
end

local count = 0
local function start(self, key, source, text)
  count = count + 1
  local token = string.format("%s-%d-%d", key, count, math.floor(rex.time.now() * 1000))
  local live = { token = token, text = text, seen = rex.time.now() }
  self.cache.rexkit_live[key] = live
  local job = { block = self.id, token = token, source = source }
  local _, err = rex.call("client.action", { action = ACTION, args = { job = rex.json.encode(job) } })
  if err then live.failed = tostring(err) end
  return live.failed
end

-- Starts what should run and doesn't, and forgets what shouldn't run. Its helper then stops.
local function keep_live(self, spec)
  local sources = spec.live
  if type(sources) == "function" then sources = sources(self) end
  local all = self.cache.rexkit_live or {}
  self.cache.rexkit_live = all
  for key in pairs(all) do
    if not (sources or {})[key] then all[key] = nil end
  end
  local now = rex.time.now()
  for key, source in pairs(sources or {}) do
    local live, text = all[key], describe(source)
    local restart = source.restart == nil and 5 or source.restart
    local due = live and live.ended and restart and now >= live.ended + restart
    if not live or live.text ~= text or due or (not live.ended and now > live.seen + GONE) then
      local failed = start(self, key, source, text)
      if failed then
        all[key].ended = now
        if spec.on_live then
          local hint = "can't start background work: " .. failed
          spec.on_live(self, key, { ended = -1, error = hint })
        end
      end
    end
  end
end

-- Looks at `live` again now. Call it after a change to what `live` returns.
function kit.refresh(self)
  if self.cache.rexkit_refresh then self.cache.rexkit_refresh() end
end

-- Writes to a live program that has `stdin = true`.
function kit.write(self, key, text)
  local live = (self.cache.rexkit_live or {})[key]
  if live and not live.ended then
    self:emit("rexkit_write", { token = live.token, text = text })
  end
end

-- The blocks in this session that take `topic`, or all actions without one. Not for `draw`.
-- Returns a list of { block_id, session_id, label, flavor, topic, title }.
function kit.receivers(self, topic)
  local found = {}
  local session_id, blocks = find_session(self.id)
  for _, block in ipairs(blocks or {}) do
    if block.block_id ~= self.id and block.creator_name ~= "com.superlogical.terminal" then
      local reply = rex.call("block.method", {
        session_id = session_id,
        block_id = block.block_id,
        method = "block_actions",
        args = {},
      })
      reply = reply and (reply.result or reply)
      for _, action in ipairs(reply and reply.actions or {}) do
        if not topic or action.topic == topic then
          found[#found + 1] = {
            block_id = block.block_id,
            session_id = session_id,
            label = block.label,
            flavor = block.flavor,
            topic = action.topic,
            title = action.title,
          }
        end
      end
    end
  end
  return found
end

-- Sends `data` to one of the `kit.receivers`. Returns true, or nil and an error message.
function kit.send(self, receiver, data)
  local reply, err = rex.call("block.method", {
    session_id = receiver.session_id,
    block_id = receiver.block_id,
    method = "block_message",
    args = { topic = receiver.topic, data = rex.json.encode(data), from = self.id },
  })
  if reply then return true end
  return nil, err
end

-- Declares a block, like `rex.block_type`, with three more fields:
--   live     What feeds it: a table of sources, or a function(self) that returns one.
--   on_live  function(self, key, data), called with what they say.
--   accepts  What other blocks can send it: { [topic] = { title, run = function(self, data, from) } }
function kit.block(spec)
  local block, methods = {}, {}
  for key, value in pairs(spec) do block[key] = value end
  for key, value in pairs(spec.methods or {}) do methods[key] = value end
  block.methods, block.live, block.on_live, block.accepts = methods, nil, nil, nil

  if spec.live then
    local function begin(self)
      if self.cache.rexkit_timer then return end
      local function look() keep_live(self, spec) end
      self.cache.rexkit_timer = self:every(1, look)
      self.cache.rexkit_refresh = function() self:after(0, look) end
      self:after(0, look)
    end
    -- In both, because Rex doesn't call `create` for a block that it restores.
    block.create = function(self, ...)
      begin(self)
      if spec.create then return spec.create(self, ...) end
    end
    block.draw = function(self, frame)
      begin(self)
      return spec.draw(self, frame)
    end
    block.events = {}
    for key, value in pairs(spec.events or {}) do block.events[key] = value end
    block.events.rexkit_write = { token = "string", text = "string" }
    methods.rexkit_live = {
      description = "RexKit's background work reports here.",
      args = { token = "string", data = "string" },
      run = function(self, args)
        for key, live in pairs(self.cache.rexkit_live or {}) do
          if live.token == args.token then
            live.seen = rex.time.now()
            local data = rex.json.decode(args.data) or {}
            if data.ended then live.ended = live.seen end
            if next(data) and spec.on_live then spec.on_live(self, key, data) end
            return { stop = false }
          end
        end
        return { stop = true }
      end,
    }
  end

  if spec.accepts then
    methods.block_actions = {
      description = "List what other blocks can send to this one.",
      args = {},
      run = function()
        local actions = {}
        for topic, action in pairs(spec.accepts) do
          actions[#actions + 1] = { topic = topic, title = action.title }
        end
        table.sort(actions, function(a, b) return a.topic < b.topic end)
        return { actions = actions }
      end,
    }
    methods.block_message = {
      description = "Take a message from another block.",
      args = { topic = "string", data = "string", from = "string?" },
      run = function(self, args)
        local action = spec.accepts[args.topic]
        if not action then error("this block doesn't take " .. args.topic, 0) end
        action.run(self, rex.json.decode(args.data) or {}, args.from)
        return { ok = true }
      end,
    }
  end
  rex.block_type(block)
end

return kit
