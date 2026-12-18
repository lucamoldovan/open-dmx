//! Art-Net 4 ArtDmx output. Application and protocol universe IDs are separate.
//! ArtDmx is sent to a configured unicast destination; broadcast output is not used.

pub mod discovery;
pub mod discovery_service;
pub use discovery::{encode_artpoll, parse_artpoll_reply, ArtNetDiscoveryError, ArtNetNode};
pub use discovery_service::{
    discover_artnet_nodes, ArtNetDiscoveryConfig, ArtNetDiscoveryServiceError,
};

use std::{collections::{BTreeMap, BTreeSet}, net::{SocketAddr, UdpSocket}};
use open_dmx_domain::{DmxFrame, UniverseId};
use open_dmx_output_api::{DriverCapabilities, DriverHealth, DriverState, OutputDriver, OutputError, UniverseLimit};

pub const ARTNET_UDP_PORT: u16 = 6454;
pub const ARTNET_PROTOCOL_VERSION: u16 = 14;
pub const ARTDMX_HEADER_LENGTH: usize = 18;

#[derive(Debug, Clone)]
pub struct ArtNetConfig {
    pub target: SocketAddr,
    pub universe_map: BTreeMap<UniverseId, u16>,
    pub physical: u8,
    pub use_sequence: bool,
}

impl ArtNetConfig {
    pub fn validate(&self) -> Result<(), String> {
        if self.target.port() != ARTNET_UDP_PORT {
            return Err(format!("Art-Net uses UDP port {ARTNET_UDP_PORT}"));
        }
        if !self.target.is_ipv4() {
            return Err("This Art-Net adapter currently supports IPv4 targets only".into());
        }
        if matches!(self.target, SocketAddr::V4(address) if
            address.ip().is_unspecified() || address.ip().is_broadcast() || address.ip().is_multicast()
        ) {
            return Err("Art-Net 4 ArtDmx output must use a concrete unicast target".into());
        }
        if self.universe_map.is_empty() {
            return Err("at least one Art-Net universe mapping is required".into());
        }
        let mut seen = BTreeSet::new();
        for (application_universe, address) in &self.universe_map {
            if application_universe.0 == 0 {
                return Err("application universe IDs start at 1".into());
            }
            if *address > 0x7fff { return Err(format!("Art-Net Port-Address {address} exceeds 15 bits")); }
            if !seen.insert(*address) { return Err(format!("duplicate Art-Net Port-Address {address}")); }
        }
        Ok(())
    }
}

pub fn encode_artdmx(port_address: u16, sequence: u8, physical: u8, frame: &DmxFrame) -> Result<Vec<u8>, String> {
    if port_address > 0x7fff { return Err("Art-Net Port-Address must fit in 15 bits".into()); }
    let mut packet = Vec::with_capacity(ARTDMX_HEADER_LENGTH + 512);
    packet.extend_from_slice(b"Art-Net\0");
    packet.extend_from_slice(&0x5000u16.to_le_bytes());
    packet.extend_from_slice(&ARTNET_PROTOCOL_VERSION.to_be_bytes());
    packet.push(sequence);
    packet.push(physical);
    packet.push((port_address & 0xff) as u8);
    packet.push(((port_address >> 8) & 0x7f) as u8);
    packet.extend_from_slice(&512u16.to_be_bytes());
    packet.extend_from_slice(frame.slots());
    Ok(packet)
}

pub struct ArtNetOutput {
    config: ArtNetConfig,
    socket: Option<UdpSocket>,
    sequence: u8,
    state: DriverState,
    last_error: Option<String>,
}

impl ArtNetOutput {
    pub fn new(config: ArtNetConfig) -> Result<Self, String> {
        config.validate()?;
        Ok(Self { config, socket: None, sequence: 0, state: DriverState::Stopped, last_error: None })
    }
    fn next_sequence(&mut self) -> u8 {
        if !self.config.use_sequence { return 0; }
        self.sequence = if self.sequence >= 255 { 1 } else { self.sequence + 1 };
        self.sequence
    }
}

