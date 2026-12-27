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
- Maintain MSRV compatibility (`rust-version = "1.80"`).

## Versions

All crates share one version, and follow [Semantic Versioning](https://semver.org).

| Bump | When |
| --- | --- |
| Patch, `0.2.0` to `0.2.1` | Fixes and small updates that break nothing |
| Minor, `0.2.1` to `0.3.0` | New features. Before 1.0, also breaking changes |
| Major, `1.4.2` to `2.0.0` | Breaking changes, from 1.0 on |

Add each change to `CHANGELOG.md`. CI compares the public API with the last release on crates.io, and fails if the version is too low for a breaking change.
