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
-- Seconds until the runtime stops when no block needs it.
local IDLE = 20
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

-- Stops a program, and what it started. `kill` alone leaves the children of a detached one.
local function stop_program(program, detached)
  if detached and package.config:sub(1, 1) == "/" then
    local group = "kill -TERM -" .. program.pid .. " 2>/dev/null"
    rex.exec.start({ "/bin/sh", "-c", group }, { detach = true })
  else
    program:kill()
  end
end

-- Runs one source for one block, and calls `done` once it isn't needed any more. Nothing here waits
-- for a program, because that would hold up every other job.
local function run(job, id, shared, watch, done)
  local source, session = job.source, nil
  local timers, program, over = {}, nil, false
  local options = { cwd = source.cwd, env = {}, stdin = source.stdin or nil }
  -- Rex stops what a callback started when the callback ends, unless it's detached.
  options.detach = shared or source.every ~= nil
  for key, value in pairs(source.env or {}) do options.env[key] = value end
  if not options.env.PATH and rex.exec.login_path then
    options.env.PATH = rex.exec.login_path()
  end

  local function every(seconds, task) timers[#timers + 1] = rex.every(seconds, task) end
  local function finish()
    if over then return end
    over = true
    for _, timer in ipairs(timers) do timer:cancel() end
    if program and program:running() then
      stop_program(program, options.detach)
      watch("del", program.pid)
    end
    done()
  end

  local function call(data)
    return session and rex.call("block.method", {
      session_id = session,
      block_id = job.block,
      method = "rexkit_live",
      args = { token = job.token, data = rex.json.encode(data), helper = id },
    })
  end
  -- Stops when the block is closed, or has another helper in place of this one.
  local function give(data)
    if over then return end
    local reply = call(data)
    if not reply then
      session = find_session(job.block) -- its window may have moved to another session
      reply = call(data)
    end
    if not reply or (reply.result or reply).stop then finish() end
  end

  -- Starts the program once. `ended` gets its exit code, and what it wrote to stderr.
  local function launch(on_text, ended)
    local pending, errors, began = "", "", rex.time.monotonic()
    options.stdout = function(text) pending = (pending .. text):sub(-MOST) end
    options.stderr = function(text) errors = (errors .. text):sub(-2000) end
    local err
    program, err = rex.exec.start(source.command, options)
    if not program then return ended(-1, tostring(err), "") end
    local mine, timer = program, nil
    watch("add", mine.pid)
    -- Several lines at once, because each call makes the block draw.
    timer = rex.every(source.pace or 0.1, function()
      local running = mine:running()
      if on_text then
        local whole, rest = pending:match("^(.*\n)(.*)$")
        if not running then whole, rest = pending, "" end
        if whole and whole ~= "" then
          pending = rest
          on_text(whole)
        end
      end
      if not running then
        timer:cancel()
        watch("del", mine.pid)
        local result = mine:wait(2)
        ended(result and result.code or -1, errors, pending)
      elseif source.every and rex.time.monotonic() - began > (source.timeout or 60) then
        stop_program(mine, options.detach)
      end
    end)
    timers[#timers + 1] = timer
  end

  give({}) -- claims the job
  if over then return finish end
  every(BEAT, function() give({}) end)
  if source.command and source.every then
    local last
    local function look()
      if program and program:running() then return end
      launch(nil, function(code, errors, text)
        if last == code .. text then return end
        last = code .. text
        give({ text = text, code = code, error = code ~= 0 and errors or nil })
      end)
    end
    look()
    every(source.every, look)
  elseif source.command then
    launch(function(text) give({ text = text }) end, function(code, errors)
      give({ ended = code, error = errors ~= "" and errors or nil })
      finish()
    end)
  end
  return finish, give, function(text) if program then program:write(text) end end
end

-- Rex doesn't stop detached programs, so this does once its input ends: when the runtime stops, also
-- if it crashed or Rex is gone. It gets a line for each program that starts or ends.
local WATCHDOG = [[
trap '' HUP INT TERM
all=
while read -r what pid; do
  rest=
  for one in $all; do [ "$one" = "$pid" ] || rest="$rest $one"; done
  all=$rest
  [ "$what" = add ] && all="$all $pid"
done
for one in $all; do kill -TERM "-$one" 2>/dev/null || kill -TERM "$one" 2>/dev/null; done
]]

-- What a script hears has to be said while it loads, so the shared helper listens to all of these.
local EVENTS = {
  "window_created", "window_closed", "window_label_changed", "active_window_changed",
  "block_created", "block_closed", "block_owner_changed", "session_label_changed",
  "session_view_changed", "client_connected", "client_disconnected", "client_connection_changed",
  "creator_changed", "terminal.child_exited", "terminal.pwd_changed", "terminal.title_changed",
  "terminal.bell", "terminal.process_changed", "terminal.ports_changed", "terminal.size_changed",
  "terminal.selection_copied", "terminal.url_clicked", "terminal.desktop_notification",
  "terminal.progress_report", "terminal.clipboard_written", "terminal.program_status_changed",
  "terminal.program_status_removed", "terminal.program_resume_changed", "session_created",
  "session_destroyed", "client_joined", "client_left", "client_changed", "keymap_changed",
  "hosts_changed", "tailscale_status_changed",
}

-- A helper for one block's source.
local function work_alone(job)
  -- A block that is just being made isn't in the list yet.
  for _ = 1, 50 do
    if find_session(job.block) then break end
    rex.sleep(0.1)
  end
  local id = "own-" .. job.token
  local _, give, write
  for _, event in ipairs(job.source.events or {}) do
    rex.on(event, function(ctx, ev)
      if give then
        give({ event = event, fields = ev, block_id = ctx.block_id, session_id = ctx.session_id })
      end
    end)
  end
  rex.on("block_event", function(ctx, ev)
    local fields = ev.payload or ev.data or ev
    if write and ctx.block_id == job.block and ev.name == "rexkit_write" and fields.token == job.token then
      write(fields.text)
    end
  end)
  _, give, write = run(job, id, false, function() end, function() rex.stop(0) end)
end

-- The runtime: one helper for the sources of every block, also of different plugins.
local function serve()
  local id = "runtime-" .. rex.time.now()
  local watchdog = rex.exec.start({ "/bin/sh", "-c", WATCHDOG }, { detach = true, stdin = true })
  if not watchdog then rex.stop(1) end
  local function watch(what, pid) watchdog:write(what .. " " .. pid .. "\n") end
  local jobs, attached, idle, known = {}, {}, rex.time.monotonic(), {}
  local function attach()
    local listed = rex.call("session.list", {})
    if not listed then -- Rex is gone
      for _, job in pairs(jobs) do if job.stop then job.stop() end end
      rex.stop(0)
    end
    for _, session in ipairs(listed.sessions or {}) do
      if not attached[session.session_id] then
        attached[session.session_id] = true
        rex.call("session.attach", { session_id = session.session_id })
      end
    end
  end
  for _, event in ipairs(EVENTS) do
    known[event] = pcall(rex.on, event, function(ctx, ev)
      for _, job in pairs(jobs) do
        if job.give and job.events[event] then
          job.give({ event = event, fields = ev, block_id = ctx.block_id, session_id = ctx.session_id })
        end
        if event == "block_closed" and job.block == ev.block_id and job.stop then job.stop() end
      end
    end)
  end
  rex.on("block_event", function(ctx, ev)
    local fields = ev.payload or ev.data or ev
    if ev.name == "rexkit_write" then
      local job = jobs[fields.token]
      if job and job.block == ctx.block_id and job.write then job.write(fields.text) end
    elseif ev.name == "rexkit_want" and not jobs[fields.token] then
      local wanted = rex.json.decode(fields.job)
      if not wanted or wanted.block ~= ctx.block_id then return end
      local job = { block = wanted.block, events = {} }
      for _, event in ipairs(wanted.source.events or {}) do
        if not known[event] then return end -- the block then starts a helper of its own
        job.events[event] = true
      end
      jobs[fields.token] = job
      job.stop, job.give, job.write = run(wanted, id, true, watch, function()
        jobs[fields.token] = nil
        idle = rex.time.monotonic()
      end)
    end
  end)
  rex.after(0, attach)
  rex.every(1, function()
    attach()
    if not next(jobs) and rex.time.monotonic() - idle > IDLE then rex.stop(0) end
  end)
end

if rex.args and rex.args.rexkit_job then
  work_alone(rex.args.rexkit_job)
  return
elseif rex.args and rex.args.rexkit_runtime then
  serve()
  return
end

---------------------------------------------------------------------------------------------------
-- In the configuration file

local RUNTIME = "rexkit_runtime"

local function start_helper(args)
  local dir = os.getenv("REX_BIN_DIR")
  local on_windows = package.config:sub(1, 1) == "\\"
  local program = on_windows and "rex.exe" or "rex"
  if dir then program = dir .. package.config:sub(1, 1) .. program end
  program = os.getenv("REX_BIN") or program
  local started, err = rex.exec.start(
    { program, "do", "--all", "--autostart=false", THIS_FILE, "--args", rex.json.encode(args) },
    { detach = true }
  )
  if not started then error(err .. ". Set REX_BIN to the path of Rex's program", 0) end
  return started
end

-- Call this once from your plugin's init.lua, after `rex.plugin`: only the configuration can
-- start a program that keeps running.
function kit.setup()
  rex.action{
    name = ACTION,
    title = "RexKit: Work in the Background for " .. MODULE:gsub("%.rexkit$", ""),
    description = "A block does this itself when it needs live data.",
    args = { job = "string" },
    run = function(_, args) start_helper({ rexkit_job = rex.json.decode(args.job) }) end,
  }
end

-- Offers one helper to every block with this kit, in place of one for each source. Call it once in
-- the whole configuration.
function kit.setup_runtime()
  -- Not on Windows yet, where nothing would stop its programs after a crash.
  if package.config:sub(1, 1) == "\\" then return end
  local helper
  rex.action{
    name = RUNTIME,
    title = "RexKit: Start the Runtime",
    description = "Blocks do this themselves when they need live data.",
    run = function()
      if not (helper and helper:running()) then helper = start_helper({ rexkit_runtime = true }) end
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
  local job = rex.json.encode({ block = self.id, token = token, source = source })
  local live = { token = token, text = text, seen = rex.time.now() }
  self.cache.rexkit_live[key] = live
  local function alone()
    local _, err = rex.call("client.action", { action = ACTION, args = { job = job } })
    return err and tostring(err)
  end
  -- The runtime if there is one, or else a helper for only this source.
  local _, missing = rex.call("client.action", { action = RUNTIME, args = {} })
  if missing then return alone() end
  local tries = 0
  local function ask()
    if live.helper or self.cache.rexkit_live[key] ~= live then return end
    tries = tries + 1
    if tries > 20 then return alone() end
    self:emit("rexkit_want", { token = token, job = job })
    self:after(0.25, ask)
  end
  self:after(0, ask)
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
    block.events.rexkit_want = { token = "string", job = "string" }
    methods.rexkit_live = {
      description = "RexKit's background work reports here.",
      args = { token = "string", data = "string", helper = "string?" },
      run = function(self, args)
        for key, live in pairs(self.cache.rexkit_live or {}) do
          if live.token == args.token then
            -- Only the first helper that takes the job keeps it.
            live.helper = live.helper or args.helper
            if live.helper ~= args.helper then return { stop = true } end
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
