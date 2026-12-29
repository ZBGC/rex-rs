# RexKit docs

How to build custom blocks for Rex. New here? Read them in this order:

1. **[Put a GUI on a terminal app](first-gui.md)**: your first block, step by step, from nothing to buttons you can click
2. **[Build a block with an AI agent](with-an-agent.md)**: prompts to paste, and how the agent tests its own work
3. **[How Rex blocks work](rex-blocks.md)**: state, keys, drawing, limits, and what goes wrong most

![A chat with Claude in a Rex pane, with bubbles and buttons](images/chat.webp)

This is [a block too](https://github.com/ZBGC/rexkit-examples/blob/main/lua/chat/block.lua), in one Lua file.

## I want to…

| | |
| --- | --- |
| Show what a program prints | [Live data](lua-kit.md#live-data) |
| Use my own fonts, colors and buttons | [Any font, and free layouts](lua-kit.md#any-font-and-free-layouts) |
| Show a picture, GIF or video | [Pictures](lua-kit.md#pictures) |
| Run something slow | [Slow work](lua-kit.md#slow-work) |
| Make a sound | [Sound](lua-kit.md#sound) |
| Open files, or take dropped ones | [Opening files](lua-kit.md#opening-files) |
| Follow my coding agents | [Coding agents](lua-kit.md#coding-agents) |
| Read what an agent changed or answered | [Agent data](agent-data.md) |
| Let blocks send things to each other | [Block messages](block-messages.md) |
| Find out why my block doesn't work | [When it doesn't work](rex-blocks.md#when-it-doesnt-work) |
| Let others install my block | [Share it](../README.md#share-it) |
| Write a block in Rust | [RexKit in Rust](rust.md) |
| Copy from a finished block | [Examples](https://github.com/ZBGC/rexkit-examples) |

Something missing or unclear? [Tell us](https://github.com/ZBGC/rexkit/issues). That's how these get better.
