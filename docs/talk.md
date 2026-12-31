# Ask, talk and listen

Ask the user on their phone, say something aloud, or let them speak in place of typing. This needs `rexkit` 0.2.13 or later, and a block made with [`kit.block`](lua-kit.md).

## Ask on any device

```lua
kit.prompt(self, { title = "Delete 3 files?", items = { "Delete", "Keep" } }, function(self, answer, why)
  if answer == "Delete" then delete(self) end
end)
```

The question opens in the Rex app on every device that the user has connected, such as a Mac and a phone. The first answer counts, and closes it on the others. Your block goes on meanwhile.

Without `items`, the user types a text:

```lua
kit.prompt(self, { title = "Name of the branch", placeholder = "fix-login" }, function(self, name) ... end)
```

| | |
| --- | --- |
| `title` | The question |
| `items` | What to choose from: texts, or tables with `id`, `title`, `subtitle`, `icon` and `detail`. The answer is the `id` |
| `multiple` | Several of them. The answer is then a list |
| `allow_other` | A text in place of an item. The answer is then `{ text = "..." }` |
| `value`, `placeholder` | The text to start with, and the hint in an empty field |
| `confirm` | What the button says |
| `timeout` | Seconds to wait: 300, and 3600 at most |

Without an answer, `answer` is nil, and `why` says what happened: `cancelled`, `timeout`, `no_client` if no app is connected, `busy` if another question is open, `unsupported` or `failed`. Treat all of them as a no.

A question on a phone only shows while Rex is open there. To ask inside the block, use [a dialog](parts.md#dialogs).

## Talk and listen

```lua
kit.say(self, "The build is done.")
```

It comes out of the phone if that [listens through Rex](lua-kit.md#sound), and otherwise out of the computer. `voice` and `rate` change how it sounds, and `done(self, err)` comes at the end. A new text ends the one before. `rexkit sound off` silences this too.

```lua
self.cache.listening = kit.listen(self, {
  progress = function(self, text) self.cache.heard = text self:redraw() end,
}, function(self, text, err)
  self.cache.listening = nil
  if text then send(self, text) else self.cache.problem = err end
  self:redraw()
end)
```

It ends when the user stops talking. `stop()` on what it returns ends it now, and `cancel()` throws it away. Show that it listens from the first `progress`, which has an empty text.

| | |
| --- | --- |
| `language` | Such as `en-US`. Without it, the computer's |
| `silence` | How many seconds of silence end the turn: 1.5 |
| `timeout` | The seconds after which it ends anyway: 60 |
| `from` | `"phone"` or `"computer"`. Without it, the phone's microphone if one is connected |
| `file` | The path of a recording, in place of a microphone |

Only listen after the user asked for it, such as with a button.

### What it needs

| | Say | Listen |
| --- | --- | --- |
| macOS | Nothing | macOS 26 or later, and Apple's command line tools: `xcode-select --install` |
| Linux | `espeak-ng` or `spd-say` | Your own program, see below |
| Windows | Nothing | Not yet |

**On a Mac,** Apple's own model writes it down on that computer, and nothing is sent anywhere. The first time takes some seconds longer, because the kit builds a small program for it, in the folder `rexkit/bin` beside your Rex configuration. macOS may also load the language, and asks once whether Rex may use the microphone.

**From a phone,** Rex has to send its microphone to the Mac: install Rex's audio driver as [for sound](lua-kit.md#sound), and turn on the microphone in **Settings > Developer** in Rex on the phone. `rex microphone status` says whether it's ready. We haven't tried `kit.listen` with a phone yet, so tell us if it doesn't work.

**On Linux,** the kit records, and a program of your own writes it down. Put it at `rexkit/listen` in the folder of your Rex configuration. It gets the path of a WAV file, and `REXKIT_LANGUAGE`, and prints the text. With [whisper.cpp](https://github.com/ggml-org/whisper.cpp), for example:

```bash
#!/bin/sh
exec whisper-cli -m ~/models/ggml-base.bin -nt -np -f "$1"
```

The kit can't hear silence there, so the turn ends with `stop()` or after `timeout`.

## Test it

In [a test](testing.md), nobody has to be there:

```text
press:Delete
answer:Keep
miss:Deleted
```

`answer:` without a text is a cancelled question, or silence.
