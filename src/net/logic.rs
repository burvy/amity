use amity_protocol::net::config::SERVER_ADDR;
use bevy::prelude::*;
use lightyear::{
    netcode::{client_plugin::NetcodeConfig, Key, NetcodeClient},
    prelude::{
        client::{ClientConfig, InputTimelineConfig},
        *,
    },
    websocket::client::WebSocketClientIo,
};

use super::config::{CLIENT_TIMEOUT_SECS, JITTER_MARGIN, MAX_ROLLBACK_TICKS};

/// The server's address in a browser: the site this page came from, so the same build
/// works on burvy.dev and on a site running on this machine
#[cfg(target_family = "wasm")]
fn server_url() -> String {
    use amity_protocol::net::config::SERVER_PATH;
    let location = web_sys::window().expect("a browser has a window").location();
    let scheme = match location.protocol().as_deref() {
        Ok("https:") => "wss",
        _ => "ws",
    };
    let host = location.host().unwrap_or_default();
    format!("{scheme}://{host}{SERVER_PATH}")
}

/// The server's address in a desktop build: straight to the server on this machine in
/// dev-local, burvy.dev otherwise
#[cfg(not(target_family = "wasm"))]
fn server_url() -> String {
    #[cfg(feature = "dev-local")]
    return format!("ws://{SERVER_ADDR}");
    #[cfg(not(feature = "dev-local"))]
    return format!("wss://burvy.dev{}", amity_protocol::net::config::SERVER_PATH);
}

/// Handles web handshake and creating a connection to the server
pub fn connect(mut cmds: Commands) -> Result {
    let auth = Authentication::Manual {
        server_addr: SERVER_ADDR,
        // TODO: Let server assign the client id
        client_id: getrandom::u64()?,
        private_key: Key::default(),
        protocol_id: 0,
    };

    let client = cmds
        .spawn((
            Client,
            PeerAddr(SERVER_ADDR),
            Link::default(),
            ReplicationReceiver,
            NetcodeClient::new(
                auth,
                NetcodeConfig {
                    client_timeout_secs: CLIENT_TIMEOUT_SECS, // controls timeout
                    ..default()
                },
            )?,
            WebSocketClientIo::from_url(ClientConfig::default(), server_url()),
        ))
        .id();

    cmds.trigger(Connect { entity: client });
    Ok(())
}

/// Turns on prediction, and sets how far ahead of the server our inputs run.
/// Both are app-wide (there's one local timeline), so they're resources
pub fn prediction_resources() -> (PredictionManager, InputTimelineConfig) {
    let mut prediction = PredictionManager::default();
    prediction.rollback_policy.max_rollback_ticks = MAX_ROLLBACK_TICKS;
    (
        prediction,
        InputTimelineConfig::default().with_sync_config(SyncConfig {
            jitter_margin: JITTER_MARGIN,
            ..default()
        }),
    )
}
