-- RexKit for blocks written in Lua. Version 4.
-- https://github.com/ZBGC/rexkit/blob/main/docs/lua-kit.md (MIT license)
--
-- Copy this file beside your block. It adds what Rex's own functions don't have: programs that
-- keep running and feed the block, slow work, pictures, and actions that blocks can find in each other.
--
-- It runs in three places: in the block's plugin, in the configuration file, which has to start
-- the background work, and with `rex do`, as that background work.
---@diagnostic disable

local kit = { version = 4 }
local MODULE = (...) or ""
local ACTION = "rexkit_live_" .. MODULE:gsub("%.rexkit$", ""):gsub("[^%w_]", "_")
local WINDOWS = package.config:sub(1, 1) == "\\"
local THIS_FILE = debug.getinfo(1, "S").source:gsub("^@", "")

-- Seconds between two signs of life, and until a helper without them counts as gone.
local BEAT, GONE = 10, 35
-- The same for the runtime, which has only one process for all blocks.
local RUNTIME_BEAT, RUNTIME_GONE = 2, 7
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
  if detached and WINDOWS then
    rex.exec.start({ "taskkill", "/T", "/F", "/PID", tostring(program.pid) }, { detach = true })
  elseif detached then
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
  local file, path -- what `kit.work` got so far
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
    if file then file:close() end
    if path then os.remove(path) end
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
    options.stdout = function(text)
      if file then file:write(text) end
      if on_text or not file then pending = (pending .. text):sub(-MOST) end
    end
    options.stderr = function(text) errors = (errors .. text):sub(-2000) end
    local err
    program, err = rex.exec.start(source.command, options)
    if not program then return ended(-1, tostring(err), "") end
    local mine, timer, late = program, nil, false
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
        ended(result and result.code or -1, errors, pending, late)
      elseif rex.time.monotonic() - began > (source.timeout or source.every and 60 or math.huge) then
        late = true
        stop_program(mine, options.detach)
      end
    end)
    timers[#timers + 1] = timer
  end

  give({}) -- claims the job
  if over then return finish end
  every(shared and RUNTIME_BEAT or BEAT, function() give({}) end)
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
  elseif source.work then
    -- Through a file, because a block takes at most 1 MiB at once, and only text.
    path = os.tmpname()
    local err
    file, err = io.open(path, "wb")
    if not file then
      give({ ended = -1, error = tostring(err) })
      finish()
      return finish
    end
    launch(source.progress and function(text) give({ text = text }) end, function(code, errors, _, late)
      file:close()
      file = nil
      if late then code, errors = -1, "it took longer than " .. source.timeout .. " seconds" end
      if code ~= 0 and errors == "" then errors = "it ended with code " .. code end
      give({ ended = code, error = code ~= 0 and errors or nil, path = path })
      finish()
    end)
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

local WATCHDOG_WINDOWS = [[
$all = @{}
while ($null -ne ($line = [Console]::In.ReadLine())) {
  $what, $id = $line.Trim() -split ' '
  if ($what -eq 'add') { $all[$id] = 1 } else { $all.Remove($id) }
}
foreach ($id in $all.Keys) { taskkill /T /F /PID $id 2>$null | Out-Null }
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
  local stop, give, write
  for _, event in ipairs(job.source.events or {}) do
    rex.on(event, function(ctx, ev)
      if give then
        give({ event = event, fields = ev, block_id = ctx.block_id, session_id = ctx.session_id })
      end
    end)
  end
  rex.on("block_event", function(ctx, ev)
    local fields = ev.payload or ev.data or ev
    if ctx.block_id ~= job.block or fields.token ~= job.token then return end
    if ev.name == "rexkit_write" and write then write(fields.text) end
    if ev.name == "rexkit_stop" and stop then stop() end
  end)
  stop, give, write = run(job, id, false, function() end, function() rex.stop(0) end)
end

-- Follows every coding agent, and any other program that reports its status to Rex. It looks at
-- everything once, and then only at what changed.
local URGENCY = { blocked = 5, error = 4, working = 3, done = 2, idle = 1 }
local function follow_agents()
  local agents = {}
  local self = { agents = agents, changed = true }

  function self.forget(block_id)
    if agents[block_id] then agents[block_id], self.changed = nil, true end
  end

  function self.look(session_id, block_id, label)
    local function ask(method, args)
      local reply = rex.call("block.method", {
        session_id = session_id, block_id = block_id, method = method, args = args or {},
      })
      return reply and (reply.result or reply) or {}
    end
    -- A program can report several, such as one for each subagent. The most urgent one counts.
    local top, root
    for _, record in ipairs(ask("program_status").records or {}) do
      if not record.id then root = record end
      if not top or (URGENCY[record.state] or 0) > (URGENCY[top.state] or 0) then top = record end
    end
    if not top then return self.forget(block_id) end
    root = root or top
    local old = agents[block_id]
    local process = ask("process").foreground or {}
    agents[block_id] = {
      block_id = block_id,
      session_id = session_id,
      label = label or (old and old.label),
      app = root.effective_app or root.app or top.effective_app or top.app,
      state = top.state,
      kind = top.kind,
      message = top.msg or root.msg,
      directory = process.cwd,
      title = ask("title").title,
      since = old and old.state == top.state and old.since or rex.time.now(),
    }
    self.changed = true
  end

  function self.look_everywhere(sessions)
    local open = {}
    for _, session in ipairs(sessions) do
      local listed = rex.call("session.list_blocks", { session_id = session.session_id })
      for _, block in ipairs(listed and listed.blocks or {}) do
        if block.creator_name == "com.superlogical.terminal" then
          open[block.block_id] = true
          self.look(session.session_id, block.block_id, block.label)
        end
      end
    end
    for block_id in pairs(agents) do
      if not open[block_id] then self.forget(block_id) end
    end
  end

  -- Those that need you come first, and then the latest.
  function self.list()
    local list = {}
    for _, agent in pairs(agents) do list[#list + 1] = agent end
    table.sort(list, function(a, b)
      local x, y = URGENCY[a.state] or 0, URGENCY[b.state] or 0
      if x ~= y then return x > y end
      if a.since ~= b.since then return a.since > b.since end
      return a.block_id < b.block_id
    end)
    return list
  end
  return self
end

-- The runtime: one helper for the sources of every block, also of different plugins.
local function serve()
  local id = "runtime-" .. rex.time.now()
  local watchdog
  local function watch(what, pid)
    if not (watchdog and watchdog:running()) then
      local command = WINDOWS and { "powershell", "-NoProfile", "-Command", WATCHDOG_WINDOWS }
        or { "/bin/sh", "-c", WATCHDOG }
      watchdog = rex.exec.start(command, { detach = true, stdin = true })
    end
    if watchdog then watchdog:write(what .. " " .. pid .. "\n") end
  end
  local jobs, attached, idle, known = {}, {}, rex.time.monotonic(), {}
  local agents, looked, sessions = nil, 0, {}
  local function wants_agents()
    for _, job in pairs(jobs) do if job.agents then return true end end
  end
  -- Tells the blocks that want to know, or only `one`.
  local function tell_agents(one)
    local list = agents.list()
    for _, job in pairs(jobs) do
      if job.agents and job.give and (not one or job == one) then job.give({ agents = list }) end
    end
  end
  local function attach()
    local listed = rex.call("session.list", {})
    if not listed then -- Rex is gone
      for _, job in pairs(jobs) do if job.stop then job.stop() end end
      rex.stop(0)
    end
    sessions = listed.sessions or {}
    for _, session in ipairs(sessions) do
      if not attached[session.session_id] then
        attached[session.session_id] = true
        rex.call("session.attach", { session_id = session.session_id })
      end
    end
  end
  for _, event in ipairs(EVENTS) do
    known[event] = pcall(rex.on, event, function(ctx, ev)
      if agents and event == "block_closed" then agents.forget(ev.block_id)
      elseif agents and event:find("^terminal%.program_status") then
        agents.look(ctx.session_id, ctx.block_id)
      end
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
    elseif ev.name == "rexkit_stop" then
      local job = jobs[fields.token]
      if job and job.block == ctx.block_id and job.stop then job.stop() end
    elseif ev.name == "rexkit_want" and not jobs[fields.token] then
      local wanted = rex.json.decode(fields.job)
      if not wanted or wanted.block ~= ctx.block_id then return end
      local job = { block = wanted.block, events = {}, agents = wanted.source.agents }
      for _, event in ipairs(wanted.source.events or {}) do
        if not known[event] then return end -- the block then starts a helper of its own
        job.events[event] = true
      end
      jobs[fields.token] = job
      job.stop, job.give, job.write = run(wanted, id, true, watch, function()
        jobs[fields.token] = nil
        idle = rex.time.monotonic()
      end)
      if job.agents and jobs[fields.token] then
        if not agents then
          agents, looked = follow_agents(), rex.time.monotonic()
          attach()
          agents.look_everywhere(sessions)
        end
        tell_agents(job)
      end
    end
  end)
  -- Several changes at once, such as from an agent and its subagents.
  rex.every(0.15, function()
    if not (agents and agents.changed) then return end
    agents.changed = false
    tell_agents()
  end)
  rex.after(0, attach)
  rex.every(1, function()
    attach()
    -- For what an event didn't say, such as another folder or title.
    if agents and not wants_agents() then agents = nil
    elseif agents and rex.time.monotonic() - looked > 15 then
      looked = rex.time.monotonic()
      agents.look_everywhere(sessions)
    end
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

-- Where Rex's program is. The app starts its server without saying so, but what runs this is Rex too.
local function rex_program()
  local set, dir = os.getenv("REX_BIN"), os.getenv("REX_BIN_DIR")
  if set then return set end
  if dir then return dir .. package.config:sub(1, 1) .. (WINDOWS and "rex.exe" or "rex") end
  if WINDOWS then return "rex.exe" end
  local ask = "readlink /proc/$PPID/exe 2>/dev/null || ps -o comm= -p $PPID"
  local parent = rex.exec({ "/bin/sh", "-c", ask }, { timeout = 5 })
  return parent and parent.stdout:match("^(/[^\n]*/rex)\n") or "rex"
end

local function start_helper(args)
  local started, err = rex.exec.start(
    { rex_program(), "do", "--all", "--autostart=false", THIS_FILE, "--args", rex.json.encode(args) },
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

-- Rex can open files in a block, and drop them on it, but `rex.block_type` can't say so yet. This runs
-- the plugin as Rex does, and adds that to the first line it sends, which says what it offers. Anything
-- it doesn't expect goes through as it is.
local OPENER = [=[
set -- "$1" __internal lua-plugin "--root=$2" "--file=$3" "--endpoint=$REX_SERVER"
[ "$REX_PLUGIN_PIPES" = 3,4 ] || exec "$@"
list() {
  printf '%s' "$line" | sed -n 's|.*Rex'"$1"' (RexKit): \([-a-z0-9+./*, ]*\);.*|"\1"|p' | sed 's/, /","/g'
}
relay() {
  IFS= read -r line || exit
  opens=$(list ' opens') drops=$(list ' drops') more=
  [ -n "$opens" ] && more="\"open\":[{\"types\":[$opens],\"many\":true}],"
  [ -n "$drops" ] && more="$more\"drop\":[$drops],"
  case $line in
    *'"flavors":[{'*'"flavors":[{'* | *'"open":['* | *'"drop":['*) ;;
    *'"flavors":[{'*) line="${line%%'"flavors":[{'*}\"flavors\":[{$more${line#*'"flavors":[{'}" ;;
  esac
  printf '%s\n' "$line"
  exec cat
}
dir=$(mktemp -d) && mkfifo "$dir/pipe" || exec "$@"
relay 3<&- <"$dir/pipe" >&4 &
exec 6>"$dir/pipe"
rm -r "$dir"
# In this same process, by which Rex knows the plugin.
exec "$@" 4>&6 6>&-
]=]

-- Like `rex.plugin`, for a block with `opens` or `drops`. Where Rex can't do that, such as on Windows or
-- in a version that works differently, the block loads as always, without them. Returns whether it can.
function kit.plugin(options)
  local root = THIS_FILE:sub(1, -#(MODULE:gsub("%.", "/") .. ".lua") - 2)
  local file = root .. "/" .. (options.module or ""):gsub("%.", "/") .. ".lua"
  local source, can, program = io.open(file, "rb"), false, nil
  if source and not WINDOWS then
    -- The whole path, because a plugin has another PATH.
    local look = 'command -v "$1" && "$1" __internal lua-plugin --help'
    local found = rex.exec({ "/bin/sh", "-c", look, "rexkit", rex_program() }, { timeout = 5 })
    local help = found and found.code == 0 and found.stdout or ""
    program = help:match("^(/[^\n]+)")
    can = program and help:find("--root ", 1, true) and help:find("--file ", 1, true)
      and help:find("--endpoint ", 1, true)
  end
  if source and can then
    local mine, sum = {}, 0
    for key, value in pairs(options) do mine[key] = value end
    -- Rex starts the plugin again when this changes. It follows Lua files only for `module`.
    for _, path in ipairs{ file, THIS_FILE } do
      local changed = io.open(path, "rb")
      local text = changed and changed:read("*a") or ""
      if changed then changed:close() end
      for i = 1, #text do sum = (sum * 31 + text:byte(i)) % 4294967291 end
    end
    mine.module, mine.env = nil, { REXKIT_SOURCE = tostring(sum) }
    for key, value in pairs(options.env or {}) do mine.env[key] = value end
    mine.command = { "/bin/sh", "-c", OPENER, "rexkit", program, root, file }
    options = mine
  end
  if source then source:close() end
  rex.plugin(options)
  return can and true or false
end

-- Offers one helper to every block with this kit, in place of one for each source. Call it once in
-- the whole configuration.
function kit.setup_runtime()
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

local function whole_path(path)
  return path:find("^/") or path:find("^%a:[/\\]") or path:find("^\\\\")
end

local count = 0
local NEEDS_RUNTIME = "this needs the RexKit runtime. Install it with: rexkit runtime"
local function start(self, key, source, text, needed)
  count = count + 1
  local token = string.format("%s-%d-%d", key, count, math.floor(rex.time.now() * 1000))
  local job = rex.json.encode({ block = self.id, token = token, source = source })
  local live = { token = token, text = text, seen = rex.time.monotonic() }
  self.cache.rexkit_live[key] = live
  local function alone()
    local _, err = rex.call("client.action", { action = ACTION, args = { job = job } })
    return err and tostring(err)
  end
  -- The runtime if there is one, or else a helper for only this source.
  local _, missing = rex.call("client.action", { action = RUNTIME, args = {} })
  self.cache.rexkit_missing = missing and needed or nil
  if missing then return needed and NEEDS_RUNTIME or alone() end
  local tries = 0
  local function ask()
    if live.helper or self.cache.rexkit_live[key] ~= live then return end
    tries = tries + 1
    if tries > 20 then
      if needed then live.ended = rex.time.monotonic() else alone() end
      return
    end
    self:emit("rexkit_want", { token = token, job = job })
    self:after(0.25, ask)
  end
  self:after(0, ask)
end

-- Hands over the result of `kit.work`, once.
local function finish_work(self, key, result)
  local work = (self.cache.rexkit_work or {})[key]
  if not work then return end
  self.cache.rexkit_work[key] = nil
  if self.cache.rexkit_live then self.cache.rexkit_live[key] = nil end
  -- Later, so that the helper needn't wait for what the block does with it.
  if work.done then self:after(0, function() work.done(self, result) end) end
end

-- Starts what should run and doesn't, and forgets what shouldn't run. Its helper then stops.
local function keep_live(self, spec)
  local declared, sources = spec.live, {}
  if type(declared) == "function" then declared = declared(self) end
  for key, source in pairs(declared or {}) do sources[key] = source end
  local works = self.cache.rexkit_work or {}
  for key, work in pairs(works) do sources[key] = work.source end
  local all = self.cache.rexkit_live or {}
  self.cache.rexkit_live = all
  for key in pairs(all) do
    if not sources[key] then all[key] = nil end
  end
  local now = rex.time.monotonic()
  -- Nobody could report while the computer slept, so that doesn't count as silence.
  local paused = now - (self.cache.rexkit_looked or now) > 5
  self.cache.rexkit_looked = now
  for key, source in pairs(sources) do
    local live, text = all[key], describe(source)
    local restart = source.restart == nil and 5 or source.restart
    if live and paused then live.seen = now end
    local gone = live and live.shared and RUNTIME_GONE or GONE
    local due = live and live.ended and restart and now >= live.ended + restart
    if works[key] and live and now > live.seen + gone then
      -- Not again, because it may have done half of its work.
      finish_work(self, key, { code = -1, error = "the background work stopped" })
    elseif not live or live.text ~= text or due or (not live.ended and now > live.seen + gone) then
      local failed = start(self, key, source, text, source.agents or spec.requires_runtime)
      if failed then
        all[key].ended = now
        local hint = "can't start background work: " .. failed
        if works[key] then
          finish_work(self, key, { code = -1, error = hint })
        elseif spec.on_live then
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

-- Runs slow work outside the block, and calls `done(self, result)` once it ends, however long it takes
-- and however much it prints. `result` has `text`, `code`, and `error` if it failed. `job` has either
-- `command`, a program with its arguments, or `lua`, Lua code as text, which gets `args` as `rex.args`. It
-- can also have `cwd`, `env`, `timeout` in seconds, and `progress(self, text)` for what it prints
-- meanwhile.
-- Returns a table with `cancel()`, after which `done` isn't called, and `running()`. Not for `draw`.
function kit.work(self, job, done)
  if not self.cache.rexkit_refresh then error("kit.work needs a block made with kit.block", 2) end
  local command = job.command
  if job.lua then
    command = { rex_program(), "do", "--autostart=false", "-e", job.lua }
    if next(job.args or {}) then
      command[6], command[7] = "--args", rex.json.encode(job.args)
    end
  end
  if type(command) ~= "table" then error("kit.work needs `command` or `lua`", 2) end
  count = count + 1
  local key = "rexkit work " .. count
  local works = self.cache.rexkit_work or {}
  self.cache.rexkit_work = works
  works[key] = {
    done = done,
    progress = job.progress,
    source = {
      work = true, restart = false, command = command, cwd = job.cwd, env = job.env,
      timeout = job.timeout, progress = job.progress ~= nil,
    },
  }
  kit.refresh(self)
  return {
    running = function() return works[key] ~= nil end,
    cancel = function()
      local live = works[key] and (self.cache.rexkit_live or {})[key]
      works[key] = nil
      if live then
        self.cache.rexkit_live[key] = nil
        self:emit("rexkit_stop", { token = live.token })
      end
    end,
  }
end

-- Shows a picture in Rex's viewer beside the block, or several to step through. The next call uses the
-- same pane. Each path has to be whole, or start with `~`. `options` can have `side` ("right", "left",
-- "above", "below"), `ratio` for the picture's share of the space, `index` of the first one to show, and
-- `focus`. Returns the pane's block ID, or nil and an error message. Not for `draw`.
function kit.show_image(self, images, options)
  options = options or {}
  if type(images) == "string" then images = { images } end
  local items, index = {}, options.index or 1
  for i, path in ipairs(images) do
    local home = os.getenv("HOME") or os.getenv("USERPROFILE")
    if home and path:find("^~[/\\]") then path = home .. path:sub(2) end
    if not whole_path(path) then return nil, "this needs the whole path: " .. path end
    items[i] = { kind = "file", path = path, name = path:match("[^/\\]+$") }
  end
  if not items[index] then return nil, "there is no picture to show" end
  local file, missing = io.open(items[index].path, "rb")
  if not file then return nil, tostring(missing) end
  file:close()

  local session_id, blocks = find_session(self.id)
  if not session_id then return nil, "the block isn't in a session" end
  local function show(block_id)
    return rex.call("block.method", {
      session_id = session_id, block_id = block_id, method = "open",
      args = { items = items, index = index - 1 },
    })
  end
  for _, block in ipairs(blocks) do
    if block.block_id == self.cache.rexkit_viewer and show(block.block_id) then
      if options.focus then
        rex.call("session.focus_block", { session_id = session_id, block_id = block.block_id })
      end
      return block.block_id
    end
  end

  local side, ratio = options.side or "right", options.ratio or 0.5
  local before = side == "left" or side == "above"
  local made, err = rex.call("session.new_split", {
    session_id = session_id,
    anchor_id = self.id,
    direction = (side == "above" or side == "below") and "vertical" or "horizontal",
    side = before and "before" or "after",
    ratio = before and ratio or 1 - ratio,
    focus = options.focus or false,
    layout = { block = {
      flavor = "com.superlogical.viewer.file", options = { path = items[index].path },
    } },
  })
  if not made then return nil, tostring(err) end
  local viewer = made.block_ids[1]
  self.cache.rexkit_viewer = viewer
  if #items > 1 then
    local ok, problem = show(viewer)
    if not ok then return nil, tostring(problem) end
  end
  return viewer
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

-- Asks one of the `kit.receivers`, and returns its answer, or nil and an error message. Not for `draw`,
-- and not for `run` in `accepts`: two blocks that ask each other there wait for nothing.
function kit.ask(self, receiver, data)
  local reply, err = rex.call("block.method", {
    session_id = receiver.session_id,
    block_id = receiver.block_id,
    method = "block_message",
    args = { topic = receiver.topic, data = rex.json.encode(data or rex.json.null), from = self.id },
  })
  if not reply then return nil, tostring(err) end
  local answer = (reply.result or reply).answer
  if type(answer) ~= "string" then return nil, "it has no answer" end
  local ok, value = pcall(rex.json.decode, answer)
  if not ok or value == nil then return nil, "its answer isn't JSON" end
  return value
end

-- What an agent's terminal shows now, as text.
function kit.screen(agent)
  local reply = rex.call("block.method", {
    session_id = agent.session_id,
    block_id = agent.block_id,
    method = "format",
    args = { format = "text", area = { from = { tag = "active", x = 0, y = 0 } } },
  })
  return reply and (reply.result or reply).content
end

-- Goes to an agent's terminal. Returns true, or nil and an error message.
function kit.go_to(agent)
  local reply, err = rex.call("session.focus_block", {
    session_id = agent.session_id, block_id = agent.block_id,
  })
  if reply then return true end
  return nil, err
end

-- Sends an agent a message, as if you had typed it. Returns true, or nil and an error message. It
-- refuses while the agent waits for an answer: enter could approve a command that nobody has read.
function kit.reply(agent, text)
  local at = { session_id = agent.session_id, block_id = agent.block_id }
  local status = rex.call("block.method", {
    session_id = at.session_id, block_id = at.block_id, method = "program_status", args = {},
  })
  local records = status and (status.result or status).records or {}
  if not records[1] then return nil, "the agent is gone" end
  for _, record in ipairs(records) do
    if record.state == "blocked" then return nil, "it waits for an answer in its own terminal" end
  end
  local reply, err = rex.call("block.method", {
    session_id = at.session_id, block_id = at.block_id, method = "input",
    args = { parts = { { paste = text }, { key = "enter" } } },
  })
  if reply then return true end
  return nil, err
end

-- Declares a block, like `rex.block_type`, with these fields too:
--   live     What feeds it: a table of sources, or a function(self) that returns one.
--   on_live  function(self, key, data), called with what they say.
--   accepts  What other blocks can send it: { [topic] = { title, run = function(self, data, from) } }
--            What `run` returns is the answer for a block that used `kit.ask`.
--   opens    File types that open in this block, such as { "text/csv", "image/*" }.
--   drops    What can be dropped on it, such as { "file", "directory", "text/plain" }.
--   on_open  function(self, items, at), called with both. `at` is the cell of a drop. `opens` and `drops`
--            need `kit.plugin` in init.lua, and work with one block in a plugin.
--   requires_runtime  true if it's no use without the runtime. `rexkit` then installs that too.
function kit.block(spec)
  local block, methods = {}, {}
  for key, value in pairs(spec) do block[key] = value end
  for key, value in pairs(spec.methods or {}) do methods[key] = value end
  block.methods, block.live, block.on_live, block.accepts = methods, nil, nil, nil
  block.requires_runtime, block.opens, block.drops, block.on_open = nil, nil, nil, nil

  -- The timer runs while there is something to look after.
  local function begin(self)
    if not self.cache.rexkit_refresh then
      local function look()
        if spec.live or next(self.cache.rexkit_work or {}) then
          self.cache.rexkit_timer = self.cache.rexkit_timer or self:every(1, look)
        elseif self.cache.rexkit_timer then
          self.cache.rexkit_timer:stop()
          self.cache.rexkit_timer = nil
        end
        keep_live(self, spec)
      end
      self.cache.rexkit_refresh = function() self:after(0, look) end
      if spec.live then self.cache.rexkit_refresh() end
    end
  end
  -- In both, because Rex doesn't call `create` for a block that it restores.
  block.create = function(self, ...)
    begin(self)
    if spec.create then return spec.create(self, ...) end
  end
  block.draw = spec.draw and function(self, frame)
    begin(self)
    if self.cache.rexkit_missing and spec.requires_runtime then
      frame:print(1, 1, "This block needs the RexKit runtime.")
      frame:print(1, 2, "Install it with: rexkit runtime")
      return
    end
    return spec.draw(self, frame)
  end
  block.events = {}
  for key, value in pairs(spec.events or {}) do block.events[key] = value end
  block.events.rexkit_write = { token = "string", text = "string" }
  block.events.rexkit_want = { token = "string", job = "string" }
  block.events.rexkit_stop = { token = "string" }
  methods.rexkit_live = {
    description = "RexKit's background work reports here.",
    args = { token = "string", data = "string", helper = "string?" },
    run = function(self, args)
      for key, live in pairs(self.cache.rexkit_live or {}) do
        if live.token == args.token then
          -- Only the first helper that takes the job keeps it.
          live.helper = live.helper or args.helper
          live.shared = (args.helper or ""):find("^runtime") ~= nil
          if live.helper ~= args.helper then return { stop = true } end
          live.seen = rex.time.monotonic()
          local data = rex.json.decode(args.data) or {}
          if data.ended then live.ended = live.seen end
          local work = (self.cache.rexkit_work or {})[key]
          if work and data.ended then
            local file = data.path and io.open(data.path, "rb")
            local text = file and file:read("*a") or ""
            if file then file:close() end
            finish_work(self, key, { text = text, code = data.ended, error = data.error })
          elseif work then
            if data.text and work.progress then work.progress(self, data.text) end
          elseif next(data) and spec.on_live then
            spec.on_live(self, key, data)
          end
          return { stop = false }
        end
      end
      return { stop = true }
    end,
  }

  -- `kit.plugin` reads the descriptions.
  local function opener(title, list, output)
    return {
      description = title .. " (RexKit): " .. table.concat(list, ", ") .. "; from RexKit.",
      args = { items = "any?", index = "integer?", at = "any?" },
      run = function(self, args)
        local items, at = {}, args.at
        for i, item in ipairs(args.items or {}) do
          if item.path or item.data then items[#items + 1] = item end
          if args.index == i - 1 then items.index = #items end
        end
        if #items == 0 then error("this block only takes files from the computer that it runs on", 0) end
        items.index = items.index or 1
        -- From 1, as in the block's other events.
        at = at and { x = at.x + 1, y = at.y + 1 } or nil
        if spec.on_open(self, items, at) == false then return output end
        self:redraw()
        return {}
      end,
    }
  end
  if spec.opens then methods.open = opener("Rex opens", spec.opens, { declined = true }) end
  if spec.drops then methods.drop = opener("Rex drops", spec.drops, {}) end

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
        local data = rex.json.decode(args.data)
        if data == nil or data == rex.json.null then data = {} end
        local answer = action.run(self, data, args.from)
        -- As text, because Lua has one empty table for both [] and {}.
        return { ok = true, answer = answer ~= nil and rex.json.encode(answer) or nil }
      end,
    }
  end
  rex.block_type(block)
end

return kit
