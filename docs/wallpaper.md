# A wallpaper for your terminal

```bash
rexkit wallpaper photo.jpg
```

Your shell starts again in this pane, with the picture behind its text. It stays there while you scroll, clear the screen, or use `vim`. `exit` takes it away.

In a new tab:

```bash
rex window new "Wallpaper" --shell=none -- rexkit wallpaper ~/Pictures/photo.jpg
```

| Option | |
| --- | --- |
| `--dim 55` | How much darker the picture gets, in percent, so that you can read the text. 0 leaves it as it is |
| `--light` | Makes it lighter instead, for a light theme |
| `-- PROGRAM...` | Runs this instead of your shell, such as `-- vim notes.md` |

The picture can be a JPEG, PNG, WebP or GIF, of which it shows the first frame. On macOS it can also be a HEIC, as iPhones make them. It's cut to the shape of the pane, never stretched.

## Good to know

- It's for macOS and Linux, and for one pane at a time.
- Programs that color their whole background, as some `vim` themes do, cover it.
- Rex keeps the picture in memory, up to about 20 MB for each pane, and twice that while a program such as `vim` has the whole screen.
- A program that saves the cursor's place, and only goes back to it later, can scroll the picture away until then.

## How it works

`rexkit` runs the program in a terminal of its own, and passes on everything as it is. Between two pieces of output, it puts the picture back with the [Kitty graphics protocol](https://sw.kovidgoyal.net/kitty/graphics-protocol/), which Rex supports, below the text. Rex itself isn't changed.
