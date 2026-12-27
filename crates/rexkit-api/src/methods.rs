// Generated from `rex api list --json` by `cargo run -p rexkit-api --example generate`.
// Don't edit it.

use crate::{Result, RexClient};

/// Rex's API methods. Get this from [`RexClient::methods`].
#[derive(Debug, Clone, Copy)]
pub struct Methods<'a>(pub(crate) &'a RexClient);

impl Methods<'_> {
    /// Close a block and end the program running in it.
    pub async fn block_close(&self, request: &BlockCloseRequest) -> Result<BlockCloseResponse> {
        self.0.call("block.close", request).await
    }

    /// Send an input event, such as a key press or a paste, to a block.
    pub async fn block_event(&self, request: &BlockEventRequest) -> Result<()> {
        self.0.call::<_, serde_json::Value>("block.event", request).await.map(drop)
    }

    /// List the creators the server can make blocks with, and their flavors.
    pub async fn block_creator_list(&self) -> Result<BlockCreatorListResponse> {
        self.0.call("block_creator.list", &serde_json::json!({})).await
    }

    /// Perform an action from the configuration file or a block, as this client.
    pub async fn client_action(&self, request: &ClientActionRequest) -> Result<ClientActionResponse> {
        self.0.call("client.action", request).await
    }

    /// Get one connected client's details, including the actions it offers.
    pub async fn client_inspect(&self, request: &ClientInspectRequest) -> Result<ClientInspectResponse> {
        self.0.call("client.inspect", request).await
    }

    /// Send a key to a block, giving Lua key bindings the first chance at it.
    pub async fn client_key(&self, request: &ClientKeyRequest) -> Result<ClientKeyResponse> {
        self.0.call("client.key", request).await
    }

    /// Get what each key does for this client. The result combines the client's own bindings with the configuration file and the client's Lua scripts.
    pub async fn client_keymap(&self, request: &ClientKeymapRequest) -> Result<ClientKeymapResponse> {
        self.0.call("client.keymap", request).await
    }

    /// List the clients connected to the server, in the order they connected.
    pub async fn client_list(&self, request: &ClientListRequest) -> Result<ClientListResponse> {
        self.0.call("client.list", request).await
    }

    /// Ask another client to perform one of its actions and wait for its answer.
    pub async fn client_perform(&self, request: &ClientPerformRequest) -> Result<ClientPerformResponse> {
        self.0.call("client.perform", request).await
    }

    /// Answer a client_call_requested, client_perform_requested, or client_prompt_requested event.
    pub async fn client_reply(&self, request: &ClientReplyRequest) -> Result<()> {
        self.0.call::<_, serde_json::Value>("client.reply", request).await.map(drop)
    }

    /// Set or remove this client's label.
    pub async fn client_set_label(&self, request: &ClientSetLabelRequest) -> Result<()> {
        self.0.call::<_, serde_json::Value>("client.set_label", request).await.map(drop)
    }

    /// Load Lua scripts for this client, replacing any it loaded before.
    pub async fn client_set_script(&self, request: &ClientSetScriptRequest) -> Result<ClientSetScriptResponse> {
        self.0.call("client.set_script", request).await
    }

    /// Reopen what this client closed most recently, a pane, a window, or a session, if it can still be undone.
    pub async fn client_undo_close(&self) -> Result<ClientUndoCloseResponse> {
        self.0.call("client.undo_close", &serde_json::json!({})).await
    }

    /// Get a one-time ticket for opening a data connection to a block. A data connection streams a block's content as it changes, such as a terminal's output.
    pub async fn data_connect(&self, request: &DataConnectRequest) -> Result<DataConnectResponse> {
        self.0.call("data.connect", request).await
    }

    /// The former name of server.focus_history.reverse, which new code should call instead. Both do the same thing.
    pub async fn focus_history_reverse(&self, request: &FocusHistoryReverseRequest) -> Result<FocusHistoryReverseResponse> {
        self.0.call("focus_history.reverse", request).await
    }

    /// List the server's hosts: the other Rex servers you connect to by label.
    pub async fn hosts_list(&self) -> Result<HostsListResponse> {
        self.0.call("hosts.list", &serde_json::json!({})).await
    }

    /// Add a host to the server's host list, or replace the host with the same ID.
    pub async fn hosts_put(&self, request: &HostsPutRequest) -> Result<HostsPutResponse> {
        self.0.call("hosts.put", request).await
    }

    /// Remove a host from the server's host list.
    pub async fn hosts_remove(&self, request: &HostsRemoveRequest) -> Result<HostsRemoveResponse> {
        self.0.call("hosts.remove", request).await
    }

    /// Let the server, and every program it runs, read files a Mac app was given.
    pub async fn server_apple_grant_file_access(&self, request: &ServerAppleGrantFileAccessRequest) -> Result<ServerAppleGrantFileAccessResponse> {
        self.0.call("server.apple.grant_file_access", request).await
    }

    /// Report the macOS privacy permissions the server and its programs have.
    pub async fn server_apple_privacy_status(&self) -> Result<ServerApplePrivacyStatusResponse> {
        self.0.call("server.apple.privacy_status", &serde_json::json!({})).await
    }

    /// Reload the configuration file and tell every client to fetch its keymap again.
    pub async fn server_config_reload(&self) -> Result<ServerConfigReloadResponse> {
        self.0.call("server.config_reload", &serde_json::json!({})).await
    }

    /// Step back through the focus changes the calling principal made.
    pub async fn server_focus_history_reverse(&self, request: &ServerFocusHistoryReverseRequest) -> Result<ServerFocusHistoryReverseResponse> {
        self.0.call("server.focus_history.reverse", request).await
    }

    /// Let a device open a client's data streams straight on the server that runs a block, without pairing it.
    pub async fn server_pairing_admit(&self, request: &ServerPairingAdmitRequest) -> Result<ServerPairingAdmitResponse> {
        self.0.call("server.pairing.admit", request).await
    }

    /// Stop new devices from asking to pair. Paired devices stay paired.
    pub async fn server_pairing_close(&self) -> Result<ServerPairingCloseResponse> {
        self.0.call("server.pairing.close", &serde_json::json!({})).await
    }

    /// Pair the device that asked to pair, once it shows the same code.
    pub async fn server_pairing_confirm(&self, request: &ServerPairingConfirmRequest) -> Result<ServerPairingConfirmResponse> {
        self.0.call("server.pairing.confirm", request).await
    }

    /// Let one new device ask to pair with the server, and get the pairing link to show it.
    pub async fn server_pairing_open(&self, request: &ServerPairingOpenRequest) -> Result<ServerPairingOpenResponse> {
        self.0.call("server.pairing.open", request).await
    }

    /// Turn away the device that asked to pair.
    pub async fn server_pairing_reject(&self, request: &ServerPairingRejectRequest) -> Result<ServerPairingRejectResponse> {
        self.0.call("server.pairing.reject", request).await
    }

    /// Unpair a device, so that it can no longer reach the server.
    pub async fn server_pairing_remove(&self, request: &ServerPairingRemoveRequest) -> Result<ServerPairingRemoveResponse> {
        self.0.call("server.pairing.remove", request).await
    }

    /// Restart one of the server's block plugins.
    pub async fn server_plugin_restart(&self, request: &ServerPluginRestartRequest) -> Result<()> {
        self.0.call::<_, serde_json::Value>("server.plugin_restart", request).await.map(drop)
    }

    /// Get the server's identity, session count, configuration, and Tailscale and pairing status.
    pub async fn server_status(&self) -> Result<ServerStatusResponse> {
        self.0.call("server.status", &serde_json::json!({})).await
    }

    /// Shut the server down, or with if_idle, only if nothing is using it.
    pub async fn server_stop(&self, request: &ServerStopRequest) -> Result<()> {
        self.0.call::<_, serde_json::Value>("server.stop", request).await.map(drop)
    }

    /// Turn off built-in Tailscale, keeping its sign-in for the next enable.
    pub async fn server_tailscale_disable(&self) -> Result<ServerTailscaleDisableResponse> {
        self.0.call("server.tailscale.disable", &serde_json::json!({})).await
    }

    /// Turn on built-in Tailscale so devices on your tailnet can reach the server.
    pub async fn server_tailscale_enable(&self, request: &ServerTailscaleEnableRequest) -> Result<ServerTailscaleEnableResponse> {
        self.0.call("server.tailscale.enable", request).await
    }

    /// Ask Tailscale for a sign-in link for the server's Tailscale device.
    pub async fn server_tailscale_login(&self) -> Result<ServerTailscaleLoginResponse> {
        self.0.call("server.tailscale.login", &serde_json::json!({})).await
    }

    /// Sign the server out of Tailscale and turn off built-in Tailscale.
    pub async fn server_tailscale_logout(&self) -> Result<ServerTailscaleLogoutResponse> {
        self.0.call("server.tailscale.logout", &serde_json::json!({})).await
    }

    /// Change the server's Tailscale device name without signing in again.
    pub async fn server_tailscale_rename(&self, request: &ServerTailscaleRenameRequest) -> Result<ServerTailscaleRenameResponse> {
        self.0.call("server.tailscale.rename", request).await
    }

    /// Get the version of Rex that the server is running and how it was built.
    pub async fn server_version(&self) -> Result<ServerVersionResponse> {
        self.0.call("server.version", &serde_json::json!({})).await
    }

    /// Get how the server identified you, and the account the server runs as.
    pub async fn server_whoami(&self) -> Result<ServerWhoamiResponse> {
        self.0.call("server.whoami", &serde_json::json!({})).await
    }

    /// Attach to a session: start receiving its events and get its current view.
    pub async fn session_attach(&self, request: &SessionAttachRequest) -> Result<SessionAttachResponse> {
        self.0.call("session.attach", request).await
    }

    /// Start receiving events from the whole server and get the list of sessions.
    pub async fn session_attach_all(&self, request: &SessionAttachAllRequest) -> Result<SessionAttachAllResponse> {
        self.0.call("session.attach_all", request).await
    }

    /// Set up a new connection in one call: receive events, list sessions, and attach.
    pub async fn session_bootstrap(&self, request: &SessionBootstrapRequest) -> Result<SessionBootstrapResponse> {
        self.0.call("session.bootstrap", request).await
    }

    /// Close a floating layer and every block in it.
    pub async fn session_close_layer(&self, request: &SessionCloseLayerRequest) -> Result<SessionCloseLayerResponse> {
        self.0.call("session.close_layer", request).await
    }

    /// Close a window and every block in it.
    pub async fn session_close_window(&self, request: &SessionCloseWindowRequest) -> Result<SessionCloseWindowResponse> {
        self.0.call("session.close_window", request).await
    }

    /// Create a session, optionally with its first windows already in it.
    pub async fn session_create(&self, request: &SessionCreateRequest) -> Result<SessionCreateResponse> {
        self.0.call("session.create", request).await
    }

    /// Get a block's details and the methods, events, and actions it provides.
    pub async fn session_describe_block(&self, request: &SessionDescribeBlockRequest) -> Result<SessionDescribeBlockResponse> {
        self.0.call("session.describe_block", request).await
    }

    /// Destroy a session and close every block in it.
    pub async fn session_destroy(&self, request: &SessionDestroyRequest) -> Result<()> {
        self.0.call::<_, serde_json::Value>("session.destroy", request).await.map(drop)
    }

    /// Detach the connection from a session. The connection stays open and the session keeps running.
    pub async fn session_detach(&self, request: &SessionDetachRequest) -> Result<()> {
        self.0.call::<_, serde_json::Value>("session.detach", request).await.map(drop)
    }

    /// Take a block out of its window without closing it. The block keeps running.
    pub async fn session_detach_block(&self, request: &SessionDetachBlockRequest) -> Result<SessionDetachBlockResponse> {
        self.0.call("session.detach_block", request).await
    }

    /// Give up the calling client's claim on blocks. The result lists each block's owner.
    pub async fn session_disown_block(&self, request: &SessionDisownBlockRequest) -> Result<SessionDisownBlockResponse> {
        self.0.call("session.disown_block", request).await
    }

    /// Move a block out of its window's layout into a new floating layer.
    pub async fn session_float_block(&self, request: &SessionFloatBlockRequest) -> Result<SessionFloatBlockResponse> {
        self.0.call("session.float_block", request).await
    }

    /// Focus a block, and make its window the active window if it isn't.
    pub async fn session_focus_block(&self, request: &SessionFocusBlockRequest) -> Result<SessionFocusBlockResponse> {
        self.0.call("session.focus_block", request).await
    }

    /// Move focus to the nearest block to the left, right, above, or below.
    pub async fn session_focus_direction(&self, request: &SessionFocusDirectionRequest) -> Result<SessionFocusDirectionResponse> {
        self.0.call("session.focus_direction", request).await
    }

    /// Move focus to the next block in the active window.
    pub async fn session_focus_next_pane(&self, request: &SessionFocusNextPaneRequest) -> Result<SessionFocusNextPaneResponse> {
        self.0.call("session.focus_next_pane", request).await
    }

    /// Make the next window the active window.
    pub async fn session_focus_next_window(&self, request: &SessionFocusNextWindowRequest) -> Result<SessionFocusNextWindowResponse> {
        self.0.call("session.focus_next_window", request).await
    }

    /// Move focus to the previous block in the active window.
    pub async fn session_focus_previous_pane(&self, request: &SessionFocusPreviousPaneRequest) -> Result<SessionFocusPreviousPaneResponse> {
        self.0.call("session.focus_previous_pane", request).await
    }

    /// Make the previous window the active window.
    pub async fn session_focus_previous_window(&self, request: &SessionFocusPreviousWindowRequest) -> Result<SessionFocusPreviousWindowResponse> {
        self.0.call("session.focus_previous_window", request).await
    }

    /// Make a window the active window. Focus goes to the block it last had focused.
    pub async fn session_focus_window(&self, request: &SessionFocusWindowRequest) -> Result<SessionFocusWindowResponse> {
        self.0.call("session.focus_window", request).await
    }

    /// List the sessions on the server.
    pub async fn session_list(&self) -> Result<SessionListResponse> {
        self.0.call("session.list", &serde_json::json!({})).await
    }

    /// List every block in the session, including detached blocks.
    pub async fn session_list_blocks(&self, request: &SessionListBlocksRequest) -> Result<SessionListBlocksResponse> {
        self.0.call("session.list_blocks", request).await
    }

    /// List the clients attached to the session.
    pub async fn session_list_clients(&self, request: &SessionListClientsRequest) -> Result<SessionListClientsResponse> {
        self.0.call("session.list_clients", request).await
    }

    /// Move a floating layer to the back, or just below another floating layer.
    pub async fn session_lower_layer(&self, request: &SessionLowerLayerRequest) -> Result<SessionLowerLayerResponse> {
        self.0.call("session.lower_layer", request).await
    }

    /// Move a session to another place in the order that session.list returns.
    pub async fn session_move(&self, request: &SessionMoveRequest) -> Result<()> {
        self.0.call::<_, serde_json::Value>("session.move", request).await.map(drop)
    }

    /// Move a block, or place a detached one, in a new split beside another block.
    pub async fn session_move_block(&self, request: &SessionMoveBlockRequest) -> Result<SessionMoveBlockResponse> {
        self.0.call("session.move_block", request).await
    }

    /// Move a window to another place in the session's window order.
    pub async fn session_move_window(&self, request: &SessionMoveWindowRequest) -> Result<SessionMoveWindowResponse> {
        self.0.call("session.move_window", request).await
    }

    /// Create a block without placing it in a window. Place it later with session.move_block.
    pub async fn session_new_block(&self, request: &SessionNewBlockRequest) -> Result<SessionNewBlockResponse> {
        self.0.call("session.new_block", request).await
    }

    /// Create blocks in a new floating layer at the front of a window.
    pub async fn session_new_layer(&self, request: &SessionNewLayerRequest) -> Result<SessionNewLayerResponse> {
        self.0.call("session.new_layer", request).await
    }

    /// Create blocks in a new split beside an existing block or split.
    pub async fn session_new_split(&self, request: &SessionNewSplitRequest) -> Result<SessionNewSplitResponse> {
        self.0.call("session.new_split", request).await
    }

    /// Create a window and the blocks in its layout. It becomes the active window by default.
    pub async fn session_new_window(&self, request: &SessionNewWindowRequest) -> Result<SessionNewWindowResponse> {
        self.0.call("session.new_window", request).await
    }

    /// Open files or directories in a new block beside another. The server chooses the block by their type.
    pub async fn session_open_items(&self, request: &SessionOpenItemsRequest) -> Result<SessionOpenItemsResponse> {
        self.0.call("session.open_items", request).await
    }

    /// Claim blocks for the calling client. The result lists each block's owner.
    pub async fn session_own_block(&self, request: &SessionOwnBlockRequest) -> Result<SessionOwnBlockResponse> {
        self.0.call("session.own_block", request).await
    }

    /// Move a floating layer to the front, or just above another floating layer.
    pub async fn session_raise_layer(&self, request: &SessionRaiseLayerRequest) -> Result<SessionRaiseLayerResponse> {
        self.0.call("session.raise_layer", request).await
    }

    /// Move or resize a floating layer.
    pub async fn session_resize_layer(&self, request: &SessionResizeLayerRequest) -> Result<SessionResizeLayerResponse> {
        self.0.call("session.resize_layer", request).await
    }

    /// Move the border between two blocks to change their sizes.
    pub async fn session_resize_pane(&self, request: &SessionResizePaneRequest) -> Result<SessionResizePaneResponse> {
        self.0.call("session.resize_pane", request).await
    }

    /// Set a block's label.
    pub async fn session_set_block_label(&self, request: &SessionSetBlockLabelRequest) -> Result<SessionSetBlockLabelResponse> {
        self.0.call("session.set_block_label", request).await
    }

    /// Set the session's label.
    pub async fn session_set_label(&self, request: &SessionSetLabelRequest) -> Result<SessionSetLabelResponse> {
        self.0.call("session.set_label", request).await
    }

    /// Minimize a floating layer or return it to normal, optionally raising and focusing it.
    pub async fn session_set_layer_state(&self, request: &SessionSetLayerStateRequest) -> Result<SessionSetLayerStateResponse> {
        self.0.call("session.set_layer_state", request).await
    }

    /// Set a window's label.
    pub async fn session_set_window_label(&self, request: &SessionSetWindowLabelRequest) -> Result<SessionSetWindowLabelResponse> {
        self.0.call("session.set_window_label", request).await
    }

    /// Swap the places of two blocks.
    pub async fn session_swap_blocks(&self, request: &SessionSwapBlocksRequest) -> Result<SessionSwapBlocksResponse> {
        self.0.call("session.swap_blocks", request).await
    }

    /// Move a window, with its blocks still running, to another session.
    pub async fn session_transfer_window(&self, request: &SessionTransferWindowRequest) -> Result<SessionTransferWindowResponse> {
        self.0.call("session.transfer_window", request).await
    }

    /// Get the session's windows, their layouts, and their blocks in one snapshot.
    pub async fn session_view(&self, request: &SessionViewRequest) -> Result<SessionViewResponse> {
        self.0.call("session.view", request).await
    }

    /// Zoom a block to fill its window, or undo the zoom.
    pub async fn session_zoom_block(&self, request: &SessionZoomBlockRequest) -> Result<SessionZoomBlockResponse> {
        self.0.call("session.zoom_block", request).await
    }

    /// List the labels, window positions, and short IDs that start with a prefix. Use it to complete a name as someone types it.
    pub async fn target_complete(&self, request: &TargetCompleteRequest) -> Result<TargetCompleteResponse> {
        self.0.call("target.complete", request).await
    }

    /// Look up sessions, windows, blocks, or clients by ID, label, or position. Each query gets its own result, which says whether it matched one thing, nothing, or several.
    pub async fn target_resolve(&self, request: &TargetResolveRequest) -> Result<TargetResolveResponse> {
        self.0.call("target.resolve", request).await
    }
}

/// Request of [`Methods::block_close`].
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct BlockCloseRequest {
    /// The block to close. It may be a detached block. Send this or window_id, not both.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub block_id: Option<String>,
    /// If true, fail rather than close the only block left in a window, counting floating layers. Ignored for detached blocks.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub keep_last: Option<bool>,
    /// The session that holds the block.
    pub session_id: String,
    /// How many seconds to hold the block so that the calling client can bring it back with client.undo_close. Send it when a person closed the block. Zero, or leaving it out, closes at once. The server holds for at most 600 seconds, however many are asked for. It only has an effect for a client attached to the session, and for a block that is in a window and has started.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub undoable_for_secs: Option<i64>,
    /// The window whose focused block to close. It doesn't have to be the active window. Send this or block_id, not both.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub window_id: Option<String>,
}

/// Response of [`Methods::block_close`].
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct BlockCloseResponse {
    /// The block that closed.
    pub block_id: String,
    /// The session's revision after this call. It is unchanged if the block was detached, because a detached block isn't part of the view.
    pub revision: u64,
}

/// Request of [`Methods::block_event`].
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct BlockEventRequest {
    /// The block to send the event to.
    pub block_id: String,
    /// The event to send: its type, such as paste, and its payload.
    pub event: BlockEventRequestEvent,
    /// The session that holds the block.
    pub session_id: String,
}

/// The event to send: its type, such as paste, and its payload.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct BlockEventRequestEvent {
    /// The event's fields. Leaving it out is the same as an empty object.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payload: Option<serde_json::Value>,
    /// The kind of event, such as key, paste, mouse, wheel, or focus.
    pub r#type: String,
}

/// Response of [`Methods::block_creator_list`].
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct BlockCreatorListResponse {
    /// Every creator available, with its flavors and the API its blocks provide.
    pub creators: Option<Vec<BlockCreatorListResponseCreatorsItem>>,
    /// Identifies this version of the list. It starts at zero when the server starts and goes up each time the list changes. If a block_creators_changed event carries a higher number, call block_creator.list again. Left out when it is zero.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub generation: Option<u64>,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct BlockCreatorListResponseCreatorsItem {
    /// The methods and events that this creator's blocks provide.
    pub api: BlockCreatorListResponseCreatorsItemApi,
    /// Why this creator can't make blocks right now, in the same words as a block's availability, such as plugin_crashed with the time of the next retry. Creating a block from it fails with block_unavailable until then. Left out when it can make blocks.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub availability: Option<BlockCreatorListResponseCreatorsItemAvailability>,
    /// A sentence about what the creator's blocks do.
    pub description: String,
    /// Optional features the creator supports. Ignore names you don't know. No names are defined yet.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub features: Option<Vec<String>>,
    /// The flavors this creator offers.
    pub flavors: Option<Vec<BlockCreatorListResponseCreatorsItemFlavorsItem>>,
    /// Identifies the machine and account its blocks run as. If it equals your local server's host_id, its blocks see the same files you do.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub host_id: Option<String>,
    /// The creator's name, such as com.superlogical.terminal.
    pub name: String,
    /// The block plugin that offers this creator, as rex.plugin names it in the configuration file. Left out for a creator built into Rex.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub plugin: Option<String>,
    /// A short name for people to read, such as Terminal.
    pub title: String,
}

/// The methods and events that this creator's blocks provide.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct BlockCreatorListResponseCreatorsItemApi {
    /// The block events, by name. Each value is a JSON Schema for the event's fields.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub events: Option<serde_json::Value>,
    /// The default keys of the blocks. The block handles them itself. If several entries have the same key, pressing it performs the first one whose action applies at that moment. Left out when there are none, and by older servers.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub keys: Option<Vec<BlockCreatorListResponseCreatorsItemApiKeysItem>>,
    /// The block methods, by short name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub methods: Option<serde_json::Value>,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct BlockCreatorListResponseCreatorsItemApiKeysItem {
    /// The name of the action that the key performs, which is the short name of the method it calls. If you don't know the method, skip the entry and keep the others.
    pub action: String,
    /// The arguments the method is called with when the key is pressed. Left out when the key supplies none. If the method requires some, the block can ask the person for them.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub args: Option<serde_json::Value>,
    /// The key to press. This is the character that the key types, such as r, G or ?, or a name, such as enter, space or pgdown. Modifiers come first, as in ctrl+c or ctrl+alt+x. They are ctrl, alt, shift and super. The case of a letter matters. If you can't read a key, skip the entry and keep the others.
    pub key: String,
    /// What the key does, such as Show as Hex.
    pub title: String,
}

/// Why this creator can't make blocks right now, in the same words as a block's availability, such as plugin_crashed with the time of the next retry. Creating a block from it fails with block_unavailable until then. Left out when it can make blocks.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct BlockCreatorListResponseCreatorsItemAvailability {
    /// The reason as a short sentence for people, such as 'the plugin crashed'. Show it as it is. It may be left out.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
    /// A short stable word that says why, such as plugin_crashed. More reasons may come later. Show a reason you don't know as it is, or show message.
    pub reason: String,
    /// When the server will next try to bring the block back by itself, as an RFC 3339 timestamp. Left out when no time is set.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retry_at: Option<String>,
    /// What the block is doing: 'starting' (calls wait for it to start) or 'unavailable' (calls fail with block_unavailable). Treat a value you don't know as 'unavailable'.
    pub state: String,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct BlockCreatorListResponseCreatorsItemFlavorsItem {
    /// A sentence about what this flavor creates.
    pub description: String,
    /// True if items can be dragged out of this flavor's blocks, as in session.view. Left out when they can't, and by older servers.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub drag: Option<bool>,
    /// What this flavor's blocks accept when items are dropped on them, as in session.view: kinds of item such as file, and media types such as text/plain. Left out when they accept no drops, and by older servers.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub drop: Option<Vec<String>>,
    /// The flavor's full name, such as com.superlogical.terminal.shell. Use it in the flavor field of session.new_block or a layout.
    pub flavor: String,
    /// The flavor's short name within its creator, such as shell.
    pub name: String,
    /// The types of item this flavor's blocks can open. The session uses them to choose a flavor when it is asked to open an item without being told which block should show it. Left out when the blocks claim no types, and by older servers.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub open: Option<Vec<BlockCreatorListResponseCreatorsItemFlavorsItemOpenItem>>,
    /// A JSON Schema for the options this flavor accepts.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub options_schema: Option<serde_json::Value>,
    /// A short name for people to read, such as Shell.
    pub title: String,
    /// The kinds of user interface this flavor's blocks present, as in session.view, in the order they prefer them. 'terminal' means a block serves the terminal data stream and the methods and events a terminal renderer uses. More kinds may come later: skip a kind you don't know. Left out when the blocks present none, and by servers that predate this member.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ui: Option<Vec<String>>,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct BlockCreatorListResponseCreatorsItemFlavorsItemOpenItem {
    /// True if the flavor's blocks take several items of these types in one request. Left out when they take one at a time.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub many: Option<bool>,
    /// Decides between claims that are equally specific: default goes before fallback. The more specific type always goes first, so a text/csv claim at fallback goes before a text/plain claim at default. Left out when it is default. Read a rank you don't know as default.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rank: Option<String>,
    /// The media types the flavor's blocks open, in lower case. Each is a full type such as text/csv, a type with /* for all of its subtypes such as image/*, or */* for everything. A directory is inode/directory. Skip a type you can't read and keep the rest of the claim.
    pub types: Option<Vec<String>>,
}

/// Request of [`Methods::client_action`].
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct ClientActionRequest {
    /// The full name of the action, such as dev_layout or com.superlogical.terminal.reset. client.keymap lists them.
    pub action: String,
    /// The action's arguments, as a JSON object. Leave it out if there are none, and always for an action a creator declares.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub args: Option<serde_json::Value>,
    /// The block the action applies to. Defaults to the session's focused block, unless server is set. Requires session_id.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub block_id: Option<String>,
    /// What caused the request: key, palette, or api (the default). The action reads it as ctx.origin. Other values count as api, but script makes the call fail with bad_request.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub origin: Option<String>,
    /// The name, from servers, of the server that holds session_id and block_id. Leave it out when they're on the server you're sending this to.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub server: Option<String>,
    /// Other servers this client is connected to, which a configuration file action can call with rex.server(name). Don't list the server you're sending this to.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub servers: Option<Vec<ClientActionRequestServersItem>>,
    /// The session the action applies to. Required for a block action. A configuration file action may leave it out, and then has no default session.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub session_id: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct ClientActionRequestServersItem {
    /// Any non-empty value the client uses to recognize the server. It comes back unchanged in client_call_requested events.
    pub id: String,
    /// The name an action uses for the server, in rex.server(name) and ctx.server. It must be unique and not empty.
    pub name: String,
}

