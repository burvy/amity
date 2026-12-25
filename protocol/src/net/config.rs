use std::net::{IpAddr, Ipv4Addr, SocketAddr};

/// Shared physics timestep between server and client
pub const TIMESTEP: f64 = 1.0 / 20.0;

/// Where the server listens. Only this machine can reach it: players connect to the site
/// (`SERVER_PATH`), which passes their messages on to this address.
///
/// The client also names this address in its connect token, which the server checks.
pub const SERVER_ADDR: SocketAddr = SocketAddr::new(IpAddr::V4(Ipv4Addr::LOCALHOST), 5001);

/// The address on the site that leads to this server
pub const SERVER_PATH: &str = "/projects/amity/play";
