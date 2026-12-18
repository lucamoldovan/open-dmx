//! Shared operating-system network interface inventory for output adapters.
//!
//! The inventory uses `netdev` because `if-addrs` only exposes interface
//! addresses and does not provide the link state, index, point-to-point flag,
//! or hardware address required by the discovery workflow.

use std::{collections::BTreeMap, net::Ipv4Addr};

use netdev::{ipnet::Ipv4Net, Interface};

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

/// Enumerate host interfaces with IPv4 addresses, including subnet and
/// directed-broadcast metadata. No interface is selected automatically.
pub fn list_local_network_interfaces() -> Result<Vec<LocalNetworkInterface>, String> {
    let mut grouped: BTreeMap<String, LocalNetworkInterface> = BTreeMap::new();

    for interface in netdev::get_interfaces() {
        let name = interface.name.clone();
        let entry = grouped
            .entry(name)
            .or_insert_with(|| local_interface_metadata(&interface));

        let supports_broadcast = interface.is_broadcast();
        entry.ipv4_addresses.extend(
            interface.ipv4.iter().copied().map(|address| local_ipv4_address(address, supports_broadcast)),
        );
    }

    Ok(grouped.into_values().collect())
}

fn local_interface_metadata(interface: &Interface) -> LocalNetworkInterface {
    LocalNetworkInterface {
        name: interface.name.clone(),
        index: Some(interface.index),
        ipv4_addresses: Vec::new(),
        is_loopback: interface.is_loopback(),
        is_up: interface.is_up(),
        is_point_to_point: interface.is_point_to_point(),
        mac_address: interface.mac_addr.map(|address| address.to_string()),
    }
}

fn local_ipv4_address(address: Ipv4Net, supports_broadcast: bool) -> LocalIpv4Address {
    let ip = address.addr();
    let prefix = address.prefix_len();
    let mask = if prefix == 0 { 0 } else { u32::MAX << (32 - prefix) };

    // RFC 3021 /31 links and /32 host routes do not have a directed-broadcast
    // address suitable for ArtPoll.
    let broadcast = (supports_broadcast && prefix <= 30)
        .then(|| Ipv4Addr::from(u32::from(ip) | !mask));

    LocalIpv4Address {
        ip,
        netmask: Ipv4Addr::from(mask),
        broadcast,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn derives_netmask_and_directed_broadcast_from_prefix() {
        let address: Ipv4Net = "192.168.10.42/24".parse().unwrap();
        let metadata = local_ipv4_address(address, true);

        assert_eq!(metadata.ip, Ipv4Addr::new(192, 168, 10, 42));
        assert_eq!(metadata.netmask, Ipv4Addr::new(255, 255, 255, 0));
        assert_eq!(metadata.broadcast, Some(Ipv4Addr::new(192, 168, 10, 255)));
    }

    #[test]
    fn does_not_create_directed_broadcast_for_point_to_point_prefixes() {
        for cidr in ["192.0.2.10/31", "192.0.2.10/32"] {
            let address: Ipv4Net = cidr.parse().unwrap();
            assert_eq!(
                local_ipv4_address(address, true).broadcast,
                None,
                "{cidr} must not have a directed broadcast"
            );
        }
    }

    #[test]
    fn does_not_invent_broadcast_for_interfaces_without_broadcast_capability() {
        let address: Ipv4Net = "192.0.2.10/24".parse().unwrap();
        assert_eq!(local_ipv4_address(address, false).broadcast, None);
    }

    #[test]
    fn handles_a_zero_prefix_without_overflowing() {
        let address: Ipv4Net = "10.20.30.40/0".parse().unwrap();
        let metadata = local_ipv4_address(address, true);

        assert_eq!(metadata.netmask, Ipv4Addr::UNSPECIFIED);
        assert_eq!(metadata.broadcast, Some(Ipv4Addr::BROADCAST));
    }

    #[test]
    fn enumerates_interfaces_without_panicking() {
        let interfaces = list_local_network_interfaces().unwrap();
        for interface in interfaces {
            assert!(!interface.name.is_empty());
            for address in interface.ipv4_addresses {
                assert_ne!(address.ip, Ipv4Addr::BROADCAST);
            }
        }
    }
}
