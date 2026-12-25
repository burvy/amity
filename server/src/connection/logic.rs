use amity_protocol::{
    net::config::SERVER_ADDR,
    player::definition::PlayerMarker,
};
use bevy::prelude::*;
use lightyear::prelude::*;
use lightyear::{
    connection::{client::Connected, client_of::ClientOf, server::Start},
    netcode::{server_plugin::NetcodeConfig, NetcodeServer},
    websocket::server::{ServerConfig, WebSocketServerIo},
};

use super::config::{CLIENT_TIMEOUT_SECS, HEARTBEAT_SECS};

/// Opens the server for connections
pub fn start_server(mut cmds: Commands) -> Result {
    let server = cmds
        .spawn((
            NetcodeServer::new(NetcodeConfig {
                client_timeout_secs: CLIENT_TIMEOUT_SECS,
                // clients name this address in their connect token
                additional_expected_addresses: vec![SERVER_ADDR],
                ..default()
            }),
            LocalAddr(SERVER_ADDR),
            // no encryption: only the site on this machine connects here
            WebSocketServerIo {
                config: ServerConfig::builder()
                    .with_bind_address(SERVER_ADDR)
                    .with_no_encryption(),
            },
        ))
        .id();

    cmds.trigger(Start { entity: server });
    Ok(())
}

/// Logging function to show connected things every minute
pub fn heartbeat(
    clients: Query<(), (With<ClientOf>, With<Connected>)>,
    senders: Query<(), With<ReplicationSender>>,
    players: Query<(), With<PlayerMarker>>,
    time: Res<Time>,
    mut next: Local<f32>,
) {
    if time.elapsed_secs() < *next {
        return;
    }

    *next = time.elapsed_secs() + HEARTBEAT_SECS;
    info!(
        "clients: {}, senders: {}, players: {}",
        clients.iter().count(),
        senders.iter().count(),
        players.iter().count(),
    )
}