/// Response of [`Methods::client_action`].
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct ClientActionResponse {
    /// Actions the configuration file action asked this client to perform with rex.client.queue, in order. Perform each one as you would a key binding.
    pub client_actions: Option<Vec<ClientActionResponseClientActionsItem>>,
    /// The id of the request this connection ran just before this one, counting only methods that run in order, such as client.key. Left out if there was none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ordered_after: Option<String>,
    /// The block method's result, or what the configuration file action returned. Left out if that action returned nothing, nil, or true.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result: Option<serde_json::Value>,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct ClientActionResponseClientActionsItem {
    /// The name of the client action to perform. Ignore a name you don't know.
    pub action: String,
    /// The action's arguments, as a JSON object. Left out if there are none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub args: Option<serde_json::Value>,
}

/// Request of [`Methods::client_inspect`].
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct ClientInspectRequest {
    /// The client to describe. It can be any client, not only the one calling.
    pub client_id: String,
}

/// Response of [`Methods::client_inspect`].
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct ClientInspectResponse {
    /// The actions the client declared in its latest client.keymap request that listed any. Left out if it declared none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub actions: Option<Vec<ClientInspectResponseActionsItem>>,
    /// The client, as client.list describes it.
    pub client: ClientInspectResponseClient,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct ClientInspectResponseActionsItem {
    /// A JSON Schema of the arguments the action takes. Left out when the action doesn't describe any.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub args: Option<serde_json::Value>,
    /// A group of related actions, such as Layouts. Configuration file actions without one are filed under Actions.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub category: Option<String>,
    /// A sentence about what the action does, to show under its title in a menu or command palette.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// The keys that perform the action in a block. These are the default keys of the block, with the changes that the user's configuration makes. If there is room to show only one, use the first. Only the actions of block types have it, and only in the reply to client.keymap. It has no key sequences and no keys in modes, which are only in bindings. Left out if there are none, and by older servers.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub keys: Option<Vec<ClientInspectResponseActionsItemKeysItem>>,
    /// More words to search for the action by, separated by spaces.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub keywords: Option<String>,
    /// What performs the action: client (the client itself), lua (a rex.action in the configuration file), or block (a block of the creator that the name starts with).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    /// The name that bindings use for the action, such as pane.split. Names from the configuration file never contain a dot.
    pub name: String,
    /// True if holding the key down should run the action again, as holding an arrow key does.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub repeats: Option<bool>,
    /// Where the action is defined, as file:line, such as init.lua:12. Left out when there's no location, as for every action a client declares.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    /// The name to show a person, such as Split Pane.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct ClientInspectResponseActionsItemKeysItem {
    /// The arguments that this key performs the action with, as a JSON object. Left out if it passes none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub args: Option<serde_json::Value>,
    /// The key to press, such as r, G, ? or ctrl+f. The case of a letter matters. The format is the same as for a binding with a block_type.
    pub key: String,
    /// What this key does, such as Show as Hex. If it is left out, the title of the action says it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
}

/// The client, as client.list describes it.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct ClientInspectResponseClient {
    /// The client's ID. It stays the same when the client reconnects.
    pub client_id: String,
    /// When the client first connected, as an RFC 3339 timestamp. It doesn't change when the client reconnects.
    pub connected_at: String,
    /// When the server noticed the connection drop, as an RFC 3339 timestamp. Set only while connection_state is lost.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub connection_lost_at: Option<String>,
    /// Whether the client has a connection: connected, or lost if it dropped and the client may still reconnect. Treat a missing or unknown value as connected.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub connection_state: Option<String>,
    /// What the client says about itself, such as its name and version, for showing to people. Left out if it said nothing.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub info: Option<ClientInspectResponseClientInfo>,
    /// Who the client is, as the server identified it when it accepted the connection.
    pub principal: ClientInspectResponseClientPrincipal,
    /// The sessions the client attached to with session.attach or session.bootstrap, sorted by ID. Left out if there are none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub session_ids: Option<Vec<String>>,
}

/// What the client says about itself, such as its name and version, for showing to people. Left out if it said nothing.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct ClientInspectResponseClientInfo {
    /// What sort of program the client is: app, cli, agent, or other. Left out if the client didn't say. Treat a kind you don't know as other.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    /// The client's label, such as studio. Two clients can share a label.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// The program's name, such as Rex.app or rex. If it is longer than 256 bytes, the server keeps only the first 256.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// What the client runs on: macos, ios, linux, windows, freebsd, web, or other. Left out if the client didn't say. Treat a platform you don't know as other.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub platform: Option<String>,
    /// The program's version, as the program prints it, such as 1.6.0. If it is longer than 256 bytes, the server keeps only the first 256.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
}

/// Who the client is, as the server identified it when it accepted the connection.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct ClientInspectResponseClientPrincipal {
    /// A readable name for the client, such as uid 501 or alice@example.com. It can be out of date or shared, so compare uid, sid, or user_id instead.
    pub display: String,
    /// The client's Unix group ID. Only for kind peer.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gid: Option<i64>,
    /// How the server identified the client: 'peer' (Unix socket credentials), 'windows_peer' (named pipe credentials), 'tailscale' (a Tailscale login), 'paired_device' (a paired device), or 'anonymous' (not identified). Show a kind you don't know by its name.
    pub kind: String,
    /// The client's Tailscale login name, usually an email address. For display only.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub login_name: Option<String>,
    /// The name of the client's Tailscale device. Only for kind tailscale.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub node: Option<String>,
    /// The route the client took to this server, for troubleshooting. Entries include 'tailscale' (built-in Tailscale), 'tailnet' and 'tailnet-serve' (the machine's own Tailscale), and 'login-server' (passed on by a login server).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path: Option<Vec<String>>,
    /// The client's process ID when it connected, for kind peer or windows_peer, if known. Process IDs are reused, so use it only for debugging.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pid: Option<i64>,
    /// The client's network address. Left out when there is none, such as on a Unix socket.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remote_addr: Option<String>,
    /// The client's Windows security identifier, which survives account renames. Only for kind windows_peer.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sid: Option<String>,
    /// The Tailscale tags of the client's device. Any tag means the client is a machine, such as a CI runner, not a person.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tags: Option<Vec<String>>,
    /// How the client first reached Rex: 'unix', 'named_pipe', 'tcp', 'tailscale', or 'pairing'. A login server passes it on unchanged. Show a transport you don't know by its name.
    pub transport: String,
    /// The client's Unix user ID. Only for kind peer.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub uid: Option<i64>,
    /// The Tailscale user ID that owns the client's device. Only for kind tailscale. Check tags before treating it as a person.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_id: Option<String>,
}

/// Request of [`Methods::client_key`].
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct ClientKeyRequest {
    /// The block to send the key to. Defaults to the session's focused block.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub block_id: Option<String>,
    /// The key event, as the keyboard reported it.
    pub key: ClientKeyRequestKey,
    /// The keys pressed before key when key ends a key sequence, in order. For ctrl+b then x, send x as key and ctrl+b here.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prefix: Option<Vec<String>>,
    /// The session the key is typed in.
    pub session_id: String,
}

/// The key event, as the keyboard reported it.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct ClientKeyRequestKey {
    /// What happened to the key: press, release, or repeat while it's held down.
    pub action: String,
    /// True while the key is part of an unfinished composition, such as a dead key or an input method.
    pub composing: bool,
    /// The modifiers the keyboard layout used to produce text, such as shift for a capital letter. Written like mods, which also includes them.
    pub consumed_mods: String,
    /// The physical key, named after its W3C KeyboardEvent code in snake_case, such as key_a for KeyA, the A key on a US keyboard. It doesn't change with the keyboard layout. Any other key is unidentified.
    pub key: String,
    /// The modifier keys held down, joined with + in this order: shift, ctrl, alt, super, caps_lock, num_lock, shift_side, ctrl_side, alt_side, super_side. On a Mac, super is the Command key. The lock names mean the lock is on, and a name ending in _side means the right-hand key of that pair is held. An empty string means none.
    pub mods: String,
    /// The text the key typed. Empty for keys that type nothing, such as arrows and modifiers.
    pub text: String,
    /// The Unicode code point the key types without shift, such as 110 for n. Bindings such as ctrl+n match on it, so they follow the keyboard layout. 0 if none.
    pub unshifted_codepoint: i64,
}

/// Response of [`Methods::client_key`].
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct ClientKeyResponse {
    /// True if a Lua function in the client's script or the configuration file took the key. No block received it then.
    pub handled: bool,
}

/// Request of [`Methods::client_keymap`].
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct ClientKeymapRequest {
    /// The actions the client performs itself. Leave it out to skip the checks for unknown actions and wrong arguments. The server keeps the list for client.inspect and client.perform.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub actions: Option<Vec<ClientKeymapRequestActionsItem>>,
    /// The client's built-in layers, lowest first. They sit beneath the configuration file. Problems found only in them aren't reported, because the user can't edit them.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub defaults: Option<Vec<ClientKeymapRequestDefaultsItem>>,
    /// Layers of shortcuts a person recorded in the client, lowest first. They sit above the configuration file and this client's scripts. Problems in them come back as warnings.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub overrides: Option<Vec<ClientKeymapRequestOverridesItem>>,
    /// Which of the server's actions the reply lists: all (the default), configured (only the configuration file's), or none. An unknown value means all.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub server_actions: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct ClientKeymapRequestActionsItem {
    /// A JSON Schema of the arguments the action takes. Left out when the action doesn't describe any.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub args: Option<serde_json::Value>,
    /// A group of related actions, such as Layouts. Configuration file actions without one are filed under Actions.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub category: Option<String>,
    /// A sentence about what the action does, to show under its title in a menu or command palette.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// The keys that perform the action in a block. These are the default keys of the block, with the changes that the user's configuration makes. If there is room to show only one, use the first. Only the actions of block types have it, and only in the reply to client.keymap. It has no key sequences and no keys in modes, which are only in bindings. Left out if there are none, and by older servers.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub keys: Option<Vec<ClientKeymapRequestActionsItemKeysItem>>,
    /// More words to search for the action by, separated by spaces.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub keywords: Option<String>,
    /// What performs the action: client (the client itself), lua (a rex.action in the configuration file), or block (a block of the creator that the name starts with).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    /// The name that bindings use for the action, such as pane.split. Names from the configuration file never contain a dot.
    pub name: String,
    /// True if holding the key down should run the action again, as holding an arrow key does.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub repeats: Option<bool>,
    /// Where the action is defined, as file:line, such as init.lua:12. Left out when there's no location, as for every action a client declares.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    /// The name to show a person, such as Split Pane.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct ClientKeymapRequestActionsItemKeysItem {
    /// The arguments that this key performs the action with, as a JSON object. Left out if it passes none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub args: Option<serde_json::Value>,
    /// The key to press, such as r, G, ? or ctrl+f. The case of a letter matters. The format is the same as for a binding with a block_type.
    pub key: String,
    /// What this key does, such as Show as Hex. If it is left out, the title of the action says it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct ClientKeymapRequestDefaultsItem {
    /// What the layer binds, in the order it bound them. A later binding sits above an earlier one on the same key.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bindings: Option<Vec<ClientKeymapRequestDefaultsItemBindingsItem>>,
    /// The layer's name, such as default or settings, which its bindings report as their source. Unique in the request, with no colon.
    pub name: String,
    /// What the layer takes off the layers beneath it. Removals never touch the layer's own bindings.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub removals: Option<Vec<ClientKeymapRequestDefaultsItemRemovalsItem>>,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct ClientKeymapRequestDefaultsItemBindingsItem {
    /// The name of the action to run.
    pub action: String,
    /// The arguments to run the action with, as a JSON object, exactly as the user wrote them. Left out if there are none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub args: Option<serde_json::Value>,
    /// The block type that the binding belongs to, such as com.superlogical.fs. The server matches the key and performs the action, so a client must not. If a block of this type has focus, send the key to the block as if it had no binding, and ignore the bindings that follow. Otherwise, go on to the next binding. Left out for all other bindings, and by older servers. Ignored in a request.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub block_type: Option<String>,
    /// The keys that trigger the binding, such as cmd+k, or cmd+[KeyK] for a key by its position. A key sequence has one element per key, in the order pressed. If block_type is set, this is one key in a different format. It is the character that the key types, such as G, ? or super+k, so G and g are different keys. It can also be a position, such as super+[KeyK].
    pub keys: Option<Vec<String>>,
    /// The mode the binding belongs to, such as resize. The binding applies only while that mode is active. Left out for a binding outside every mode.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mode: Option<String>,
    /// Where the binding came from: a layer name, such as default, or a file:line, such as init.lua:12. Ignored in a request.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct ClientKeymapRequestDefaultsItemRemovalsItem {
    /// The one action to take off the keys, such as pane.split. Leave it out to clear the keys whatever is bound to them.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action: Option<String>,
    /// The keys to clear, spelled like a binding's keys. Only the same spelling matches. Empty, with mode set, to remove that whole mode.
    pub keys: Option<Vec<String>>,
    /// The mode to remove the keys from. Leave it out for keys outside every mode. With empty keys, it removes the whole mode.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mode: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct ClientKeymapRequestOverridesItem {
    /// What the layer binds, in the order it bound them. A later binding sits above an earlier one on the same key.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bindings: Option<Vec<ClientKeymapRequestOverridesItemBindingsItem>>,
    /// The layer's name, such as default or settings, which its bindings report as their source. Unique in the request, with no colon.
    pub name: String,
    /// What the layer takes off the layers beneath it. Removals never touch the layer's own bindings.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub removals: Option<Vec<ClientKeymapRequestOverridesItemRemovalsItem>>,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct ClientKeymapRequestOverridesItemBindingsItem {
    /// The name of the action to run.
    pub action: String,
    /// The arguments to run the action with, as a JSON object, exactly as the user wrote them. Left out if there are none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub args: Option<serde_json::Value>,
    /// The block type that the binding belongs to, such as com.superlogical.fs. The server matches the key and performs the action, so a client must not. If a block of this type has focus, send the key to the block as if it had no binding, and ignore the bindings that follow. Otherwise, go on to the next binding. Left out for all other bindings, and by older servers. Ignored in a request.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub block_type: Option<String>,
    /// The keys that trigger the binding, such as cmd+k, or cmd+[KeyK] for a key by its position. A key sequence has one element per key, in the order pressed. If block_type is set, this is one key in a different format. It is the character that the key types, such as G, ? or super+k, so G and g are different keys. It can also be a position, such as super+[KeyK].
    pub keys: Option<Vec<String>>,
    /// The mode the binding belongs to, such as resize. The binding applies only while that mode is active. Left out for a binding outside every mode.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mode: Option<String>,
    /// Where the binding came from: a layer name, such as default, or a file:line, such as init.lua:12. Ignored in a request.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct ClientKeymapRequestOverridesItemRemovalsItem {
    /// The one action to take off the keys, such as pane.split. Leave it out to clear the keys whatever is bound to them.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action: Option<String>,
    /// The keys to clear, spelled like a binding's keys. Only the same spelling matches. Empty, with mode set, to remove that whole mode.
    pub keys: Option<Vec<String>>,
    /// The mode to remove the keys from. Leave it out for keys outside every mode. With empty keys, it removes the whole mode.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mode: Option<String>,
}

/// Response of [`Methods::client_keymap`].
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct ClientKeymapResponse {
    /// The server's actions that keys can be bound to: the configuration file's, then each creator's, by creator name. Left out when there are none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub actions: Option<Vec<ClientKeymapResponseActionsItem>>,
    /// The resolved bindings, in the order to try them. When several share a key, run the first one whose action is available.
    pub bindings: Option<Vec<ClientKeymapResponseBindingsItem>>,
    /// The configuration file the keymap came from. Present even when the file doesn't exist, so you can tell the user where to create it.
    pub config: ClientKeymapResponseConfig,
    /// Problems to show the user, such as a binding to an action that doesn't exist. Empty when there are none.
    pub diagnostics: Option<Vec<ClientKeymapResponseDiagnosticsItem>>,
    /// Every mode in the keymap, sorted by name. Left out when there are none. The client decides which mode is active.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub modes: Option<Vec<ClientKeymapResponseModesItem>>,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct ClientKeymapResponseActionsItem {
    /// A JSON Schema of the arguments the action takes. Left out when the action doesn't describe any.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub args: Option<serde_json::Value>,
    /// A group of related actions, such as Layouts. Configuration file actions without one are filed under Actions.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub category: Option<String>,
    /// A sentence about what the action does, to show under its title in a menu or command palette.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// The keys that perform the action in a block. These are the default keys of the block, with the changes that the user's configuration makes. If there is room to show only one, use the first. Only the actions of block types have it, and only in the reply to client.keymap. It has no key sequences and no keys in modes, which are only in bindings. Left out if there are none, and by older servers.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub keys: Option<Vec<ClientKeymapResponseActionsItemKeysItem>>,
    /// More words to search for the action by, separated by spaces.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub keywords: Option<String>,
    /// What performs the action: client (the client itself), lua (a rex.action in the configuration file), or block (a block of the creator that the name starts with).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    /// The name that bindings use for the action, such as pane.split. Names from the configuration file never contain a dot.
    pub name: String,
    /// True if holding the key down should run the action again, as holding an arrow key does.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub repeats: Option<bool>,
    /// Where the action is defined, as file:line, such as init.lua:12. Left out when there's no location, as for every action a client declares.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    /// The name to show a person, such as Split Pane.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct ClientKeymapResponseActionsItemKeysItem {
    /// The arguments that this key performs the action with, as a JSON object. Left out if it passes none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub args: Option<serde_json::Value>,
    /// The key to press, such as r, G, ? or ctrl+f. The case of a letter matters. The format is the same as for a binding with a block_type.
    pub key: String,
    /// What this key does, such as Show as Hex. If it is left out, the title of the action says it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct ClientKeymapResponseBindingsItem {
    /// The name of the action to run.
    pub action: String,
    /// The arguments to run the action with, as a JSON object, exactly as the user wrote them. Left out if there are none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub args: Option<serde_json::Value>,
    /// The block type that the binding belongs to, such as com.superlogical.fs. The server matches the key and performs the action, so a client must not. If a block of this type has focus, send the key to the block as if it had no binding, and ignore the bindings that follow. Otherwise, go on to the next binding. Left out for all other bindings, and by older servers. Ignored in a request.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub block_type: Option<String>,
    /// The keys that trigger the binding, such as cmd+k, or cmd+[KeyK] for a key by its position. A key sequence has one element per key, in the order pressed. If block_type is set, this is one key in a different format. It is the character that the key types, such as G, ? or super+k, so G and g are different keys. It can also be a position, such as super+[KeyK].
    pub keys: Option<Vec<String>>,
    /// The mode the binding belongs to, such as resize. The binding applies only while that mode is active. Left out for a binding outside every mode.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mode: Option<String>,
    /// Where the binding came from: a layer name, such as default, or a file:line, such as init.lua:12. Ignored in a request.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
}

/// The configuration file the keymap came from. Present even when the file doesn't exist, so you can tell the user where to create it.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct ClientKeymapResponseConfig {
    /// True if the file existed when the server last read it.
    pub exists: bool,
    /// How many times the server has loaded its configuration file since it started, counting from 1. It goes up even when the file didn't change, so compare hash and instance_id, not this, to tell whether a keymap you kept is current.
    pub generation: u64,
    /// Identifies the server's part of your keymap, as a SHA-256 in lowercase hexadecimal. It covers the configuration file, and the actions and default keys of the server's block types. If hash and instance_id are the same as before, a keymap you kept is current.
    pub hash: String,
    /// The ID of the server process, as server.status reports it. A new value means the server restarted, so send your client.set_script scripts again.
    pub instance_id: String,
    /// The absolute path of the configuration file, whether or not it exists.
    pub path: String,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct ClientKeymapResponseDiagnosticsItem {
    /// The full name of the action the problem is about, as written, even if misspelled. Left out if it isn't about one action.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action: Option<String>,
    /// The key the problem is about, spelled like a binding's keys, with a sequence joined by spaces, such as ctrl+a b. Left out if it isn't about one key.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    /// The problem in one sentence, ready to show. Its wording may change, so don't parse it.
    pub message: String,
    /// The mode the problem is about. Left out if it isn't about a mode.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mode: Option<String>,
    /// How serious the problem is: warning, for something the user probably didn't mean, or error, for a part that was skipped. Show a value you don't know as a warning.
    pub severity: String,
    /// Where the problem is, as file:line, such as init.lua:22. Left out when it isn't known.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct ClientKeymapResponseModesItem {
    /// Keys that must not reach the bindings outside the mode while it's active. If the mode also binds one, that binding still runs. Each is spelled like a binding's keys.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub blocked: Option<Vec<Option<Vec<String>>>>,
    /// True if keys the mode doesn't bind are ignored while it's active. If false, they do what they do outside the mode.
    pub exclusive: bool,
    /// The mode's name, such as resize. Its bindings have it as their mode, and client.mode.enter takes it as its name argument.
    pub name: String,
}

/// Request of [`Methods::client_list`].
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct ClientListRequest {
    /// List only the clients of these kinds, such as app. A client that didn't report a kind matches none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kinds: Option<Vec<String>>,
    /// List only the clients attached to this session with session.attach or session.bootstrap.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub session_id: Option<String>,
}

/// Response of [`Methods::client_list`].
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct ClientListResponse {
    /// The clients, in the order they first connected. An empty list, never null, when none match.
    pub clients: Option<Vec<ClientListResponseClientsItem>>,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct ClientListResponseClientsItem {
    /// The client's ID. It stays the same when the client reconnects.
    pub client_id: String,
    /// When the client first connected, as an RFC 3339 timestamp. It doesn't change when the client reconnects.
    pub connected_at: String,
    /// When the server noticed the connection drop, as an RFC 3339 timestamp. Set only while connection_state is lost.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub connection_lost_at: Option<String>,
    /// Whether the client has a connection: connected, or lost if it dropped and the client may still reconnect. Treat a missing or unknown value as connected.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub connection_state: Option<String>,
    /// What the client says about itself, such as its name and version, for showing to people. Left out if it said nothing.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub info: Option<ClientListResponseClientsItemInfo>,
    /// Who the client is, as the server identified it when it accepted the connection.
    pub principal: ClientListResponseClientsItemPrincipal,
    /// The sessions the client attached to with session.attach or session.bootstrap, sorted by ID. Left out if there are none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub session_ids: Option<Vec<String>>,
}

/// What the client says about itself, such as its name and version, for showing to people. Left out if it said nothing.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct ClientListResponseClientsItemInfo {
    /// What sort of program the client is: app, cli, agent, or other. Left out if the client didn't say. Treat a kind you don't know as other.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    /// The client's label, such as studio. Two clients can share a label.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// The program's name, such as Rex.app or rex. If it is longer than 256 bytes, the server keeps only the first 256.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// What the client runs on: macos, ios, linux, windows, freebsd, web, or other. Left out if the client didn't say. Treat a platform you don't know as other.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub platform: Option<String>,
    /// The program's version, as the program prints it, such as 1.6.0. If it is longer than 256 bytes, the server keeps only the first 256.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
}

/// Who the client is, as the server identified it when it accepted the connection.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct ClientListResponseClientsItemPrincipal {
    /// A readable name for the client, such as uid 501 or alice@example.com. It can be out of date or shared, so compare uid, sid, or user_id instead.
    pub display: String,
    /// The client's Unix group ID. Only for kind peer.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gid: Option<i64>,
    /// How the server identified the client: 'peer' (Unix socket credentials), 'windows_peer' (named pipe credentials), 'tailscale' (a Tailscale login), 'paired_device' (a paired device), or 'anonymous' (not identified). Show a kind you don't know by its name.
    pub kind: String,
    /// The client's Tailscale login name, usually an email address. For display only.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub login_name: Option<String>,
    /// The name of the client's Tailscale device. Only for kind tailscale.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub node: Option<String>,
    /// The route the client took to this server, for troubleshooting. Entries include 'tailscale' (built-in Tailscale), 'tailnet' and 'tailnet-serve' (the machine's own Tailscale), and 'login-server' (passed on by a login server).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path: Option<Vec<String>>,
    /// The client's process ID when it connected, for kind peer or windows_peer, if known. Process IDs are reused, so use it only for debugging.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pid: Option<i64>,
    /// The client's network address. Left out when there is none, such as on a Unix socket.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remote_addr: Option<String>,
    /// The client's Windows security identifier, which survives account renames. Only for kind windows_peer.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sid: Option<String>,
    /// The Tailscale tags of the client's device. Any tag means the client is a machine, such as a CI runner, not a person.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tags: Option<Vec<String>>,
    /// How the client first reached Rex: 'unix', 'named_pipe', 'tcp', 'tailscale', or 'pairing'. A login server passes it on unchanged. Show a transport you don't know by its name.
    pub transport: String,
    /// The client's Unix user ID. Only for kind peer.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub uid: Option<i64>,
    /// The Tailscale user ID that owns the client's device. Only for kind tailscale. Check tags before treating it as a person.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_id: Option<String>,
}

/// Request of [`Methods::client_perform`].
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct ClientPerformRequest {
    /// The name of an action the client declared, such as pane.split. client.inspect lists them. At most 256 bytes.
    pub action: String,
    /// The action's arguments, as a JSON object. Leave it out if there are none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub args: Option<serde_json::Value>,
    /// The block to act on instead of the client's focused block, if any. The client receives it without the server checking it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub block_id: Option<String>,
    /// The client to ask. To find one by its label, call target.resolve with kinds set to client.
    pub client_id: String,
    /// What caused the request, such as key, palette, api, or cli. The client receives it unchanged. Empty means api.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub origin: Option<String>,
    /// The session the action applies to, if any. The client receives it without the server checking it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub session_id: Option<String>,
    /// How long to wait for the answer, in milliseconds, once the client is sent the request. Defaults to 10000. Values over 30000 count as 30000.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timeout_ms: Option<i64>,
}

/// Response of [`Methods::client_perform`].
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct ClientPerformResponse {
    /// The client that performed the action. It is always the client that client_id named.
    pub performed_by: String,
    /// What the client's action returned. Left out if it returned null, as most actions do.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result: Option<serde_json::Value>,
}

/// Request of [`Methods::client_reply`].
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct ClientReplyRequest {
    /// The call_id of the event you're answering.
    pub call_id: String,
    /// Why the call failed, the action wasn't performed, or the prompt couldn't be shown. Set this or result, not both.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<ClientReplyRequestError>,
    /// The call's result, what the action returned, or the prompt's answer. For a call or action with no output, use null. For a prompt, send a prompt result: text, ids, or cancelled. Set this or error, not both.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result: Option<serde_json::Value>,
}

/// Why the call failed, the action wasn't performed, or the prompt couldn't be shown. Set this or result, not both.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct ClientReplyRequestError {
    /// The kind of failure, as an error code such as not_found, refused, or internal.
    pub code: String,
    /// What went wrong, written for people. In client.reply, a message longer than 4096 bytes is shortened and ends with an ellipsis.
    pub message: String,
}

/// Request of [`Methods::client_set_label`].
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct ClientSetLabelRequest {
    /// The label to set, such as studio. An empty string removes it. At most 64 bytes, with no control characters.
    pub label: String,
}

