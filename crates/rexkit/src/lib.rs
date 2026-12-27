//! Idiomatic Rust SDK for [Superlogical Rex](https://www.superlogical.com/rex).
//!
//! `rexkit` brings together modular crates behind feature flags:
//!
//! - [`osc`] (`rexkit-osc`) — Zero-dependency encoder, parser, and TTY-safe emitter
//!   for Rex's **OSC 7501 Program Status Protocol**.
//! - [`api`] (`rexkit-api`) — Typed async client for Rex's self-documenting
//!   **Server API**, live `rex events` stream, and JSON-Schema-to-Rust codegen.
//! - [`block`] (`rexkit-block`) — Custom **Rex Block** trait, virtual `Frame`
//!   primitives, stdio daemon runtime, and `1.1.0-preview.2+` Lua shim generator.
//! - [`agents`] (`rexkit-agents`) — What coding agents changed, their answers, models, and usage
//!   limits. Not on by default.

#[cfg(feature = "osc")]
pub use rexkit_osc as osc;

#[cfg(feature = "api")]
pub use rexkit_api as api;

#[cfg(feature = "block")]
pub use rexkit_block as block;

#[cfg(feature = "agents")]
pub use rexkit_agents as agents;
