"""Writes docs/rex-functions.md and docs/kit-functions.md from the editor hints, which a test compares
with real Rex. `--check` only says whether they are up to date, and whether every command is documented."""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
HINTS = ROOT / "crates/rexkit-cli/src/hints.lua"
# What the docs call an object, by its name in the hints.
SHORT = {"Block": "self", "Timer": "timer", "Frame": "frame", "List": "list", "Field": "field",
         "TextView": "view", "Process": "process", "Canvas": "page"}

REX = """# Rex's functions

Everything that Rex gives a block, with or without RexKit. For what to do with it, read [How Rex blocks work](rex-blocks.md).

Rex's own docs don't list these for blocks yet. We learned them from Rex 1.1.0-preview.4, and a test checks that they exist. A `?` marks what you can leave out. In a type, `|` means "or", and `string[]` is a list of strings.
"""
KIT = """# RexKit's functions

Everything in `rexkit.lua`, the file beside your block. For examples, read [The Lua kit](lua-kit.md).

```lua
local kit = require("block_my_block.rexkit")
```

A `?` marks what you can leave out. In a type, `|` means "or", and `string[]` is a list of strings.
"""


def split_type(text):
    """Splits `type and words` where the type ends, which can have spaces inside brackets."""
    depth, quoted = 0, False
    for at, char in enumerate(text):
        if char == '"':
            quoted = not quoted
        elif not quoted and char in "{(<[":
            depth += 1
        elif not quoted and char in "})>]":
            depth -= 1
        elif char == " " and depth == 0 and not quoted and text[at - 1] not in ":,|":
            return text[:at], text[at + 1:]
    return text, ""


def code(text):
    # In a table, GitHub and mdBook read `\|` as a plain bar.
    return "`" + text.replace("|", "\\|") + "`"


def table(rows):
    lines = ["| | | |", "| --- | --- | --- |"]
    lines += [f"| {code(name)} | {code(kind)} | {words.replace('|', chr(92) + '|')} |" for name, kind, words in rows]
    return "\n".join(lines)


def fields(notes):
    rows = []
    for note in notes:
        if found := re.match(r"@field (\S+) (.*)", note):
            kind, words = split_type(found[2])
            rows.append((found[1], kind, words))
    return rows


def show_function(name, args, notes):
    owner, dot, rest = name.partition(":")
    out = [f"### `{SHORT.get(owner, owner) + dot + rest}({args})`"]
    words = " ".join(n for n in notes if not n.startswith("@"))
    if words:
        out.append(words)
    rows = []
    for note in notes:
        found = re.match(r"@param (\S+) (.*)", note)
        if found and found[1] != "self":
            rows.append((found[1], *split_type(found[2])))
    if rows:
        out.append(table(rows))
    returns = []
    for note in notes:
        if note.startswith("@return "):
            kind, words = split_type(note[8:])
            name, _, more = words.rstrip(".").partition(" ")  # Such as `error`, or `rows Or why there is none`.
            words = f" ({name}, {more[0].lower()}{more[1:]})" if more else f" ({name})" if name else ""
            returns.append(f"`{kind}`{words}")
    if returns:
        out.append("Returns " + ", then ".join(returns) + ".")
    return "\n\n".join(out)


def pages():
    parts, notes = {"rex": [REX], "kit": [KIT]}, []
    where = "rex"
    lines = HINTS.read_text().splitlines()
    for at, line in enumerate(lines):
        if line.startswith("---------"):
            title = lines[at + 1].removeprefix("-- ").strip()
            notes = []
            if title.startswith("rexkit.lua"):
                where = "kit"
            else:
                heading, _, words = title.partition(". ")
                parts[where].append(f"## {heading.rstrip('.')}" + (f"\n\n{words}" if words else ""))
        elif line.startswith("---"):
            if line.startswith("---@class ") and any(n.startswith("@class") for n in notes):
                parts[where].append(show_class(notes))
                notes = []
            notes.append(line[3:].strip())
        elif found := re.match(r"function ([\w.:]+)\((.*?)\) end", line):
            parts[where].append(show_function(found[1], found[2], notes))
            notes = []
        elif notes:
            if any(n.startswith("@class") for n in notes):
                parts[where].append(show_class(notes))
            notes = []
    return {name: "\n\n".join(p.strip() for p in part if p) + "\n" for name, part in parts.items()}


def show_class(notes):
    name = next(n for n in notes if n.startswith("@class"))[7:]
    name, _, base = name.partition(": ")
    rows = fields(notes)
    words = " ".join(n for n in notes if not n.startswith("@"))
    if name == "rex":
        return "### `rex`\n\n" + table([(f"rex.{n}", k, w) for n, k, w in rows])
    overload = next((n[10:] for n in notes if n.startswith("@overload ")), "")
    if name == "rex.exec":
        return ("### `rex.exec(argv, options?)`\n\nRuns a program, and waits until it ends.\n\n"
                + table([("argv", "string[]", "The program and its arguments."), ("options?", "rex.ExecOptions", "")])
                + "\n\nReturns `rex.ExecResult?`, then `string?` (error).")
    if not (rows or words or base or overload):
        return ""
    out = [f"### `{name}`"]
    if words:
        out.append(words)
    if base:
        out.append(f"Everything in `{base}`, and:")
    if overload:
        out.append("Call it: `" + overload.removeprefix("fun") + "`")
    if rows:
        out.append(table(rows))
    return "\n\n".join(out)


def main():
    check, bad = "--check" in sys.argv, []
    for name, text in pages().items():
        file = ROOT / f"docs/{name}-functions.md"
        if check and (not file.exists() or file.read_text() != text):
            bad.append(f"{file.name} is old. Run: python3 site/functions.py")
        elif not check:
            file.write_text(text)
    documented = (ROOT / "docs/commands.md").read_text()
    for command in set(re.findall(r"^  rexkit (\w+)", (ROOT / "crates/rexkit-cli/src/main.rs").read_text(), re.M)):
        if f"rexkit {command}" not in documented:
            bad.append(f"docs/commands.md doesn't have: rexkit {command}")
    sys.exit("\n".join(bad) or 0)


main()