/// Request of [`Methods::client_set_script`].
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct ClientSetScriptRequest {
    /// Every Lua source to load, run in order. They replace all the scripts loaded before. An empty list unloads them.
    pub scripts: Option<Vec<ClientSetScriptRequestScriptsItem>>,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct ClientSetScriptRequestScriptsItem {
    /// A file name to show in error messages and diagnostics, such as init.lua.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// The Lua code.
    pub source: String,
}

/// Response of [`Methods::client_set_script`].
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct ClientSetScriptResponse {
    /// Never sent by this server. If an older server sends true, send every key to client.key, not only those in bindings.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub all_keys: Option<bool>,
    /// The single keys the scripts bind to Lua functions. A key sent alone reaches the scripts only if it's listed here and pressed or repeating. Key sequences aren't listed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bindings: Option<Vec<String>>,
    /// Problems in the scripts, written to show the user. The server skips each line it can't carry out and loads the rest.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub diagnostics: Option<Vec<ClientSetScriptResponseDiagnosticsItem>>,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct ClientSetScriptResponseDiagnosticsItem {
    /// The full name of the action the problem is about, as written, even if misspelled. Left out if it isn't about one action.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action: Option<String>,
    /// The key the problem is about, spelled like a binding's keys, with a sequence joined by spaces, such as ctrl+a b. Left out if it isn't about one key.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    /// The problem in one sentence, ready to show. Its wording may change, so don't parse it.
    pub message: String,
    /// The mode the problem is about. Left out if it isn't about a mode.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mode: Option<String>,
    /// How serious the problem is: warning, for something the user probably didn't mean, or error, for a part that was skipped. Show a value you don't know as a warning.
    pub severity: String,
    /// Where the problem is, as file:line, such as init.lua:22. Left out when it isn't known.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
}

/// Response of [`Methods::client_undo_close`].
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct ClientUndoCloseResponse {
    /// The reopened block, or the focused block of the reopened window. For a session that came back, it is the focused block of its active window. Left out if that window has no focused block.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub block_id: Option<String>,
    /// The session that holds what came back, or the session that came back. It may not be the session the client is showing.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub session_id: Option<String>,
    /// The window that holds the reopened block, or the reopened window. It is that session's active window. For a session that came back, it is the session's active window, and is left out if the session has none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub window_id: Option<String>,
}

/// Request of [`Methods::data_connect`].
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct DataConnectRequest {
    /// The block that provides the data.
    pub block_id: String,
    /// The channel nonce the data connection will have, as a decimal number from 1 to 18446744073709551615. Leave it out and the server picks one. A server that passes the stream on to a client of its own sends that client's nonce.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub channel_nonce: Option<String>,
    /// Which of the block's data sources to open, such as terminal.
    pub data_ref_id: String,
    /// The session that holds the block. The connection must be attached to it with session.attach or session.bootstrap.
    pub session_id: String,
    /// The subprotocol the data connection will use, such as rex.data.terminal.v1. If set, the ticket works only on a connection that uses it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subprotocol: Option<String>,
}

/// Response of [`Methods::data_connect`].
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct DataConnectResponse {
    /// How long the ticket stays valid after the server issues it, in milliseconds.
    pub expires_in_ms: u64,
    /// A single-use ticket to send in the HELLO message that opens the data connection. Only a data connection from the same user can use it.
    pub ticket: String,
}

/// Request of [`Methods::focus_history_reverse`].
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct FocusHistoryReverseRequest {
    /// The cursor from an earlier result, to keep stepping back from where that call stopped. Leave it out to start from where focus is now.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cursor: Option<u64>,
    /// Only go back to a block in another session than this one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub not_session_id: Option<String>,
    /// Only go back to a block in another window than this one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub not_window_id: Option<String>,
    /// Only go back to a block in this session. The client must be attached to it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub session_id: Option<String>,
    /// Only go back to a block in this window.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub window_id: Option<String>,
}

/// Response of [`Methods::focus_history_reverse`].
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct FocusHistoryReverseResponse {
    /// The block focus moved to.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub block_id: Option<String>,
    /// Pass this as cursor in the next call to keep stepping back.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cursor: Option<u64>,
    /// Whether the call moved focus. False means no place the request allows was left to go back to, and the other fields are left out.
    pub reversed: bool,
    /// The session that holds the block focus moved to. It may not be the session the client is showing.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub session_id: Option<String>,
    /// The window that holds the block focus moved to. It is that session's active window.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub window_id: Option<String>,
}

/// Response of [`Methods::hosts_list`].
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct HostsListResponse {
    /// Warnings about the hosts declared in the configuration file. Left out when there are none. The hash doesn't cover them.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub diagnostics: Option<Vec<HostsListResponseDiagnosticsItem>>,
    /// Identifies this version of the list. hosts.put, hosts.remove, and the hosts_changed event report the same hash for the same list.
    pub hash: String,
    /// Every host in the list, sorted by label, ignoring case, then by id. An empty list when there are no hosts.
    pub hosts: Option<Vec<HostsListResponseHostsItem>>,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct HostsListResponseDiagnosticsItem {
    /// The full name of the action the problem is about, as written, even if misspelled. Left out if it isn't about one action.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action: Option<String>,
    /// The key the problem is about, spelled like a binding's keys, with a sequence joined by spaces, such as ctrl+a b. Left out if it isn't about one key.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    /// The problem in one sentence, ready to show. Its wording may change, so don't parse it.
    pub message: String,
    /// The mode the problem is about. Left out if it isn't about a mode.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mode: Option<String>,
    /// How serious the problem is: warning, for something the user probably didn't mean, or error, for a part that was skipped. Show a value you don't know as a warning.
    pub severity: String,
    /// Where the problem is, as file:line, such as init.lua:22. Left out when it isn't known.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct HostsListResponseHostsItem {
    /// The device or client that added the host. For display only.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub added_from: Option<String>,
    /// The addresses that reach the host, in the order to try them, such as studio.tail1234.ts.net or unix:///tmp/rex.sock. Each takes a form the -S option of rex accepts. A socket path works only on a device where the path exists, such as the local end of an ssh -L forward.
    pub endpoints: Option<Vec<String>>,
    /// The host_id that the host's server.status reported when the host was added, if known. Compare it with a server's host_id to tell whether this host is that server.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub host_id: Option<String>,
    /// The name of an icon for clients to show next to the label. Rex doesn't interpret it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
    /// The host's ID, such as host:<uuid>, chosen by the device that adds the host. If hosts.put leaves it out, the server creates one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// The name you connect to the host by, such as studio. Unique in the list, ignoring case, and at most 64 characters.
    pub label: String,
    /// Where the configuration file declares the host, such as init.lua:12. Left out for a host added with hosts.put. The server sets it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    /// When the host last changed, as an RFC 3339 timestamp. The server sets it and ignores any value a client sends.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
}

/// Request of [`Methods::hosts_put`].
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct HostsPutRequest {
    /// The host to add, or to store in place of the host with the same id.
    pub host: HostsPutRequestHost,
}

/// The host to add, or to store in place of the host with the same id.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct HostsPutRequestHost {
    /// The device or client that added the host. For display only.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub added_from: Option<String>,
    /// The addresses that reach the host, in the order to try them, such as studio.tail1234.ts.net or unix:///tmp/rex.sock. Each takes a form the -S option of rex accepts. A socket path works only on a device where the path exists, such as the local end of an ssh -L forward.
    pub endpoints: Option<Vec<String>>,
    /// The host_id that the host's server.status reported when the host was added, if known. Compare it with a server's host_id to tell whether this host is that server.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub host_id: Option<String>,
    /// The name of an icon for clients to show next to the label. Rex doesn't interpret it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
    /// The host's ID, such as host:<uuid>, chosen by the device that adds the host. If hosts.put leaves it out, the server creates one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// The name you connect to the host by, such as studio. Unique in the list, ignoring case, and at most 64 characters.
    pub label: String,
    /// Where the configuration file declares the host, such as init.lua:12. Left out for a host added with hosts.put. The server sets it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    /// When the host last changed, as an RFC 3339 timestamp. The server sets it and ignores any value a client sends.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
}

/// Response of [`Methods::hosts_put`].
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct HostsPutResponse {
    /// Identifies the list after the call, the same way hosts.list does.
    pub hash: String,
    /// The host as the server stored it, with its id and updated_at.
    pub host: HostsPutResponseHost,
}

/// The host as the server stored it, with its id and updated_at.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct HostsPutResponseHost {
    /// The device or client that added the host. For display only.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub added_from: Option<String>,
    /// The addresses that reach the host, in the order to try them, such as studio.tail1234.ts.net or unix:///tmp/rex.sock. Each takes a form the -S option of rex accepts. A socket path works only on a device where the path exists, such as the local end of an ssh -L forward.
    pub endpoints: Option<Vec<String>>,
    /// The host_id that the host's server.status reported when the host was added, if known. Compare it with a server's host_id to tell whether this host is that server.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub host_id: Option<String>,
    /// The name of an icon for clients to show next to the label. Rex doesn't interpret it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
    /// The host's ID, such as host:<uuid>, chosen by the device that adds the host. If hosts.put leaves it out, the server creates one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// The name you connect to the host by, such as studio. Unique in the list, ignoring case, and at most 64 characters.
    pub label: String,
    /// Where the configuration file declares the host, such as init.lua:12. Left out for a host added with hosts.put. The server sets it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    /// When the host last changed, as an RFC 3339 timestamp. The server sets it and ignores any value a client sends.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
}

/// Request of [`Methods::hosts_remove`].
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct HostsRemoveRequest {
    /// The host to remove.
    pub id: String,
}

/// Response of [`Methods::hosts_remove`].
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct HostsRemoveResponse {
    /// Identifies the list after the call, the same way hosts.list does.
    pub hash: String,
    /// True if the host was in the list before the call and isn't now. False if there was nothing to remove.
    pub removed: bool,
}

/// Request of [`Methods::server_apple_grant_file_access`].
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct ServerAppleGrantFileAccessRequest {
    /// The files to make readable, in the order they were dropped or pasted. At most 256.
    pub files: Option<Vec<ServerAppleGrantFileAccessRequestFilesItem>>,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct ServerAppleGrantFileAccessRequestFilesItem {
    /// The file's absolute path. If it names a directory, access covers everything inside it.
    pub path: String,
    /// A macOS sandbox extension token for path, which the app gets from sandbox_extension_issue_file. The server uses it only if it can't already open path.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub token: Option<String>,
}

/// Response of [`Methods::server_apple_grant_file_access`].
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct ServerAppleGrantFileAccessResponse {
    /// One result for each requested file, in the same order as the request.
    pub files: Option<Vec<ServerAppleGrantFileAccessResponseFilesItem>>,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct ServerAppleGrantFileAccessResponseFilesItem {
    /// 'readable' if the server could already open the file, 'granted' if it can now because it used the token, or 'denied' if it still can't. Treat a value you don't know as 'denied'.
    pub access: String,
    /// Why access was denied, written for a log. The wording can change, so check access instead.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
    /// The requested path, unchanged.
    pub path: String,
}

/// Response of [`Methods::server_apple_privacy_status`].
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct ServerApplePrivacyStatusResponse {
    /// The executable macOS holds responsible for the server. Privacy decisions belong to the app that contains it. Left out when the server can't tell.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub responsible_path: Option<String>,
    /// One entry for each privacy service the server knows. Empty when the server can't read privacy decisions, for example when it doesn't run on macOS.
    pub services: Option<Vec<ServerApplePrivacyStatusResponseServicesItem>>,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct ServerApplePrivacyStatusResponseServicesItem {
    /// The protected resource. Later versions of Rex may add services, so skip one you don't know.
    pub service: String,
    /// 'granted' if the server may use the resource, 'denied' if the person turned it off or has not turned it on, 'not_determined' if the person has not been asked yet, or 'unknown' if the server could not tell. Treat a value you don't know as 'unknown'.
    pub status: String,
}

/// Response of [`Methods::server_config_reload`].
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct ServerConfigReloadResponse {
    /// Problems found in the configuration file, written for people to read. Empty when there are none.
    pub diagnostics: Option<Vec<ServerConfigReloadResponseDiagnosticsItem>>,
    /// How many times the server has loaded its configuration file since it started, counting this load. It goes up on every load, even one that fails.
    pub generation: u64,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct ServerConfigReloadResponseDiagnosticsItem {
    /// The full name of the action the problem is about, as written, even if misspelled. Left out if it isn't about one action.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action: Option<String>,
    /// The key the problem is about, spelled like a binding's keys, with a sequence joined by spaces, such as ctrl+a b. Left out if it isn't about one key.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    /// The problem in one sentence, ready to show. Its wording may change, so don't parse it.
    pub message: String,
    /// The mode the problem is about. Left out if it isn't about a mode.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mode: Option<String>,
    /// How serious the problem is: warning, for something the user probably didn't mean, or error, for a part that was skipped. Show a value you don't know as a warning.
    pub severity: String,
    /// Where the problem is, as file:line, such as init.lua:22. Left out when it isn't known.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
}

/// Request of [`Methods::server_focus_history_reverse`].
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct ServerFocusHistoryReverseRequest {
    /// The cursor from an earlier result, to keep stepping back from where that call stopped. Leave it out to start from where focus is now.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cursor: Option<u64>,
    /// Only go back to a block in another session than this one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub not_session_id: Option<String>,
    /// Only go back to a block in another window than this one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub not_window_id: Option<String>,
    /// Only go back to a block in this session. The client must be attached to it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub session_id: Option<String>,
    /// Only go back to a block in this window.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub window_id: Option<String>,
}

/// Response of [`Methods::server_focus_history_reverse`].
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct ServerFocusHistoryReverseResponse {
    /// The block focus moved to.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub block_id: Option<String>,
    /// Pass this as cursor in the next call to keep stepping back.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cursor: Option<u64>,
    /// Whether the call moved focus. False means no place the request allows was left to go back to, and the other fields are left out.
    pub reversed: bool,
    /// The session that holds the block focus moved to. It may not be the session the client is showing.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub session_id: Option<String>,
    /// The window that holds the block focus moved to. It is that session's active window.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub window_id: Option<String>,
}

/// Request of [`Methods::server_pairing_admit`].
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct ServerPairingAdmitRequest {
    /// The block whose server should admit the device. Set it with session_id.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub block_id: Option<String>,
    /// The public key the device will connect with, such as nodekey:2de6…. Make a new key for each server.
    pub device_id: String,
    /// With block_id, a block that runs on another server. The call is passed on to that server. Leave both out to admit the device on this server, for the client in the request's forwarded_for.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub session_id: Option<String>,
}

/// Response of [`Methods::server_pairing_admit`].
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct ServerPairingAdmitResponse {
    /// The pairing address of the server that admitted the device. Dial it with the key in device_id. Keep it secret and don't log it.
    pub address: String,
}

/// Response of [`Methods::server_pairing_close`].
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct ServerPairingCloseResponse {
    /// The pairing status after the call.
    pub pairing: ServerPairingCloseResponsePairing,
}

/// The pairing status after the call.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct ServerPairingCloseResponsePairing {
    /// The paired devices, oldest first. Left out when there are none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub devices: Option<Vec<ServerPairingCloseResponsePairingDevicesItem>>,
    /// Why pairing couldn't come online, such as no network. Left out when there is no problem.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    /// The devices that server.pairing.admit let in without pairing, oldest first. Left out when there are none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub guests: Option<Vec<ServerPairingCloseResponsePairingGuestsItem>>,
    /// Until when a new device can ask to pair, as an RFC 3339 timestamp. Left out when no new device can. Allowing a device closes the window early.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub open_until: Option<String>,
    /// The device that has asked to pair and is waiting for an answer. Left out when no device is waiting. Answer it with server.pairing.confirm or server.pairing.reject.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request: Option<ServerPairingCloseResponsePairingRequest>,
    /// 'off' (no device is paired, no guest is admitted, and no pairing window is open), 'starting' (coming online), or 'on' (paired devices can connect). Treat a value you don't know as 'starting'.
    pub state: String,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct ServerPairingCloseResponsePairingDevicesItem {
    /// True while the device has a connection to the server open. Left out when it has none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub connected: Option<bool>,
    /// Identifies the device, such as nodekey:7a10…. Pass it to server.pairing.remove.
    pub id: String,
    /// What the device called itself when it paired, such as Jack's iPhone. Left out when the device gave none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// When the device paired, as an RFC 3339 timestamp. Left out when the server didn't record it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub paired_at: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct ServerPairingCloseResponsePairingGuestsItem {
    /// When the guest was admitted, as an RFC 3339 timestamp.
    pub admitted_at: String,
    /// The client the guest stands for. It is a client of the server that admitted the guest, not of this one.
    pub client_id: String,
    /// True while the guest has a connection to the server open. Left out when it has none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub connected: Option<bool>,
    /// Identifies the device, such as nodekey:7a10….
    pub id: String,
}

/// The device that has asked to pair and is waiting for an answer. Left out when no device is waiting. Answer it with server.pairing.confirm or server.pairing.reject.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct ServerPairingCloseResponsePairingRequest {
    /// Six digits that the device also shows. Confirm only if the device in hand shows the same code.
    pub code: String,
    /// Identifies the device that asked, such as nodekey:2de6…. Pass it to server.pairing.confirm or server.pairing.reject.
    pub device_id: String,
    /// What the device calls itself, such as Jack's iPhone. The device chose it, so it proves nothing. Left out when the device gave none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// When the device asked, as an RFC 3339 timestamp.
    pub requested_at: String,
}

/// Request of [`Methods::server_pairing_confirm`].
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct ServerPairingConfirmRequest {
    /// The device_id of the request to confirm, from the pairing status.
    pub device_id: String,
}

/// Response of [`Methods::server_pairing_confirm`].
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct ServerPairingConfirmResponse {
    /// The pairing status after the call.
    pub pairing: ServerPairingConfirmResponsePairing,
}

/// The pairing status after the call.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct ServerPairingConfirmResponsePairing {
    /// The paired devices, oldest first. Left out when there are none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub devices: Option<Vec<ServerPairingConfirmResponsePairingDevicesItem>>,
    /// Why pairing couldn't come online, such as no network. Left out when there is no problem.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    /// The devices that server.pairing.admit let in without pairing, oldest first. Left out when there are none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub guests: Option<Vec<ServerPairingConfirmResponsePairingGuestsItem>>,
    /// Until when a new device can ask to pair, as an RFC 3339 timestamp. Left out when no new device can. Allowing a device closes the window early.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub open_until: Option<String>,
    /// The device that has asked to pair and is waiting for an answer. Left out when no device is waiting. Answer it with server.pairing.confirm or server.pairing.reject.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request: Option<ServerPairingConfirmResponsePairingRequest>,
    /// 'off' (no device is paired, no guest is admitted, and no pairing window is open), 'starting' (coming online), or 'on' (paired devices can connect). Treat a value you don't know as 'starting'.
    pub state: String,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct ServerPairingConfirmResponsePairingDevicesItem {
    /// True while the device has a connection to the server open. Left out when it has none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub connected: Option<bool>,
    /// Identifies the device, such as nodekey:7a10…. Pass it to server.pairing.remove.
    pub id: String,
    /// What the device called itself when it paired, such as Jack's iPhone. Left out when the device gave none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// When the device paired, as an RFC 3339 timestamp. Left out when the server didn't record it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub paired_at: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct ServerPairingConfirmResponsePairingGuestsItem {
    /// When the guest was admitted, as an RFC 3339 timestamp.
    pub admitted_at: String,
    /// The client the guest stands for. It is a client of the server that admitted the guest, not of this one.
    pub client_id: String,
    /// True while the guest has a connection to the server open. Left out when it has none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub connected: Option<bool>,
    /// Identifies the device, such as nodekey:7a10….
    pub id: String,
}

/// The device that has asked to pair and is waiting for an answer. Left out when no device is waiting. Answer it with server.pairing.confirm or server.pairing.reject.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct ServerPairingConfirmResponsePairingRequest {
    /// Six digits that the device also shows. Confirm only if the device in hand shows the same code.
    pub code: String,
    /// Identifies the device that asked, such as nodekey:2de6…. Pass it to server.pairing.confirm or server.pairing.reject.
    pub device_id: String,
    /// What the device calls itself, such as Jack's iPhone. The device chose it, so it proves nothing. Left out when the device gave none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// When the device asked, as an RFC 3339 timestamp.
    pub requested_at: String,
}

/// Request of [`Methods::server_pairing_open`].
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct ServerPairingOpenRequest {
    /// What the link calls this server, such as Studio. The device saves the server under this name. If left out, the server uses the machine's host name. Longer than 64 bytes is cut.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

/// Response of [`Methods::server_pairing_open`].
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct ServerPairingOpenResponse {
    /// The pairing link, such as rex://pair?a=…&n=Studio&t=…. Show it as a QR code or copy it to the new device. Every call returns a new link, and a device can use it to ask to pair only until pairing.open_until. Don't log it.
    pub link: String,
    /// The pairing status after the call.
    pub pairing: ServerPairingOpenResponsePairing,
}

/// The pairing status after the call.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct ServerPairingOpenResponsePairing {
    /// The paired devices, oldest first. Left out when there are none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub devices: Option<Vec<ServerPairingOpenResponsePairingDevicesItem>>,
    /// Why pairing couldn't come online, such as no network. Left out when there is no problem.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    /// The devices that server.pairing.admit let in without pairing, oldest first. Left out when there are none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub guests: Option<Vec<ServerPairingOpenResponsePairingGuestsItem>>,
    /// Until when a new device can ask to pair, as an RFC 3339 timestamp. Left out when no new device can. Allowing a device closes the window early.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub open_until: Option<String>,
    /// The device that has asked to pair and is waiting for an answer. Left out when no device is waiting. Answer it with server.pairing.confirm or server.pairing.reject.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request: Option<ServerPairingOpenResponsePairingRequest>,
    /// 'off' (no device is paired, no guest is admitted, and no pairing window is open), 'starting' (coming online), or 'on' (paired devices can connect). Treat a value you don't know as 'starting'.
    pub state: String,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct ServerPairingOpenResponsePairingDevicesItem {
    /// True while the device has a connection to the server open. Left out when it has none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub connected: Option<bool>,
    /// Identifies the device, such as nodekey:7a10…. Pass it to server.pairing.remove.
    pub id: String,
    /// What the device called itself when it paired, such as Jack's iPhone. Left out when the device gave none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// When the device paired, as an RFC 3339 timestamp. Left out when the server didn't record it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub paired_at: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct ServerPairingOpenResponsePairingGuestsItem {
    /// When the guest was admitted, as an RFC 3339 timestamp.
    pub admitted_at: String,
    /// The client the guest stands for. It is a client of the server that admitted the guest, not of this one.
    pub client_id: String,
    /// True while the guest has a connection to the server open. Left out when it has none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub connected: Option<bool>,
    /// Identifies the device, such as nodekey:7a10….
    pub id: String,
}

/// The device that has asked to pair and is waiting for an answer. Left out when no device is waiting. Answer it with server.pairing.confirm or server.pairing.reject.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct ServerPairingOpenResponsePairingRequest {
    /// Six digits that the device also shows. Confirm only if the device in hand shows the same code.
    pub code: String,
    /// Identifies the device that asked, such as nodekey:2de6…. Pass it to server.pairing.confirm or server.pairing.reject.
    pub device_id: String,
    /// What the device calls itself, such as Jack's iPhone. The device chose it, so it proves nothing. Left out when the device gave none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// When the device asked, as an RFC 3339 timestamp.
    pub requested_at: String,
}

/// Request of [`Methods::server_pairing_reject`].
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct ServerPairingRejectRequest {
    /// The device_id of the request to reject, from the pairing status.
    pub device_id: String,
}

/// Response of [`Methods::server_pairing_reject`].
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct ServerPairingRejectResponse {
    /// The pairing status after the call.
    pub pairing: ServerPairingRejectResponsePairing,
}

/// The pairing status after the call.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct ServerPairingRejectResponsePairing {
    /// The paired devices, oldest first. Left out when there are none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub devices: Option<Vec<ServerPairingRejectResponsePairingDevicesItem>>,
    /// Why pairing couldn't come online, such as no network. Left out when there is no problem.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    /// The devices that server.pairing.admit let in without pairing, oldest first. Left out when there are none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub guests: Option<Vec<ServerPairingRejectResponsePairingGuestsItem>>,
    /// Until when a new device can ask to pair, as an RFC 3339 timestamp. Left out when no new device can. Allowing a device closes the window early.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub open_until: Option<String>,
    /// The device that has asked to pair and is waiting for an answer. Left out when no device is waiting. Answer it with server.pairing.confirm or server.pairing.reject.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request: Option<ServerPairingRejectResponsePairingRequest>,
    /// 'off' (no device is paired, no guest is admitted, and no pairing window is open), 'starting' (coming online), or 'on' (paired devices can connect). Treat a value you don't know as 'starting'.
    pub state: String,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct ServerPairingRejectResponsePairingDevicesItem {
    /// True while the device has a connection to the server open. Left out when it has none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub connected: Option<bool>,
    /// Identifies the device, such as nodekey:7a10…. Pass it to server.pairing.remove.
    pub id: String,
    /// What the device called itself when it paired, such as Jack's iPhone. Left out when the device gave none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// When the device paired, as an RFC 3339 timestamp. Left out when the server didn't record it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub paired_at: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct ServerPairingRejectResponsePairingGuestsItem {
    /// When the guest was admitted, as an RFC 3339 timestamp.
    pub admitted_at: String,
    /// The client the guest stands for. It is a client of the server that admitted the guest, not of this one.
    pub client_id: String,
    /// True while the guest has a connection to the server open. Left out when it has none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub connected: Option<bool>,
    /// Identifies the device, such as nodekey:7a10….
    pub id: String,
}

/// The device that has asked to pair and is waiting for an answer. Left out when no device is waiting. Answer it with server.pairing.confirm or server.pairing.reject.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct ServerPairingRejectResponsePairingRequest {
    /// Six digits that the device also shows. Confirm only if the device in hand shows the same code.
    pub code: String,
    /// Identifies the device that asked, such as nodekey:2de6…. Pass it to server.pairing.confirm or server.pairing.reject.
    pub device_id: String,
    /// What the device calls itself, such as Jack's iPhone. The device chose it, so it proves nothing. Left out when the device gave none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// When the device asked, as an RFC 3339 timestamp.
    pub requested_at: String,
}

/// Request of [`Methods::server_pairing_remove`].
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct ServerPairingRemoveRequest {
    /// The id of the device to unpair, from the pairing status.
    pub device_id: String,
}

/// Response of [`Methods::server_pairing_remove`].
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct ServerPairingRemoveResponse {
    /// The pairing status after the call.
    pub pairing: ServerPairingRemoveResponsePairing,
}

/// The pairing status after the call.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct ServerPairingRemoveResponsePairing {
    /// The paired devices, oldest first. Left out when there are none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub devices: Option<Vec<ServerPairingRemoveResponsePairingDevicesItem>>,
    /// Why pairing couldn't come online, such as no network. Left out when there is no problem.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    /// The devices that server.pairing.admit let in without pairing, oldest first. Left out when there are none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub guests: Option<Vec<ServerPairingRemoveResponsePairingGuestsItem>>,
    /// Until when a new device can ask to pair, as an RFC 3339 timestamp. Left out when no new device can. Allowing a device closes the window early.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub open_until: Option<String>,
    /// The device that has asked to pair and is waiting for an answer. Left out when no device is waiting. Answer it with server.pairing.confirm or server.pairing.reject.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request: Option<ServerPairingRemoveResponsePairingRequest>,
    /// 'off' (no device is paired, no guest is admitted, and no pairing window is open), 'starting' (coming online), or 'on' (paired devices can connect). Treat a value you don't know as 'starting'.
    pub state: String,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct ServerPairingRemoveResponsePairingDevicesItem {
    /// True while the device has a connection to the server open. Left out when it has none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub connected: Option<bool>,
    /// Identifies the device, such as nodekey:7a10…. Pass it to server.pairing.remove.
    pub id: String,
    /// What the device called itself when it paired, such as Jack's iPhone. Left out when the device gave none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// When the device paired, as an RFC 3339 timestamp. Left out when the server didn't record it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub paired_at: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct ServerPairingRemoveResponsePairingGuestsItem {
    /// When the guest was admitted, as an RFC 3339 timestamp.
    pub admitted_at: String,
    /// The client the guest stands for. It is a client of the server that admitted the guest, not of this one.
    pub client_id: String,
    /// True while the guest has a connection to the server open. Left out when it has none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub connected: Option<bool>,
    /// Identifies the device, such as nodekey:7a10….
    pub id: String,
}

/// The device that has asked to pair and is waiting for an answer. Left out when no device is waiting. Answer it with server.pairing.confirm or server.pairing.reject.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct ServerPairingRemoveResponsePairingRequest {
    /// Six digits that the device also shows. Confirm only if the device in hand shows the same code.
    pub code: String,
    /// Identifies the device that asked, such as nodekey:2de6…. Pass it to server.pairing.confirm or server.pairing.reject.
    pub device_id: String,
    /// What the device calls itself, such as Jack's iPhone. The device chose it, so it proves nothing. Left out when the device gave none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// When the device asked, as an RFC 3339 timestamp.
    pub requested_at: String,
}

