# rexkit-agents

Coding agents for [Rex](https://www.superlogical.com/rex) blocks. One API for Claude Code, Codex, Antigravity, Gemini CLI, OpenCode and Copilot CLI, so a block doesn't have to know how each of them works.

| To | Use |
| --- | --- |
| Get what an agent changed each time it finishes | `Follower` |
| List saved turns, show their changes, and undo them | `Repo` |
| Ask an agent something and follow its answer | `ask` |
| Let the user allow or deny what it wants to do (Claude Code) | `ask_with` |
| See how much of a plan's limits is used | `usage` |
| List the models that an agent offers | `models` |
| List every saved conversation, and continue one | `conversations` |
| Start an agent with several repositories, and a memory that all agents share | `Workspace` |

`conversations` and `Workspace` work with all six agents. Codex also works with `ask`, `ask_with` and `models`. `Follower` and `Repo` work with every agent that reports its status to Rex.

It runs the user's own `claude`, `codex` and `agy` commands, with their sign-in. Asking counts toward their plan's limits, and the rest uses no tokens.

The data has an [open format](https://github.com/ZBGC/rexkit/blob/main/docs/agent-data.md) that other languages can read. The [review, chat, and usage blocks](https://github.com/ZBGC/rexkit-examples) are built on this crate.
