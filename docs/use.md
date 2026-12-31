# Find, install and open blocks

You need Rex 1.1.0-preview.4 or later. Custom blocks are experimental in Rex, so an update can break one until its author fixes it.

## Find one

- [The gallery](gallery.md): pictures of blocks, and how to install each
- [RexKit's examples](https://github.com/ZBGC/rexkit-examples): a music player, a photo desk, a chat, your coding agents, any log, and more
- [rexpluginmarketplace.com](https://rexpluginmarketplace.com): plugins by the community, blocks among them
- [Which blocks work with which Rex](https://github.com/ZBGC/rexkit/tree/compat): tested every day

**A block runs programs as you, with your permissions.** Only install blocks from people you trust, or read `block.lua` first.

## Install it

Follow the block's README. These are the usual ways:

| | |
| --- | --- |
| Shared with [`rexkit share`](share.md) | `rexkit add OWNER/REPO` |
| In the community's registry | `rexpkg install ID`, with [rexpkg](https://github.com/bedirhangull/rexpkg) |
| You have its folder, with `block.lua` | `rexkit install` in that folder |

For the first and the last one, [install RexKit](install.md). For example, this installs the block Notes:

```bash
git clone https://github.com/ZBGC/rexkit-examples
cd rexkit-examples/lua/notes
rexkit install
```

## Open one

```bash
rex block new local.notes.block
```

It opens beside the pane you are in. `rex block types` lists the names of all blocks that you have. To put it somewhere else, or give it options:

```bash
rex block new --split below --ratio 30 local.notes.block
rex block new local.notes.block '{"dir":"/Users/me/Notes"}'
```

Which options there are is up to the block.

## A key for a block

Put this in Rex's configuration, `~/.config/rex/init.lua`. It opens the block in a tab of its own:

```lua
rex.action{
  name = "open_notes",
  title = "Open Notes",
  run = function()
    local tab, err = rex.session.new_window{ layout = rex.layout.block{ flavor = "local.notes.block" } }
    if not tab then error(err, 0) end
  end,
}
rex.bind("ctrl+shift+n", "open_notes")
```

Then run `rex config reload`. The action is also in Rex's command palette, and `rex do open_notes` runs it from a pane.

A key can also call a method of the block you are in: `rex.bind("ctrl+shift+a", "local.agents.block.reply")`.

## On your phone

Open the session in Rex on your iPhone, and the block is there. It runs on your computer, so there is nothing to install on the phone. A good block changes its layout to fit.

## Remove one

`rexkit install` and `rexkit add` put a folder in `~/.config/rex`, and a line in `init.lua` there, such as:

```lua
require("block_notes").setup()
```

Delete that line, run `rex config reload`, and delete the folder `block_notes`. For a block from the registry, use `rexpkg remove ID`.
