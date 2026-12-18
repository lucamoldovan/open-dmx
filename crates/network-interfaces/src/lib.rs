//! Shared operating-system network interface inventory for output adapters.

use std::net::Ipv4Addr;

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

/// Enumerate host interfaces with IPv4 addresses, including subnet and
/// directed-broadcast metadata. No interface is selected automatically.
pub fn list_local_network_interfaces() -> Result<Vec<LocalNetworkInterface>, String> {
    let interfaces = if_addrs::get_if_addrs()
        .map_err(|error| format!("Could not enumerate network interfaces: {error}"))?;
    let mut grouped: std::collections::BTreeMap<String, LocalNetworkInterface> =
        std::collections::BTreeMap::new();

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
