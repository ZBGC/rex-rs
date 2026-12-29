# Agent data

Rex tells blocks whether a coding agent is working, blocked, or done. This describes the next level down: what an agent changed, what it answered, and how much of its plan is used, in one form for every agent.

It's plain JSON and Git, so it needs nothing from RexKit. A block in another language can use it, and Rex could build it in. RexKit's [`rexkit-agents`](https://github.com/ZBGC/rexkit/tree/main/crates/rexkit-agents) reads and writes it.

This is version 1. New fields and agents can be added, and readers must ignore what they don't know.

## Agents

`claude-code`, `codex`, `antigravity`, `gemini`, `opencode` and `copilot`. These are the names that agents give as `app` in their [program status](https://www.superlogical.com/rex/docs/build/program-status.md).

## Turns

A turn is everything that changed in a Git repository from when an agent reported `working` until it stopped. `blocked` is part of the turn. This works for any agent that reports its status.

Each turn has two commits, with the files before and after it. They belong to no branch, and are found by these refs:

```
refs/rexkit/turns/ID/before
refs/rexkit/turns/ID/after
```

- `ID` is when the turn started, in Unix milliseconds.
- `after` is missing while the turn runs.
- The message of `before` has the agent's `app` as its first line, and its terminal's block ID below.
- A turn that changed nothing isn't kept, and neither are turns before the last 50.
- Hold `rexkit-turns.lock` in the Git directory while writing. Create it only if it doesn't exist, and remove it afterwards.
- If the same terminal has an unfinished turn that started less than 5 seconds ago, another block has saved it already.

So `git diff refs/rexkit/turns/ID/before refs/rexkit/turns/ID/after` shows a turn. As JSON:

```json
{ "id": 1798400000000, "app": "claude-code", "pane": "block:01a2…", "before": "3f1c…", "after": "9ab0…" }
```

## Conversations

```json
{
  "agent": "claude-code",
  "id": "6d1f…",
  "title": "Fix the build",
  "directory": "/src/app/web",
  "project": "/src/app",
  "updated": 1798400000000,
  "open": true,
  "pane": "block:01a2…"
}
```

- `directory` is where the agent started, and `project` is the top of its Git repository, or else the same directory. Worktrees belong to their repository's project. Both are null if the agent doesn't say.
- `updated` is in Unix milliseconds.
- `open` says whether a terminal has it open, and `pane` is that terminal's block ID in Rex. Claude Code tells. One of another agent is only found if its command has the conversation's ID, as when it's continued. On Windows, none is.
- Conversations that a program had, and not a person, are left out for Claude Code and Codex. The others don't tell them apart.

## Shared memory

A workspace is some repositories, and a directory with these files:

| File | For |
| --- | --- |
| `MEMORY.md` | What the agents tell each other |
| `AGENTS.md`, `GEMINI.md`, `.github/instructions/project.instructions.md` | The same instructions three times: which repositories there are, and to read and keep the memory |

Each agent gets them its own way, without a change to its settings:

| Agent | Repositories | Instructions |
| --- | --- | --- |
| Claude Code | `--add-dir` | `--append-system-prompt` |
| Codex | `--add-dir`, or `-c sandbox_workspace_write.writable_roots=[…]` to continue | `-c developer_instructions=…` |
| Antigravity | `--add-dir` | It reads `AGENTS.md` in those |
| Gemini CLI | `--include-directories` | It reads `GEMINI.md` in those |
| OpenCode | `permission.external_directory` in `OPENCODE_CONFIG_CONTENT` | `instructions` in there |
| Copilot CLI | `--add-dir` | `COPILOT_CUSTOM_INSTRUCTIONS_DIRS` |

`Workspace` in `rexkit-agents` does this.

## Usage limits

```json
{
  "agent": "antigravity",
  "models": "Gemini Models",
  "limits": [{ "name": "5 hours", "used_percent": 7, "resets_at": 1798410000 }]
}
```

`models` is null if the agent has one set of limits. `used_percent` is null if the limit isn't in effect, and `resets_at` is in Unix seconds, or null if the agent doesn't say.

## Answers

```json
{ "text": "Yes, there's a race.", "activity": "", "conversation": "6d1f…", "failed": false, "stopped": false }
```

`text` is Markdown. `activity` is what the agent is doing while it works, such as `Read main.rs`. Pass `conversation` back to continue.

## From any language

```bash
rexkit agent turns [DIR]      # the repository's turns, as JSON
rexkit agent diff ID [DIR]    # what a turn changed
rexkit agent conversations    # every saved conversation, as JSON
rexkit agent usage            # every agent's limits, as JSON
rexkit agent models AGENT     # the models that an agent offers, as JSON
```

## If Rex builds this in

The parts are separate, so Rex can take over any of them. Of these, a turn event with the changed files would help most: Rex already knows when an agent starts and stops, while each block now has to ask once a second. `rexkit-agents` would then use Rex's data behind the same API, and blocks wouldn't have to change.
