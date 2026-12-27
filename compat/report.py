#!/usr/bin/env python3
"""Adds results to the history, and writes the table of blocks and Rex versions.

report.py RESULTS_DIR STATE.json TABLE.md BROKEN.md

BROKEN.md is only written if a block that worked doesn't any more. The results come from jobs that
ran other people's code, so nothing in them is trusted.
"""

import datetime
import json
import pathlib
import re
import sys

VERSIONS = 5  # columns of the table


def clean(text, most=200):
    """Plain text for a table cell, in which no Markdown, link or mention works."""
    text = re.sub(r"\s+", " ", re.sub(r"[^\x20-\x7e]", " ", str(text)))
    return "`" + text.replace("`", "'").replace("|", "/")[:most].strip() + "`"


def read(directory, blocks):
    found = {}
    for file in pathlib.Path(directory).rglob("*.json"):
        try:
            result = json.loads(file.read_text(errors="replace"))
            name, rex, commit = (str(result[key]) for key in ("name", "rex", "commit"))
            ok, error = result["ok"] is True, str(result["error"])
        except (ValueError, KeyError, TypeError):
            continue
        # Each job can only speak for its own block.
        if file.stem == name and name in blocks and re.fullmatch(r"[\w.+-]{1,40}", rex):
            commit = commit if re.fullmatch(r"[0-9a-f]{7,40}", commit) else ""
            found[name] = {"rex": rex, "ok": ok, "error": error[:500], "commit": commit}
    return found


def update(state, found, today):
    """Puts the results in the state, and returns the blocks that worked before and now don't."""
    broken = []
    for name, now in sorted(found.items()):
        history = state.setdefault("blocks", {}).setdefault(name, {})
        last = history.get(state.get("last", {}).get(name))
        if last and last["ok"] and not now["ok"]:
            broken.append((name, last, now))
        history[now["rex"]] = {**now, "date": today}
        state.setdefault("last", {})[name] = now["rex"]
        if now["rex"] not in state.setdefault("versions", []):
            state["versions"].append(now["rex"])
    return broken


def table(state, blocks, loaded=()):
    versions = state.get("versions", [])[-VERSIONS:][::-1]
    lines = [
        "# Which blocks work with which Rex",
        "",
        "Custom blocks are experimental in Rex, so a new version can break them. This is checked"
        " every day, and says whether each block loads and draws without errors in a hidden Rex on"
        " Linux. `loads` means that it wasn't drawn, because it only works beside others. This doesn't"
        " try a block's features, and some blocks are made for macOS.",
        "",
        "| Block | " + " | ".join(versions) + " |",
        "| --- |" + " --- |" * len(versions),
    ]
    notes = []
    for name, repo in blocks.items():
        cells = []
        for version in versions:
            result = state.get("blocks", {}).get(name, {}).get(version)
            cells.append("" if not result else ("loads" if name in loaded else "works") if result["ok"] else "**fails**")
        lines.append(f"| [{name}](https://github.com/{repo}) | " + " | ".join(cells) + " |")
        last = state.get("blocks", {}).get(name, {}).get(state.get("last", {}).get(name))
        if last and not last["ok"]:
            notes.append(f"- **{name}** at {clean(last['commit'])}: {clean(last['error'])}")
    if notes:
        lines += ["", "## What fails", "", *notes]
    lines += [
        "",
        "To add a block, or correct how one is set up, change"
        " [blocks.json](https://github.com/ZBGC/rexkit/blob/main/compat/blocks.json)."
        " To check your own block in the same way: `rexkit check`.",
        "",
    ]
    return "\n".join(lines)


def main(results, state_file, table_file, broken_file):
    listed = json.loads((pathlib.Path(__file__).parent / "blocks.json").read_text())
    blocks = {block["name"]: block["repo"] for block in listed}
    state_file = pathlib.Path(state_file)
    state = json.loads(state_file.read_text()) if state_file.exists() else {}
    broken = update(state, read(results, blocks), datetime.date.today().isoformat())
    state_file.write_text(json.dumps(state, indent=1, sort_keys=True) + "\n")
    pathlib.Path(table_file).write_text(
        table(state, blocks, [block["name"] for block in listed if block.get("load")])
    )
    if broken:
        lines = ["These blocks worked at the last check, and don't now:", ""]
        for name, last, now in broken:
            same = "the same code" if last["commit"] == now["commit"] else "new code"
            lines.append(
                f"- [{name}](https://github.com/{blocks[name]}), Rex {last['rex']} to"
                f" {now['rex']}, {same}: {clean(now['error'])}"
            )
        lines += ["", "Look into it before telling the author: our setup can be wrong too."]
        pathlib.Path(broken_file).write_text("\n".join(lines) + "\n")


if __name__ == "__main__":
    main(*sys.argv[1:])