/// Request of [`Methods::server_plugin_restart`].
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct ServerPluginRestartRequest {
    /// The plugin's name, as server.status lists it in plugins.
    pub name: String,
}

/// Response of [`Methods::server_status`].
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct ServerStatusResponse {
    /// The oldest revision of the API the server supports. Left out when it is 0.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub api_min_revision: Option<u64>,
    /// The newest revision of the API the server supports. Left out when it is 0.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub api_revision: Option<u64>,
    /// The configuration file the server loaded most recently. Always present, even when there is no file.
    pub config: ServerStatusResponseConfig,
    /// The device policy of the server's machine: who manages it, which remote features it turns off and why, and whether the server must restart to apply it. Left out when there is no policy. A server that leaves it out for that reason lists the device_policy feature in its welcome.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub device_policy: Option<ServerStatusResponseDevicePolicy>,
    /// True if the server stops on its own soon after its last session and last connection close.
    pub exit_empty: bool,
    /// Identifies the machine and account the server runs as. Servers that see the same files report the same value. Left out when the server has no state directory.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub host_id: Option<String>,
    /// A random ID for this run of the server. A new value means a new server process, even if pid is the same.
    pub instance_id: String,
    /// Each endpoint the server accepts connections on, primary first. Servers older than API revision 12 leave it out. Doesn't include built-in Tailscale, which the tailscale member describes. From API revision 57, the list can shrink while the server runs, when the device policy turns off an extra listener.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub listeners: Option<Vec<ServerStatusResponseListenersItem>>,
    /// Each network plugin the server was started with, such as rex-net-foo for --extra-listen foo://studio. Only callers on the server's Unix socket or named pipe receive auth_url. Left out when there are none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub network_plugins: Option<Vec<ServerStatusResponseNetworkPluginsItem>>,
    /// The status of pairing: whether paired devices can reach the server, a device that is asking to pair, and the paired devices. Present only when the server can pair and the caller connected through the server's Unix socket or named pipe, where pairing is managed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pairing: Option<ServerStatusResponsePairing>,
    /// The server's process ID.
    pub pid: i64,
    /// Each block plugin the server runs, in the order the configuration file declares them, then each removed plugin that still has blocks. Left out when there are none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub plugins: Option<Vec<ServerStatusResponsePluginsItem>>,
    /// Identifies this version of plugins. It starts at zero when the server starts and goes up each time plugins changes. If a plugins_changed event carries a higher number, call server.status again. Left out when it is zero.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub plugins_generation: Option<u64>,
    /// How many sessions the server has.
    pub session_count: i64,
    /// When the server started, as an RFC 3339 timestamp.
    pub started_at: String,
    /// The status of built-in Tailscale. Present only when the server can run it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tailscale: Option<ServerStatusResponseTailscale>,
}

/// The configuration file the server loaded most recently. Always present, even when there is no file.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct ServerStatusResponseConfig {
    /// How many times the server has loaded its configuration file since it started, counting from 1. It goes up on every load, even one that fails.
    pub generation: u64,
    /// Identifies the server's part of every client's keymap, as a SHA-256 in lowercase hexadecimal. It covers the configuration file, and the actions and default keys of the server's block types. It matches config.hash in client.keymap.
    pub hash: String,
}

/// The device policy of the server's machine: who manages it, which remote features it turns off and why, and whether the server must restart to apply it. Left out when there is no policy. A server that leaves it out for that reason lists the device_policy feature in its welcome.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct ServerStatusResponseDevicePolicy {
    /// Whether the policy allows listeners that let in anyone who can connect, such as TCP listeners started with --allow-anonymous.
    pub anonymous: ServerStatusResponseDevicePolicyAnonymous,
    /// What the server was asked to serve when it started but didn't, because of the policy, such as a listener or an origin pattern. It doesn't change while the server runs, and what the server turns off later isn't added. Left out when there is nothing.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub disabled: Option<Vec<ServerStatusResponseDevicePolicyDisabledItem>>,
    /// True if the machine has a device policy. False only when the policy was removed after the server started and disabled still lists what it turned off then.
    pub managed: bool,
    /// The organization that manages the machine, such as Example Corp. For display only. Left out when the policy doesn't name one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub managed_by: Option<String>,
    /// The oldest Rex version that may use remote features. An older Rex has all of them turned off. Left out when the policy sets none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub minimum_version: Option<String>,
    /// Whether the policy allows network plugins, such as rex-net-foo for foo:// listeners. Servers older than API revision 57 leave it out. Treat a rule with allowed false and no cause as unknown, not off.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub network_plugins: Option<ServerStatusResponseDevicePolicyNetworkPlugins>,
    /// Whether the policy allows pairing devices with the server.
    pub pairing: ServerStatusResponseDevicePolicyPairing,
    /// Whether the policy allows remote access at all. When it doesn't, tailscale, anonymous, pairing, and network_plugins are off too.
    pub remote_access: ServerStatusResponseDevicePolicyRemoteAccess,
    /// What the server still serves that the policy now turns off, such as a listener or an origin pattern. The server turns these off by itself within about a minute of a policy change, so the only item that stays is the primary listener when the policy is untrusted or needs a newer Rex. A server older than API revision 57 turns them off only when it restarts. Left out when there is nothing.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub restart_required: Option<Vec<ServerStatusResponseDevicePolicyRestartRequiredItem>>,
    /// Each place the server looked for a policy, in the order it read them.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stores: Option<Vec<ServerStatusResponseDevicePolicyStoresItem>>,
    /// Whether the policy allows built-in Tailscale and tailnet listeners.
    pub tailscale: ServerStatusResponseDevicePolicyTailscale,
    /// True if a policy exists that the server can't trust, such as one that other users can write or that isn't valid. Every remote feature is then off. Left out when false.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub untrusted: Option<bool>,
    /// Problems that don't change what the policy allows, such as a key this version of Rex doesn't know. Show them as they are. Left out when there are none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub warnings: Option<Vec<String>>,
    /// Which browser origin patterns the server may allow.
    pub websocket_origins: ServerStatusResponseDevicePolicyWebsocketOrigins,
}

/// Whether the policy allows listeners that let in anyone who can connect, such as TCP listeners started with --allow-anonymous.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct ServerStatusResponseDevicePolicyAnonymous {
    /// True if the user may turn the feature on.
    pub allowed: bool,
    /// Why the feature is off: 'key' (a policy key turns it off), 'untrusted' (a policy can't be trusted), or 'minimum_version' (this Rex is older than the policy allows). Left out when allowed. Show a value you don't know as it is.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cause: Option<String>,
    /// The policy key that turned the feature off, such as allow_pairing or allow_remote_access. Present when cause is 'key'.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    /// A sentence that says why the feature is off, to show to a person. Left out when allowed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    /// Where the policy that turned the feature off is stored, such as a file path. Sent only to callers on the server's Unix socket or named pipe.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub store: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct ServerStatusResponseDevicePolicyDisabledItem {
    /// Why the item is off, as in a rule.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cause: Option<String>,
    /// The policy key that turned the item off. Present when cause is 'key'.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    /// What the item is, such as an endpoint, a flag like --tailscale, or an origin pattern.
    pub name: String,
    /// A sentence that says why the item is off, to show to a person.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    /// The policy key that governs the item, such as allow_anonymous or websocket_origins.
    pub setting: String,
    /// Where the request for the item came from, such as --extra-listen or --websocket-origin-pattern.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    /// Where the policy that turned the item off is stored. Sent only to callers on the server's Unix socket or named pipe.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub store: Option<String>,
}

/// Whether the policy allows network plugins, such as rex-net-foo for foo:// listeners. Servers older than API revision 57 leave it out. Treat a rule with allowed false and no cause as unknown, not off.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct ServerStatusResponseDevicePolicyNetworkPlugins {
    /// True if the user may turn the feature on.
    pub allowed: bool,
    /// Why the feature is off: 'key' (a policy key turns it off), 'untrusted' (a policy can't be trusted), or 'minimum_version' (this Rex is older than the policy allows). Left out when allowed. Show a value you don't know as it is.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cause: Option<String>,
    /// The policy key that turned the feature off, such as allow_pairing or allow_remote_access. Present when cause is 'key'.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    /// A sentence that says why the feature is off, to show to a person. Left out when allowed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    /// Where the policy that turned the feature off is stored, such as a file path. Sent only to callers on the server's Unix socket or named pipe.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub store: Option<String>,
}

/// Whether the policy allows pairing devices with the server.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct ServerStatusResponseDevicePolicyPairing {
    /// True if the user may turn the feature on.
    pub allowed: bool,
    /// Why the feature is off: 'key' (a policy key turns it off), 'untrusted' (a policy can't be trusted), or 'minimum_version' (this Rex is older than the policy allows). Left out when allowed. Show a value you don't know as it is.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cause: Option<String>,
    /// The policy key that turned the feature off, such as allow_pairing or allow_remote_access. Present when cause is 'key'.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    /// A sentence that says why the feature is off, to show to a person. Left out when allowed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    /// Where the policy that turned the feature off is stored, such as a file path. Sent only to callers on the server's Unix socket or named pipe.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub store: Option<String>,
}

/// Whether the policy allows remote access at all. When it doesn't, tailscale, anonymous, pairing, and network_plugins are off too.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct ServerStatusResponseDevicePolicyRemoteAccess {
    /// True if the user may turn the feature on.
    pub allowed: bool,
    /// Why the feature is off: 'key' (a policy key turns it off), 'untrusted' (a policy can't be trusted), or 'minimum_version' (this Rex is older than the policy allows). Left out when allowed. Show a value you don't know as it is.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cause: Option<String>,
    /// The policy key that turned the feature off, such as allow_pairing or allow_remote_access. Present when cause is 'key'.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    /// A sentence that says why the feature is off, to show to a person. Left out when allowed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    /// Where the policy that turned the feature off is stored, such as a file path. Sent only to callers on the server's Unix socket or named pipe.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub store: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct ServerStatusResponseDevicePolicyRestartRequiredItem {
    /// Why the item is off, as in a rule.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cause: Option<String>,
    /// The policy key that turned the item off. Present when cause is 'key'.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    /// What the item is, such as an endpoint, a flag like --tailscale, or an origin pattern.
    pub name: String,
    /// A sentence that says why the item is off, to show to a person.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    /// The policy key that governs the item, such as allow_anonymous or websocket_origins.
    pub setting: String,
    /// Where the request for the item came from, such as --extra-listen or --websocket-origin-pattern.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    /// Where the policy that turned the item off is stored. Sent only to callers on the server's Unix socket or named pipe.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub store: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct ServerStatusResponseDevicePolicyStoresItem {
    /// What is wrong with an untrusted store and how to fix it. Sent only to callers on the server's Unix socket or named pipe.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    /// The kind of store: 'file', 'profile' (a macOS configuration profile), or 'registry' (the Windows registry). Show a value you don't know as it is.
    pub kind: String,
    /// Where the store is, such as a file path. Sent only to callers on the server's Unix socket or named pipe.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub location: Option<String>,
    /// Whom a configuration profile applies to: 'system' (the whole Mac) or 'user' (the account the server runs as). Left out when the store has no scope or the server can't tell.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scope: Option<String>,
    /// What the store holds: 'absent' (no policy), 'valid', or 'untrusted'. Treat a value you don't know as 'untrusted'.
    pub state: String,
}

/// Whether the policy allows built-in Tailscale and tailnet listeners.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct ServerStatusResponseDevicePolicyTailscale {
    /// True if the user may turn the feature on.
    pub allowed: bool,
    /// Why the feature is off: 'key' (a policy key turns it off), 'untrusted' (a policy can't be trusted), or 'minimum_version' (this Rex is older than the policy allows). Left out when allowed. Show a value you don't know as it is.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cause: Option<String>,
    /// The policy key that turned the feature off, such as allow_pairing or allow_remote_access. Present when cause is 'key'.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    /// A sentence that says why the feature is off, to show to a person. Left out when allowed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    /// Where the policy that turned the feature off is stored, such as a file path. Sent only to callers on the server's Unix socket or named pipe.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub store: Option<String>,
}

/// Which browser origin patterns the server may allow.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct ServerStatusResponseDevicePolicyWebsocketOrigins {
    /// True if the policy allows every browser origin pattern.
    pub any: bool,
    /// Why origins are limited, as in a rule. Left out when any is true.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cause: Option<String>,
    /// The only origin patterns the server may allow. Present, possibly empty, when any is false. An empty list allows none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub patterns: Option<Vec<String>>,
    /// A sentence that says why origins are limited. Left out when any is true.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    /// Where the policy that limits origins is stored. Sent only to callers on the server's Unix socket or named pipe.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub store: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct ServerStatusResponseListenersItem {
    /// The addresses the listener is bound to, such as a socket path or 127.0.0.1:54321. They show the port that an endpoint like 127.0.0.1:0 got. Left out when the server can't tell.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub addresses: Option<Vec<String>>,
    /// Which callers the listener lets in: 'peer_credentials', 'anonymous', 'tailscale_owner', 'tailscale_identified', or 'login_server'. Left out when the server can't tell. Show a value you don't know as it is.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub admission: Option<String>,
    /// The endpoint the listener was configured with, such as unix:///run/rex.sock, 127.0.0.1:7297, or tailnet://:7297.
    pub endpoint: String,
    /// True for the server's primary endpoint, where commands such as rex server status and rex server stop look for the server. Left out for the other listeners.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub primary: Option<bool>,
    /// How the listener identifies its callers: 'unix', 'named_pipe', 'tcp', or 'tailscale'. Show a value you don't know as it is.
    pub transport: String,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct ServerStatusResponseNetworkPluginsItem {
    /// Where callers on the network reach this machine, such as its name on the network. Present while running, if the plugin reported it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub address: Option<String>,
    /// The plugin's addresses as the user typed them, such as foo://studio.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub addresses: Option<Vec<String>>,
    /// The link to open to sign in, while state is needs_login. Sent only to callers on the server's Unix socket or named pipe. The network_plugins_changed event never includes it, so call server.status for it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub auth_url: Option<String>,
    /// A message for a person. While failed or disabled, why the plugin can't run. In other states, a problem that doesn't stop the plugin, such as a rejected sign-in or an address on the network that the server can't listen on.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    /// The network's name, which is also the scheme of its addresses, such as foo for foo://studio.
    pub network: String,
    /// 'starting', 'needs_login' (a person must sign in), 'needs_approval' (an administrator of the network must approve this machine), 'running', 'failed' (see error), or 'disabled' (the device policy turned it off, see error). Treat a value you don't know as 'starting'.
    pub state: String,
}

/// The status of pairing: whether paired devices can reach the server, a device that is asking to pair, and the paired devices. Present only when the server can pair and the caller connected through the server's Unix socket or named pipe, where pairing is managed.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct ServerStatusResponsePairing {
    /// The paired devices, oldest first. Left out when there are none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub devices: Option<Vec<ServerStatusResponsePairingDevicesItem>>,
    /// Why pairing couldn't come online, such as no network. Left out when there is no problem.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    /// The devices that server.pairing.admit let in without pairing, oldest first. Left out when there are none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub guests: Option<Vec<ServerStatusResponsePairingGuestsItem>>,
    /// Until when a new device can ask to pair, as an RFC 3339 timestamp. Left out when no new device can. Allowing a device closes the window early.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub open_until: Option<String>,
    /// The device that has asked to pair and is waiting for an answer. Left out when no device is waiting. Answer it with server.pairing.confirm or server.pairing.reject.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request: Option<ServerStatusResponsePairingRequest>,
    /// 'off' (no device is paired, no guest is admitted, and no pairing window is open), 'starting' (coming online), or 'on' (paired devices can connect). Treat a value you don't know as 'starting'.
    pub state: String,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct ServerStatusResponsePairingDevicesItem {
    /// True while the device has a connection to the server open. Left out when it has none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub connected: Option<bool>,
    /// Identifies the device, such as nodekey:7a10…. Pass it to server.pairing.remove.
    pub id: String,
    /// What the device called itself when it paired, such as Jack's iPhone. Left out when the device gave none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// When the device paired, as an RFC 3339 timestamp. Left out when the server didn't record it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub paired_at: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct ServerStatusResponsePairingGuestsItem {
    /// When the guest was admitted, as an RFC 3339 timestamp.
    pub admitted_at: String,
    /// The client the guest stands for. It is a client of the server that admitted the guest, not of this one.
    pub client_id: String,
    /// True while the guest has a connection to the server open. Left out when it has none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub connected: Option<bool>,
    /// Identifies the device, such as nodekey:7a10….
    pub id: String,
}

/// The device that has asked to pair and is waiting for an answer. Left out when no device is waiting. Answer it with server.pairing.confirm or server.pairing.reject.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct ServerStatusResponsePairingRequest {
    /// Six digits that the device also shows. Confirm only if the device in hand shows the same code.
    pub code: String,
    /// Identifies the device that asked, such as nodekey:2de6…. Pass it to server.pairing.confirm or server.pairing.reject.
    pub device_id: String,
    /// What the device calls itself, such as Jack's iPhone. The device chose it, so it proves nothing. Left out when the device gave none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// When the device asked, as an RFC 3339 timestamp.
    pub requested_at: String,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct ServerStatusResponsePluginsItem {
    /// Why the plugin can't run blocks right now, in the same words as its creators' and blocks' availability, such as plugin_crashed with the time of the next start. Left out while the plugin runs.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub availability: Option<ServerStatusResponsePluginsItemAvailability>,
    /// The names of the plugin's block creators that sessions can use, sorted. Left out when there are none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub creators: Option<Vec<String>>,
    /// The most recent problem with the plugin, such as a crash. Kept after the plugin runs again. Left out if nothing has gone wrong.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_error: Option<ServerStatusResponsePluginsItemLastError>,
    /// The plugin's name, as rex.plugin declares it in the configuration file.
    pub name: String,
    /// The process ID of the plugin's program. Left out while no process runs.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pid: Option<i64>,
    /// How many times the server started the plugin again after its first start, for any reason. Left out when zero.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub restarts: Option<i64>,
    /// True if the plugin's program changed on disk since the plugin started. The new version runs after the next restart. Left out when false.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub update_pending: Option<bool>,
    /// The version the plugin reported when it last started. The text comes from the plugin. One line of at most 256 bytes. Left out until the plugin has started once.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
}

/// Why the plugin can't run blocks right now, in the same words as its creators' and blocks' availability, such as plugin_crashed with the time of the next start. Left out while the plugin runs.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct ServerStatusResponsePluginsItemAvailability {
    /// The reason as a short sentence for people, such as 'the plugin crashed'. Show it as it is. It may be left out.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
    /// A short stable word that says why, such as plugin_crashed. More reasons may come later. Show a reason you don't know as it is, or show message.
    pub reason: String,
    /// When the server will next try to bring the block back by itself, as an RFC 3339 timestamp. Left out when no time is set.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retry_at: Option<String>,
    /// What the block is doing: 'starting' (calls wait for it to start) or 'unavailable' (calls fail with block_unavailable). Treat a value you don't know as 'unavailable'.
    pub state: String,
}

/// The most recent problem with the plugin, such as a crash. Kept after the plugin runs again. Left out if nothing has gone wrong.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct ServerStatusResponsePluginsItemLastError {
    /// When the problem happened, as an RFC 3339 timestamp.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub at: Option<String>,
    /// The problem, in a sentence the server writes, such as 'the plugin crashed (exit status 1)'. Never contains text from the plugin.
    pub message: String,
    /// The plugin's own explanation, such as why it rejected its settings. The text comes from the plugin. One line of at most 256 bytes. Left out when the plugin gave none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub plugin_message: Option<String>,
}

/// The status of built-in Tailscale. Present only when the server can run it.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct ServerStatusResponseTailscale {
    /// The Tailscale account that signed the device in. Left out until Tailscale reports it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account: Option<ServerStatusResponseTailscaleAccount>,
    /// True if anyone your tailnet's access rules allow may connect. False lets in only the Tailscale user who signed the device in.
    pub allow_tailnet_members: bool,
    /// The link to open to sign the device in to Tailscale. Present while state is needs_login, once Tailscale has made the link.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub auth_url: Option<String>,
    /// The control server the device uses, such as a Headscale server. Left out for Tailscale's own, while built-in Tailscale is off, and by older servers.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub control_url: Option<String>,
    /// The device's MagicDNS name, such as rex.tail1234.ts.net. Left out until known.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dns_name: Option<String>,
    /// A message for a person. While disabled: why Tailscale is off when nobody turned it off, such as a security tool that blocked it. The next enable clears it. While starting: what the start is waiting for, such as someone to approve the program that runs Tailscale. It clears by itself.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    /// The state of the device's HTTPS listener. Left out while built-in Tailscale is off, and by older servers.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub https: Option<ServerStatusResponseTailscaleHttps>,
    /// True if commands and apps on the server's machine may connect to tailnet devices through the device. Left out when that's off, while built-in Tailscale is off, and by older servers.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub outbound: Option<bool>,
    /// 'disabled' (off), 'starting', 'needs_login' (see auth_url), 'needs_machine_approval' (a tailnet admin must approve the device), or 'running' (on the tailnet). Treat a value you don't know as 'starting'.
    pub state: String,
    /// The Tailscale tags the device has, such as tag:rex. A tagged device has no owner. Left out when it has none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tags: Option<Vec<String>>,
    /// The tailnet's display name, or its domain if it has none. Left out until known.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tailnet_name: Option<String>,
}

/// The Tailscale account that signed the device in. Left out until Tailscale reports it.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct ServerStatusResponseTailscaleAccount {
    /// The Tailscale login name, usually an email address. For display only, because it can change.
    pub login_name: String,
}

/// The state of the device's HTTPS listener. Left out while built-in Tailscale is off, and by older servers.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct ServerStatusResponseTailscaleHttps {
    /// 'pending' until the HTTPS listener is ready, then 'available'. The server is reachable over the tailnet only when available. Treat a value you don't know as 'pending'.
    pub state: String,
    /// The server's address on the tailnet, such as https://rex.tail1234.ts.net. Present once HTTPS is available and the device's name is known.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
}

/// Request of [`Methods::server_stop`].
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct ServerStopRequest {
    /// Stop only if the server has no sessions and no other client is connected. A server that is in use refuses with conflict and keeps running.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub if_idle: Option<bool>,
}

/// Response of [`Methods::server_tailscale_disable`].
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct ServerTailscaleDisableResponse {
    /// The status of built-in Tailscale after the call.
    pub tailscale: ServerTailscaleDisableResponseTailscale,
}

/// The status of built-in Tailscale after the call.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct ServerTailscaleDisableResponseTailscale {
    /// The Tailscale account that signed the device in. Left out until Tailscale reports it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account: Option<ServerTailscaleDisableResponseTailscaleAccount>,
    /// True if anyone your tailnet's access rules allow may connect. False lets in only the Tailscale user who signed the device in.
    pub allow_tailnet_members: bool,
    /// The link to open to sign the device in to Tailscale. Present while state is needs_login, once Tailscale has made the link.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub auth_url: Option<String>,
    /// The control server the device uses, such as a Headscale server. Left out for Tailscale's own, while built-in Tailscale is off, and by older servers.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub control_url: Option<String>,
    /// The device's MagicDNS name, such as rex.tail1234.ts.net. Left out until known.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dns_name: Option<String>,
    /// A message for a person. While disabled: why Tailscale is off when nobody turned it off, such as a security tool that blocked it. The next enable clears it. While starting: what the start is waiting for, such as someone to approve the program that runs Tailscale. It clears by itself.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    /// The state of the device's HTTPS listener. Left out while built-in Tailscale is off, and by older servers.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub https: Option<ServerTailscaleDisableResponseTailscaleHttps>,
    /// True if commands and apps on the server's machine may connect to tailnet devices through the device. Left out when that's off, while built-in Tailscale is off, and by older servers.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub outbound: Option<bool>,
    /// 'disabled' (off), 'starting', 'needs_login' (see auth_url), 'needs_machine_approval' (a tailnet admin must approve the device), or 'running' (on the tailnet). Treat a value you don't know as 'starting'.
    pub state: String,
    /// The Tailscale tags the device has, such as tag:rex. A tagged device has no owner. Left out when it has none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tags: Option<Vec<String>>,
    /// The tailnet's display name, or its domain if it has none. Left out until known.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tailnet_name: Option<String>,
}

/// The Tailscale account that signed the device in. Left out until Tailscale reports it.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct ServerTailscaleDisableResponseTailscaleAccount {
    /// The Tailscale login name, usually an email address. For display only, because it can change.
    pub login_name: String,
}

/// The state of the device's HTTPS listener. Left out while built-in Tailscale is off, and by older servers.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct ServerTailscaleDisableResponseTailscaleHttps {
    /// 'pending' until the HTTPS listener is ready, then 'available'. The server is reachable over the tailnet only when available. Treat a value you don't know as 'pending'.
    pub state: String,
    /// The server's address on the tailnet, such as https://rex.tail1234.ts.net. Present once HTTPS is available and the device's name is known.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
}

/// Request of [`Methods::server_tailscale_enable`].
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct ServerTailscaleEnableRequest {
    /// Tailscale tags, such as tag:rex, for the device to sign in with. Used only when this call starts the device. Needs allow_tailnet_members set to true.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub advertise_tags: Option<Vec<String>>,
    /// True lets in anyone your tailnet's access rules allow. False lets in only the Tailscale user who signed the device in. Applies on every call, even when the device is already on.
    pub allow_tailnet_members: bool,
    /// A Tailscale auth key that signs the device in without a browser. Used only when this call starts the device. Never logged or saved.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub auth_key: Option<String>,
    /// The control server to sign in with if this call starts the device, such as https://headscale.example.com. If left out, the server uses its configured control server, or Tailscale's own.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub control_url: Option<String>,
    /// The device name to use if this call starts the device, such as studio. If left out, the server uses its configured name, or rex.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hostname: Option<String>,
    /// True lets commands and apps on the server's machine connect to tailnet devices through the device, so the machine needs no Tailscale app. Off unless asked for. Applies on every call, even when the device is already on.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub outbound: Option<bool>,
}

/// Response of [`Methods::server_tailscale_enable`].
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct ServerTailscaleEnableResponse {
    /// The status of built-in Tailscale after the call.
    pub tailscale: ServerTailscaleEnableResponseTailscale,
}

/// The status of built-in Tailscale after the call.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct ServerTailscaleEnableResponseTailscale {
    /// The Tailscale account that signed the device in. Left out until Tailscale reports it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account: Option<ServerTailscaleEnableResponseTailscaleAccount>,
    /// True if anyone your tailnet's access rules allow may connect. False lets in only the Tailscale user who signed the device in.
    pub allow_tailnet_members: bool,
    /// The link to open to sign the device in to Tailscale. Present while state is needs_login, once Tailscale has made the link.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub auth_url: Option<String>,
    /// The control server the device uses, such as a Headscale server. Left out for Tailscale's own, while built-in Tailscale is off, and by older servers.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub control_url: Option<String>,
    /// The device's MagicDNS name, such as rex.tail1234.ts.net. Left out until known.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dns_name: Option<String>,
    /// A message for a person. While disabled: why Tailscale is off when nobody turned it off, such as a security tool that blocked it. The next enable clears it. While starting: what the start is waiting for, such as someone to approve the program that runs Tailscale. It clears by itself.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    /// The state of the device's HTTPS listener. Left out while built-in Tailscale is off, and by older servers.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub https: Option<ServerTailscaleEnableResponseTailscaleHttps>,
    /// True if commands and apps on the server's machine may connect to tailnet devices through the device. Left out when that's off, while built-in Tailscale is off, and by older servers.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub outbound: Option<bool>,
    /// 'disabled' (off), 'starting', 'needs_login' (see auth_url), 'needs_machine_approval' (a tailnet admin must approve the device), or 'running' (on the tailnet). Treat a value you don't know as 'starting'.
    pub state: String,
    /// The Tailscale tags the device has, such as tag:rex. A tagged device has no owner. Left out when it has none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tags: Option<Vec<String>>,
    /// The tailnet's display name, or its domain if it has none. Left out until known.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tailnet_name: Option<String>,
}

