# Install RexKit

RexKit is one command, `rexkit`. It creates, reloads, tests, installs and shares blocks. You need [Rex](https://www.superlogical.com/rex/docs/installation) 1.1.0-preview.4 or later.

macOS and Linux:

```bash
curl -fsSL https://raw.githubusercontent.com/ZBGC/rexkit/main/install.sh | sh
```

Windows, in PowerShell:

```powershell
irm https://raw.githubusercontent.com/ZBGC/rexkit/main/install.ps1 | iex
```

Or with Rust, on any of them:

```bash
cargo install rexkit-cli
```

To update it, do the same again. Then run `rexkit runtime`, so that the blocks you have [use the new version too](lua-kit.md#one-kit-for-all-blocks).

## Try it

```bash
rexkit new my-block
cd my-block
rexkit dev
```

A pane opens with your block, and reloads whenever you save `block.lua`. `rexkit install` keeps it.

Next: [your first block, step by step](first-gui.md), or [let an AI agent write it](with-an-agent.md).

## What works where

| | macOS | Linux | Windows |
| --- | --- | --- | --- |
| Blocks, live data, slow work, messages | Yes | Yes | Yes |
| Pictures, GIFs and any font inside a block | Yes | Yes, with `rsvg-convert` or ImageMagick | No |
| Opening files, and dropping them on a block | Yes | Yes | No |
| Sound | Yes | Not listened to yet | Not listened to yet |
| Wallpaper | Yes | Yes | No |

A block runs on the computer with the Rex server. What it shows is also on your iPhone, if you open the session there.
