//! ANSI E1.31-2018 (sACN) output adapter with explicit universe mapping.

use std::{collections::{BTreeMap, BTreeSet}, net::{IpAddr, Ipv4Addr, SocketAddr}};
use open_dmx_domain::{DmxFrame, UniverseId};
use open_dmx_output_api::{DriverCapabilities, DriverHealth, DriverState, OutputDriver, OutputError, UniverseLimit};
use sacn::source::SacnSource;
use uuid::Uuid;
use if_addrs::{IfAddr, IfOperStatus};


#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LocalIpv4Address {
    pub ip: Ipv4Addr,
    pub netmask: Ipv4Addr,
    pub broadcast: Option<Ipv4Addr>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LocalNetworkInterface {
    pub name: String,
    pub index: Option<u32>,
    pub ipv4_addresses: Vec<LocalIpv4Address>,
    pub is_loopback: bool,
    pub is_up: bool,
    pub is_point_to_point: bool,
    pub mac_address: Option<String>,
}

/// Enumerate host interfaces with IPv4 addresses, including their subnet masks
/// and directed-broadcast addresses for explicit Art-Net interface selection.
pub fn list_local_network_interfaces() -> Result<Vec<LocalNetworkInterface>, String> {
    let interfaces = if_addrs::get_if_addrs()
        .map_err(|error| format!("Could not enumerate network interfaces: {error}"))?;
    let mut grouped: BTreeMap<String, LocalNetworkInterface> = BTreeMap::new();

    for interface in interfaces {
        let is_loopback = interface.is_loopback();
        let is_up = interface.oper_status == IfOperStatus::Up;
        let is_point_to_point = interface.is_p2p();
        let index = interface.index;
        let mac_address = interface.mac_addr().map(|address| address.to_string());
        let name = interface.name;

        if let IfAddr::V4(address) = interface.addr {
            let entry = grouped.entry(name.clone()).or_insert_with(|| LocalNetworkInterface {
                name,
                index,
                ipv4_addresses: Vec::new(),
                is_loopback,
                is_up,
                is_point_to_point,
                mac_address,
            });
            entry.ipv4_addresses.push(LocalIpv4Address {
                ip: address.ip,
                netmask: address.netmask,
                broadcast: address.broadcast,
            });
        }
    }

    Ok(grouped.into_values().collect())
}

pub const SACN_MIN_UNIVERSE: u16 = 1;
pub const SACN_MAX_UNIVERSE: u16 = 63_999;

#[derive(Debug, Clone)]
pub struct SacnConfig {
    pub source_name: String,
    /// Stable source identity persisted by the desktop application.
    pub cid: Uuid,
    /// Optional local IPv4 interface used for multicast/unicast output.
    pub interface_ip: Option<Ipv4Addr>,
    pub universe_map: BTreeMap<UniverseId, u16>,
    pub priority: u8,
    pub preview_data: bool,
}

impl SacnConfig {
    pub fn validate(&self) -> Result<(), String> {
        if self.source_name.trim().is_empty() { return Err("sACN source name must not be empty".into()); }
        if self.source_name.as_bytes().len() > 63 {
            return Err("sACN source name must not exceed 63 UTF-8 bytes".into());
        }
        if self.universe_map.is_empty() {
            return Err("at least one sACN universe mapping is required".into());
        }
        if let Some(ip) = self.interface_ip {
            if ip.is_unspecified() || ip.is_broadcast() || ip.is_multicast() {
                return Err("sACN interface_ip must be a concrete unicast IPv4 address".into());
            }
        }
        if self.priority > 200 { return Err("sACN priority must be between 0 and 200".into()); }
        let mut seen = BTreeSet::new();
        for universe in self.universe_map.values() {
            if !(SACN_MIN_UNIVERSE..=SACN_MAX_UNIVERSE).contains(universe) {
                return Err(format!("sACN universe {universe} is outside 1..=63999"));
            }
            if !seen.insert(*universe) { return Err(format!("duplicate sACN universe {universe}")); }
        }
        Ok(())
    }
}

pub struct SacnOutput {
    config: SacnConfig,
    source: Option<SacnSource>,
    state: DriverState,
    last_error: Option<String>,
}

impl SacnOutput {
    pub fn new(config: SacnConfig) -> Result<Self, String> {
        config.validate()?;
        Ok(Self { config, source: None, state: DriverState::Stopped, last_error: None })
    }
}

impl OutputDriver for SacnOutput {
    fn capabilities(&self) -> DriverCapabilities {
        DriverCapabilities { output: true, input: false, rdm: false, universe_limit: UniverseLimit::Limited(self.config.universe_map.len()) }
    }

