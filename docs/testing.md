# Test your block

A test is a file in the folder `tests`, with a step on each line. This is `tests/click.txt`:

```text
# Space counts as a click.
space
see:clicks: 1
```

```bash
rexkit test
```

```text
ok      click
All 1 passed.
```

Each test opens the block in a new, hidden copy of Rex, and leaves yours alone. It fails if something doesn't show up, or if the block has an error. `rexkit test click` runs only that one. A block from `rexkit new` has this file already.

## Steps

All steps of [`rexkit try`](commands.md#test-it) work, such as `enter`, `text:hello`, `click:3,5` and `size:50,40`. A test also has:

| Step | |
| --- | --- |
| `see:TEXT` | Waits until the block shows the text, for up to 3 seconds |
| `miss:TEXT` | Waits until it doesn't |
| `live:KEY:TEXT` | Hands the text to `on_live`, in place of what a program would say |
| `press:TEXT` | Presses the part that says this, such as a button |
| `answer:TEXT` | Answers what [`kit.prompt`](talk.md) asks, or says it to `kit.listen`. Without a text, nobody answers |
| `look:NAME` | Compares the block with a picture |
| `options:JSON` | Opens the block with these options, wherever the line is |

`see` finds text in [parts](parts.md) too, also when they are pictures. A line that starts with `#` and a space is a comment.

## Samples in place of live data

In a test, nothing in `live` runs, so the result is the same on every computer. Say what the program would have said:

```text
live:pulls:3 open
see:3 open
live:pulls:@many.txt
live:pulls:{"error":"no connection","code":1}
see:no connection
```

`@many.txt` is a file in `tests`. JSON becomes the whole `data` of `on_live`. In other text, `\n` is a line break. `kit.work` runs as always.

## Pictures of your block

`look:start` saves a picture the first time, in `tests/pictures/macos` or `linux`. After that, the test fails if the block looks different, and says where the new picture is. If the change is right:

```bash
rexkit test --accept
```

Add the pictures to Git. The fonts differ between computers, so Mac and Linux have their own. Linux needs `rsvg-convert` or ImageMagick for them. On Windows, `look` is left out.

Something that moves or shows the time looks different each time, so take the picture where nothing does.

To see all of it at once, in a pane and on a phone:

```bash
rexkit preview
```

This writes a page with a picture of the block at the end of each test, and prints where it is.

## On GitHub

Rex runs without a screen, so the tests work in GitHub Actions too. Put Rex in a step before `rexkit test`, as [Rex's own docs](https://www.superlogical.com/rex/docs) say for Linux.
