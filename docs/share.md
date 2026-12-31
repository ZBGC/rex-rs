# Share your block

Others can install your block with one command, and need no compiler. It takes a public GitHub repository.

## 1. Get it ready

In your block's folder:

```bash
rexkit check
rexkit share
```

`rexkit share` writes a GitHub workflow, `.github/workflows/release-blocks.yml`, and a recipe for the [plugin registry](#be-found) in `recipes`. For a repository with several blocks, name their folders: `rexkit share chat usage`.

Before others have it:

- Give the block a name of your own, such as `com.yourname.notes.pane`. `local.` is for blocks that stay with you. [Only one plugin can use a prefix](rex-blocks.md#what-to-watch-out-for).
- Take out your own folders and names. Let people choose with [options](use.md#open-one), in `self.options`.
- Say in the README what it runs, and which programs it needs.
- Put a picture in the README. `rexkit try wait:2 picture:block.png` makes one.

## 2. Release it

Commit, then push a tag:

```bash
git tag v0.1.0
git push origin v0.1.0
```

GitHub builds the downloads, and puts them in a release with their checksums. For the next version, use a new tag.

To try a download before that, run `rexkit pack`, and then `rexkit add dist NAME`.

### A Rust block with more programs

If your block needs other programs of its crate beside it, such as one without a console window on Windows, list them in `Cargo.toml`:

```toml
[package]
name = "my-block"
default-run = "my-block" # which one is the block, if it hasn't the package's name

[package.metadata.rexkit]
programs = ["my-blockw"]
```

`rexkit pack` then includes them, and `rexkit add` puts them in the same folder before it runs the block's `install`.

## 3. Tell people how to get it

```bash
rexkit add OWNER/REPO
```

With several blocks in the repository, it's `rexkit add OWNER/REPO/NAME`.

`rexkit add` compares the download with its checksum. That finds a broken download, but doesn't show that a block is safe.

## Be found

- **The [plugin registry](https://github.com/bedirhangull/rex-plugin-registry)** is a list that the community keeps, and what [rexpluginmarketplace.com](https://rexpluginmarketplace.com) shows. Its README says how to add yours. With the recipe from `rexkit share`, people can also install it with `rexpkg install`, without RexKit.
- **[RexKit's README](https://github.com/ZBGC/rexkit#made-with-rexkit)** lists blocks that were made with it. Open a pull request to add yours.

## When Rex changes

Custom blocks are experimental in Rex, so an update can break yours. [This table](https://github.com/ZBGC/rexkit/tree/compat) shows every day which public blocks work with which Rex. [Add yours](https://github.com/ZBGC/rexkit/blob/main/compat/blocks.json), and you see it there.
