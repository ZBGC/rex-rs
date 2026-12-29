# Build a block with an AI agent

You can describe a block, and let Claude Code, Codex or another coding agent write it. Rex blocks are new, so agents don't know them yet. RexKit teaches them, and lets them test what they make.

## Set it up

```bash
rexkit new my-block
cd my-block
```

This writes an `AGENTS.md`, which most agents read by themselves. In one pane, run `rexkit dev`, to see the block change while the agent works. In another, start your agent in the same folder.

To teach your agent about Rex blocks everywhere, and not only in this folder:

```bash
npx skills add ZBGC/rexkit
```

## Prompts to start with

**A GUI for a command**

> Read AGENTS.md. Make this block a GUI for `docker ps`: one row for each container, with its name, its state as a colored dot, and a button to restart it. Use kit.canvas. Run `rexkit check` before you say it's done.

**A dashboard**

> Read AGENTS.md. Make this block show my open pull requests from `gh pr list --json title,url,reviewDecision`, again every minute. Put those that I can merge first. A click opens one in the browser.

**A log that's easy to read**

> Read AGENTS.md. Make this block follow /tmp/app.log. Errors are red, and `e` shows only errors.

**Something for your agents**

> Read AGENTS.md. Make this block list every coding agent that is open, with those that wait for me at the top. A click goes to that agent.

## What makes a good prompt

- **Name the command** that has the data. "Show my containers from `docker ps`" works better than "show my containers".
- **Say what a click or key does.** Otherwise you get something to look at.
- **Say how it should look**, or paste a screenshot of something you like.
- **Ask for one thing at a time.** First the data, then the looks, then the buttons.

## How it tests its work

The agent can do this by itself. It runs in a hidden copy of Rex, and leaves yours alone:

```bash
rexkit check                       # does it load and draw? If not, why, and how to fix it
rexkit try space text:hello enter  # presses keys, then prints what the block shows
rexkit try picture:block.png       # saves what it looks like, with its canvases and images
```

A `kit.canvas` is a picture, so it isn't in the text that `rexkit try` prints. The step `picture:block.png` saves it as a file, and most agents can look at one. `size:50,40` before it shows how the block fits a phone:

```bash
rexkit try wait:2 picture:wide.png size:50,40 wait:1 picture:phone.png
```

The pictures need `rexkit` 0.2.11 or later, on macOS or Linux. If the agent says it's done without them, ask:

> Save a picture of the block with `rexkit try`, look at it, and fix what is cut off, covered or hard to read. Do the same at the size of a phone.

## When it gets stuck

> Run `rexkit check` and fix what it says. Then read https://raw.githubusercontent.com/ZBGC/rexkit/main/docs/rex-blocks.md, above all "What to watch out for".

A block runs programs as you, with your permissions. Read what the agent wrote before you install it, as with any code.