impl OutputDriver for ArtNetOutput {
    fn capabilities(&self) -> DriverCapabilities {
        DriverCapabilities { output: true, input: false, rdm: false, universe_limit: UniverseLimit::Limited(self.config.universe_map.len()) }
    }
    fn start(&mut self) -> Result<(), OutputError> {
        if self.socket.is_some() { return Err(OutputError::AlreadyRunning); }
        let socket = UdpSocket::bind("0.0.0.0:0").map_err(|e| OutputError::DriverFault(e.to_string()))?;
        self.socket = Some(socket);
        self.state = DriverState::Running;
        self.last_error = None;
        Ok(())
    }
    fn submit_frame(&mut self, universe: UniverseId, frame: DmxFrame) -> Result<(), OutputError> {
        let address = *self.config.universe_map.get(&universe)
            .ok_or_else(|| OutputError::DriverFault(format!("application universe {} has no Art-Net mapping", universe.0)))?;
        let sequence = self.next_sequence();
        let packet = encode_artdmx(address, sequence, self.config.physical, &frame).map_err(OutputError::DriverFault)?;
        let socket = self.socket.as_ref().ok_or(OutputError::NotRunning)?;
        match socket.send_to(&packet, self.config.target) {
            Ok(bytes) if bytes == packet.len() => {
                self.state = DriverState::Running;
                self.last_error = None;
                Ok(())
            },
            Ok(bytes) => {
                let message = format!("incomplete Art-Net datagram: sent {bytes} of {} bytes", packet.len());
                self.last_error = Some(message.clone());
                self.state = DriverState::Faulted;
                Err(OutputError::DriverFault(message))
            }
            Err(error) => {
                self.last_error = Some(error.to_string());
                self.state = DriverState::Faulted;
                Err(OutputError::DriverFault(error.to_string()))
            }
        }
    }
    fn health(&self) -> DriverHealth { DriverHealth { state: self.state, last_error: self.last_error.clone() } }
    fn stop(&mut self) -> Result<(), OutputError> {
        self.socket = None;
        self.state = DriverState::Stopped;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn packet_has_correct_artdmx_header_and_full_frame() {
        let mut frame = DmxFrame::new(); frame.set(1, 0x12).unwrap(); frame.set(512, 0xFE).unwrap();
        let packet = encode_artdmx(0x1234, 7, 2, &frame).unwrap();
        assert_eq!(&packet[0..8], b"Art-Net\0");
        assert_eq!(&packet[8..10], &[0x00, 0x50]);
        assert_eq!(&packet[10..12], &[0x00, 0x0e]);
        assert_eq!(packet[12], 7); assert_eq!(packet[13], 2);
        assert_eq!(packet[14], 0x34); assert_eq!(packet[15], 0x12);
        assert_eq!(&packet[16..18], &[0x02, 0x00]);
        assert_eq!(packet.len(), ARTDMX_HEADER_LENGTH + 512);
        assert_eq!(packet[18], 0x12); assert_eq!(packet[18 + 511], 0xFE);
    }
    #[test]
    fn rejects_duplicate_addresses_and_broadcast_destinations() {
        let mut map = BTreeMap::new(); map.insert(UniverseId(1), 7); map.insert(UniverseId(2), 7);
        let duplicate = ArtNetConfig { target: "127.0.0.1:6454".parse().unwrap(), universe_map: map, physical: 0, use_sequence: true };
        assert!(duplicate.validate().unwrap_err().contains("duplicate"));
        let broadcast = ArtNetConfig { target: "255.255.255.255:6454".parse().unwrap(), universe_map: BTreeMap::new(), physical: 0, use_sequence: false };
        assert!(broadcast.validate().unwrap_err().contains("unicast"));
        let unspecified = ArtNetConfig { target: "0.0.0.0:6454".parse().unwrap(), universe_map: BTreeMap::from([(UniverseId(1), 0)]), physical: 0, use_sequence: false };
        assert!(unspecified.validate().unwrap_err().contains("unicast"));
        let multicast = ArtNetConfig { target: "239.1.2.3:6454".parse().unwrap(), universe_map: BTreeMap::from([(UniverseId(1), 0)]), physical: 0, use_sequence: false };
        assert!(multicast.validate().unwrap_err().contains("unicast"));
        let zero_app_universe = ArtNetConfig {
            target: "127.0.0.1:6454".parse().unwrap(),
            universe_map: BTreeMap::from([(UniverseId(0), 0)]),
            physical: 0,
            use_sequence: false,
        };
        assert!(zero_app_universe.validate().unwrap_err().contains("start at 1"));
        let ipv6 = ArtNetConfig { target: "[::1]:6454".parse().unwrap(), universe_map: BTreeMap::new(), physical: 0, use_sequence: false };
        assert!(ipv6.validate().unwrap_err().contains("IPv4"));
        assert!(encode_artdmx(0x8000, 0, 0, &DmxFrame::new()).is_err());
    }
    #[test]
    fn rejects_empty_universe_mapping() {
        let config = ArtNetConfig {
            target: "127.0.0.1:6454".parse().unwrap(),
            universe_map: BTreeMap::new(),
            physical: 0,
            use_sequence: false,
        };
        assert!(config.validate().unwrap_err().contains("at least one"));
    }

    #[test]
    fn maps_application_ids_independently_of_artnet_port_addresses() {
        let mut map = BTreeMap::new(); map.insert(UniverseId(100), 0x1234);
        let config = ArtNetConfig { target: "127.0.0.1:6454".parse().unwrap(), universe_map: map, physical: 0, use_sequence: false };
        assert!(config.validate().is_ok());
    }
}
