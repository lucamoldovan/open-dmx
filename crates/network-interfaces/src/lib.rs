//! Shared operating-system network interface inventory for output adapters.
//!
//! The inventory uses `netdev` because `if-addrs` only exposes interface
//! addresses and does not provide the link state, index, point-to-point flag,
//! or hardware address required by the discovery workflow.

use std::{collections::BTreeMap, net::Ipv4Addr};

use netdev::Interface;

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
            .entry(name.clone())
            .or_insert_with(|| local_interface_metadata(&interface));

        for address in &interface.ipv4 {
            let ip = address.addr();
            let prefix = address.prefix_len();
            let mask = if prefix == 0 {
                0
            } else {
                u32::MAX << (32 - prefix)
            };
            let netmask = Ipv4Addr::from(mask);
            // RFC 3021 /31 links and /32 host routes do not have a
            // directed-broadcast address suitable for ArtPoll.
            let broadcast = (prefix <= 30)
                .then(|| Ipv4Addr::from(u32::from(ip) | !mask));

            entry.ipv4_addresses.push(LocalIpv4Address {
                ip,
                netmask,
                broadcast,
            });
        }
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn derives_netmask_and_directed_broadcast_from_prefix() {
        let address: netdev::ipnet::Ipv4Net = "192.168.10.42/24".parse().unwrap();
        let ip = address.addr();
        let prefix = address.prefix_len();
        let mask = u32::MAX << (32 - prefix);

        assert_eq!(ip, Ipv4Addr::new(192, 168, 10, 42));
        assert_eq!(Ipv4Addr::from(mask), Ipv4Addr::new(255, 255, 255, 0));
        assert_eq!(
            Ipv4Addr::from(u32::from(ip) | !mask),
            Ipv4Addr::new(192, 168, 10, 255)
        );
    }

    #[test]
    fn does_not_create_directed_broadcast_for_point_to_point_prefixes() {
        for cidr in ["192.0.2.10/31", "192.0.2.10/32"] {
            let address: netdev::ipnet::Ipv4Net = cidr.parse().unwrap();
            let prefix = address.prefix_len();
            let mask = if prefix == 0 { 0 } else { u32::MAX << (32 - prefix) };
            let broadcast = (prefix <= 30)
                .then(|| Ipv4Addr::from(u32::from(address.addr()) | !mask));
            assert_eq!(broadcast, None, "{cidr} must not have a directed broadcast");
        }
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
