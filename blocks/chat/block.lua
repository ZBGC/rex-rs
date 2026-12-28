-- A chat with Claude that looks like an app: the system's own font, bubbles, and buttons to click. It shows
-- `kit.canvas` with text that flows. For macOS. It needs Claude Code, which answers with your account.
--   rex block new local.chat.block '{"dir":"~/Developer/mine"}'
-- Claude can read files, first of all those in that folder, and search the web. It can't change anything.
-- Options: `dir`, `model` ("opus", "sonnet" or "haiku"), `theme` ("light" or "dark"), and `background`
-- ("aurora", "sunset", "ocean" or "plain"). A click on the round button beside New Chat changes that too.

---@type rexkit
local kit = require("block_chat.rexkit")

local THEMES = {
  light = { paper = "#ffffff", ink = "#1d1d1f", soft = "#86868b", line = "#e5e5ea", field = "#f2f2f7", code = "#f5f5f7", blue = "#0a7aff", red = "#d70015" },
  dark = { paper = "#1c1c1e", ink = "#f5f5f7", soft = "#98989d", line = "#38383a", field = "#2c2c2e", code = "#2c2c2e", blue = "#0a84ff", red = "#ff6961" },
}
-- Each is two colors from the top to the bottom, and soft lights on them: x, y, size and color.
local BACKGROUNDS = {
  { name = "aurora", dark = { "#0c1024", "#170f2b", { 0.1, 0.05, 0.75, "#5b3df5" }, { 1, 0.4, 0.65, "#0e8f9e" }, { 0.3, 1.05, 0.7, "#b0357e" } },
    light = { "#f3f1ff", "#fdf1f6", { 0.1, 0.05, 0.75, "#c9bcff" }, { 1, 0.4, 0.65, "#b5ecf0" }, { 0.3, 1.05, 0.7, "#ffc9e2" } } },
  { name = "sunset", dark = { "#1a0f24", "#26101a", { 0.9, 0, 0.8, "#d1495b" }, { 0, 0.5, 0.6, "#6a2c91" }, { 0.8, 1.05, 0.7, "#c8702a" } },
    light = { "#fff3ee", "#fff0f3", { 0.9, 0, 0.8, "#ffc2b5" }, { 0, 0.5, 0.6, "#e7ccff" }, { 0.8, 1.05, 0.7, "#ffdcae" } } },
  { name = "ocean", dark = { "#07131f", "#0a1626", { 0, 0.1, 0.7, "#0b63c9" }, { 1, 0.55, 0.7, "#0a8f8a" }, { 0.2, 1.05, 0.6, "#2a3fb0" } },
    light = { "#eef7ff", "#effbf9", { 0, 0.1, 0.7, "#b4d8ff" }, { 1, 0.55, 0.7, "#b2efe6" }, { 0.2, 1.05, 0.6, "#c9d2ff" } } },
  { name = "plain" },
}
local MODELS = { "sonnet", "opus", "haiku" }
local IDEAS = { "What can you help me with?", "What's in this folder?", "Explain Rex blocks simply" }
-- On a background, these let it through.
local GLASS = {
  light = { line = "rgba(0,0,0,0.08)", field = "rgba(255,255,255,0.65)", code = "rgba(255,255,255,0.6)", soft = "#6e6e78" },
  dark = { line = "rgba(255,255,255,0.12)", field = "rgba(255,255,255,0.12)", code = "rgba(0,0,0,0.32)", soft = "#b4b4c4" },
}
local SIZE, LEADING = 15, 22
local ASK = [[
printf '%s' "$1" | exec claude -p --model "$2" --output-format stream-json --include-partial-messages --verbose \
  --strict-mcp-config --tools "Read,Glob,Grep,WebSearch" --allowedTools "Read,Glob,Grep,WebSearch" ${3:+--resume "$3"}]]

local function saved(self) return self.state or {} end
local function save(self, changes)
  local state = {}
  for key, value in pairs(saved(self)) do state[key] = value end
  for key, value in pairs(changes) do state[key] = value end
  self.state = state
end
local function background(self)
  local wanted = saved(self).background or self.options.background
  for i, one in ipairs(BACKGROUNDS) do if one.name == wanted then return one, i end end
  return BACKGROUNDS[1], 1
