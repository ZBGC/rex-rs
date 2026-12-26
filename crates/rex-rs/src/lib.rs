//! Idiomatic Rust SDK for [Superlogical Rex](https://www.superlogical.com/rex).
//!
//! `rex-rs` brings together three modular crates behind feature flags:
//!
//! - [`osc`] (`rex-osc`) — Zero-dependency encoder, parser, and TTY-safe emitter
//!   for Rex's **OSC 7501 Program Status Protocol**.
//! - [`api`] (`rex-api`) — Typed async client for Rex's self-documenting
//!   **Server API**, live `rex events` stream, and JSON-Schema-to-Rust codegen.
//! - [`block`] (`rex-block`) — Custom **Rex Block** trait, virtual `Frame`
//!   primitives, stdio daemon runtime, and `1.1.0-preview.2+` Lua shim generator.

#[cfg(feature = "osc")]
pub use rex_osc as osc;

#[cfg(feature = "api")]
pub use rex_api as api;

#[cfg(feature = "block")]
pub use rex_block as block;