/// The Tailscale account that signed the device in. Left out until Tailscale reports it.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct ServerTailscaleEnableResponseTailscaleAccount {
    /// The Tailscale login name, usually an email address. For display only, because it can change.
    pub login_name: String,
}

/// The state of the device's HTTPS listener. Left out while built-in Tailscale is off, and by older servers.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct ServerTailscaleEnableResponseTailscaleHttps {
    /// 'pending' until the HTTPS listener is ready, then 'available'. The server is reachable over the tailnet only when available. Treat a value you don't know as 'pending'.
    pub state: String,
    /// The server's address on the tailnet, such as https://rex.tail1234.ts.net. Present once HTTPS is available and the device's name is known.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
}

/// Response of [`Methods::server_tailscale_login`].
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct ServerTailscaleLoginResponse {
    /// The status of built-in Tailscale after the call. auth_url holds the sign-in link if it is ready.
    pub tailscale: ServerTailscaleLoginResponseTailscale,
}

/// The status of built-in Tailscale after the call. auth_url holds the sign-in link if it is ready.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct ServerTailscaleLoginResponseTailscale {
    /// The Tailscale account that signed the device in. Left out until Tailscale reports it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account: Option<ServerTailscaleLoginResponseTailscaleAccount>,
    /// True if anyone your tailnet's access rules allow may connect. False lets in only the Tailscale user who signed the device in.
    pub allow_tailnet_members: bool,
    /// The link to open to sign the device in to Tailscale. Present while state is needs_login, once Tailscale has made the link.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub auth_url: Option<String>,
    /// The control server the device uses, such as a Headscale server. Left out for Tailscale's own, while built-in Tailscale is off, and by older servers.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub control_url: Option<String>,
    /// The device's MagicDNS name, such as rex.tail1234.ts.net. Left out until known.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dns_name: Option<String>,
    /// A message for a person. While disabled: why Tailscale is off when nobody turned it off, such as a security tool that blocked it. The next enable clears it. While starting: what the start is waiting for, such as someone to approve the program that runs Tailscale. It clears by itself.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    /// The state of the device's HTTPS listener. Left out while built-in Tailscale is off, and by older servers.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub https: Option<ServerTailscaleLoginResponseTailscaleHttps>,
    /// True if commands and apps on the server's machine may connect to tailnet devices through the device. Left out when that's off, while built-in Tailscale is off, and by older servers.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub outbound: Option<bool>,
    /// 'disabled' (off), 'starting', 'needs_login' (see auth_url), 'needs_machine_approval' (a tailnet admin must approve the device), or 'running' (on the tailnet). Treat a value you don't know as 'starting'.
    pub state: String,
    /// The Tailscale tags the device has, such as tag:rex. A tagged device has no owner. Left out when it has none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tags: Option<Vec<String>>,
    /// The tailnet's display name, or its domain if it has none. Left out until known.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tailnet_name: Option<String>,
}

/// The Tailscale account that signed the device in. Left out until Tailscale reports it.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct ServerTailscaleLoginResponseTailscaleAccount {
    /// The Tailscale login name, usually an email address. For display only, because it can change.
    pub login_name: String,
}

/// The state of the device's HTTPS listener. Left out while built-in Tailscale is off, and by older servers.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct ServerTailscaleLoginResponseTailscaleHttps {
    /// 'pending' until the HTTPS listener is ready, then 'available'. The server is reachable over the tailnet only when available. Treat a value you don't know as 'pending'.
    pub state: String,
    /// The server's address on the tailnet, such as https://rex.tail1234.ts.net. Present once HTTPS is available and the device's name is known.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
}

/// Response of [`Methods::server_tailscale_logout`].
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct ServerTailscaleLogoutResponse {
    /// The status of built-in Tailscale after the call.
    pub tailscale: ServerTailscaleLogoutResponseTailscale,
}

/// The status of built-in Tailscale after the call.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct ServerTailscaleLogoutResponseTailscale {
    /// The Tailscale account that signed the device in. Left out until Tailscale reports it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account: Option<ServerTailscaleLogoutResponseTailscaleAccount>,
    /// True if anyone your tailnet's access rules allow may connect. False lets in only the Tailscale user who signed the device in.
    pub allow_tailnet_members: bool,
    /// The link to open to sign the device in to Tailscale. Present while state is needs_login, once Tailscale has made the link.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub auth_url: Option<String>,
    /// The control server the device uses, such as a Headscale server. Left out for Tailscale's own, while built-in Tailscale is off, and by older servers.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub control_url: Option<String>,
    /// The device's MagicDNS name, such as rex.tail1234.ts.net. Left out until known.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dns_name: Option<String>,
    /// A message for a person. While disabled: why Tailscale is off when nobody turned it off, such as a security tool that blocked it. The next enable clears it. While starting: what the start is waiting for, such as someone to approve the program that runs Tailscale. It clears by itself.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    /// The state of the device's HTTPS listener. Left out while built-in Tailscale is off, and by older servers.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub https: Option<ServerTailscaleLogoutResponseTailscaleHttps>,
    /// True if commands and apps on the server's machine may connect to tailnet devices through the device. Left out when that's off, while built-in Tailscale is off, and by older servers.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub outbound: Option<bool>,
    /// 'disabled' (off), 'starting', 'needs_login' (see auth_url), 'needs_machine_approval' (a tailnet admin must approve the device), or 'running' (on the tailnet). Treat a value you don't know as 'starting'.
    pub state: String,
    /// The Tailscale tags the device has, such as tag:rex. A tagged device has no owner. Left out when it has none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tags: Option<Vec<String>>,
    /// The tailnet's display name, or its domain if it has none. Left out until known.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tailnet_name: Option<String>,
}

/// The Tailscale account that signed the device in. Left out until Tailscale reports it.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct ServerTailscaleLogoutResponseTailscaleAccount {
    /// The Tailscale login name, usually an email address. For display only, because it can change.
    pub login_name: String,
}

/// The state of the device's HTTPS listener. Left out while built-in Tailscale is off, and by older servers.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct ServerTailscaleLogoutResponseTailscaleHttps {
    /// 'pending' until the HTTPS listener is ready, then 'available'. The server is reachable over the tailnet only when available. Treat a value you don't know as 'pending'.
    pub state: String,
    /// The server's address on the tailnet, such as https://rex.tail1234.ts.net. Present once HTTPS is available and the device's name is known.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
}

/// Request of [`Methods::server_tailscale_rename`].
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct ServerTailscaleRenameRequest {
    /// The new device name, such as studio: 1 to 63 ASCII letters, digits, and hyphens, not starting or ending with a hyphen.
    pub hostname: String,
}

/// Response of [`Methods::server_tailscale_rename`].
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct ServerTailscaleRenameResponse {
    /// The status of built-in Tailscale after the call. dns_name may still show the old name.
    pub tailscale: ServerTailscaleRenameResponseTailscale,
}

/// The status of built-in Tailscale after the call. dns_name may still show the old name.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct ServerTailscaleRenameResponseTailscale {
    /// The Tailscale account that signed the device in. Left out until Tailscale reports it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account: Option<ServerTailscaleRenameResponseTailscaleAccount>,
    /// True if anyone your tailnet's access rules allow may connect. False lets in only the Tailscale user who signed the device in.
    pub allow_tailnet_members: bool,
    /// The link to open to sign the device in to Tailscale. Present while state is needs_login, once Tailscale has made the link.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub auth_url: Option<String>,
    /// The control server the device uses, such as a Headscale server. Left out for Tailscale's own, while built-in Tailscale is off, and by older servers.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub control_url: Option<String>,
    /// The device's MagicDNS name, such as rex.tail1234.ts.net. Left out until known.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dns_name: Option<String>,
    /// A message for a person. While disabled: why Tailscale is off when nobody turned it off, such as a security tool that blocked it. The next enable clears it. While starting: what the start is waiting for, such as someone to approve the program that runs Tailscale. It clears by itself.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    /// The state of the device's HTTPS listener. Left out while built-in Tailscale is off, and by older servers.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub https: Option<ServerTailscaleRenameResponseTailscaleHttps>,
    /// True if commands and apps on the server's machine may connect to tailnet devices through the device. Left out when that's off, while built-in Tailscale is off, and by older servers.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub outbound: Option<bool>,
    /// 'disabled' (off), 'starting', 'needs_login' (see auth_url), 'needs_machine_approval' (a tailnet admin must approve the device), or 'running' (on the tailnet). Treat a value you don't know as 'starting'.
    pub state: String,
    /// The Tailscale tags the device has, such as tag:rex. A tagged device has no owner. Left out when it has none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tags: Option<Vec<String>>,
    /// The tailnet's display name, or its domain if it has none. Left out until known.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tailnet_name: Option<String>,
}

/// The Tailscale account that signed the device in. Left out until Tailscale reports it.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct ServerTailscaleRenameResponseTailscaleAccount {
    /// The Tailscale login name, usually an email address. For display only, because it can change.
    pub login_name: String,
}

/// The state of the device's HTTPS listener. Left out while built-in Tailscale is off, and by older servers.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct ServerTailscaleRenameResponseTailscaleHttps {
    /// 'pending' until the HTTPS listener is ready, then 'available'. The server is reachable over the tailnet only when available. Treat a value you don't know as 'pending'.
    pub state: String,
    /// The server's address on the tailnet, such as https://rex.tail1234.ts.net. Present once HTTPS is available and the device's name is known.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
}

/// Response of [`Methods::server_version`].
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct ServerVersionResponse {
    /// The oldest revision of the API the server supports. Left out when it is 0.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub api_min_revision: Option<u64>,
    /// The newest revision of the API the server supports. Left out when it is 0.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub api_revision: Option<u64>,
    /// When the server was built, as an RFC 3339 timestamp. Most builds record the time of their Git commit. Left out when unknown.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub built_at: Option<String>,
    /// The Git commit the server was built from. Left out when unknown.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub commit: Option<String>,
    /// True if the server was built from source with uncommitted changes.
    pub dirty: bool,
    /// The operating system and CPU the server was built for, such as darwin_arm64 or linux_amd64.
    pub platform: String,
    /// The version of Rex the server runs, as rex version prints it, such as 1.2.0-snapshot.214.
    pub rex_version: String,
}

/// Response of [`Methods::server_whoami`].
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct ServerWhoamiResponse {
    /// The operating system account the server runs as. It can differ from your own name. Left out when unknown.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account: Option<String>,
    /// How the server identified you when your connection opened.
    pub principal: ServerWhoamiResponsePrincipal,
}

/// How the server identified you when your connection opened.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct ServerWhoamiResponsePrincipal {
    /// A readable name for the client, such as uid 501 or alice@example.com. It can be out of date or shared, so compare uid, sid, or user_id instead.
    pub display: String,
    /// The client's Unix group ID. Only for kind peer.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gid: Option<i64>,
    /// How the server identified the client: 'peer' (Unix socket credentials), 'windows_peer' (named pipe credentials), 'tailscale' (a Tailscale login), 'paired_device' (a paired device), or 'anonymous' (not identified). Show a kind you don't know by its name.
    pub kind: String,
    /// The client's Tailscale login name, usually an email address. For display only.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub login_name: Option<String>,
    /// The name of the client's Tailscale device. Only for kind tailscale.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub node: Option<String>,
    /// The route the client took to this server, for troubleshooting. Entries include 'tailscale' (built-in Tailscale), 'tailnet' and 'tailnet-serve' (the machine's own Tailscale), and 'login-server' (passed on by a login server).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path: Option<Vec<String>>,
    /// The client's process ID when it connected, for kind peer or windows_peer, if known. Process IDs are reused, so use it only for debugging.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pid: Option<i64>,
    /// The client's network address. Left out when there is none, such as on a Unix socket.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remote_addr: Option<String>,
    /// The client's Windows security identifier, which survives account renames. Only for kind windows_peer.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sid: Option<String>,
    /// The Tailscale tags of the client's device. Any tag means the client is a machine, such as a CI runner, not a person.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tags: Option<Vec<String>>,
    /// How the client first reached Rex: 'unix', 'named_pipe', 'tcp', 'tailscale', or 'pairing'. A login server passes it on unchanged. Show a transport you don't know by its name.
    pub transport: String,
    /// The client's Unix user ID. Only for kind peer.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub uid: Option<i64>,
    /// The Tailscale user ID that owns the client's device. Only for kind tailscale. Check tags before treating it as a person.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_id: Option<String>,
}

/// Request of [`Methods::session_attach`].
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct SessionAttachRequest {
    /// The session to attach to.
    pub session_id: String,
}

/// Response of [`Methods::session_attach`].
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct SessionAttachResponse {
    /// This connection's client ID. It's the same for every session the connection attaches to.
    pub client_id: String,
    /// The session's view, read after the connection started receiving its events. Apply it first, then the events whose seq is higher than the response's.
    pub view: SessionAttachResponseView,
}

/// The session's view, read after the connection started receiving its events. Apply it first, then the events whose seq is higher than the response's.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct SessionAttachResponseView {
    /// The window the session shows. Left out when the session has no windows.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub active_window_id: Option<String>,
    /// The session's label.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// The view's revision. A larger revision is a newer view of the session, even across a server restart. It goes up by one with each change, and jumps ahead when a restarted server restores the session.
    pub revision: u64,
    /// The session's ID.
    pub session_id: Option<String>,
    /// The session's windows, in order. Rex.app shows them as tabs in this order.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub windows: Option<Vec<SessionAttachResponseViewWindowsItem>>,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct SessionAttachResponseViewWindowsItem {
    /// The window's focused block, which receives typing while the window is active. Left out if the window has none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub focused_block_id: Option<String>,
    /// The window's label.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// The window's layers, from back to front. The first is the tiled layer, which holds the window's layout and fills the window.
    pub layers: Option<Vec<SessionAttachResponseViewWindowsItemLayersItem>>,
    /// The block of the tiled layer zoomed to fill the window, if any. Focus can be on it or in a floating layer. Draw it over the whole window, behind the floating layers. Layouts keep their normal sizes.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tiled_zoomed_block_id: Option<String>,
    /// The window's ID.
    pub window_id: Option<String>,
    /// The focused block, if it is zoomed to fill the window. If it equals tiled_zoomed_block_id, draw it as that field says. Otherwise it is in a floating layer, so draw it over the whole window, in front of every layer. Layouts keep their normal sizes.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub zoomed_block_id: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct SessionAttachResponseViewWindowsItemLayersItem {
    /// The blocks in the layer, in layout order. The layout field says where each one sits.
    pub blocks: Option<Vec<SessionAttachResponseViewWindowsItemLayersItemBlocksItem>>,
    /// Where the layer sits, as [x, y, w, h] fractions of the window's width and height.
    pub bounds: Vec<f64>,
    /// How the layer is placed: 'tiled' for the layer that fills the window, or 'floating' for a floating layer. Draw a kind you don't know as 'floating'.
    pub kind: String,
    /// The layer's ID.
    pub layer_id: Option<String>,
    /// How the layer divides its space between blocks, as a tree of splits. Null when the layer is empty.
    pub layout: Option<SessionAttachResponseViewWindowsItemLayersItemLayout>,
    /// How the layer is presented: 'minimized' means don't draw it, though its blocks keep running, and only a floating layer can be minimized. Left out for a normal layer. Draw a state you don't know as normal.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub state: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct SessionAttachResponseViewWindowsItemLayersItemBlocksItem {
    /// Why the block can't take calls or input right now, with a reason and a retry time. Left out when the block is available. Show the block in its place either way.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub availability: Option<SessionAttachResponseViewWindowsItemLayersItemBlocksItemAvailability>,
    /// The block's ID.
    pub block_id: Option<String>,
    /// The creator that made the block, such as com.superlogical.terminal.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub creator_name: Option<String>,
    /// True if items can be dragged out of the block. Call its drag method at the cell where a drag starts. Left out when they can't, and by older servers. Read it again after block_availability_changed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub drag: Option<bool>,
    /// What the block accepts when items are dropped on it with its drop method. An entry without a slash is a kind of item, such as file or directory. An entry with a slash is a media type, such as text/plain. Skip entries you don't recognize. Left out when the block accepts no drops, and by older servers. Read it again after block_availability_changed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub drop: Option<Vec<String>>,
    /// The flavor the block was made from, such as com.superlogical.terminal.shell.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub flavor: Option<String>,
    /// The host the block runs on, as the ID of a record from hosts.list, such as host:<uuid>. It is the host the block was created with. Left out when the block runs on this server.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub host: Option<String>,
    /// Identifies the machine and account the block runs as. If it equals your local server's host_id, the block sees the same files you do. Otherwise treat the block as remote.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub host_id: Option<String>,
    /// The block's label.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// The client that owns the block. Left out when the block has no owner.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub owner: Option<String>,
    /// The kinds of user interface the block presents, in the order it prefers them. 'terminal' means the block serves the terminal data stream and the methods and events a terminal renderer uses, so draw it as a terminal. More kinds may come later: skip a kind you don't know and use the first one you do. Left out when the block presents none. A server that predates this member never sends it. With such a server, decide by creator_name as before. A block may list different kinds after block_availability_changed says it is available again, so read it again then.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ui: Option<Vec<String>>,
}

/// Why the block can't take calls or input right now, with a reason and a retry time. Left out when the block is available. Show the block in its place either way.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct SessionAttachResponseViewWindowsItemLayersItemBlocksItemAvailability {
    /// The reason as a short sentence for people, such as 'the plugin crashed'. Show it as it is. It may be left out.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
    /// A short stable word that says why, such as plugin_crashed. More reasons may come later. Show a reason you don't know as it is, or show message.
    pub reason: String,
    /// When the server will next try to bring the block back by itself, as an RFC 3339 timestamp. Left out when no time is set.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retry_at: Option<String>,
    /// What the block is doing: 'starting' (calls wait for it to start) or 'unavailable' (calls fail with block_unavailable). Treat a value you don't know as 'unavailable'.
    pub state: String,
}

/// How the layer divides its space between blocks, as a tree of splits. Null when the layer is empty.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct SessionAttachResponseViewWindowsItemLayersItemLayout {
    /// The block at this node. Set only when split isn't.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub block_id: Option<String>,
    /// Where this node sits, as [x, y, w, h] fractions of the window's width and height.
    pub rect: Vec<f64>,
    /// How this node divides in two. Set only when block_id isn't.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub split: Option<SessionAttachResponseViewWindowsItemLayersItemLayoutSplit>,
}

/// How this node divides in two. Set only when block_id isn't.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct SessionAttachResponseViewWindowsItemLayersItemLayoutSplit {
    /// The node on the right or bottom.
    pub after: serde_json::Value,
    /// The node on the left or top.
    pub before: serde_json::Value,
    /// How the space is divided: 'horizontal' puts before on the left and after on the right, and 'vertical' puts before above after. Draw a direction you don't know as 'horizontal'.
    pub direction: String,
    /// The fraction of the space that before gets, between 0 and 1.
    pub ratio: f64,
    /// The split's ID. It stays the same while the split exists, so you can match splits across views.
    pub split_id: Option<String>,
}

/// Request of [`Methods::session_attach_all`].
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct SessionAttachAllRequest {
    /// Which events to receive. 'session' sends every session's events except block_event, plus session_created, session_destroyed, session_moved, and tailscale_status_changed. 'all' also sends block_event and the client events, such as client_joined.
    pub event_scope: String,
}

/// Response of [`Methods::session_attach_all`].
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct SessionAttachAllResponse {
    /// Every session on the server when this connection started receiving events.
    pub sessions: Option<Vec<SessionAttachAllResponseSessionsItem>>,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct SessionAttachAllResponseSessionsItem {
    /// The session's label.
    pub label: String,
    /// The session's ID.
    pub session_id: String,
}

/// Request of [`Methods::session_bootstrap`].
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct SessionBootstrapRequest {
    /// The sessions to attach to, in order. Unknown and repeated IDs are skipped, and an empty list attaches none. Leave it out to let the server pick one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attach_session_ids: Option<Vec<String>>,
    /// The kinds of block to issue data tickets for. The response has a ticket for each visible block in an attached session that matches one. At most 8 entries.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data_tickets: Option<Vec<SessionBootstrapRequestDataTicketsItem>>,
    /// Which events to receive. 'session' sends every session's events except block_event, plus session_created, session_destroyed, session_moved, and tailscale_status_changed. 'all' also sends block_event and the client events, such as client_joined.
    pub event_scope: String,
    /// The session to attach to, if it exists. Otherwise the server attaches the first session it can. Ignored when attach_session_ids is set.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub preferred_session_id: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct SessionBootstrapRequestDataTicketsItem {
    /// Issue tickets for blocks whose creator_name is this, such as com.superlogical.terminal. Required.
    pub creator_name: String,
    /// Which of each block's data sources the ticket opens, such as terminal.
    pub data_ref_id: String,
    /// The subprotocol the data connection will use, such as rex.data.terminal.v1. If set, each ticket works only on a connection that uses it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subprotocol: Option<String>,
}

/// Response of [`Methods::session_bootstrap`].
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct SessionBootstrapResponse {
    /// What session.attach_all returns: every session on the server when this connection started receiving events.
    pub attach_all: SessionBootstrapResponseAttachAll,
    /// The sessions attached from attach_session_ids, in the order requested. Sessions that don't exist are left out, and so may be sessions that are being destroyed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attached_sessions: Option<Vec<SessionBootstrapResponseAttachedSessionsItem>>,
    /// This connection's client ID, the same one session.attach returns. Present even when no session is attached.
    pub client_id: String,
    /// A data ticket for each visible block in the returned views that matches an entry of the request's data_tickets. Call data.connect for a block that has none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data_tickets: Option<Vec<SessionBootstrapResponseDataTicketsItem>>,
    /// The session the server chose and attached. Null if you sent attach_session_ids, or if no session could be attached.
    pub selected_session: Option<SessionBootstrapResponseSelectedSession>,
    /// The server's status, as server.status returns it.
    pub server_status: SessionBootstrapResponseServerStatus,
}

/// What session.attach_all returns: every session on the server when this connection started receiving events.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct SessionBootstrapResponseAttachAll {
    /// Every session on the server when this connection started receiving events.
    pub sessions: Option<Vec<SessionBootstrapResponseAttachAllSessionsItem>>,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct SessionBootstrapResponseAttachAllSessionsItem {
    /// The session's label.
    pub label: String,
    /// The session's ID.
    pub session_id: String,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct SessionBootstrapResponseAttachedSessionsItem {
    /// The session's entry from attach_all.
    pub session: SessionBootstrapResponseAttachedSessionsItemSession,
    /// The session's view, read after the connection started receiving its events. Apply it first, then the events whose seq is higher than the response's.
    pub view: SessionBootstrapResponseAttachedSessionsItemView,
}

/// The session's entry from attach_all.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct SessionBootstrapResponseAttachedSessionsItemSession {
    /// The session's label.
    pub label: String,
    /// The session's ID.
    pub session_id: String,
}

/// The session's view, read after the connection started receiving its events. Apply it first, then the events whose seq is higher than the response's.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct SessionBootstrapResponseAttachedSessionsItemView {
    /// The window the session shows. Left out when the session has no windows.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub active_window_id: Option<String>,
    /// The session's label.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// The view's revision. A larger revision is a newer view of the session, even across a server restart. It goes up by one with each change, and jumps ahead when a restarted server restores the session.
    pub revision: u64,
    /// The session's ID.
    pub session_id: Option<String>,
    /// The session's windows, in order. Rex.app shows them as tabs in this order.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub windows: Option<Vec<SessionBootstrapResponseAttachedSessionsItemViewWindowsItem>>,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct SessionBootstrapResponseAttachedSessionsItemViewWindowsItem {
    /// The window's focused block, which receives typing while the window is active. Left out if the window has none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub focused_block_id: Option<String>,
    /// The window's label.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// The window's layers, from back to front. The first is the tiled layer, which holds the window's layout and fills the window.
    pub layers: Option<Vec<SessionBootstrapResponseAttachedSessionsItemViewWindowsItemLayersItem>>,
    /// The block of the tiled layer zoomed to fill the window, if any. Focus can be on it or in a floating layer. Draw it over the whole window, behind the floating layers. Layouts keep their normal sizes.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tiled_zoomed_block_id: Option<String>,
    /// The window's ID.
    pub window_id: Option<String>,
    /// The focused block, if it is zoomed to fill the window. If it equals tiled_zoomed_block_id, draw it as that field says. Otherwise it is in a floating layer, so draw it over the whole window, in front of every layer. Layouts keep their normal sizes.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub zoomed_block_id: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct SessionBootstrapResponseAttachedSessionsItemViewWindowsItemLayersItem {
    /// The blocks in the layer, in layout order. The layout field says where each one sits.
    pub blocks: Option<Vec<SessionBootstrapResponseAttachedSessionsItemViewWindowsItemLayersItemBlocksItem>>,
    /// Where the layer sits, as [x, y, w, h] fractions of the window's width and height.
    pub bounds: Vec<f64>,
    /// How the layer is placed: 'tiled' for the layer that fills the window, or 'floating' for a floating layer. Draw a kind you don't know as 'floating'.
    pub kind: String,
    /// The layer's ID.
    pub layer_id: Option<String>,
    /// How the layer divides its space between blocks, as a tree of splits. Null when the layer is empty.
    pub layout: Option<SessionBootstrapResponseAttachedSessionsItemViewWindowsItemLayersItemLayout>,
    /// How the layer is presented: 'minimized' means don't draw it, though its blocks keep running, and only a floating layer can be minimized. Left out for a normal layer. Draw a state you don't know as normal.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub state: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct SessionBootstrapResponseAttachedSessionsItemViewWindowsItemLayersItemBlocksItem {
    /// Why the block can't take calls or input right now, with a reason and a retry time. Left out when the block is available. Show the block in its place either way.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub availability: Option<SessionBootstrapResponseAttachedSessionsItemViewWindowsItemLayersItemBlocksItemAvailability>,
    /// The block's ID.
    pub block_id: Option<String>,
    /// The creator that made the block, such as com.superlogical.terminal.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub creator_name: Option<String>,
    /// True if items can be dragged out of the block. Call its drag method at the cell where a drag starts. Left out when they can't, and by older servers. Read it again after block_availability_changed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub drag: Option<bool>,
    /// What the block accepts when items are dropped on it with its drop method. An entry without a slash is a kind of item, such as file or directory. An entry with a slash is a media type, such as text/plain. Skip entries you don't recognize. Left out when the block accepts no drops, and by older servers. Read it again after block_availability_changed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub drop: Option<Vec<String>>,
    /// The flavor the block was made from, such as com.superlogical.terminal.shell.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub flavor: Option<String>,
    /// The host the block runs on, as the ID of a record from hosts.list, such as host:<uuid>. It is the host the block was created with. Left out when the block runs on this server.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub host: Option<String>,
    /// Identifies the machine and account the block runs as. If it equals your local server's host_id, the block sees the same files you do. Otherwise treat the block as remote.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub host_id: Option<String>,
    /// The block's label.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// The client that owns the block. Left out when the block has no owner.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub owner: Option<String>,
    /// The kinds of user interface the block presents, in the order it prefers them. 'terminal' means the block serves the terminal data stream and the methods and events a terminal renderer uses, so draw it as a terminal. More kinds may come later: skip a kind you don't know and use the first one you do. Left out when the block presents none. A server that predates this member never sends it. With such a server, decide by creator_name as before. A block may list different kinds after block_availability_changed says it is available again, so read it again then.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ui: Option<Vec<String>>,
}

