//! Reads statuses from a real Rex server, with its own config, state and socket.
//!
//! ```bash
//! REXKIT_LIVE=1 cargo test -p rexkit-api --test live
//! ```
#![allow(clippy::expect_used, clippy::unwrap_used)]

use rexkit_api::{
    methods::{SessionCreateRequest, SessionSetLabelRequest},
    RexClient, RexClientConfig,
};
use std::{env, fs, path::PathBuf, process::Stdio, time::Duration};
use tokio::{
    process::Command,
    time::{sleep, timeout},
};

struct Dir(PathBuf);

impl Drop for Dir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[tokio::test]
async fn follows_program_statuses() {
    if env::var_os("REXKIT_LIVE").is_none() {
        eprintln!("skipped: set REXKIT_LIVE=1 to run against Rex");
        return;
    }
    let binary = PathBuf::from(env::var_os("REX_BIN").unwrap_or_else(|| "rex".into()));
    let temp = if cfg!(windows) {
        env::temp_dir()
    } else {
        "/tmp".into()
    };
    let dir = Dir(temp.join(format!("rexkit-api-{}", std::process::id())));
    fs::create_dir(&dir.0).unwrap();
    let endpoint = if cfg!(windows) {
        format!("npipe:////./pipe/rexkit-api-{}", std::process::id())
    } else {
        format!("unix://{}/s", dir.0.display())
    };
    let config = dir.0.join("init.lua");
    fs::write(&config, "").unwrap();
    let _server = Command::new(&binary)
        .args(["server", "run", "--restore=false", "--listen", &endpoint])
        .arg("--state-dir")
        .arg(dir.0.join("state"))
        .arg("--config")
        .arg(config)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .kill_on_drop(true)
        .spawn()
        .unwrap();
    let client = RexClient::new(RexClientConfig {
        binary: binary.clone(),
        server: Some(endpoint.clone()),
        session: None,
    });
    for _ in 0..100 {
        if client.server_version().await.is_ok() {
            break;
        }
        sleep(Duration::from_millis(100)).await;
    }

    let mut events = client.subscribe_events().unwrap();
    sleep(Duration::from_millis(500)).await;
    let script = "sleep 1; printf '\\033]7501;state=working:app=test:msg=aGk=\\033\\\\'; sleep 60";
    for (name, script) in [("other", "sleep 60"), ("test", script)] {
        let created = Command::new(&binary)
            .args(["new", name, "--shell=none", "--", "sh", "-c", script])
            .env("REX_SERVER", &endpoint)
            .env_remove("REX_BLOCK")
            .env_remove("REX_SESSION")
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .status()
            .await
            .unwrap();
        assert!(created.success());
    }

    let event = timeout(Duration::from_secs(10), async {
        loop {
            let event = events.recv().await.expect("event stream");
            if let Some(status) = event.as_pane_attention() {
                return status;
            }
        }
    })
    .await
    .expect("a status event");
    assert_eq!(event.state, "working");
    assert_eq!(event.app.as_deref(), Some("test"));
    assert_eq!(event.message.as_deref(), Some("hi"));
    assert_eq!(
        client.program_statuses().await.unwrap(),
        std::slice::from_ref(&event)
    );

    // A client in one session still sees the others.
    let in_other = RexClient::new(RexClientConfig {
        binary: binary.clone(),
        server: Some(endpoint.clone()),
        session: Some("other".to_owned()),
    });
    assert_eq!(
        in_other.program_statuses().await.unwrap(),
        std::slice::from_ref(&event)
    );

    let in_session = RexClient::new(RexClientConfig {
        binary,
        server: Some(endpoint),
        session: event.session_id.clone(),
    });
    let blocks = in_session.list_blocks().await.unwrap();
    assert_eq!(blocks.len(), 1);
    assert_eq!(blocks[0].block_id, event.block_id);

    // Typed methods, including one for a session that isn't the client's own.
    let created = client
        .methods()
        .session_create(&SessionCreateRequest {
            label: Some("typed".to_owned()),
            ..Default::default()
        })
        .await
        .unwrap();
    let listed = client.methods().session_list().await.unwrap();
    let sessions = listed.sessions.unwrap();
    assert!(sessions.iter().any(|session| session.label == "typed"));
    let request = SessionSetLabelRequest {
        session_id: created.session_id,
        label: Some("renamed".to_owned()),
    };
    client.methods().session_set_label(&request).await.unwrap();
}

/// `src/methods.rs` matches this Rex. The workflow for new previews sets `REXKIT_CHECK_API`; other
/// runs don't, so that a new Rex doesn't fail unrelated changes.
#[tokio::test]
async fn generated_methods_are_current() {
    if env::var_os("REXKIT_CHECK_API").is_none() {
        eprintln!("skipped: set REXKIT_CHECK_API=1 to compare with Rex");
        return;
    }
    let methods = RexClient::from_env().list_methods().await.unwrap();
    assert!(
        rexkit_api::generate_rust_client(&methods) == include_str!("../src/methods.rs"),
        "Rex's API changed. Run: cargo run -p rexkit-api --example generate"
    );
}
