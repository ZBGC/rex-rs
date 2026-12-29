# Contributing to rexkit

Thank you for your interest in contributing to **rexkit**!

## The Critical Rule

**You must understand your code.** Using AI tools to help explore, draft, or test code is totally fine, provided you thoroughly review every line and can explain all edge cases yourself. Please read our [AI Usage Policy](AI_POLICY.md) before submitting an issue or pull request.

## Before Opening a Pull Request

1. **Check existing issues first** — for larger changes or new crate APIs, open a feature request issue to align on design before writing lots of code.
2. **Keep PRs focused** — one logical change per PR makes review fast and reliable.
3. **Add unit tests** — every new encoder, parser, codegen rule, or block runtime behavior should ship with tests.
4. **Run the full local check suite:**

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features
RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --workspace --all-features
```

## Coding Standards

- `unsafe_code` is forbidden across the workspace.
- Public items must have Rustdoc comments (`missing_docs = "warn"`).
- Avoid `.unwrap()` and `.expect()` in library code (they are allowed in `#[cfg(test)]`).
- Maintain MSRV compatibility (`rust-version = "1.88"`).

## Docs

The docs are the files in [`docs`](docs), and [the website](https://zbgc.github.io/rexkit/) is made from them. A new page also needs a line in [`docs/SUMMARY.md`](docs/SUMMARY.md). The two lists of functions come from [`hints.lua`](crates/rexkit-cli/src/hints.lua), so change them there. To see the website, install [mdBook](https://rust-lang.github.io/mdBook/), and then:

```bash
site/build.sh && open target/site/index.html
```

CI fails if a link leads nowhere, or if a command or function is missing.

## Versions

All crates share one version, and follow [Semantic Versioning](https://semver.org).

Releases are patches, such as `0.2.0` to `0.2.1`, so nobody's block breaks when they update. That means a change can add to the public API, but can't remove or change what is there. A minor or major version needs the maintainer's decision first.

To release one, publish the crates, and then push a tag such as `v0.2.4`. [`release.yml`](.github/workflows/release.yml) builds the downloads that `install.sh` and `install.ps1` get.

Add each change to `CHANGELOG.md`. CI compares the public API with the last release on crates.io, and fails if the version is too low for a breaking change.
