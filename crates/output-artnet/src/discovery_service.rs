//! Bounded, interface-explicit Art-Net 4 node discovery.
//!
//! Discovery uses ArtPoll broadcast on UDP/6454 and listens for ArtPollReply
//! packets on the selected interface. ArtDmx output remains a separate unicast
//! path. The caller must provide the interface IPv4 address and its broadcast
//! address; this module never guesses a network interface or subnet mask.

use std::{
    collections::BTreeMap,
    io,
    net::{Ipv4Addr, SocketAddrV4, UdpSocket},
    time::{Duration, Instant},
};

use crate::{
    encode_artpoll, parse_artpoll_reply, ArtNetDiscoveryError, ArtNetNode, ARTNET_PORT,
};

const MAX_POLL_TIMEOUT: Duration = Duration::from_secs(5);
const MIN_POLL_TIMEOUT: Duration = Duration::from_millis(100);
const RECEIVE_SLICE: Duration = Duration::from_millis(100);
const MAX_REPLY_PACKET: usize = 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ArtNetDiscoveryConfig {
    /// IPv4 address assigned to the selected local network interface.
    pub interface_ip: Ipv4Addr,
    /// Directed broadcast for that interface, or 255.255.255.255.
    pub broadcast_ip: Ipv4Addr,
    /// Total time to collect replies after sending the poll.
    pub timeout: Duration,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ArtNetDiscoveryServiceError {
    InvalidConfiguration(&'static str),
    Socket(String),
    Send(String),
}

impl ArtNetDiscoveryConfig {
    pub fn validate(&self) -> Result<(), ArtNetDiscoveryServiceError> {
        if self.interface_ip.is_unspecified()
            || self.interface_ip.is_broadcast()
            || self.interface_ip.is_multicast()
        {
            return Err(ArtNetDiscoveryServiceError::InvalidConfiguration(
                "interface_ip must be a concrete unicast IPv4 address",
            ));
        }
        if self.broadcast_ip.is_unspecified() || self.broadcast_ip.is_multicast() {
            return Err(ArtNetDiscoveryServiceError::InvalidConfiguration(
                "broadcast_ip must be an IPv4 broadcast address",
            ));
        }
        if self.timeout < MIN_POLL_TIMEOUT || self.timeout > MAX_POLL_TIMEOUT {
            return Err(ArtNetDiscoveryServiceError::InvalidConfiguration(
                "timeout must be between 100 and 5000 milliseconds",
            ));
        }
        Ok(())
    }
}

/// Poll one explicitly selected interface and return unique responding nodes.
///
/// Nodes are de-duplicated by MAC address and BindIndex (Art-Net 4 can expose
/// multiple logical interfaces for a physical node). Invalid or unrelated UDP
/// packets are ignored. Socket setup/send errors are returned to the caller.
pub fn discover_artnet_nodes(
    config: ArtNetDiscoveryConfig,
) -> Result<Vec<ArtNetNode>, ArtNetDiscoveryServiceError> {
    config.validate()?;

    let socket = UdpSocket::bind(SocketAddrV4::new(config.interface_ip, ARTNET_PORT))
        .map_err(|error| ArtNetDiscoveryServiceError::Socket(socket_error_message(error)))?;
    socket
        .set_broadcast(true)
        .map_err(|error| ArtNetDiscoveryServiceError::Socket(socket_error_message(error)))?;

    let destination = SocketAddrV4::new(config.broadcast_ip, ARTNET_PORT);
    socket
        .send_to(&encode_artpoll(), destination)
        .map_err(|error| ArtNetDiscoveryServiceError::Send(socket_error_message(error)))?;

    let deadline = Instant::now() + config.timeout;
    let mut packet = [0u8; MAX_REPLY_PACKET];
    let mut nodes: BTreeMap<([u8; 6], u8), ArtNetNode> = BTreeMap::new();

    loop {
        let now = Instant::now();
        if now >= deadline {
            break;
        }
        let remaining = deadline.saturating_duration_since(now);
        let read_timeout = remaining.min(RECEIVE_SLICE);
        socket
            .set_read_timeout(Some(read_timeout))
            .map_err(|error| ArtNetDiscoveryServiceError::Socket(socket_error_message(error)))?;

        match socket.recv_from(&mut packet) {
            Ok((length, source)) => {
                let source_ip = match source.ip() {
                    std::net::IpAddr::V4(ip) => ip,
                    std::net::IpAddr::V6(_) => continue,
                };
                if let Ok(node) = parse_artpoll_reply(&packet[..length], source_ip) {
                    let key = (node.mac_address, node.bind_index.unwrap_or(0));
                    nodes.insert(key, node);
                }
            }
            Err(error)
                if error.kind() == io::ErrorKind::WouldBlock
                    || error.kind() == io::ErrorKind::TimedOut => {}
            Err(error) => {
                return Err(ArtNetDiscoveryServiceError::Socket(socket_error_message(error)));
            }
        }
    }

    Ok(nodes.into_values().collect())
}

fn socket_error_message(error: io::Error) -> String {
    format!("{error} (Art-Net discovery listens on UDP/{ARTNET_PORT}; close conflicting Art-Net applications or select another host)")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn config() -> ArtNetDiscoveryConfig {
        ArtNetDiscoveryConfig {
            interface_ip: Ipv4Addr::new(192, 168, 1, 10),
            broadcast_ip: Ipv4Addr::new(192, 168, 1, 255),
            timeout: Duration::from_secs(1),
        }
    }

    #[test]
    fn accepts_explicit_interface_and_broadcast() {
        assert!(config().validate().is_ok());
    }

    #[test]
    fn rejects_unspecified_multicast_and_invalid_interface_addresses() {
        let mut invalid = config();
        invalid.interface_ip = Ipv4Addr::UNSPECIFIED;
        assert!(invalid.validate().is_err());

        let mut invalid = config();
        invalid.interface_ip = Ipv4Addr::new(224, 0, 0, 1);
        assert!(invalid.validate().is_err());

        let mut invalid = config();
        invalid.broadcast_ip = Ipv4Addr::new(224, 0, 0, 251);
        assert!(invalid.validate().is_err());

        let mut invalid = config();
        invalid.broadcast_ip = Ipv4Addr::UNSPECIFIED;
        assert!(invalid.validate().is_err());
    }

    #[test]
    fn enforces_bounded_discovery_timeout() {
        let mut invalid = config();
        invalid.timeout = Duration::from_millis(99);
        assert!(invalid.validate().is_err());

        let mut invalid = config();
        invalid.timeout = Duration::from_millis(5001);
        assert!(invalid.validate().is_err());
    }
}