end
local function next_background(self)
  local _, at = background(self)
  save(self, { background = BACKGROUNDS[at % #BACKGROUNDS + 1].name })
end
local function model(self) return saved(self).model or self.options.model or MODELS[1] end
local function folder(self) return ((self.options.dir or "~"):gsub("^~", rex.fs.home_dir())) end

local function add(self, message)
  local messages = {}
  for i, one in ipairs(saved(self).messages or {}) do messages[i] = one end
  messages[#messages + 1] = message
  while #messages > 200 do table.remove(messages, 1) end
  save(self, { messages = messages })
end

local function finish(self, problem)
  local now = self.cache.answer
  self.cache.answer, self.cache.job = nil, nil
  if now and now.text ~= "" then add(self, { from = "claude", text = now.text }) end
  if problem then add(self, { from = "problem", text = problem }) end
  self:redraw()
end

local DOING = { Read = "Reading", Glob = "Looking for files", Grep = "Searching files", WebSearch = "Searching the web" }
local function hear(self, text)
  local answer = self.cache.answer
  if not answer then return end
  for line in text:gmatch("[^\n]+") do
    local ok, data = pcall(rex.json.decode, line)
    data = ok and type(data) == "table" and data or {}
    if data.type == "stream_event" then
      local event = data.event or {}
      local delta, part = event.delta or {}, event.content_block or {}
      if delta.type == "text_delta" then
        answer.text, answer.doing = answer.text .. delta.text, nil
      elseif event.type == "content_block_start" and part.type == "tool_use" then
        answer.doing = DOING[part.name] or part.name
        if answer.text ~= "" and not answer.text:find("\n\n$") then answer.text = answer.text .. "\n\n" end
      end
    elseif data.type == "result" then
      answer.session = data.session_id
      if data.is_error then answer.problem = tostring(data.result or "Claude couldn't answer") end
    end
  end
  self:redraw()
end

-- Three dots that move until the first words are there.
local function tick(self)
  self.cache.ticking = nil
  if not self.cache.answer then return end
  self.cache.dots = ((self.cache.dots or 0) + 1) % 3
  self.cache.ticking = self:after(0.35, tick)
  self:redraw()
end

local function send(self, text)
  text = text or self.cache.draft or ""
  if self.cache.answer or not text:find("%S") then return end
  add(self, { from = "me", text = text })
  self.cache.draft, self.cache.at, self.cache.scroll = "", 0, 0
  self.cache.answer = { text = "" }
  tick(self)
  self.cache.job = kit.work(self, {
    command = { "/bin/zsh", "-lc", ASK, "chat", text, model(self), saved(self).session or "" },
    cwd = folder(self), timeout = 600, progress = hear,
  }, function(_, result)
    local answer = self.cache.answer or {}
    if answer.session then save(self, { session = answer.session }) end
    finish(self, answer.problem or not answer.session and (result.error or "Claude didn't answer") or nil)
  end)
end

local function stop(self)
  if not self.cache.job then return end
  self.cache.job.cancel()
  finish(self)
end
local function fresh(self)
  stop(self)
  save(self, { messages = {}, session = false })
  self.state = { model = saved(self).model, background = saved(self).background }
  self.cache.scroll = 0
end
local function next_model(self)
  for i, name in ipairs(MODELS) do
    if name == model(self) then save(self, { model = MODELS[i % #MODELS + 1] }) return end
  end
  save(self, { model = MODELS[1] })
end

---------------------------------------------------------------------------------------------------
-- Text that flows. A line is a list of runs, each with its own font.

local function runs(text, base)
  local list = {}
  local function put(part, more)
    if part == "" then return end
    local o = {}
    for key, value in pairs(base) do o[key] = value end
    for key, value in pairs(more or {}) do o[key] = value end
    list[#list + 1] = { text = part, o = o }
  end
  while text ~= "" do
    local a, b, bold = text:find("%*%*(.-)%*%*")
    local c, d, code = text:find("`([^`]+)`")
    local e, f, slanted = text:find("%*([^%s*][^*]-)%*")
    if e and (a and e >= a or c and e > c) then e = nil end
    if e then
      put(text:sub(1, e - 1))
      put(slanted, { italic = true })
      text = text:sub(f + 1)
    elseif c and (not a or c < a) then
      put(text:sub(1, c - 1))
      put(code, { font = "Menlo", size = base.size - 2 })
      text = text:sub(d + 1)
    elseif a then
      put(text:sub(1, a - 1))
      put(bold, { weight = 600 })
      text = text:sub(b + 1)
    else
      put(text)
      text = ""
    end
  end
  return list
end

-- Breaks the runs into lines, and adds them to `lines`.
local function flow(page, lines, list, width, indent, mark)
  local line = { x = indent, mark = mark, height = LEADING }
  local x = 0
  local function turn() lines[#lines + 1], line, x = line, { x = indent, height = LEADING }, 0 end
  local function put(word, o, wide)
    local last = line[#line]
    if last and last.o == o then last.text = last.text .. word
    else line[#line + 1] = { x = x, text = word, o = o } end
    x = x + wide
  end
  for _, run in ipairs(list) do
    for gap, word in run.text:gmatch("(%s*)(%S*)") do
      if gap ~= "" and x > 0 then put(" ", run.o, page:measure(" ", run.o)) end
      if word ~= "" then
        local wide = page:measure(word, run.o)
        if x > 0 and x + wide > width - indent then turn() end
        while wide > width - indent and #word > 1 do
          -- A word that is longer than a line, such as an address.
          local cut = math.max(1, math.floor(#word * (width - indent) / wide) - 1)
          while cut < #word and word:byte(cut + 1) >= 128 and word:byte(cut + 1) < 192 do cut = cut + 1 end
          put(word:sub(1, cut), run.o, 0)
          turn()
          word = word:sub(cut + 1)
          wide = page:measure(word, run.o)
        end
        put(word, run.o, wide)
      end
    end
  end
  lines[#lines + 1] = line
end

local function lay_out(page, text, width, color, plain)
  local lines, code = {}, false
  local base = { size = SIZE, fill = color }
  for row in (text .. "\n"):gmatch("(.-)\n") do
    if not plain and row:find("^%s*```") then
      code = not code
      lines[#lines + 1] = { x = 0, height = 8 }
    elseif code then
      lines[#lines + 1] = { x = 12, height = 19, code = true, { x = 0, text = row:gsub("\t", "  "), o = { font = "Menlo", size = 12.5, fill = color, width = width - 24 } } }
    elseif not row:find("%S") then
      if #lines > 0 then lines[#lines + 1] = { x = 0, height = 10 } end
    elseif plain then flow(page, lines, { { text = row, o = base } }, width, 0)
    else
      local quote = row:match("^%s*>%s?(.*)")
      local title = row:match("^#+%s+(.*)")
      local bullet = row:match("^%s*[-*]%s+(.*)")
      local number, rest = row:match("^%s*(%d+[.)])%s+(.*)")
      if quote then
        local from = #lines + 1
        flow(page, lines, runs(quote, { size = SIZE, italic = true, fill = color }), width, 18)
        for i = from, #lines do lines[i].quote = true end
      elseif title then flow(page, lines, runs(title, { size = 17, weight = 700, fill = color }), width, 0)
      elseif bullet then flow(page, lines, runs(bullet, base), width, 18, "•")
      elseif number then flow(page, lines, runs(rest, base), width, 24, number)
      else flow(page, lines, runs(row, base), width, 0) end
    end
  end
  while #lines > 1 and #lines[#lines] == 0 and not lines[#lines].code do table.remove(lines) end
  local height, wide = 0, 0
  for _, line in ipairs(lines) do
    height = height + line.height
    local last = line[#line]
    if last then wide = math.max(wide, line.x + last.x + page:measure(last.text, last.o)) end
  end
  return { lines = lines, height = height, width = wide }
end

-- The same again for a message that hasn't changed.
local function laid_out(self, page, message, width, color, plain)
  local all = self.cache.layouts or {}
  self.cache.layouts = all
  local key = table.concat({ width, color, tostring(plain), message.text }, "\1")
  local found = all[message.from] and all[message.from][key]
  if found then return found end
  local before = page.unready
  page.unready = false
  local layout = lay_out(page, message.text, width, color, plain)
  if not page.unready and message ~= self.cache.answer then
    all[message.from] = all[message.from] or {}
    all[message.from][key] = layout
  end
  page.unready = page.unready or before
  return layout
end

local function draw_text(page, layout, x, y, theme, width)
  local from
  for i, line in ipairs(layout.lines) do
    if line.code and not from then
      from = y
      local tall = 0
      for j = i, #layout.lines do if not layout.lines[j].code then break end tall = tall + layout.lines[j].height end
      page:rect(x, y - 6, width, tall + 12, { fill = theme.code, radius = 10 })
    elseif not line.code then from = nil end
    if y > -30 and y < page.height + 30 then
      if line.quote then page:rect(x + 2, y, 3, line.height, { fill = theme.blue }) end
      if line.mark then page:text(x + (line.mark == "•" and 4 or 0), y + 16, line.mark, { size = SIZE, fill = theme.soft }) end
      for _, run in ipairs(line) do page:text(x + line.x + run.x, y + (line.code and 13 or 16), run.text, run.o) end
    end
    y = y + line.height
  end
end

---------------------------------------------------------------------------------------------------

-- Smooth, so it can be stretched to any shape.
local function draw_background(self, frame, theme)
  local colors = background(self)[theme.name]
  if not colors then
    kit.background(self, frame, string.format('<svg xmlns="http://www.w3.org/2000/svg" width="8" height="8"><rect width="8" height="8" fill="%s"/></svg>', theme.paper))
    return
  end
  local defs, shapes = {}, {}
  defs[1] = string.format('<linearGradient id="base" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="%s"/>'
    .. '<stop offset="1" stop-color="%s"/></linearGradient>', colors[1], colors[2])
  for i = 3, #colors do
    local x, y, size, color = colors[i][1], colors[i][2], colors[i][3], colors[i][4]
    local stops = {}
    -- A curve, so that the lights have no edge.
    for step = 0, 8 do
      stops[#stops + 1] = string.format('<stop offset="%g" stop-color="%s" stop-opacity="%.3f"/>', step / 8, color, 0.6 * (1 - step / 8) ^ 2)
    end
    defs[#defs + 1] = string.format('<radialGradient id="light%d" cx="0.5" cy="0.5" r="0.5">%s</radialGradient>', i, table.concat(stops))
    shapes[#shapes + 1] = string.format('<ellipse cx="%g" cy="%g" rx="%g" ry="%g" fill="url(#light%d)"/>', x * 800, y * 800, size * 880, size * 800, i)
  end
  kit.background(self, frame, string.format('<svg xmlns="http://www.w3.org/2000/svg" width="800" height="800"><defs>%s</defs>'
    .. '<rect width="800" height="800" fill="url(#base)"/>%s</svg>', table.concat(defs), table.concat(shapes)))
end

local function draw_header(self, page, theme)
  page:text(20, 30, "Claude", { size = 17, weight = 600, fill = theme.ink })
  local name = model(self):gsub("^%l", string.upper)
  local wide = page:measure(name, { size = 13, weight = 500 }) + 24
  page:rect(86, 13, wide, 24, { fill = theme.field, radius = 12 })
  page:text(98, 30, name, { size = 13, weight = 500, fill = theme.soft })
  page:button(82, 6, wide + 8, 38, next_model)
  local label = { size = 14, weight = 500, fill = theme.blue, align = "right" }
  page:text(page.width - 20, 30, "New Chat", label)
  page:button(page.width - 100, 4, 100, 40, fresh)
  local colors = background(self)[theme.name]
  local x = page.width - 122
  page:circle(x, 25, 8, { fill = colors and colors[3][4] or theme.field, stroke = theme.ink, stroke_width = 1.5 })
  page:button(x - 18, 4, 36, 40, next_background)
  page:rect(0, page.height - 1, page.width, 1, { fill = theme.line })
end

local function draw_messages(self, page, theme)
  local column = math.min(page.width - 40, 720)
  local left = (page.width - column) / 2
  local messages = saved(self).messages or {}
  if #messages == 0 and not self.cache.answer then
    local middle = page.height / 2 - 50
    page:text(page.width / 2, middle, "How can I help?", { size = 28, weight = 700, fill = theme.ink, align = "center" })
    for i, idea in ipairs(IDEAS) do
      local o = { size = 14, weight = 500, fill = theme.ink, align = "center" }
      local wide, y = page:measure(idea, o) + 36, middle + 28 + (i - 1) * 46
      if y + 36 < page.height then
        page:rect(page.width / 2 - wide / 2, y, wide, 36, { fill = theme.field, radius = 18 })
        page:text(page.width / 2, y + 23, idea, o)
        page:button(page.width / 2 - wide / 2, y, wide, 36, function(self) send(self, idea) end)
      end
    end
    return
  end

  local items, total = {}, 24
  local function item(message)
    local mine = message.from == "me"
    local width = mine and column * 0.78 - 32 or column
    local layout = laid_out(self, page, message, width, mine and "#ffffff" or message.from == "problem" and theme.red or theme.ink, mine)
    local height = layout.height + (mine and 18 or 4)
    items[#items + 1] = { mine = mine, layout = layout, height = height, width = width }
    total = total + height + 20
  end
  for _, message in ipairs(messages) do item(message) end
  local answer = self.cache.answer
  if answer then
    if answer.text ~= "" then
      answer.from = "claude"
      item(answer)
    end
    total = total + 26
  end

  self.cache.most = math.max(0, total - page.height)
  self.cache.scroll = math.max(0, math.min(self.cache.scroll or 0, self.cache.most))
  local y = 24 + math.min(0, page.height - total) + self.cache.scroll
  for _, one in ipairs(items) do
    if y + one.height > 0 and y < page.height then
      if one.mine then
        local wide = one.layout.width + 32
        page:rect(left + column - wide, y, wide, one.height, { fill = theme.blue, radius = 19 })
        draw_text(page, one.layout, left + column - wide + 16, y + 8, theme, one.width)
      else draw_text(page, one.layout, left, y, theme, one.width) end
    end
    y = y + one.height + 20
  end
  if answer then
    for i = 0, 2 do page:circle(left + 6 + i * 13, y, 4, { fill = theme.soft, opacity = i == self.cache.dots and 1 or 0.35 }) end
    if answer.doing then page:text(left + 48, y + 5, answer.doing .. "…", { size = 13, fill = theme.soft }) end
  end
  if self.cache.scroll > 40 then
    local x, down = page.width / 2, page.height - 26
    page:circle(x, down, 16, { fill = theme.field, stroke = theme.line, stroke_width = 1 })
    page:svg(string.format('<path d="M%g %g l5 5 l5 -5 M%g %g v-11" fill="none" stroke="%s" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/>',
      x - 5, down + 1, x, down + 6, theme.ink))
    page:button(x - 20, down - 20, 40, 40, function(self) self.cache.scroll = 0 end)
  end
end

-- The lines of what is being typed, with the cursor in its place.
local MARK = "\226\128\139" -- a space without width
local function draft_lines(self, page, width)
  local text, at = self.cache.draft or "", self.cache.at or 0
  local layout = lay_out(page, text:sub(1, at) .. MARK .. text:sub(at + 1), width, "", true)
  return layout.lines
end

local function draw_composer(self, page, theme, lines)
  local column = math.min(page.width - 40, 720)
  local left, tall = (page.width - column) / 2, page.height - 18
  page:rect(left, 4, column, tall, { fill = theme.field, radius = math.min(22, tall / 2) })
  local top = 4 + tall / 2 - #lines * LEADING / 2
  if (self.cache.draft or "") == "" then
    page:text(left + 20, top + 16, "Message Claude", { size = SIZE, fill = theme.soft })
  end
  for i, line in ipairs(lines) do
    local x, y = left + 18, top + (i - 1) * LEADING
    for _, run in ipairs(line) do
      local before, after = run.text:match("^(.-)" .. MARK .. "(.*)$")
      local o = { size = SIZE, fill = theme.ink }
      if before then
        local wide = page:measure(before, o)
        page:text(x + run.x, y + 16, before, o)
        if self.cache.focused ~= false then page:rect(x + run.x + wide - 0.5, y + 2, 2, 18, { fill = theme.blue, radius = 1 }) end
        page:text(x + run.x + wide, y + 16, after, o)
      else page:text(x + run.x, y + 16, run.text, o) end
    end
  end
  local x, y, busy = left + column - 22, 4 + tall - 22, self.cache.answer ~= nil
  local ready = busy or (self.cache.draft or ""):find("%S")
  page:circle(x, y, 15, { fill = ready and theme.blue or theme.line })
  if busy then page:rect(x - 5, y - 5, 10, 10, { fill = "#ffffff", radius = 2 })
  else
    page:svg(string.format('<path d="M%g %g v-12 M%g %g l5.5 -5.5 l5.5 5.5" fill="none" stroke="#ffffff" stroke-width="2.4" stroke-linecap="round" stroke-linejoin="round"/>',
      x, y + 6, x - 5.5, y - 0.5))
  end
  page:button(x - 22, y - 22, 44, 44, function(self) if self.cache.answer then stop(self) else send(self) end end)
end

local function insert(self, text)
  local draft, at = self.cache.draft or "", self.cache.at or 0
  text = text:gsub("\r\n?", "\n"):gsub("[%z\1-\8\11-\31\127]", "")
  self.cache.draft, self.cache.at = draft:sub(1, at) .. text .. draft:sub(at + 1), at + #text
end
-- The start of the letter before or after `at`, which can have several bytes.
local function letter(draft, at, way)
  repeat at = at + way until at <= 0 or at >= #draft or (draft:byte(at + 1) or 0) < 128 or draft:byte(at + 1) >= 192
  return math.max(0, math.min(#draft, at))
end

local KEYS = {
  enter = function(self) send(self) end,
  ["shift+enter"] = function(self) insert(self, "\n") end,
  ["alt+enter"] = function(self) insert(self, "\n") end,
  ["ctrl+j"] = function(self) insert(self, "\n") end,
  esc = stop,
  ["ctrl+n"] = fresh,
  ["ctrl+o"] = next_model,
  left = function(self) self.cache.at = letter(self.cache.draft or "", self.cache.at or 0, -1) end,
  right = function(self) self.cache.at = letter(self.cache.draft or "", self.cache.at or 0, 1) end,
  home = function(self) self.cache.at = 0 end,
  ["end"] = function(self) self.cache.at = #(self.cache.draft or "") end,
  backspace = function(self)
    local draft, at = self.cache.draft or "", self.cache.at or 0
    if at == 0 then return end
    local from = letter(draft, at, -1)
    self.cache.draft, self.cache.at = draft:sub(1, from) .. draft:sub(at + 1), from
  end,
  ["ctrl+u"] = function(self) self.cache.draft, self.cache.at = "", 0 end,
  up = function(self) self.cache.scroll = (self.cache.scroll or 0) + 60 end,
  down = function(self) self.cache.scroll = (self.cache.scroll or 0) - 60 end,
  pageup = function(self) self.cache.scroll = (self.cache.scroll or 0) + 400 end,
  pagedown = function(self) self.cache.scroll = (self.cache.scroll or 0) - 400 end,
}
KEYS["ctrl+a"], KEYS["ctrl+e"] = KEYS.home, KEYS["end"]

local function look(self)
  local found = rex.exec({ "/usr/bin/defaults", "read", "-g", "AppleInterfaceStyle" }, { timeout = 3 })
  local theme = found and found.code == 0 and found.stdout:find("Dark") and "dark" or "light"
  if theme ~= self.cache.theme then self.cache.theme = theme self:redraw() end
end

kit.block{
  name = "local.chat.block",
  title = "Chat",
  description = "Chat with Claude in a window that looks like an app.",
  methods = {
    -- The canvas is a picture, so this is how scripts and agents read the chat.
    messages = {
      description = "The messages in this chat.",
      args = {},
      run = function(self) return { messages = saved(self).messages or {}, answering = self.cache.answer ~= nil } end,
    },
    send = {
      description = "Send a message to Claude.",
      args = { text = "string" },
      run = function(self, args) send(self, args.text) return {} end,
    },
  },
  on = {
    mouse = function(self, event)
      if event.kind == "wheel" then self.cache.scroll = (self.cache.scroll or 0) - (event.dy or 0) * 22
      else kit.click(self, event) end
    end,
    paste = function(self, event) insert(self, event.text) end,
    focus = function(self, event) self.cache.focused = event.focused end,
  },
  key = function(self, event)
    local run = KEYS[event.key]
    if run then run(self)
    elseif event.text and event.text ~= "" and not event.key:find("^ctrl%+") then insert(self, event.text)
    elseif event.key == "space" then insert(self, " ") end
  end,
  draw = function(self, frame)
    if not self.cache.looking then
      self.cache.looking = true
      self:after(0, look)
      self:every(20, look)
    end
    local name = self.options.theme == "light" and "light" or self.options.theme == "dark" and "dark" or self.cache.theme or "light"
    local theme = { name = name }
    for key, value in pairs(THEMES[name]) do theme[key] = value end
    if background(self)[name] then for key, value in pairs(GLASS[name]) do theme[key] = value end end
    draw_background(self, frame, theme)
    local composer = kit.canvas(self, frame, { name = "composer" })
    local column = math.min(composer.width - 40, 720)
    local lines = draft_lines(self, composer, column - 70)
    while #lines > 8 do table.remove(lines, 1) end
    local tall = math.ceil((#lines * LEADING + 22 + 18) * composer.rows / composer.height)
    if frame.height < tall + 8 then frame:print(1, 1, "Make this pane taller") return end

    local header = kit.canvas(self, frame, { name = "header", height = 3 })
    draw_header(self, header, theme)
    header:show()
    local messages = kit.canvas(self, frame, { name = "messages", y = 4, height = frame.height - 3 - tall })
    draw_messages(self, messages, theme)
    local shown, why = messages:show()
    if not shown and why ~= "loading" then frame:print(2, 5, why) end
    composer = kit.canvas(self, frame, { name = "composer", y = frame.height - tall + 1, height = tall })
    draw_composer(self, composer, theme, lines)
    composer:show()
  end,
}
