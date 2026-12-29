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
```

A `kit.canvas` is a picture, so `rexkit try` can't print the text on it. Ask for a method that returns what the block shows, or look at the pane yourself and tell the agent what's off.

## When it gets stuck

> Run `rexkit check` and fix what it says. Then read https://raw.githubusercontent.com/ZBGC/rexkit/main/docs/rex-blocks.md, above all "What to watch out for".

A block runs programs as you, with your permissions. Read what the agent wrote before you install it, as with any code.