/// Why the block can't take calls or input right now, with a reason and a retry time. Left out when the block is available. Show the block in its place either way.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct SessionBootstrapResponseAttachedSessionsItemViewWindowsItemLayersItemBlocksItemAvailability {
    /// The reason as a short sentence for people, such as 'the plugin crashed'. Show it as it is. It may be left out.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
    /// A short stable word that says why, such as plugin_crashed. More reasons may come later. Show a reason you don't know as it is, or show message.
    pub reason: String,
    /// When the server will next try to bring the block back by itself, as an RFC 3339 timestamp. Left out when no time is set.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retry_at: Option<String>,
    /// What the block is doing: 'starting' (calls wait for it to start) or 'unavailable' (calls fail with block_unavailable). Treat a value you don't know as 'unavailable'.
    pub state: String,
}

/// How the layer divides its space between blocks, as a tree of splits. Null when the layer is empty.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct SessionBootstrapResponseAttachedSessionsItemViewWindowsItemLayersItemLayout {
    /// The block at this node. Set only when split isn't.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub block_id: Option<String>,
    /// Where this node sits, as [x, y, w, h] fractions of the window's width and height.
    pub rect: Vec<f64>,
    /// How this node divides in two. Set only when block_id isn't.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub split: Option<SessionBootstrapResponseAttachedSessionsItemViewWindowsItemLayersItemLayoutSplit>,
}

/// How this node divides in two. Set only when block_id isn't.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct SessionBootstrapResponseAttachedSessionsItemViewWindowsItemLayersItemLayoutSplit {
    /// The node on the right or bottom.
    pub after: serde_json::Value,
    /// The node on the left or top.
    pub before: serde_json::Value,
    /// How the space is divided: 'horizontal' puts before on the left and after on the right, and 'vertical' puts before above after. Draw a direction you don't know as 'horizontal'.
    pub direction: String,
    /// The fraction of the space that before gets, between 0 and 1.
    pub ratio: f64,
    /// The split's ID. It stays the same while the split exists, so you can match splits across views.
    pub split_id: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct SessionBootstrapResponseDataTicketsItem {
    /// The block the ticket opens.
    pub block_id: String,
    /// The data source the ticket opens.
    pub data_ref_id: String,
    /// How long the ticket stays valid after the server issues it, in milliseconds.
    pub expires_in_ms: u64,
    /// The session that holds the block.
    pub session_id: String,
    /// The subprotocol the ticket is bound to. Left out if the request named none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subprotocol: Option<String>,
    /// A single-use ticket to send in the HELLO message that opens the data connection. Only a data connection from the same user can use it.
    pub ticket: String,
}

/// The session the server chose and attached. Null if you sent attach_session_ids, or if no session could be attached.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct SessionBootstrapResponseSelectedSession {
    /// The session's entry from attach_all.
    pub session: SessionBootstrapResponseSelectedSessionSession,
    /// The session's view, read after the connection started receiving its events. Apply it first, then the events whose seq is higher than the response's.
    pub view: SessionBootstrapResponseSelectedSessionView,
}

/// The session's entry from attach_all.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct SessionBootstrapResponseSelectedSessionSession {
    /// The session's label.
    pub label: String,
    /// The session's ID.
    pub session_id: String,
}

/// The session's view, read after the connection started receiving its events. Apply it first, then the events whose seq is higher than the response's.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct SessionBootstrapResponseSelectedSessionView {
    /// The window the session shows. Left out when the session has no windows.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub active_window_id: Option<String>,
    /// The session's label.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// The view's revision. A larger revision is a newer view of the session, even across a server restart. It goes up by one with each change, and jumps ahead when a restarted server restores the session.
    pub revision: u64,
    /// The session's ID.
    pub session_id: Option<String>,
    /// The session's windows, in order. Rex.app shows them as tabs in this order.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub windows: Option<Vec<SessionBootstrapResponseSelectedSessionViewWindowsItem>>,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct SessionBootstrapResponseSelectedSessionViewWindowsItem {
    /// The window's focused block, which receives typing while the window is active. Left out if the window has none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub focused_block_id: Option<String>,
    /// The window's label.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// The window's layers, from back to front. The first is the tiled layer, which holds the window's layout and fills the window.
    pub layers: Option<Vec<SessionBootstrapResponseSelectedSessionViewWindowsItemLayersItem>>,
    /// The block of the tiled layer zoomed to fill the window, if any. Focus can be on it or in a floating layer. Draw it over the whole window, behind the floating layers. Layouts keep their normal sizes.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tiled_zoomed_block_id: Option<String>,
    /// The window's ID.
    pub window_id: Option<String>,
    /// The focused block, if it is zoomed to fill the window. If it equals tiled_zoomed_block_id, draw it as that field says. Otherwise it is in a floating layer, so draw it over the whole window, in front of every layer. Layouts keep their normal sizes.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub zoomed_block_id: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct SessionBootstrapResponseSelectedSessionViewWindowsItemLayersItem {
    /// The blocks in the layer, in layout order. The layout field says where each one sits.
    pub blocks: Option<Vec<SessionBootstrapResponseSelectedSessionViewWindowsItemLayersItemBlocksItem>>,
    /// Where the layer sits, as [x, y, w, h] fractions of the window's width and height.
    pub bounds: Vec<f64>,
    /// How the layer is placed: 'tiled' for the layer that fills the window, or 'floating' for a floating layer. Draw a kind you don't know as 'floating'.
    pub kind: String,
    /// The layer's ID.
    pub layer_id: Option<String>,
    /// How the layer divides its space between blocks, as a tree of splits. Null when the layer is empty.
    pub layout: Option<SessionBootstrapResponseSelectedSessionViewWindowsItemLayersItemLayout>,
    /// How the layer is presented: 'minimized' means don't draw it, though its blocks keep running, and only a floating layer can be minimized. Left out for a normal layer. Draw a state you don't know as normal.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub state: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct SessionBootstrapResponseSelectedSessionViewWindowsItemLayersItemBlocksItem {
    /// Why the block can't take calls or input right now, with a reason and a retry time. Left out when the block is available. Show the block in its place either way.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub availability: Option<SessionBootstrapResponseSelectedSessionViewWindowsItemLayersItemBlocksItemAvailability>,
    /// The block's ID.
    pub block_id: Option<String>,
    /// The creator that made the block, such as com.superlogical.terminal.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub creator_name: Option<String>,
    /// True if items can be dragged out of the block. Call its drag method at the cell where a drag starts. Left out when they can't, and by older servers. Read it again after block_availability_changed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub drag: Option<bool>,
    /// What the block accepts when items are dropped on it with its drop method. An entry without a slash is a kind of item, such as file or directory. An entry with a slash is a media type, such as text/plain. Skip entries you don't recognize. Left out when the block accepts no drops, and by older servers. Read it again after block_availability_changed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub drop: Option<Vec<String>>,
    /// The flavor the block was made from, such as com.superlogical.terminal.shell.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub flavor: Option<String>,
    /// The host the block runs on, as the ID of a record from hosts.list, such as host:<uuid>. It is the host the block was created with. Left out when the block runs on this server.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub host: Option<String>,
    /// Identifies the machine and account the block runs as. If it equals your local server's host_id, the block sees the same files you do. Otherwise treat the block as remote.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub host_id: Option<String>,
    /// The block's label.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// The client that owns the block. Left out when the block has no owner.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub owner: Option<String>,
    /// The kinds of user interface the block presents, in the order it prefers them. 'terminal' means the block serves the terminal data stream and the methods and events a terminal renderer uses, so draw it as a terminal. More kinds may come later: skip a kind you don't know and use the first one you do. Left out when the block presents none. A server that predates this member never sends it. With such a server, decide by creator_name as before. A block may list different kinds after block_availability_changed says it is available again, so read it again then.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ui: Option<Vec<String>>,
}

/// Why the block can't take calls or input right now, with a reason and a retry time. Left out when the block is available. Show the block in its place either way.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct SessionBootstrapResponseSelectedSessionViewWindowsItemLayersItemBlocksItemAvailability {
    /// The reason as a short sentence for people, such as 'the plugin crashed'. Show it as it is. It may be left out.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
    /// A short stable word that says why, such as plugin_crashed. More reasons may come later. Show a reason you don't know as it is, or show message.
    pub reason: String,
    /// When the server will next try to bring the block back by itself, as an RFC 3339 timestamp. Left out when no time is set.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retry_at: Option<String>,
    /// What the block is doing: 'starting' (calls wait for it to start) or 'unavailable' (calls fail with block_unavailable). Treat a value you don't know as 'unavailable'.
    pub state: String,
}

/// How the layer divides its space between blocks, as a tree of splits. Null when the layer is empty.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct SessionBootstrapResponseSelectedSessionViewWindowsItemLayersItemLayout {
    /// The block at this node. Set only when split isn't.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub block_id: Option<String>,
    /// Where this node sits, as [x, y, w, h] fractions of the window's width and height.
    pub rect: Vec<f64>,
    /// How this node divides in two. Set only when block_id isn't.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub split: Option<SessionBootstrapResponseSelectedSessionViewWindowsItemLayersItemLayoutSplit>,
}

/// How this node divides in two. Set only when block_id isn't.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct SessionBootstrapResponseSelectedSessionViewWindowsItemLayersItemLayoutSplit {
    /// The node on the right or bottom.
    pub after: serde_json::Value,
    /// The node on the left or top.
    pub before: serde_json::Value,
    /// How the space is divided: 'horizontal' puts before on the left and after on the right, and 'vertical' puts before above after. Draw a direction you don't know as 'horizontal'.
    pub direction: String,
    /// The fraction of the space that before gets, between 0 and 1.
    pub ratio: f64,
    /// The split's ID. It stays the same while the split exists, so you can match splits across views.
    pub split_id: Option<String>,
}

/// The server's status, as server.status returns it.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct SessionBootstrapResponseServerStatus {
    /// The oldest revision of the API the server supports. Left out when it is 0.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub api_min_revision: Option<u64>,
    /// The newest revision of the API the server supports. Left out when it is 0.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub api_revision: Option<u64>,
    /// The configuration file the server loaded most recently. Always present, even when there is no file.
    pub config: SessionBootstrapResponseServerStatusConfig,
    /// The device policy of the server's machine: who manages it, which remote features it turns off and why, and whether the server must restart to apply it. Left out when there is no policy. A server that leaves it out for that reason lists the device_policy feature in its welcome.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub device_policy: Option<SessionBootstrapResponseServerStatusDevicePolicy>,
    /// True if the server stops on its own soon after its last session and last connection close.
    pub exit_empty: bool,
    /// Identifies the machine and account the server runs as. Servers that see the same files report the same value. Left out when the server has no state directory.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub host_id: Option<String>,
    /// A random ID for this run of the server. A new value means a new server process, even if pid is the same.
    pub instance_id: String,
    /// Each endpoint the server accepts connections on, primary first. Servers older than API revision 12 leave it out. Doesn't include built-in Tailscale, which the tailscale member describes. From API revision 57, the list can shrink while the server runs, when the device policy turns off an extra listener.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub listeners: Option<Vec<SessionBootstrapResponseServerStatusListenersItem>>,
    /// Each network plugin the server was started with, such as rex-net-foo for --extra-listen foo://studio. Only callers on the server's Unix socket or named pipe receive auth_url. Left out when there are none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub network_plugins: Option<Vec<SessionBootstrapResponseServerStatusNetworkPluginsItem>>,
    /// The status of pairing: whether paired devices can reach the server, a device that is asking to pair, and the paired devices. Present only when the server can pair and the caller connected through the server's Unix socket or named pipe, where pairing is managed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pairing: Option<SessionBootstrapResponseServerStatusPairing>,
    /// The server's process ID.
    pub pid: i64,
    /// Each block plugin the server runs, in the order the configuration file declares them, then each removed plugin that still has blocks. Left out when there are none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub plugins: Option<Vec<SessionBootstrapResponseServerStatusPluginsItem>>,
    /// Identifies this version of plugins. It starts at zero when the server starts and goes up each time plugins changes. If a plugins_changed event carries a higher number, call server.status again. Left out when it is zero.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub plugins_generation: Option<u64>,
    /// How many sessions the server has.
    pub session_count: i64,
    /// When the server started, as an RFC 3339 timestamp.
    pub started_at: String,
    /// The status of built-in Tailscale. Present only when the server can run it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tailscale: Option<SessionBootstrapResponseServerStatusTailscale>,
}

/// The configuration file the server loaded most recently. Always present, even when there is no file.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct SessionBootstrapResponseServerStatusConfig {
    /// How many times the server has loaded its configuration file since it started, counting from 1. It goes up on every load, even one that fails.
    pub generation: u64,
    /// Identifies the server's part of every client's keymap, as a SHA-256 in lowercase hexadecimal. It covers the configuration file, and the actions and default keys of the server's block types. It matches config.hash in client.keymap.
    pub hash: String,
}

/// The device policy of the server's machine: who manages it, which remote features it turns off and why, and whether the server must restart to apply it. Left out when there is no policy. A server that leaves it out for that reason lists the device_policy feature in its welcome.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct SessionBootstrapResponseServerStatusDevicePolicy {
    /// Whether the policy allows listeners that let in anyone who can connect, such as TCP listeners started with --allow-anonymous.
    pub anonymous: SessionBootstrapResponseServerStatusDevicePolicyAnonymous,
    /// What the server was asked to serve when it started but didn't, because of the policy, such as a listener or an origin pattern. It doesn't change while the server runs, and what the server turns off later isn't added. Left out when there is nothing.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub disabled: Option<Vec<SessionBootstrapResponseServerStatusDevicePolicyDisabledItem>>,
    /// True if the machine has a device policy. False only when the policy was removed after the server started and disabled still lists what it turned off then.
    pub managed: bool,
    /// The organization that manages the machine, such as Example Corp. For display only. Left out when the policy doesn't name one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub managed_by: Option<String>,
    /// The oldest Rex version that may use remote features. An older Rex has all of them turned off. Left out when the policy sets none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub minimum_version: Option<String>,
    /// Whether the policy allows network plugins, such as rex-net-foo for foo:// listeners. Servers older than API revision 57 leave it out. Treat a rule with allowed false and no cause as unknown, not off.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub network_plugins: Option<SessionBootstrapResponseServerStatusDevicePolicyNetworkPlugins>,
    /// Whether the policy allows pairing devices with the server.
    pub pairing: SessionBootstrapResponseServerStatusDevicePolicyPairing,
    /// Whether the policy allows remote access at all. When it doesn't, tailscale, anonymous, pairing, and network_plugins are off too.
    pub remote_access: SessionBootstrapResponseServerStatusDevicePolicyRemoteAccess,
    /// What the server still serves that the policy now turns off, such as a listener or an origin pattern. The server turns these off by itself within about a minute of a policy change, so the only item that stays is the primary listener when the policy is untrusted or needs a newer Rex. A server older than API revision 57 turns them off only when it restarts. Left out when there is nothing.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub restart_required: Option<Vec<SessionBootstrapResponseServerStatusDevicePolicyRestartRequiredItem>>,
    /// Each place the server looked for a policy, in the order it read them.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stores: Option<Vec<SessionBootstrapResponseServerStatusDevicePolicyStoresItem>>,
    /// Whether the policy allows built-in Tailscale and tailnet listeners.
    pub tailscale: SessionBootstrapResponseServerStatusDevicePolicyTailscale,
    /// True if a policy exists that the server can't trust, such as one that other users can write or that isn't valid. Every remote feature is then off. Left out when false.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub untrusted: Option<bool>,
    /// Problems that don't change what the policy allows, such as a key this version of Rex doesn't know. Show them as they are. Left out when there are none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub warnings: Option<Vec<String>>,
    /// Which browser origin patterns the server may allow.
    pub websocket_origins: SessionBootstrapResponseServerStatusDevicePolicyWebsocketOrigins,
}

/// Whether the policy allows listeners that let in anyone who can connect, such as TCP listeners started with --allow-anonymous.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct SessionBootstrapResponseServerStatusDevicePolicyAnonymous {
    /// True if the user may turn the feature on.
    pub allowed: bool,
    /// Why the feature is off: 'key' (a policy key turns it off), 'untrusted' (a policy can't be trusted), or 'minimum_version' (this Rex is older than the policy allows). Left out when allowed. Show a value you don't know as it is.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cause: Option<String>,
    /// The policy key that turned the feature off, such as allow_pairing or allow_remote_access. Present when cause is 'key'.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    /// A sentence that says why the feature is off, to show to a person. Left out when allowed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    /// Where the policy that turned the feature off is stored, such as a file path. Sent only to callers on the server's Unix socket or named pipe.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub store: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct SessionBootstrapResponseServerStatusDevicePolicyDisabledItem {
    /// Why the item is off, as in a rule.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cause: Option<String>,
    /// The policy key that turned the item off. Present when cause is 'key'.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    /// What the item is, such as an endpoint, a flag like --tailscale, or an origin pattern.
    pub name: String,
    /// A sentence that says why the item is off, to show to a person.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    /// The policy key that governs the item, such as allow_anonymous or websocket_origins.
    pub setting: String,
    /// Where the request for the item came from, such as --extra-listen or --websocket-origin-pattern.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    /// Where the policy that turned the item off is stored. Sent only to callers on the server's Unix socket or named pipe.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub store: Option<String>,
}

/// Whether the policy allows network plugins, such as rex-net-foo for foo:// listeners. Servers older than API revision 57 leave it out. Treat a rule with allowed false and no cause as unknown, not off.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct SessionBootstrapResponseServerStatusDevicePolicyNetworkPlugins {
    /// True if the user may turn the feature on.
    pub allowed: bool,
    /// Why the feature is off: 'key' (a policy key turns it off), 'untrusted' (a policy can't be trusted), or 'minimum_version' (this Rex is older than the policy allows). Left out when allowed. Show a value you don't know as it is.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cause: Option<String>,
    /// The policy key that turned the feature off, such as allow_pairing or allow_remote_access. Present when cause is 'key'.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    /// A sentence that says why the feature is off, to show to a person. Left out when allowed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    /// Where the policy that turned the feature off is stored, such as a file path. Sent only to callers on the server's Unix socket or named pipe.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub store: Option<String>,
}

/// Whether the policy allows pairing devices with the server.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct SessionBootstrapResponseServerStatusDevicePolicyPairing {
    /// True if the user may turn the feature on.
    pub allowed: bool,
    /// Why the feature is off: 'key' (a policy key turns it off), 'untrusted' (a policy can't be trusted), or 'minimum_version' (this Rex is older than the policy allows). Left out when allowed. Show a value you don't know as it is.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cause: Option<String>,
    /// The policy key that turned the feature off, such as allow_pairing or allow_remote_access. Present when cause is 'key'.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    /// A sentence that says why the feature is off, to show to a person. Left out when allowed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    /// Where the policy that turned the feature off is stored, such as a file path. Sent only to callers on the server's Unix socket or named pipe.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub store: Option<String>,
}

/// Whether the policy allows remote access at all. When it doesn't, tailscale, anonymous, pairing, and network_plugins are off too.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct SessionBootstrapResponseServerStatusDevicePolicyRemoteAccess {
    /// True if the user may turn the feature on.
    pub allowed: bool,
    /// Why the feature is off: 'key' (a policy key turns it off), 'untrusted' (a policy can't be trusted), or 'minimum_version' (this Rex is older than the policy allows). Left out when allowed. Show a value you don't know as it is.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cause: Option<String>,
    /// The policy key that turned the feature off, such as allow_pairing or allow_remote_access. Present when cause is 'key'.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    /// A sentence that says why the feature is off, to show to a person. Left out when allowed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    /// Where the policy that turned the feature off is stored, such as a file path. Sent only to callers on the server's Unix socket or named pipe.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub store: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct SessionBootstrapResponseServerStatusDevicePolicyRestartRequiredItem {
    /// Why the item is off, as in a rule.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cause: Option<String>,
    /// The policy key that turned the item off. Present when cause is 'key'.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    /// What the item is, such as an endpoint, a flag like --tailscale, or an origin pattern.
    pub name: String,
    /// A sentence that says why the item is off, to show to a person.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    /// The policy key that governs the item, such as allow_anonymous or websocket_origins.
    pub setting: String,
    /// Where the request for the item came from, such as --extra-listen or --websocket-origin-pattern.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    /// Where the policy that turned the item off is stored. Sent only to callers on the server's Unix socket or named pipe.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub store: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct SessionBootstrapResponseServerStatusDevicePolicyStoresItem {
    /// What is wrong with an untrusted store and how to fix it. Sent only to callers on the server's Unix socket or named pipe.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    /// The kind of store: 'file', 'profile' (a macOS configuration profile), or 'registry' (the Windows registry). Show a value you don't know as it is.
    pub kind: String,
    /// Where the store is, such as a file path. Sent only to callers on the server's Unix socket or named pipe.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub location: Option<String>,
    /// Whom a configuration profile applies to: 'system' (the whole Mac) or 'user' (the account the server runs as). Left out when the store has no scope or the server can't tell.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scope: Option<String>,
    /// What the store holds: 'absent' (no policy), 'valid', or 'untrusted'. Treat a value you don't know as 'untrusted'.
    pub state: String,
}

/// Whether the policy allows built-in Tailscale and tailnet listeners.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct SessionBootstrapResponseServerStatusDevicePolicyTailscale {
    /// True if the user may turn the feature on.
    pub allowed: bool,
    /// Why the feature is off: 'key' (a policy key turns it off), 'untrusted' (a policy can't be trusted), or 'minimum_version' (this Rex is older than the policy allows). Left out when allowed. Show a value you don't know as it is.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cause: Option<String>,
    /// The policy key that turned the feature off, such as allow_pairing or allow_remote_access. Present when cause is 'key'.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    /// A sentence that says why the feature is off, to show to a person. Left out when allowed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    /// Where the policy that turned the feature off is stored, such as a file path. Sent only to callers on the server's Unix socket or named pipe.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub store: Option<String>,
}

/// Which browser origin patterns the server may allow.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct SessionBootstrapResponseServerStatusDevicePolicyWebsocketOrigins {
    /// True if the policy allows every browser origin pattern.
    pub any: bool,
    /// Why origins are limited, as in a rule. Left out when any is true.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cause: Option<String>,
    /// The only origin patterns the server may allow. Present, possibly empty, when any is false. An empty list allows none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub patterns: Option<Vec<String>>,
    /// A sentence that says why origins are limited. Left out when any is true.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    /// Where the policy that limits origins is stored. Sent only to callers on the server's Unix socket or named pipe.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub store: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct SessionBootstrapResponseServerStatusListenersItem {
    /// The addresses the listener is bound to, such as a socket path or 127.0.0.1:54321. They show the port that an endpoint like 127.0.0.1:0 got. Left out when the server can't tell.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub addresses: Option<Vec<String>>,
    /// Which callers the listener lets in: 'peer_credentials', 'anonymous', 'tailscale_owner', 'tailscale_identified', or 'login_server'. Left out when the server can't tell. Show a value you don't know as it is.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub admission: Option<String>,
    /// The endpoint the listener was configured with, such as unix:///run/rex.sock, 127.0.0.1:7297, or tailnet://:7297.
    pub endpoint: String,
    /// True for the server's primary endpoint, where commands such as rex server status and rex server stop look for the server. Left out for the other listeners.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub primary: Option<bool>,
    /// How the listener identifies its callers: 'unix', 'named_pipe', 'tcp', or 'tailscale'. Show a value you don't know as it is.
    pub transport: String,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct SessionBootstrapResponseServerStatusNetworkPluginsItem {
    /// Where callers on the network reach this machine, such as its name on the network. Present while running, if the plugin reported it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub address: Option<String>,
    /// The plugin's addresses as the user typed them, such as foo://studio.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub addresses: Option<Vec<String>>,
    /// The link to open to sign in, while state is needs_login. Sent only to callers on the server's Unix socket or named pipe. The network_plugins_changed event never includes it, so call server.status for it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub auth_url: Option<String>,
    /// A message for a person. While failed or disabled, why the plugin can't run. In other states, a problem that doesn't stop the plugin, such as a rejected sign-in or an address on the network that the server can't listen on.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    /// The network's name, which is also the scheme of its addresses, such as foo for foo://studio.
    pub network: String,
    /// 'starting', 'needs_login' (a person must sign in), 'needs_approval' (an administrator of the network must approve this machine), 'running', 'failed' (see error), or 'disabled' (the device policy turned it off, see error). Treat a value you don't know as 'starting'.
    pub state: String,
}

/// The status of pairing: whether paired devices can reach the server, a device that is asking to pair, and the paired devices. Present only when the server can pair and the caller connected through the server's Unix socket or named pipe, where pairing is managed.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct SessionBootstrapResponseServerStatusPairing {
    /// The paired devices, oldest first. Left out when there are none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub devices: Option<Vec<SessionBootstrapResponseServerStatusPairingDevicesItem>>,
    /// Why pairing couldn't come online, such as no network. Left out when there is no problem.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    /// The devices that server.pairing.admit let in without pairing, oldest first. Left out when there are none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub guests: Option<Vec<SessionBootstrapResponseServerStatusPairingGuestsItem>>,
    /// Until when a new device can ask to pair, as an RFC 3339 timestamp. Left out when no new device can. Allowing a device closes the window early.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub open_until: Option<String>,
    /// The device that has asked to pair and is waiting for an answer. Left out when no device is waiting. Answer it with server.pairing.confirm or server.pairing.reject.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request: Option<SessionBootstrapResponseServerStatusPairingRequest>,
    /// 'off' (no device is paired, no guest is admitted, and no pairing window is open), 'starting' (coming online), or 'on' (paired devices can connect). Treat a value you don't know as 'starting'.
    pub state: String,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct SessionBootstrapResponseServerStatusPairingDevicesItem {
    /// True while the device has a connection to the server open. Left out when it has none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub connected: Option<bool>,
    /// Identifies the device, such as nodekey:7a10…. Pass it to server.pairing.remove.
    pub id: String,
    /// What the device called itself when it paired, such as Jack's iPhone. Left out when the device gave none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// When the device paired, as an RFC 3339 timestamp. Left out when the server didn't record it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub paired_at: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct SessionBootstrapResponseServerStatusPairingGuestsItem {
    /// When the guest was admitted, as an RFC 3339 timestamp.
    pub admitted_at: String,
    /// The client the guest stands for. It is a client of the server that admitted the guest, not of this one.
    pub client_id: String,
    /// True while the guest has a connection to the server open. Left out when it has none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub connected: Option<bool>,
    /// Identifies the device, such as nodekey:7a10….
    pub id: String,
}

/// The device that has asked to pair and is waiting for an answer. Left out when no device is waiting. Answer it with server.pairing.confirm or server.pairing.reject.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct SessionBootstrapResponseServerStatusPairingRequest {
    /// Six digits that the device also shows. Confirm only if the device in hand shows the same code.
    pub code: String,
    /// Identifies the device that asked, such as nodekey:2de6…. Pass it to server.pairing.confirm or server.pairing.reject.
    pub device_id: String,
    /// What the device calls itself, such as Jack's iPhone. The device chose it, so it proves nothing. Left out when the device gave none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// When the device asked, as an RFC 3339 timestamp.
    pub requested_at: String,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct SessionBootstrapResponseServerStatusPluginsItem {
    /// Why the plugin can't run blocks right now, in the same words as its creators' and blocks' availability, such as plugin_crashed with the time of the next start. Left out while the plugin runs.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub availability: Option<SessionBootstrapResponseServerStatusPluginsItemAvailability>,
    /// The names of the plugin's block creators that sessions can use, sorted. Left out when there are none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub creators: Option<Vec<String>>,
    /// The most recent problem with the plugin, such as a crash. Kept after the plugin runs again. Left out if nothing has gone wrong.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_error: Option<SessionBootstrapResponseServerStatusPluginsItemLastError>,
    /// The plugin's name, as rex.plugin declares it in the configuration file.
    pub name: String,
    /// The process ID of the plugin's program. Left out while no process runs.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pid: Option<i64>,
    /// How many times the server started the plugin again after its first start, for any reason. Left out when zero.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub restarts: Option<i64>,
    /// True if the plugin's program changed on disk since the plugin started. The new version runs after the next restart. Left out when false.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub update_pending: Option<bool>,
    /// The version the plugin reported when it last started. The text comes from the plugin. One line of at most 256 bytes. Left out until the plugin has started once.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
}

