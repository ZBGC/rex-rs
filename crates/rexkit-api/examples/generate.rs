//! Rewrites `src/methods.rs` for the version of Rex that is running.

use rexkit_api::{generate_rust_client, RexClient};
use std::{error::Error, fs};

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let methods = RexClient::from_env().list_methods().await?;
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/src/methods.rs");
    fs::write(path, generate_rust_client(&methods))?;
    Ok(())
}
