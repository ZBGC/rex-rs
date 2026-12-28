# Block messages

A small convention that lets Rex blocks from different authors work together, such as a diff viewer that sends a line to a chat. It needs nothing from RexKit: any block, in Lua or another language, can follow it, and Rex could build it in.

This is version 1. New topics and fields can be added, and readers must ignore what they don't know.

## Receiving

A block that takes messages has a method named `block_message`, with these arguments:

| Argument | Type | |
| --- | --- | --- |
| `topic` | string | What the message is about, such as `selection` |
| `data` | string | JSON. It's text, because Lua has one empty table for both `[]` and `{}` |
| `from` | string | The sender's block ID. Optional |

It should return quickly, and ignore topics that it doesn't use.

```lua
methods = {
  block_message = {
    description = "Take a message from another block.",
    args = { topic = "string", data = "string", from = "string?" },
    run = function(self, args)
      if args.topic == "selection" then
        self.state = { selection = rex.json.decode(args.data) }
      end
    end,
  },
}
```

## Saying what a block takes

A block that takes messages can also have a method named `block_actions`. It has no arguments, and returns the topics with a title for people:

```lua
{ actions = { { topic = "selection", title = "Save to notes" } } }
```

So a block can ask the others in its session, and offer the user those that fit. That works with blocks it has never heard of. If one block fits, send to it. If several do, let the user choose.

## Answering

`block_message` can return `answer`, a string with JSON. It's how one block asks another, such as a chat that asks a log for its selected line:

```lua
{ answer = rex.json.encode({ text = "error: no such file" }) }
```

A block that has no answer leaves it out. Answer from what you already have, because the other block waits.

## Sending

Call `block_message` on the other blocks in your own session. Blocks without the method return an error, which you can ignore. Send from `self:after(0, ...)`, and not from inside a method, so that two blocks can't wait for each other.

From a script, `rex block call` does it:

```bash
rex block call -b chat block_message '{"topic":"selection","data":"{\"text\":\"let x = 1;\"}"}'
```

## Topics

Name your own topics with a prefix, such as `timer.done`. These are shared:

| Topic | Data | Meaning |
| --- | --- | --- |
| `selection` | `directory`, `path`, `line`, `text`, `note` | The user picked this and wants to use it in the other block. All are optional. `path` is relative to `directory`, and `line` counts from 1 |
| `selection.get` | None | Asks for what is selected. The answer has the fields of `selection` |
| `agent.turn` | `directory`, `app`, `id`, `files` | A coding agent finished a turn that changed `files`, a list of paths |

## Safety

Anything that can talk to the Rex server can send a message. So show it to the user, and don't act on it alone: put a selection in the input, for example, and let the user send it. Never pass a message straight to an agent or a shell. The same goes for an answer.

## In RexKit

In Lua, [the kit](lua-kit.md#shared-actions) has `accepts`, `kit.receivers`, `kit.send` and `kit.ask`. In Rust, `BlockLuaOptions::accepts("selection", "Ask about this")` adds `block_actions`.

```rust
// Send, from any event. Without a flavor, every block in the session gets it.
self.calls.push(RexCall::message(None, "timer.done", &json!({ "seconds": 60 })));

// Receive.
fn on_message(&mut self, message: &Message) {
    if message.topic == "timer.done" { /* ... */ }
}
```

To ask, push `RexCall::ask` instead. The other block returns its answer from `answer`, and it arrives in `on_answer`.

Receiving also needs `BlockLuaOptions::receive_messages`. If no block took the message, `on_call_failed` gets the method `RexCall::MESSAGE`.
