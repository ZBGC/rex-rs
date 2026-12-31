# Put a GUI on a terminal app

This guide turns `git status` into a panel with your own fonts, colors, and a button. The same steps work for any command that prints something. You don't need to know Lua.

![The finished panel: a branch name, four changed files with colored badges, and a Stage all button](images/git-panel-button.webp)

You need [Rex](https://www.superlogical.com/rex) 1.1.0-preview.4 or later, macOS or Linux, and [`rexkit`](install.md). On Linux, also `rsvg-convert` or ImageMagick.

## How it works

A block can't show another program's window, such as `vim` or `lazygit`, inside a GUI. Instead, it runs commands that print text, reads what they say, and draws that its own way:

1. A **command** prints something: `git status --porcelain`
2. Your block **reads** it: this file changed, that one is new
3. Your block **draws** it: a badge, a name, a button
4. A click **runs another command**: `git add --all`

## 1. Make a block

In a terminal in Rex:

```bash
rexkit new git-panel
cd git-panel
rexkit dev
```

A new pane opens beside you. Leave `rexkit dev` running: whenever you save `block.lua`, the pane follows. If a change has a mistake, the pane keeps the last version that works, and `rexkit dev` says what is wrong.

## 2. Show what the command prints

Replace everything in `block.lua` with this, and change `FOLDER` to a project of yours that uses git:

```lua
---@type rexkit
local kit = require("block_git_panel.rexkit")

local FOLDER = "/path/to/your/project" -- change this to one of yours

kit.block{
  name = "local.git-panel.block",
  title = "Git panel",
  description = "Shows what changed in a project.",
  live = {
    status = { command = { "git", "status", "--porcelain", "--branch" }, cwd = FOLDER, every = 2 },
  },
  on_live = function(self, key, data)
    self.cache.status = data.error or data.text
  end,
  draw = function(self, frame)
    local y = 1
    for line in (self.cache.status or "Waiting for git"):gmatch("[^\n]+") do
      frame:print(1, y, line)
      y = y + 1
    end
  end,
}
```

Save it, and the pane shows something like this:

```text
## main
 D old-notes.txt
 M src/cart.js
?? "gift cards.md"
?? src/checkout.js
```

- `live` runs the command every 2 seconds, for as long as the block is open.
- `on_live` gets what it printed. `self.cache` is where the block remembers things.
- `draw` puts it on the screen. Rex calls it when something changed.

Change a file in your project, and the pane follows.

## 3. Draw it your way

Now the fun part. Replace everything again, and set `FOLDER` again:

```lua
---@type rexkit
local kit = require("block_git_panel.rexkit")

local FOLDER = "/path/to/your/project" -- change this to one of yours
local COLORS = { M = "#ffb454", A = "#7fd88f", D = "#ff6f6f", ["?"] = "#7aa2f7" }

-- Turns git's text into a branch and a list of files.
local function read(text)
  local branch, files = "?", {}
  for line in text:gmatch("[^\n]+") do
    local kind, name = line:match("^(..) (.+)$")
    if kind == "##" then
      branch = name:gsub("%.%.%..*", "")
    elseif kind then
      files[#files + 1] = {
        name = name:gsub('"', ""),
        letter = kind:match("%S"),
        staged = kind:find("^[MADR]") ~= nil,
      }
    end
  end
  return branch, files
end

kit.block{
  name = "local.git-panel.block",
  title = "Git panel",
  description = "Shows what changed in a project.",
  live = {
    status = { command = { "git", "status", "--porcelain", "--branch" }, cwd = FOLDER, every = 2 },
  },
  on_live = function(self, key, data)
    self.cache.error = data.error
    self.cache.branch, self.cache.files = read(data.text)
  end,
  draw = function(self, frame)
    local page = kit.canvas(self, frame)
    page:rect(0, 0, page.width, page.height, { fill = "#15141f" })
    page:text(24, 44, self.cache.branch or "Waiting for git", { size = 26, weight = 700, fill = "#ffffff", width = page.width - 160 })

    local files = self.cache.files or {}
    local note = self.cache.error or #files .. " changed files"
    page:text(24, 68, note, { size = 13, fill = "#8d8aa5", width = page.width - 48 })

    for i, file in ipairs(files) do
      local y = 90 + (i - 1) * 40
      page:rect(24, y, page.width - 48, 34, { fill = "#211f30", radius = 9 })
      page:circle(44, y + 17, 9, { fill = COLORS[file.letter] or "#8d8aa5" })
      page:text(44, y + 21, file.letter, { size = 11, weight = 700, fill = "#15141f", align = "center" })
      page:text(64, y + 22, file.name, { size = 14, fill = "#ffffff", width = page.width - 160 })
      if file.staged then
        page:text(page.width - 38, y + 22, "staged", { size = 12, fill = "#7fd88f", align = "right" })
      end
    end

    local shown, why = page:show()
    if not shown and why ~= "loading" then frame:print(1, 1, why) end
  end,
}
```

![The same files on a dark background, with a large branch name and a colored badge for each](images/git-panel-canvas.webp)

- `read` turns git's text into a list. This is the part that you change for another program.
- `kit.canvas` is a free space to draw on, measured in points and not in letters. `rect`, `circle` and `text` take a place, a size and a color.
- `page:show()` puts it on the screen. If it can't, it says why.

Try a few things: another `fill`, a larger `radius`, or `font = "Avenir Next"` in one of the texts.

## 4. Add a button

Three small additions. First, what the button does. Put this above `kit.block{`:

```lua
local function stage(self)
  kit.work(self, { command = { "git", "add", "--all" }, cwd = FOLDER }, function(self, result)
    self.cache.error = result.error
    kit.sound(self, result.error and "error" or "done")
    self:redraw()
  end)
end
```

Then let the block hear clicks, and give the button a key too. Put this above `draw = `:

```lua
  on = { mouse = kit.click },
  methods = {
    stage = { title = "Stage all", description = "Stage every change.", keys = "s", run = stage },
  },
```

Last, draw it. Put this above `local files = `:

```lua
    page:rect(page.width - 124, 24, 100, 32, { fill = "#6c5ce7", radius = 16 })
    page:text(page.width - 74, 45, "Stage all", { size = 13, weight = 600, fill = "#ffffff", align = "center" })
    page:button(page.width - 124, 24, 100, 32, stage)
```

Click it, or press `s`. It stages your changes for real, as `git add --all` does. `git reset` undoes that.

![After a click: every file says staged](images/git-panel-staged.webp)

- `page:button` is an invisible place to click. The `rect` and `text` are what you see.
- `kit.work` runs a command once, and tells you when it ends.
- `kit.sound` plays a short sound. Leave it out if you like it quiet.

The finished file is in the [examples](https://github.com/ZBGC/rexkit-examples/blob/main/lua/git-panel/block.lua).

## 5. Keep it

Stop `rexkit dev` with `ctrl+c`. Then:

```bash
rexkit check                              # is everything all right?
rexkit try wait:2 picture:panel.png       # what does it look like?
rexkit install
rex block new local.git-panel.block
```

To let others install it, see [Share it](share.md).

## Now with your own app

Change the command, and what `read` does with it. What fits depends on your app:

| Your app | Use |
| --- | --- |
| Prints an answer and ends, such as `docker ps` or `gh pr list` | `live` with `every`, as above |
| Keeps printing, such as `tail -f` or a dev server | `live` without `every`. Each new line arrives as it comes |
| Can print JSON, such as `gh pr list --json title` | The same, and `rex.json.decode(data.text)`. That's easier than reading text, so look for a `--json` option first |
| Waits for you to type lines | `live` with `stdin = true`, and `kit.write(self, key, text)` |
| Fills the whole screen, such as `htop` or `lazygit` | Not that program itself. Use the commands behind it, such as `ps` or `git` |

[Live data](lua-kit.md#live-data) has all the options.

## Next

- [Let an AI agent build it with you](with-an-agent.md)
- [Everything a canvas can do](lua-kit.md#any-font-and-free-layouts)
- [How Rex blocks work](rex-blocks.md)
