# rexkit-chat

A [Rex](https://www.superlogical.com/rex) block for chatting with Claude Code or Antigravity.

![Asking a question in the chat block](https://raw.githubusercontent.com/ZBGC/rexkit/main/demo/chat.gif)

```bash
cargo install rexkit-chat
rexkit-chat install
rex config reload
rex block new dev.rexkit.chat.window '{"dir":"~/src/app"}'
```

`dir` is the folder new chats work in. Without it, that is your home folder.

| Key | |
| --- | --- |
| `enter` | Send. `shift+enter` adds a line |
| `esc` | Stop the answer |
| `ctrl+n` | New chat |
| `ctrl+t` | Switch a new chat between Claude and Antigravity |
| `ctrl+r` | Switch between reading files only, and also editing them |
| `ctrl+up` `ctrl+down` | Previous or next chat |
| `pageup` `pagedown` | Scroll |

The list of chats shows in panes at least 76 columns wide.

- It runs your own `claude` or `agy` command, with your sign-in, and each message counts toward your plan's limits.
- A chat starts with read-only access. It can't show permission prompts, so the agent can't do things that would need one.
- Chats are kept in `~/.local/share/rexkit-chat`, or `%LOCALAPPDATA%\rexkit-chat` on Windows. They stay on your machine, apart from what the agent sends to its own service.

It needs Rex 1.1.0-preview.4 or later.