    fn start(&mut self) -> Result<(), OutputError> {
        if self.source.is_some() { return Err(OutputError::AlreadyRunning); }
        let mut source = match self.config.interface_ip {
            Some(ip) => SacnSource::with_cid_ip(
                &self.config.source_name,
                self.config.cid,
                SocketAddr::new(IpAddr::V4(ip), 0),
            ),
            None => SacnSource::with_cid_v4(&self.config.source_name, self.config.cid),
        }.map_err(|e| OutputError::DriverFault(e.to_string()))?;
        let universes = self.config.universe_map.values().copied().collect::<Vec<_>>();
        source.register_universes(&universes).map_err(|e| OutputError::DriverFault(e.to_string()))?;
        source.set_preview_mode(self.config.preview_data).map_err(|e| OutputError::DriverFault(e.to_string()))?;
        self.source = Some(source);
        self.state = DriverState::Running;
        self.last_error = None;
        Ok(())
    }

    fn submit_frame(&mut self, universe: UniverseId, frame: DmxFrame) -> Result<(), OutputError> {
        let sacn_universe = *self.config.universe_map.get(&universe)
            .ok_or_else(|| OutputError::DriverFault(format!("application universe {} has no sACN mapping", universe.0)))?;
        let source = self.source.as_mut().ok_or(OutputError::NotRunning)?;
        let mut data = [0u8; 513];
        data[1..].copy_from_slice(frame.slots());
        let sent = source.send(&[sacn_universe], &data, Some(self.config.priority), None, None);
        if let Err(error) = sent {
            self.last_error = Some(error.to_string());
            return Err(OutputError::DriverFault(error.to_string()));
        }
        Ok(())
    }

    fn health(&self) -> DriverHealth { DriverHealth { state: self.state, last_error: self.last_error.clone() } }
    fn stop(&mut self) -> Result<(), OutputError> {
        self.source = None; // SacnSource Drop terminates registered streams.
        self.state = DriverState::Stopped;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_sacn_universe_range_and_unique_mapping() {
        let mut map = BTreeMap::new();
        map.insert(UniverseId(1), 0);
        let invalid = SacnConfig { source_name: "Open DMX".into(), cid: Uuid::nil(), interface_ip: None, universe_map: map, priority: 100, preview_data: false };
        assert!(invalid.validate().unwrap_err().contains("outside"));

        let mut duplicate = BTreeMap::new();
        duplicate.insert(UniverseId(1), 1);
        duplicate.insert(UniverseId(2), 1);
        let invalid = SacnConfig { universe_map: duplicate, ..invalid };
        assert!(invalid.validate().unwrap_err().contains("duplicate"));
    }

    #[test]
    fn rejects_empty_or_overlong_source_names_and_empty_universe_map() {
        let empty_name = SacnConfig {
            source_name: String::new(),
            cid: Uuid::nil(),
            interface_ip: None,
            universe_map: BTreeMap::from([(UniverseId(1), 1)]),
            priority: 100,
            preview_data: false,
        };
        assert!(empty_name.validate().unwrap_err().contains("must not be empty"));

        let empty = SacnConfig {
            source_name: "Open DMX".into(),
            cid: Uuid::nil(),
            interface_ip: None,
            universe_map: BTreeMap::new(),
            priority: 100,
            preview_data: false,
        };
        assert!(empty.validate().unwrap_err().contains("at least one"));

        let overlong = SacnConfig {
            source_name: "x".repeat(64),
            cid: Uuid::nil(),
            interface_ip: None,
            universe_map: BTreeMap::from([(UniverseId(1), 1)]),
            priority: 100,
            preview_data: false,
        };
        assert!(overlong.validate().unwrap_err().contains("63 UTF-8 bytes"));
    }

    #[test]
    fn validates_optional_interface_address() {
        let config = SacnConfig {
            source_name: "Open DMX".into(),
            cid: Uuid::nil(),
            interface_ip: Some(Ipv4Addr::new(192, 168, 1, 20)),
            universe_map: BTreeMap::from([(UniverseId(1), 1)]),
            priority: 100,
            preview_data: false,
        };
        assert!(config.validate().is_ok());

        let invalid = SacnConfig {
            interface_ip: Some(Ipv4Addr::UNSPECIFIED),
            ..config
        };
        assert!(invalid.validate().unwrap_err().contains("concrete unicast"));
    }

    #[test]
    fn accepts_independent_application_ids_mapped_to_protocol_universes() {
        let mut map = BTreeMap::new();
        map.insert(UniverseId(12), 1);
        map.insert(UniverseId(99), 63_999);
        let config = SacnConfig { source_name: "Open DMX".into(), cid: Uuid::nil(), interface_ip: None, universe_map: map, priority: 100, preview_data: false };
        assert!(config.validate().is_ok());
    }

    #[test]
    fn rejects_priority_above_protocol_maximum() {
        let config = SacnConfig { source_name: "Open DMX".into(), cid: Uuid::nil(), interface_ip: None, universe_map: BTreeMap::from([(UniverseId(1), 1)]), priority: 201, preview_data: false };
        assert!(config.validate().is_err());
    }
}
