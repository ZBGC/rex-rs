# All commands

`rexkit --help` prints this too. [Install it](install.md) first. Most commands work on the block in the folder you are in.

## Make a block

| | |
| --- | --- |
| `rexkit new NAME` | Creates a block in the folder NAME, in Lua |
| `rexkit new NAME --rust` | The same, [in Rust](rust.md). It needs Rust's compiler |
| `rexkit dev` | Opens the block in a pane, and reloads it when you save. If a change doesn't work, the last version that does stays, and you see why. `--test` runs its tests each time too |
| `rexkit install` | Keeps the block in your Rex |
| `rexkit kit` | Updates `rexkit.lua` in the block, or adds it |

## Test it

These run the block in a hidden copy of Rex, and leave yours alone.

| | |
| --- | --- |
| `rexkit check` | Says why the block doesn't load or draw, and how to fix it |
| `rexkit try STEP...` | Does each step in the block, then prints what it shows |
| `rexkit test [NAME...]` | Runs [the block's tests](testing.md). `--accept` keeps what it looks like now as the right pictures |
| `rexkit preview` | Makes a page with [pictures of the block](testing.md#pictures-of-your-block), in a pane and on a phone |

`rexkit check --config DIR FLAVOR` checks any plugin, also one that wasn't made with RexKit. DIR is a Rex configuration folder that loads it. `--options JSON` opens the block with options, and `--load` only loads it.

The steps of `rexkit try`:

| Step | |
| --- | --- |
| `space`, `enter`, `ctrl+n`, `x` | Presses a key |
| `text:HELLO` | Types text |
| `paste:HELLO` | Pastes text |
| `click:X,Y` | Clicks a cell. The top left is `1,1` |
| `right:X,Y` | The same with the right mouse button |
| `drag:X,Y,X,Y` | Holds the mouse button at the first cell, and lets go at the second |
| `focus:in`, `focus:out` | Gives or takes the keyboard focus |
| `wait:SECONDS` | Waits |
| `screen` | Prints the screen now, as well as at the end |
| `picture:FILE` | Saves what the block looks like as a PNG file. Not on Windows |
| `size:COLUMNS,ROWS` | Gives the block another size. It starts with `80,24`, and a phone has about `50,40` |

`--options JSON` opens the block with options. For example, this looks at the block on a wide screen and on a phone:

```bash
rexkit try size:120,40 wait:2 picture:wide.png size:50,40 wait:1 picture:phone.png
```

## Share and get blocks

| | |
| --- | --- |
| `rexkit share [DIR...]` | Writes a GitHub workflow that [releases your block](share.md) |
| `rexkit pack` | Builds the download of your block in `dist`, as the workflow does |
| `rexkit add OWNER/REPO` | Installs a block that was released that way. With several in the repository: `OWNER/REPO/NAME` |
| `rexkit runtime` | Installs or updates [the runtime](lua-kit.md#the-runtime), and the kit of all your blocks |

## Extras

| | |
| --- | --- |
| `rexkit sound [WHAT]` | Plays `done`, `error`, `message`, `attention` or a file, and says where. `off` and `on` are for [all blocks](lua-kit.md#sound) |
| `rexkit colors [NAME=#RRGGBB...]` | Shows or changes [the colors of all blocks](parts.md#colors) that use the kit's parts. `dark`, `light` and `reset` too |
| `rexkit wallpaper PICTURE` | Puts [a picture behind your shell](wallpaper.md) |
| `rexkit agent turns [DIR]` | Prints [what coding agents did](agent-data.md), for scripts. Also `diff ID [DIR]`, `usage` and `models AGENT` |

## Rex's own commands for blocks

They come with Rex, and work with any block.

| | |
| --- | --- |
| `rex block types` | Every kind of block that you can open |
| `rex block new FLAVOR [OPTIONS]` | Opens one. `--split below` and `--ratio 30` say where |
| `rex block ls` | The blocks that are open in this session |
| `rex block inspect -b BLOCK` | One block, with the methods it has |
| `rex block call -b BLOCK METHOD [ARGS]` | Calls a method |
| `rex send-key -b BLOCK KEY...` | Presses keys in it |
| `rex capture -b BLOCK` | Prints what it shows |
| `rex config check`, `rex config reload` | Checks your configuration, or reads it again |
