#![cfg_attr(test, allow(clippy::expect_used, clippy::unwrap_used))]

//! Typed async Rust client, live event stream, and JSON Schema codegen for
//! Superlogical Rex's Server API.

pub mod client;
pub mod codegen;
pub mod error;
/// Every method of Rex's API, generated from the schemas that Rex publishes.
#[allow(clippy::all, clippy::pedantic, clippy::nursery)]
#[allow(missing_docs, rustdoc::all)]
#[rustfmt::skip]
pub mod methods;
pub mod types;

pub use client::{RexClient, RexClientConfig};
pub use codegen::{generate_rust_client, generate_rust_types};
pub use error::{Result, RexApiError};
pub use types::*;