/// Why the plugin can't run blocks right now, in the same words as its creators' and blocks' availability, such as plugin_crashed with the time of the next start. Left out while the plugin runs.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct SessionBootstrapResponseServerStatusPluginsItemAvailability {
    /// The reason as a short sentence for people, such as 'the plugin crashed'. Show it as it is. It may be left out.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
    /// A short stable word that says why, such as plugin_crashed. More reasons may come later. Show a reason you don't know as it is, or show message.
    pub reason: String,
    /// When the server will next try to bring the block back by itself, as an RFC 3339 timestamp. Left out when no time is set.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retry_at: Option<String>,
    /// What the block is doing: 'starting' (calls wait for it to start) or 'unavailable' (calls fail with block_unavailable). Treat a value you don't know as 'unavailable'.
    pub state: String,
}

/// The most recent problem with the plugin, such as a crash. Kept after the plugin runs again. Left out if nothing has gone wrong.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct SessionBootstrapResponseServerStatusPluginsItemLastError {
    /// When the problem happened, as an RFC 3339 timestamp.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub at: Option<String>,
    /// The problem, in a sentence the server writes, such as 'the plugin crashed (exit status 1)'. Never contains text from the plugin.
    pub message: String,
    /// The plugin's own explanation, such as why it rejected its settings. The text comes from the plugin. One line of at most 256 bytes. Left out when the plugin gave none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub plugin_message: Option<String>,
}

/// The status of built-in Tailscale. Present only when the server can run it.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct SessionBootstrapResponseServerStatusTailscale {
    /// The Tailscale account that signed the device in. Left out until Tailscale reports it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account: Option<SessionBootstrapResponseServerStatusTailscaleAccount>,
    /// True if anyone your tailnet's access rules allow may connect. False lets in only the Tailscale user who signed the device in.
    pub allow_tailnet_members: bool,
    /// The link to open to sign the device in to Tailscale. Present while state is needs_login, once Tailscale has made the link.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub auth_url: Option<String>,
    /// The control server the device uses, such as a Headscale server. Left out for Tailscale's own, while built-in Tailscale is off, and by older servers.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub control_url: Option<String>,
    /// The device's MagicDNS name, such as rex.tail1234.ts.net. Left out until known.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dns_name: Option<String>,
    /// A message for a person. While disabled: why Tailscale is off when nobody turned it off, such as a security tool that blocked it. The next enable clears it. While starting: what the start is waiting for, such as someone to approve the program that runs Tailscale. It clears by itself.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    /// The state of the device's HTTPS listener. Left out while built-in Tailscale is off, and by older servers.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub https: Option<SessionBootstrapResponseServerStatusTailscaleHttps>,
    /// True if commands and apps on the server's machine may connect to tailnet devices through the device. Left out when that's off, while built-in Tailscale is off, and by older servers.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub outbound: Option<bool>,
    /// 'disabled' (off), 'starting', 'needs_login' (see auth_url), 'needs_machine_approval' (a tailnet admin must approve the device), or 'running' (on the tailnet). Treat a value you don't know as 'starting'.
    pub state: String,
    /// The Tailscale tags the device has, such as tag:rex. A tagged device has no owner. Left out when it has none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tags: Option<Vec<String>>,
    /// The tailnet's display name, or its domain if it has none. Left out until known.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tailnet_name: Option<String>,
}

/// The Tailscale account that signed the device in. Left out until Tailscale reports it.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct SessionBootstrapResponseServerStatusTailscaleAccount {
    /// The Tailscale login name, usually an email address. For display only, because it can change.
    pub login_name: String,
}

/// The state of the device's HTTPS listener. Left out while built-in Tailscale is off, and by older servers.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct SessionBootstrapResponseServerStatusTailscaleHttps {
    /// 'pending' until the HTTPS listener is ready, then 'available'. The server is reachable over the tailnet only when available. Treat a value you don't know as 'pending'.
    pub state: String,
    /// The server's address on the tailnet, such as https://rex.tail1234.ts.net. Present once HTTPS is available and the device's name is known.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
}

/// Request of [`Methods::session_close_layer`].
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct SessionCloseLayerRequest {
    /// The floating layer to close. Every block in it closes too.
    pub layer_id: Option<String>,
    /// The session to act on.
    pub session_id: String,
}

/// Response of [`Methods::session_close_layer`].
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct SessionCloseLayerResponse {
    /// The session's revision after this call. It is unchanged if the call changed nothing that session.view shows, unless the method's notes say otherwise.
    pub revision: u64,
}

/// Request of [`Methods::session_close_window`].
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct SessionCloseWindowRequest {
    /// The session to act on.
    pub session_id: String,
    /// How many seconds to hold the window's blocks so that the calling client can bring the window back with client.undo_close. Send it when a person closed the window. Zero, or leaving it out, closes at once. The server holds for at most 600 seconds, however many are asked for. It only has an effect for a client attached to the session.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub undoable_for_secs: Option<i64>,
    /// The window to close. Leave it out to close the active window. Every block in it closes too.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub window_id: Option<String>,
}

/// Response of [`Methods::session_close_window`].
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct SessionCloseWindowResponse {
    /// The session's revision after this call. It is unchanged if the call changed nothing that session.view shows, unless the method's notes say otherwise.
    pub revision: u64,
}

/// Request of [`Methods::session_create`].
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct SessionCreateRequest {
    /// A key of up to 128 bytes, chosen by the caller, that makes the call safe to retry. A call that repeats the key of an earlier successful call to the same method by the same principal, a short time later, creates nothing and returns the earlier response.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub idempotency_key: Option<String>,
    /// Windows to create with the session, in order. The last one becomes the active window. If any of them fails, the server creates no session.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub initial_windows: Option<Vec<SessionCreateRequestInitialWindowsItem>>,
    /// The session's label, up to 128 characters. Leave it out to let the server choose one, such as quiet-meadow.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct SessionCreateRequestInitialWindowsItem {
    /// The blocks to create in the window and how to arrange them. Required. Each node holds either block, with a flavor and optional options and label, or split, with direction, before, after, and an optional ratio.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub layout: Option<serde_json::Value>,
    /// The window's label, up to 128 characters. Leave it out for a label made from the window's ID, such as Window 89abcdef.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub window_label: Option<String>,
}

/// Response of [`Methods::session_create`].
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct SessionCreateResponse {
    /// The windows created with the session, in the order requested.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub initial_windows: Option<Vec<SessionCreateResponseInitialWindowsItem>>,
    /// The new session's ID.
    pub session_id: String,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct SessionCreateResponseInitialWindowsItem {
    /// The new blocks' IDs, in layout order: each split's before side comes ahead of its after side.
    pub block_ids: Option<Vec<String>>,
    /// The session's revision after the window was created.
    pub revision: u64,
    /// The new window's ID.
    pub window_id: String,
}

/// Request of [`Methods::session_describe_block`].
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct SessionDescribeBlockRequest {
    /// The block to describe. It may be a detached block.
    pub block_id: Option<String>,
    /// The session to act on.
    pub session_id: String,
}

/// Response of [`Methods::session_describe_block`].
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct SessionDescribeBlockResponse {
    /// The methods and events the block provides.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub api: Option<SessionDescribeBlockResponseApi>,
    /// The block, described as in session.list_blocks.
    pub block: SessionDescribeBlockResponseBlock,
}

/// The methods and events the block provides.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct SessionDescribeBlockResponseApi {
    /// The block events, by name. Each value is a JSON Schema for the event's fields.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub events: Option<serde_json::Value>,
    /// The default keys of the blocks. The block handles them itself. If several entries have the same key, pressing it performs the first one whose action applies at that moment. Left out when there are none, and by older servers.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub keys: Option<Vec<SessionDescribeBlockResponseApiKeysItem>>,
    /// The block methods, by short name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub methods: Option<serde_json::Value>,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct SessionDescribeBlockResponseApiKeysItem {
    /// The name of the action that the key performs, which is the short name of the method it calls. If you don't know the method, skip the entry and keep the others.
    pub action: String,
    /// The arguments the method is called with when the key is pressed. Left out when the key supplies none. If the method requires some, the block can ask the person for them.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub args: Option<serde_json::Value>,
    /// The key to press. This is the character that the key types, such as r, G or ?, or a name, such as enter, space or pgdown. Modifiers come first, as in ctrl+c or ctrl+alt+x. They are ctrl, alt, shift and super. The case of a letter matters. If you can't read a key, skip the entry and keep the others.
    pub key: String,
    /// What the key does, such as Show as Hex.
    pub title: String,
}

/// The block, described as in session.list_blocks.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct SessionDescribeBlockResponseBlock {
    /// Why the block can't take calls or input right now, as in session.view. Left out when the block is available.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub availability: Option<SessionDescribeBlockResponseBlockAvailability>,
    /// The block's ID.
    pub block_id: Option<String>,
    /// The creator that made the block, such as com.superlogical.terminal.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub creator_name: Option<String>,
    /// True if items can be dragged out of the block, as in session.view.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub drag: Option<bool>,
    /// What the block accepts when items are dropped on it, as in session.view.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub drop: Option<Vec<String>>,
    /// The flavor the block was made from, such as com.superlogical.terminal.shell.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub flavor: Option<String>,
    /// The host the block runs on, as the ID of a record from hosts.list, such as host:<uuid>. It is the host the block was created with. Left out when the block runs on this server.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub host: Option<String>,
    /// Identifies the machine and account the block runs as. If it equals your local server's host_id, the block sees the same files you do. Otherwise treat the block as remote.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub host_id: Option<String>,
    /// The block's label.
    pub label: String,
    /// The layer the block is in, as session.view and session.set_layer_state name it. Left out when the block is detached.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub layer_id: Option<String>,
    /// The client that owns the block. Left out when the block has no owner.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub owner: Option<String>,
    /// Whether the block is in a window: 'placed' or 'detached'. Treat a value you don't know as 'detached'.
    pub placement: String,
    /// The kinds of user interface the block presents, in the order it prefers them. 'terminal' means the block serves the terminal data stream and the methods and events a terminal renderer uses, so draw it as a terminal. More kinds may come later: skip a kind you don't know and use the first one you do. Left out when the block presents none. A server that predates this member never sends it. With such a server, decide by creator_name as before. A block may list different kinds after block_availability_changed says it is available again, so read it again then.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ui: Option<Vec<String>>,
    /// The window the block is in. Left out when the block is detached.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub window_id: Option<String>,
}

/// Why the block can't take calls or input right now, as in session.view. Left out when the block is available.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct SessionDescribeBlockResponseBlockAvailability {
    /// The reason as a short sentence for people, such as 'the plugin crashed'. Show it as it is. It may be left out.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
    /// A short stable word that says why, such as plugin_crashed. More reasons may come later. Show a reason you don't know as it is, or show message.
    pub reason: String,
    /// When the server will next try to bring the block back by itself, as an RFC 3339 timestamp. Left out when no time is set.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retry_at: Option<String>,
    /// What the block is doing: 'starting' (calls wait for it to start) or 'unavailable' (calls fail with block_unavailable). Treat a value you don't know as 'unavailable'.
    pub state: String,
}

/// Request of [`Methods::session_destroy`].
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct SessionDestroyRequest {
    /// The session to destroy. Every block in it closes.
    pub session_id: String,
    /// How many seconds to hold the session, hidden, so that the calling client can bring it back with client.undo_close. Send it when a person destroyed the session. Zero, or leaving it out, closes at once. The server holds for at most 600 seconds, however many are asked for. It only has an effect for a client attached to the session, and for a session that has a window.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub undoable_for_secs: Option<i64>,
}

/// Request of [`Methods::session_detach`].
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct SessionDetachRequest {
    /// The session to detach from.
    pub session_id: String,
}

/// Request of [`Methods::session_detach_block`].
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct SessionDetachBlockRequest {
    /// The block to detach. It keeps running but leaves its window.
    pub block_id: Option<String>,
    /// The session to act on.
    pub session_id: String,
}

/// Response of [`Methods::session_detach_block`].
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct SessionDetachBlockResponse {
    /// The session's revision after this call. It is unchanged if the call changed nothing that session.view shows, unless the method's notes say otherwise.
    pub revision: u64,
}

/// Request of [`Methods::session_disown_block`].
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct SessionDisownBlockRequest {
    /// The blocks to give up. Leave it out or empty to give up every block in the session.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub block_ids: Option<Vec<Option<String>>>,
    /// The session to act on.
    pub session_id: String,
}

/// Response of [`Methods::session_disown_block`].
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct SessionDisownBlockResponse {
    /// Each block and its owner after this call.
    pub blocks: Option<Vec<SessionDisownBlockResponseBlocksItem>>,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct SessionDisownBlockResponseBlocksItem {
    /// The block's ID.
    pub block_id: Option<String>,
    /// The client that owns the block. Left out when the block has no owner.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub owner: Option<String>,
}

/// Request of [`Methods::session_float_block`].
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct SessionFloatBlockRequest {
    /// The block to float. It must be in its window's layout, not already in a floating layer.
    pub block_id: Option<String>,
    /// Where the new floating layer sits, as [x, y, w, h] fractions of the window's width and height. It must fit inside the window.
    pub bounds: serde_json::Value,
    /// The session to act on.
    pub session_id: String,
}

/// Response of [`Methods::session_float_block`].
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct SessionFloatBlockResponse {
    /// The new floating layer's ID.
    pub layer_id: Option<String>,
    /// The session's revision after this call.
    pub revision: u64,
}

/// Request of [`Methods::session_focus_block`].
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct SessionFocusBlockRequest {
    /// The block to focus. It must be in a window, which becomes the active window.
    pub block_id: Option<String>,
    /// The session to act on.
    pub session_id: String,
}

/// Response of [`Methods::session_focus_block`].
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct SessionFocusBlockResponse {
    /// The session's revision after this call. It is unchanged if the call changed nothing that session.view shows, unless the method's notes say otherwise.
    pub revision: u64,
}

/// Request of [`Methods::session_focus_direction`].
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct SessionFocusDirectionRequest {
    /// Which way to move focus from the focused block in the active window.
    pub direction: String,
    /// The session to act on.
    pub session_id: String,
    /// Whether to continue from the opposite edge when no block lies that way. Defaults to false. Older servers ignore it and always wrap.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wrap: Option<bool>,
}

/// Response of [`Methods::session_focus_direction`].
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct SessionFocusDirectionResponse {
    /// The session's revision after this call. It is unchanged if the call changed nothing that session.view shows, unless the method's notes say otherwise.
    pub revision: u64,
}

/// Request of [`Methods::session_focus_next_pane`].
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct SessionFocusNextPaneRequest {
    /// The session to act on.
    pub session_id: String,
    /// Whether to go from the last block back to the first. Defaults to false.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wrap: Option<bool>,
}

/// Response of [`Methods::session_focus_next_pane`].
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct SessionFocusNextPaneResponse {
    /// The session's revision after this call. It is unchanged if the call changed nothing that session.view shows, unless the method's notes say otherwise.
    pub revision: u64,
}

/// Request of [`Methods::session_focus_next_window`].
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct SessionFocusNextWindowRequest {
    /// The session to act on.
    pub session_id: String,
    /// Whether to go from the last window back to the first. Defaults to false.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wrap: Option<bool>,
}

/// Response of [`Methods::session_focus_next_window`].
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct SessionFocusNextWindowResponse {
    /// The session's revision after this call. It is unchanged if the call changed nothing that session.view shows, unless the method's notes say otherwise.
    pub revision: u64,
}

/// Request of [`Methods::session_focus_previous_pane`].
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct SessionFocusPreviousPaneRequest {
    /// The session to act on.
    pub session_id: String,
    /// Whether to go from the first block back to the last. Defaults to false.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wrap: Option<bool>,
}

/// Response of [`Methods::session_focus_previous_pane`].
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct SessionFocusPreviousPaneResponse {
    /// The session's revision after this call. It is unchanged if the call changed nothing that session.view shows, unless the method's notes say otherwise.
    pub revision: u64,
}

/// Request of [`Methods::session_focus_previous_window`].
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct SessionFocusPreviousWindowRequest {
    /// The session to act on.
    pub session_id: String,
    /// Whether to go from the first window back to the last. Defaults to false.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wrap: Option<bool>,
}

/// Response of [`Methods::session_focus_previous_window`].
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct SessionFocusPreviousWindowResponse {
    /// The session's revision after this call. It is unchanged if the call changed nothing that session.view shows, unless the method's notes say otherwise.
    pub revision: u64,
}

/// Request of [`Methods::session_focus_window`].
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct SessionFocusWindowRequest {
    /// The session to act on.
    pub session_id: String,
    /// The window to make active. Focus goes to the block that was focused in it.
    pub window_id: Option<String>,
}

/// Response of [`Methods::session_focus_window`].
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct SessionFocusWindowResponse {
    /// The session's revision after this call. It is unchanged if the call changed nothing that session.view shows, unless the method's notes say otherwise.
    pub revision: u64,
}

/// Response of [`Methods::session_list`].
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct SessionListResponse {
    /// Every session on the server. New sessions go at the end, and session.move changes the order.
    pub sessions: Option<Vec<SessionListResponseSessionsItem>>,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct SessionListResponseSessionsItem {
    /// The session's label.
    pub label: String,
    /// The session's ID.
    pub session_id: String,
}

/// Request of [`Methods::session_list_blocks`].
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct SessionListBlocksRequest {
    /// The session to act on.
    pub session_id: String,
}

/// Response of [`Methods::session_list_blocks`].
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct SessionListBlocksResponse {
    /// Every block in the session, including detached blocks.
    pub blocks: Option<Vec<SessionListBlocksResponseBlocksItem>>,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct SessionListBlocksResponseBlocksItem {
    /// Why the block can't take calls or input right now, as in session.view. Left out when the block is available.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub availability: Option<SessionListBlocksResponseBlocksItemAvailability>,
    /// The block's ID.
    pub block_id: Option<String>,
    /// The creator that made the block, such as com.superlogical.terminal.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub creator_name: Option<String>,
    /// True if items can be dragged out of the block, as in session.view.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub drag: Option<bool>,
    /// What the block accepts when items are dropped on it, as in session.view.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub drop: Option<Vec<String>>,
    /// The flavor the block was made from, such as com.superlogical.terminal.shell.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub flavor: Option<String>,
    /// The host the block runs on, as the ID of a record from hosts.list, such as host:<uuid>. It is the host the block was created with. Left out when the block runs on this server.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub host: Option<String>,
    /// Identifies the machine and account the block runs as. If it equals your local server's host_id, the block sees the same files you do. Otherwise treat the block as remote.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub host_id: Option<String>,
    /// The block's label.
    pub label: String,
    /// The layer the block is in, as session.view and session.set_layer_state name it. Left out when the block is detached.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub layer_id: Option<String>,
    /// The client that owns the block. Left out when the block has no owner.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub owner: Option<String>,
    /// Whether the block is in a window: 'placed' or 'detached'. Treat a value you don't know as 'detached'.
    pub placement: String,
    /// The kinds of user interface the block presents, in the order it prefers them. 'terminal' means the block serves the terminal data stream and the methods and events a terminal renderer uses, so draw it as a terminal. More kinds may come later: skip a kind you don't know and use the first one you do. Left out when the block presents none. A server that predates this member never sends it. With such a server, decide by creator_name as before. A block may list different kinds after block_availability_changed says it is available again, so read it again then.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ui: Option<Vec<String>>,
    /// The window the block is in. Left out when the block is detached.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub window_id: Option<String>,
}

/// Why the block can't take calls or input right now, as in session.view. Left out when the block is available.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct SessionListBlocksResponseBlocksItemAvailability {
    /// The reason as a short sentence for people, such as 'the plugin crashed'. Show it as it is. It may be left out.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
    /// A short stable word that says why, such as plugin_crashed. More reasons may come later. Show a reason you don't know as it is, or show message.
    pub reason: String,
    /// When the server will next try to bring the block back by itself, as an RFC 3339 timestamp. Left out when no time is set.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retry_at: Option<String>,
    /// What the block is doing: 'starting' (calls wait for it to start) or 'unavailable' (calls fail with block_unavailable). Treat a value you don't know as 'unavailable'.
    pub state: String,
}

/// Request of [`Methods::session_list_clients`].
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct SessionListClientsRequest {
    /// The session to act on.
    pub session_id: String,
}

/// Response of [`Methods::session_list_clients`].
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct SessionListClientsResponse {
    /// The clients attached to the session, in the order they attached.
    pub clients: Option<Vec<SessionListClientsResponseClientsItem>>,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct SessionListClientsResponseClientsItem {
    /// The client's ID.
    pub client_id: Option<String>,
    /// When the client attached to this session, as an RFC 3339 timestamp.
    pub connected_at: String,
    /// When the server noticed the connection drop, as an RFC 3339 timestamp. Set only while connection_state is lost. A client that doesn't reconnect within 60 seconds leaves the session.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub connection_lost_at: Option<String>,
    /// Whether the client has a connection: connected, or lost if it dropped and the client may still reconnect. Treat a missing or unknown value as connected.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub connection_state: Option<String>,
    /// What the client says about itself, such as its name and version, for showing to people. Left out if it said nothing.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub info: Option<SessionListClientsResponseClientsItemInfo>,
    /// Who the client is, as the server identified it when it accepted the connection.
    pub principal: SessionListClientsResponseClientsItemPrincipal,
}

/// What the client says about itself, such as its name and version, for showing to people. Left out if it said nothing.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct SessionListClientsResponseClientsItemInfo {
    /// What sort of program the client is: app, cli, agent, or other. Left out if the client didn't say. Treat a kind you don't know as other.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    /// The client's label, such as studio. Two clients can share a label.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// The program's name, such as Rex.app or rex. If it is longer than 256 bytes, the server keeps only the first 256.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// What the client runs on: macos, ios, linux, windows, freebsd, web, or other. Left out if the client didn't say. Treat a platform you don't know as other.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub platform: Option<String>,
    /// The program's version, as the program prints it, such as 1.6.0. If it is longer than 256 bytes, the server keeps only the first 256.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
}

/// Who the client is, as the server identified it when it accepted the connection.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct SessionListClientsResponseClientsItemPrincipal {
    /// A readable name for the client, such as uid 501 or alice@example.com. It can be out of date or shared, so compare uid, sid, or user_id instead.
    pub display: String,
    /// The client's Unix group ID. Only for kind peer.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gid: Option<i64>,
    /// How the server identified the client: 'peer' (Unix socket credentials), 'windows_peer' (named pipe credentials), 'tailscale' (a Tailscale login), 'paired_device' (a paired device), or 'anonymous' (not identified). Show a kind you don't know by its name.
    pub kind: String,
    /// The client's Tailscale login name, usually an email address. For display only.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub login_name: Option<String>,
    /// The name of the client's Tailscale device. Only for kind tailscale.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub node: Option<String>,
    /// The route the client took to this server, for troubleshooting. Entries include 'tailscale' (built-in Tailscale), 'tailnet' and 'tailnet-serve' (the machine's own Tailscale), and 'login-server' (passed on by a login server).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path: Option<Vec<String>>,
    /// The client's process ID when it connected, for kind peer or windows_peer, if known. Process IDs are reused, so use it only for debugging.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pid: Option<i64>,
    /// The client's network address. Left out when there is none, such as on a Unix socket.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remote_addr: Option<String>,
    /// The client's Windows security identifier, which survives account renames. Only for kind windows_peer.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sid: Option<String>,
    /// The Tailscale tags of the client's device. Any tag means the client is a machine, such as a CI runner, not a person.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tags: Option<Vec<String>>,
    /// How the client first reached Rex: 'unix', 'named_pipe', 'tcp', 'tailscale', or 'pairing'. A login server passes it on unchanged. Show a transport you don't know by its name.
    pub transport: String,
    /// The client's Unix user ID. Only for kind peer.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub uid: Option<i64>,
    /// The Tailscale user ID that owns the client's device. Only for kind tailscale. Check tags before treating it as a person.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_id: Option<String>,
}

/// Request of [`Methods::session_lower_layer`].
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct SessionLowerLayerRequest {
    /// The floating layer to move back.
    pub layer_id: Option<String>,
    /// Another floating layer in the same window to place it just below. Leave it out to move it behind every other floating layer.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub relative_layer_id: Option<String>,
    /// The session to act on.
    pub session_id: String,
}

/// Response of [`Methods::session_lower_layer`].
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct SessionLowerLayerResponse {
    /// The session's revision after this call. It is unchanged if the call changed nothing that session.view shows, unless the method's notes say otherwise.
    pub revision: u64,
}

/// Request of [`Methods::session_move`].
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct SessionMoveRequest {
    /// The session to place it just before. Leave it out to move the session to the end.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub before_session_id: Option<String>,
    /// The session to move.
    pub session_id: String,
}

/// Request of [`Methods::session_move_block`].
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct SessionMoveBlockRequest {
    /// The block to place it beside. It must be placed in a window.
    pub anchor_block_id: Option<String>,
    /// The block to move. It may be detached or placed in any window.
    pub block_id: Option<String>,
    /// How to divide the anchor's space: 'horizontal' for side by side or 'vertical' for one above the other. Defaults to horizontal.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub direction: Option<String>,
    /// The fraction of the space that the before part gets, greater than 0 and less than 1. Defaults to 0.5.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ratio: Option<f64>,
    /// The session to act on.
    pub session_id: String,
    /// Where the moved block goes: 'before' for the left or top part, or 'after' for the right or bottom part. Defaults to after.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub side: Option<String>,
}

/// Response of [`Methods::session_move_block`].
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct SessionMoveBlockResponse {
    /// The split created beside the anchor.
    pub created_split_id: Option<String>,
    /// The split that held the block before the move, which the move removed. Left out if no split was removed, such as for a detached block.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub removed_split_id: Option<String>,
    /// The session's revision after this call.
    pub revision: u64,
}

/// Request of [`Methods::session_move_window`].
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct SessionMoveWindowRequest {
    /// The window to place it just before. Leave it out to move the window to the end.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub before_window_id: Option<String>,
    /// The session to act on.
    pub session_id: String,
    /// The window to move.
    pub window_id: Option<String>,
}

/// Response of [`Methods::session_move_window`].
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct SessionMoveWindowResponse {
    /// The session's revision after this call. It is unchanged if the call changed nothing that session.view shows, unless the method's notes say otherwise.
    pub revision: u64,
}

/// Request of [`Methods::session_new_block`].
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct SessionNewBlockRequest {
    /// The flavor of block to create, such as com.superlogical.terminal.shell. block_creator.list lists them.
    pub flavor: String,
    /// The host to run the block on, as the ID of a record from hosts.list, such as host:<uuid>. Leave it out to run the block on this server. The block appears in this session, and the host's server runs it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub host: Option<String>,
    /// A key of up to 128 bytes, chosen by the caller, that makes the call safe to retry. A call that repeats the key of an earlier successful call to the same method by the same principal, a short time later, creates nothing and returns the earlier response.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub idempotency_key: Option<String>,
    /// The block's label, up to 128 characters. Defaults to the flavor's short name, such as shell.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// Settings for the block's creator, in the shape of the flavor's options_schema from block_creator.list.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub options: Option<serde_json::Value>,
    /// The session to act on.
    pub session_id: String,
}

/// Response of [`Methods::session_new_block`].
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct SessionNewBlockResponse {
    /// The new block's ID. The block is detached until you place it with session.move_block.
    pub block_id: Option<String>,
    /// The session's revision. Creating a detached block doesn't change it.
    pub revision: u64,
}

/// Request of [`Methods::session_new_layer`].
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct SessionNewLayerRequest {
    /// Where the new floating layer sits, as [x, y, w, h] fractions of the window's width and height. It must fit inside the window.
    pub bounds: serde_json::Value,
    /// Whether to make the window active and focus the first new block. Defaults to false.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub focus: Option<bool>,
    /// A key of up to 128 bytes, chosen by the caller, that makes the call safe to retry. A call that repeats the key of an earlier successful call to the same method by the same principal, a short time later, creates nothing and returns the earlier response.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub idempotency_key: Option<String>,
    /// The blocks to create in the floating layer and how to arrange them. Each node holds either block, with a flavor and optional options and label, or split, with direction, before, after, and an optional ratio.
    pub layout: Option<serde_json::Value>,
    /// The session to act on.
    pub session_id: String,
    /// The window to add the floating layer to. Leave it out to use the active window.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub window_id: Option<String>,
}

/// Response of [`Methods::session_new_layer`].
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct SessionNewLayerResponse {
    /// The new blocks' IDs, in layout order: each split's before side comes ahead of its after side.
    pub block_ids: Option<Vec<Option<String>>>,
    /// The new floating layer's ID.
    pub layer_id: Option<String>,
    /// The session's revision after this call.
    pub revision: u64,
}

/// Request of [`Methods::session_new_split`].
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct SessionNewSplitRequest {
    /// The block or split whose space to split. A block ID splits that one block. A split ID puts the new blocks beside that split and everything under it. Leave it out to split the focused block of window_id, or of the active window. Don't send it with window_id.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub anchor_id: Option<String>,
    /// How to divide the anchor's space: 'horizontal' for side by side or 'vertical' for one above the other.
    pub direction: String,
    /// Whether to make the anchor's window active and focus the first new block. Defaults to false.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub focus: Option<bool>,
    /// A key of up to 128 bytes, chosen by the caller, that makes the call safe to retry. A call that repeats the key of an earlier successful call to the same method by the same principal, a short time later, creates nothing and returns the earlier response.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub idempotency_key: Option<String>,
    /// The blocks to create beside the anchor and how to arrange them. Each node holds either block, with a flavor and optional options and label, or split, with direction, before, after, and an optional ratio.
    pub layout: Option<serde_json::Value>,
    /// The fraction of the space that the before part gets, greater than 0 and less than 1. Defaults to 0.5.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ratio: Option<f64>,
    /// The session to act on.
    pub session_id: String,
    /// Where the new blocks go: 'before' for the left or top part, or 'after' for the right or bottom part.
    pub side: String,
    /// The window whose focused block to split. Send it only when anchor_id is left out.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub window_id: Option<String>,
}

/// Response of [`Methods::session_new_split`].
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct SessionNewSplitResponse {
    /// The block or split whose space was split. If the request didn't name one, this is the focused block the server used.
    pub anchor_id: Option<String>,
    /// The new blocks' IDs, in layout order: each split's before side comes ahead of its after side.
    pub block_ids: Option<Vec<Option<String>>>,
    /// The session's revision after this call.
    pub revision: u64,
    /// The IDs of the splits this call created: first the one at the anchor, then the new layout's own splits in layout order.
    pub split_ids: Option<Vec<Option<String>>>,
}

/// Request of [`Methods::session_new_window`].
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct SessionNewWindowRequest {
    /// Whether to make the new window the active window. Defaults to true. A session with no active window always makes the new one active.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub focus: Option<bool>,
    /// A key of up to 128 bytes, chosen by the caller, that makes the call safe to retry. A call that repeats the key of an earlier successful call to the same method by the same principal, a short time later, creates nothing and returns the earlier response.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub idempotency_key: Option<String>,
    /// The blocks to create in the window and how to arrange them. Required. Each node holds either block, with a flavor and optional options and label, or split, with direction, before, after, and an optional ratio.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub layout: Option<serde_json::Value>,
    /// The session to act on.
    pub session_id: String,
    /// The window's label, up to 128 characters. Leave it out for a label made from the window's ID, such as Window 89abcdef.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub window_label: Option<String>,
}

/// Response of [`Methods::session_new_window`].
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct SessionNewWindowResponse {
    /// The new blocks' IDs, in layout order: each split's before side comes ahead of its after side.
    pub block_ids: Option<Vec<Option<String>>>,
    /// The session's revision after the window was created.
    pub revision: u64,
    /// The new window's ID.
    pub window_id: Option<String>,
}

/// Request of [`Methods::session_open_items`].
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct SessionOpenItemsRequest {
    /// How to divide the opener's pane: 'horizontal' puts the new block on the right, and 'vertical' puts it below. Leave it out to divide the longer side of the pane, measured in pixels.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub direction: Option<String>,
    /// A key of up to 128 bytes, chosen by the caller, that makes the call safe to retry. A call that repeats the key of an earlier successful call to the same method by the same principal, a short time later, creates nothing and returns the earlier response.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub idempotency_key: Option<String>,
    /// The position in items of the item to show first, counting from 0. Defaults to 0. Its type decides which block opens the items.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub index: Option<i64>,
    /// The items to show, in order, from 1 to 4096 of them. A block that shows one item at a time gets only the one at index.
    pub items: Option<Vec<SessionOpenItemsRequestItemsItem>>,
    /// The block whose pane is split to make room for the new block. It must be in a window. Defaults to the focused block in the active window. A block that makes the call is always the opener, so it leaves this out.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub opener: Option<String>,
    /// The session to act on.
    pub session_id: String,
    /// The flavor to open the items with, such as com.example.table.grid. Only this flavor is tried, even if it does not claim the type. It must list open in block_creator.list. Leave it out to let the server choose.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub with: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct SessionOpenItemsRequestItemsItem {
    /// The machine that holds the item, as a host_id from block_creator.list. Leave it out for an item on the server's own machine. The server can't open items on another machine yet.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub host_id: Option<String>,
    /// What the item is: file or directory.
    pub kind: String,
    /// The media type the caller believes the item has, such as text/csv. It is only a hint. The server finds the type itself.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mime: Option<String>,
    /// The item's file name, such as report.csv, never a path. The server uses its extension to find the type. Defaults to the last part of path.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// The item's absolute path on the machine that holds it. Required for the item at index.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    /// The size in bytes. Leave it out if it is not known, as for a directory.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<i64>,
}

/// Response of [`Methods::session_open_items`].
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct SessionOpenItemsResponse {
    /// The new block that shows the items.
    pub block_id: Option<String>,
    /// The flavor of the new block, such as com.example.table.grid.
    pub flavor: String,
    /// The media type the server found for the item at index, such as text/csv, or inode/directory for a directory.
    pub mime: String,
    /// The session's revision after this call.
    pub revision: u64,
}

/// Request of [`Methods::session_own_block`].
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct SessionOwnBlockRequest {
    /// The blocks to claim. Leave it out or empty to claim every block in the session.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub block_ids: Option<Vec<Option<String>>>,
    /// How to claim them. 'take' makes the calling client the owner right away. 'request' makes it the owner only of blocks that have none, and it may get the rest when their owner gives them up or leaves. Defaults to take.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mode: Option<String>,
    /// The session to act on.
    pub session_id: String,
}

/// Response of [`Methods::session_own_block`].
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct SessionOwnBlockResponse {
    /// Each claimed block and its owner after this call.
    pub blocks: Option<Vec<SessionOwnBlockResponseBlocksItem>>,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct SessionOwnBlockResponseBlocksItem {
    /// The block's ID.
    pub block_id: Option<String>,
    /// The client that owns the block. Left out when the block has no owner.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub owner: Option<String>,
}

/// Request of [`Methods::session_raise_layer`].
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct SessionRaiseLayerRequest {
    /// The floating layer to move forward.
    pub layer_id: Option<String>,
    /// Another floating layer in the same window to place it just above. Leave it out to move it in front of every other floating layer.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub relative_layer_id: Option<String>,
    /// The session to act on.
    pub session_id: String,
}

/// Response of [`Methods::session_raise_layer`].
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct SessionRaiseLayerResponse {
    /// The session's revision after this call. It is unchanged if the call changed nothing that session.view shows, unless the method's notes say otherwise.
    pub revision: u64,
}

/// Request of [`Methods::session_resize_layer`].
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct SessionResizeLayerRequest {
    /// The layer's new position and size, as [x, y, w, h] fractions of the window's width and height. It must fit inside the window.
    pub bounds: serde_json::Value,
    /// The floating layer to move or resize.
    pub layer_id: Option<String>,
    /// The session to act on.
    pub session_id: String,
}

/// Response of [`Methods::session_resize_layer`].
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct SessionResizeLayerResponse {
    /// The session's revision after this call. It is unchanged if the call changed nothing that session.view shows, unless the method's notes say otherwise.
    pub revision: u64,
}

/// Request of [`Methods::session_resize_pane`].
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct SessionResizePaneRequest {
    /// A block on the right of the border, or below it when direction is vertical.
    pub after_block_id: Option<String>,
    /// A block on the left of the border, or above it when direction is vertical.
    pub before_block_id: Option<String>,
    /// The kind of split between the two blocks: 'horizontal' for a border between left and right, or 'vertical' for one between top and bottom.
    pub direction: String,
    /// The fraction of the split's space that the before part gets, greater than 0 and less than 1.
    pub ratio: f64,
    /// The session to act on.
    pub session_id: String,
}

/// Response of [`Methods::session_resize_pane`].
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct SessionResizePaneResponse {
    /// The session's revision after this call. It is unchanged if the call changed nothing that session.view shows, unless the method's notes say otherwise.
    pub revision: u64,
}

/// Request of [`Methods::session_set_block_label`].
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct SessionSetBlockLabelRequest {
    /// The block to relabel. Required.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub block_id: Option<String>,
    /// The new label, up to 128 characters. An empty or missing label restores a default made from the block's ID.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// The session to act on.
    pub session_id: String,
}

/// Response of [`Methods::session_set_block_label`].
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct SessionSetBlockLabelResponse {
    /// The session's revision after this call. It is unchanged if the call changed nothing that session.view shows, unless the method's notes say otherwise.
    pub revision: u64,
}

/// Request of [`Methods::session_set_label`].
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct SessionSetLabelRequest {
    /// The new label, up to 128 characters. An empty or missing label restores the label the server chose when it created the session.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// The session to act on.
    pub session_id: String,
}

/// Response of [`Methods::session_set_label`].
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct SessionSetLabelResponse {
    /// The session's revision after this call. It is unchanged if the call changed nothing that session.view shows, unless the method's notes say otherwise.
    pub revision: u64,
}

/// Request of [`Methods::session_set_layer_state`].
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct SessionSetLayerStateRequest {
    /// Whether to also raise the layer, focus the block last focused in it, and make its window active, all in one change. Needs state to be 'normal' and the layer to have a block. Defaults to false.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub focus: Option<bool>,
    /// The layer to change.
    pub layer_id: Option<String>,
    /// The session to act on.
    pub session_id: String,
    /// The state to set: 'normal' or 'minimized'.
    pub state: String,
}

/// Response of [`Methods::session_set_layer_state`].
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct SessionSetLayerStateResponse {
    /// The session's revision after this call. It is unchanged if the call changed nothing that session.view shows, unless the method's notes say otherwise.
    pub revision: u64,
}

/// Request of [`Methods::session_set_window_label`].
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct SessionSetWindowLabelRequest {
    /// The new label, up to 128 characters. An empty or missing label restores a default made from the window's ID.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// The session to act on.
    pub session_id: String,
    /// The window to relabel.
    pub window_id: Option<String>,
}

/// Response of [`Methods::session_set_window_label`].
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct SessionSetWindowLabelResponse {
    /// The session's revision after this call. It is unchanged if the call changed nothing that session.view shows, unless the method's notes say otherwise.
    pub revision: u64,
}

/// Request of [`Methods::session_swap_blocks`].
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct SessionSwapBlocksRequest {
    /// One of the two blocks to swap.
    pub block_id: Option<String>,
    /// The other block. The order of the two doesn't matter.
    pub other_block_id: Option<String>,
    /// The session to act on.
    pub session_id: String,
}

/// Response of [`Methods::session_swap_blocks`].
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct SessionSwapBlocksResponse {
    /// The session's revision after this call. It is unchanged if the call changed nothing that session.view shows, unless the method's notes say otherwise.
    pub revision: u64,
}

/// Request of [`Methods::session_transfer_window`].
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct SessionTransferWindowRequest {
    /// The window in the destination session to place it just before. Leave it out to put the window at the end.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub before_window_id: Option<String>,
    /// Whether to make the window the destination session's active window. Defaults to false. A session with no active window always makes it active.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub focus: Option<bool>,
    /// The session that holds the window.
    pub session_id: String,
    /// The session to move the window to. It must be a different session.
    pub to_session_id: String,
    /// The window to move.
    pub window_id: String,
}

/// Response of [`Methods::session_transfer_window`].
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct SessionTransferWindowResponse {
    /// The revision of the session the window left, after it left.
    pub revision: u64,
    /// The revision of the destination session, after the window arrived.
    pub to_revision: u64,
}

/// Request of [`Methods::session_view`].
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct SessionViewRequest {
    /// The session to act on.
    pub session_id: String,
}

/// Response of [`Methods::session_view`].
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct SessionViewResponse {
    /// The window the session shows. Left out when the session has no windows.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub active_window_id: Option<String>,
    /// The session's label.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// The view's revision. A larger revision is a newer view of the session, even across a server restart. It goes up by one with each change, and jumps ahead when a restarted server restores the session.
    pub revision: u64,
    /// The session's ID.
    pub session_id: Option<String>,
    /// The session's windows, in order. Rex.app shows them as tabs in this order.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub windows: Option<Vec<SessionViewResponseWindowsItem>>,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct SessionViewResponseWindowsItem {
    /// The window's focused block, which receives typing while the window is active. Left out if the window has none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub focused_block_id: Option<String>,
    /// The window's label.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// The window's layers, from back to front. The first is the tiled layer, which holds the window's layout and fills the window.
    pub layers: Option<Vec<SessionViewResponseWindowsItemLayersItem>>,
    /// The block of the tiled layer zoomed to fill the window, if any. Focus can be on it or in a floating layer. Draw it over the whole window, behind the floating layers. Layouts keep their normal sizes.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tiled_zoomed_block_id: Option<String>,
    /// The window's ID.
    pub window_id: Option<String>,
    /// The focused block, if it is zoomed to fill the window. If it equals tiled_zoomed_block_id, draw it as that field says. Otherwise it is in a floating layer, so draw it over the whole window, in front of every layer. Layouts keep their normal sizes.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub zoomed_block_id: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct SessionViewResponseWindowsItemLayersItem {
    /// The blocks in the layer, in layout order. The layout field says where each one sits.
    pub blocks: Option<Vec<SessionViewResponseWindowsItemLayersItemBlocksItem>>,
    /// Where the layer sits, as [x, y, w, h] fractions of the window's width and height.
    pub bounds: Vec<f64>,
    /// How the layer is placed: 'tiled' for the layer that fills the window, or 'floating' for a floating layer. Draw a kind you don't know as 'floating'.
    pub kind: String,
    /// The layer's ID.
    pub layer_id: Option<String>,
    /// How the layer divides its space between blocks, as a tree of splits. Null when the layer is empty.
    pub layout: Option<SessionViewResponseWindowsItemLayersItemLayout>,
    /// How the layer is presented: 'minimized' means don't draw it, though its blocks keep running, and only a floating layer can be minimized. Left out for a normal layer. Draw a state you don't know as normal.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub state: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct SessionViewResponseWindowsItemLayersItemBlocksItem {
    /// Why the block can't take calls or input right now, with a reason and a retry time. Left out when the block is available. Show the block in its place either way.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub availability: Option<SessionViewResponseWindowsItemLayersItemBlocksItemAvailability>,
    /// The block's ID.
    pub block_id: Option<String>,
    /// The creator that made the block, such as com.superlogical.terminal.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub creator_name: Option<String>,
    /// True if items can be dragged out of the block. Call its drag method at the cell where a drag starts. Left out when they can't, and by older servers. Read it again after block_availability_changed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub drag: Option<bool>,
    /// What the block accepts when items are dropped on it with its drop method. An entry without a slash is a kind of item, such as file or directory. An entry with a slash is a media type, such as text/plain. Skip entries you don't recognize. Left out when the block accepts no drops, and by older servers. Read it again after block_availability_changed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub drop: Option<Vec<String>>,
    /// The flavor the block was made from, such as com.superlogical.terminal.shell.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub flavor: Option<String>,
    /// The host the block runs on, as the ID of a record from hosts.list, such as host:<uuid>. It is the host the block was created with. Left out when the block runs on this server.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub host: Option<String>,
    /// Identifies the machine and account the block runs as. If it equals your local server's host_id, the block sees the same files you do. Otherwise treat the block as remote.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub host_id: Option<String>,
    /// The block's label.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// The client that owns the block. Left out when the block has no owner.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub owner: Option<String>,
    /// The kinds of user interface the block presents, in the order it prefers them. 'terminal' means the block serves the terminal data stream and the methods and events a terminal renderer uses, so draw it as a terminal. More kinds may come later: skip a kind you don't know and use the first one you do. Left out when the block presents none. A server that predates this member never sends it. With such a server, decide by creator_name as before. A block may list different kinds after block_availability_changed says it is available again, so read it again then.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ui: Option<Vec<String>>,
}

/// Why the block can't take calls or input right now, with a reason and a retry time. Left out when the block is available. Show the block in its place either way.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct SessionViewResponseWindowsItemLayersItemBlocksItemAvailability {
    /// The reason as a short sentence for people, such as 'the plugin crashed'. Show it as it is. It may be left out.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
    /// A short stable word that says why, such as plugin_crashed. More reasons may come later. Show a reason you don't know as it is, or show message.
    pub reason: String,
    /// When the server will next try to bring the block back by itself, as an RFC 3339 timestamp. Left out when no time is set.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retry_at: Option<String>,
    /// What the block is doing: 'starting' (calls wait for it to start) or 'unavailable' (calls fail with block_unavailable). Treat a value you don't know as 'unavailable'.
    pub state: String,
}

/// How the layer divides its space between blocks, as a tree of splits. Null when the layer is empty.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct SessionViewResponseWindowsItemLayersItemLayout {
    /// The block at this node. Set only when split isn't.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub block_id: Option<String>,
    /// Where this node sits, as [x, y, w, h] fractions of the window's width and height.
    pub rect: Vec<f64>,
    /// How this node divides in two. Set only when block_id isn't.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub split: Option<SessionViewResponseWindowsItemLayersItemLayoutSplit>,
}

/// How this node divides in two. Set only when block_id isn't.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct SessionViewResponseWindowsItemLayersItemLayoutSplit {
    /// The node on the right or bottom.
    pub after: serde_json::Value,
    /// The node on the left or top.
    pub before: serde_json::Value,
    /// How the space is divided: 'horizontal' puts before on the left and after on the right, and 'vertical' puts before above after. Draw a direction you don't know as 'horizontal'.
    pub direction: String,
    /// The fraction of the space that before gets, between 0 and 1.
    pub ratio: f64,
    /// The split's ID. It stays the same while the split exists, so you can match splits across views.
    pub split_id: Option<String>,
}

/// Request of [`Methods::session_zoom_block`].
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct SessionZoomBlockRequest {
    /// The block to zoom. It takes focus, and its window becomes active. Leave it out to use the focused block of window_id, or of the active window.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub block_id: Option<String>,
    /// The session to act on.
    pub session_id: String,
    /// A window whose focused block to zoom. The active window doesn't change. Send it only when block_id is left out.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub window_id: Option<String>,
    /// Set true to zoom or false to restore the layout. Leave it out to switch between the two.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub zoom: Option<bool>,
}

/// Response of [`Methods::session_zoom_block`].
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct SessionZoomBlockResponse {
    /// The block this call zoomed or restored. If the request didn't name one, this is the focused block the server used.
    pub block_id: Option<String>,
    /// The session's revision after this call. It is unchanged if the call changed nothing that session.view shows.
    pub revision: u64,
    /// Whether the block is zoomed after this call.
    pub zoomed: bool,
}

/// Request of [`Methods::target_complete`].
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct TargetCompleteRequest {
    /// Where the caller is. Only the caller's session is used, found from block_id or session_id as in target.resolve. Without scope.session, windows and blocks come from that session.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub context: Option<TargetCompleteRequestContext>,
    /// What to complete: session, window, block, or client, with the same rules as in target.resolve. Completions come back in this order.
    pub kinds: Option<Vec<String>>,
    /// The text typed so far. It matches the start of labels (ignoring case), window positions, and short IDs. An empty prefix matches everything.
    pub prefix: String,
    /// Limits completion to one session, or block completion to one window, as in target.resolve.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scope: Option<TargetCompleteRequestScope>,
}

/// Where the caller is. Only the caller's session is used, found from block_id or session_id as in target.resolve. Without scope.session, windows and blocks come from that session.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct TargetCompleteRequestContext {
    /// The caller's block, such as the terminal a script runs in. The session that holds it is the caller's session, even if session_id names another. In target.resolve, empty block and window queries default to it and its window.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub block_id: Option<String>,
    /// The caller's own client. In target.resolve, an empty client query selects it if it's among the clients searched.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub client_id: Option<String>,
    /// The caller's session. It's used only when block_id is left out or no longer names an open block. Without scope.session, windows and blocks are searched only in the caller's session, and an empty session query selects it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub session_id: Option<String>,
}

/// Limits completion to one session, or block completion to one window, as in target.resolve.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct TargetCompleteRequestScope {
    /// The session to search in, named by ID, label, or the end of its ID. The full ID of a block, such as $REX_BLOCK, names the session that holds it. A client search then covers only clients attached to it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub session: Option<String>,
    /// The window to search in, named by ID, label, position, or the end of its ID. Allowed only when kinds is just block.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub window: Option<String>,
}

/// Response of [`Methods::target_complete`].
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct TargetCompleteResponse {
    /// Every match, grouped by kind in the order of kinds. Empty if nothing matches or a scope doesn't resolve.
    pub completions: Option<Vec<TargetCompleteResponseCompletionsItem>>,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct TargetCompleteResponseCompletionsItem {
    /// What value is: 'label', 'ordinal' (a window position), or 'id' (a short ID, the last six hexadecimal digits of an ID).
    pub form: String,
    /// The session, window, block, or client that value names.
    pub target: TargetCompleteResponseCompletionsItemTarget,
    /// The text to offer, such as a label, a window position, or a short ID.
    pub value: String,
}

/// The session, window, block, or client that value names.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct TargetCompleteResponseCompletionsItemTarget {
    /// The block's ID. Set only for blocks.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub block_id: Option<String>,
    /// The client's ID. Set only for clients.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub client_id: Option<String>,
    /// What this is: session, window, block, or client. Skip a candidate whose kind you don't know.
    pub kind: String,
    /// Its label, or an empty string if it has none.
    pub label: String,
    /// The layer that holds the block, as session.view and session.set_layer_state name it. Left out for everything but blocks, and for detached blocks.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub layer_id: Option<String>,
    /// A window's position in its session, counting from 1, in the order session.view lists windows. Left out for everything else.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ordinal: Option<i64>,
    /// The session's ID, or the ID of the session that holds the window or block. Left out for a client.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub session_id: Option<String>,
    /// Where it is, for showing to a person, such as 'window 2' or 'detached'. For a client, the program, such as 'Rex.app 1.6.0'. May be empty. Don't parse it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r#where: Option<String>,
    /// The window's ID, or the ID of the window that holds the block. Left out for sessions, clients, and detached blocks.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub window_id: Option<String>,
}

/// Request of [`Methods::target_resolve`].
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct TargetResolveRequest {
    /// Where the caller is, such as the terminal a script runs in. IDs in it that no longer exist are ignored.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub context: Option<TargetResolveRequestContext>,
    /// What each query may name: session, window, block, or client. List each kind once, and list client only on its own.
    pub kinds: Option<Vec<String>>,
    /// The names to look up. Each is a full ID, a label, a window position, the end of an ID, or an empty string for the default. When kinds includes session but not block, the full ID of a block names the session that holds it.
    pub queries: Option<Vec<String>>,
    /// Limits the search to one session, or a block search to one window. Not allowed when kinds includes session.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scope: Option<TargetResolveRequestScope>,
}

/// Where the caller is, such as the terminal a script runs in. IDs in it that no longer exist are ignored.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct TargetResolveRequestContext {
    /// The caller's block, such as the terminal a script runs in. The session that holds it is the caller's session, even if session_id names another. In target.resolve, empty block and window queries default to it and its window.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub block_id: Option<String>,
    /// The caller's own client. In target.resolve, an empty client query selects it if it's among the clients searched.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub client_id: Option<String>,
    /// The caller's session. It's used only when block_id is left out or no longer names an open block. Without scope.session, windows and blocks are searched only in the caller's session, and an empty session query selects it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub session_id: Option<String>,
}

/// Limits the search to one session, or a block search to one window. Not allowed when kinds includes session.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct TargetResolveRequestScope {
    /// The session to search in, named by ID, label, or the end of its ID. The full ID of a block, such as $REX_BLOCK, names the session that holds it. A client search then covers only clients attached to it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub session: Option<String>,
    /// The window to search in, named by ID, label, position, or the end of its ID. Allowed only when kinds is just block.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub window: Option<String>,
}

/// Response of [`Methods::target_resolve`].
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct TargetResolveResponse {
    /// One result for each query, in the same order as queries.
    pub results: Option<Vec<TargetResolveResponseResultsItem>>,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct TargetResolveResponseResultsItem {
    /// When status is ambiguous, the choices for a person to pick from. Check each one's kind.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub candidates: Option<Vec<TargetResolveResponseResultsItemCandidatesItem>>,
    /// The query this result answers, exactly as sent.
    pub query: String,
    /// Why the query didn't resolve, for showing to a person. May be empty.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    /// Whether the query matched: 'resolved' for one thing, 'not_found' for nothing, or 'ambiguous' for several. Treat a value you don't know as 'not_found'.
    pub status: String,
    /// What the query matched. Set only when status is resolved.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target: Option<TargetResolveResponseResultsItemTarget>,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct TargetResolveResponseResultsItemCandidatesItem {
    /// The block's ID. Set only for blocks.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub block_id: Option<String>,
    /// The client's ID. Set only for clients.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub client_id: Option<String>,
    /// What this is: session, window, block, or client. Skip a candidate whose kind you don't know.
    pub kind: String,
    /// Its label, or an empty string if it has none.
    pub label: String,
    /// The layer that holds the block, as session.view and session.set_layer_state name it. Left out for everything but blocks, and for detached blocks.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub layer_id: Option<String>,
    /// A window's position in its session, counting from 1, in the order session.view lists windows. Left out for everything else.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ordinal: Option<i64>,
    /// The session's ID, or the ID of the session that holds the window or block. Left out for a client.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub session_id: Option<String>,
    /// Where it is, for showing to a person, such as 'window 2' or 'detached'. For a client, the program, such as 'Rex.app 1.6.0'. May be empty. Don't parse it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r#where: Option<String>,
    /// The window's ID, or the ID of the window that holds the block. Left out for sessions, clients, and detached blocks.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub window_id: Option<String>,
}

/// What the query matched. Set only when status is resolved.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct TargetResolveResponseResultsItemTarget {
    /// The block's ID. Set only for blocks.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub block_id: Option<String>,
    /// The client's ID. Set only for clients.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub client_id: Option<String>,
    /// What this is: session, window, block, or client. Skip a candidate whose kind you don't know.
    pub kind: String,
    /// Its label, or an empty string if it has none.
    pub label: String,
    /// The layer that holds the block, as session.view and session.set_layer_state name it. Left out for everything but blocks, and for detached blocks.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub layer_id: Option<String>,
    /// A window's position in its session, counting from 1, in the order session.view lists windows. Left out for everything else.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ordinal: Option<i64>,
    /// The session's ID, or the ID of the session that holds the window or block. Left out for a client.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub session_id: Option<String>,
    /// Where it is, for showing to a person, such as 'window 2' or 'detached'. For a client, the program, such as 'Rex.app 1.6.0'. May be empty. Don't parse it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r#where: Option<String>,
    /// The window's ID, or the ID of the window that holds the block. Left out for sessions, clients, and detached blocks.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub window_id: Option<String>,
}
