//! Art-Net discovery packet codec.
//!
//! This module deliberately provides packet encoding/decoding only. Network
//! interface selection, directed-broadcast calculation, polling lifecycle and
//! live endpoint selection belong to the discovery service/UI integration.

use std::net::Ipv4Addr;
use serde::Serialize;

pub const ARTPOLL_PACKET_LENGTH: usize = 14;
pub const ARTPOLL_REPLY_MIN_LENGTH: usize = 207;
pub const ARTNET_PORT: u16 = 0x1936;
const ARTNET_ID: &[u8; 8] = b"Art-Net\0";
const OP_POLL: [u8; 2] = [0x00, 0x20];
const OP_POLL_REPLY: [u8; 2] = [0x00, 0x21];

/// Build a baseline ArtPoll packet using Art-Net 4 protocol revision 14.
/// All optional flags and targeting fields are zero: this requests a normal
/// network-wide poll and does not request diagnostic traffic.
pub fn encode_artpoll() -> [u8; ARTPOLL_PACKET_LENGTH] {
    let mut packet = [0u8; ARTPOLL_PACKET_LENGTH];
    packet[..8].copy_from_slice(ARTNET_ID);
    packet[8..10].copy_from_slice(&OP_POLL);
    packet[10] = 0;
    packet[11] = 14;
    packet
}

/// A decoded ArtPollReply. Output Port-Addresses are derived from the node's
/// NetSwitch, SubSwitch and SwOut fields; input ports are intentionally omitted.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ArtNetNode {
    /// Node IP reported in the packet, falling back to the UDP source IP when
    /// the reported address is 0.0.0.0.
    pub ip: Ipv4Addr,
    pub bind_index: Option<u8>,
    pub firmware_version: u16,
    pub net_switch: u8,
    pub sub_switch: u8,
    pub short_name: String,
    pub long_name: String,
    pub node_report: String,
    pub style: u8,
    pub port_types: [u8; 4],
    pub good_output: [u8; 4],
    pub output_port_addresses: Vec<u16>,
    pub mac_address: [u8; 6],
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ArtNetDiscoveryError {
    InvalidPacket(&'static str),
}

fn fixed_string(bytes: &[u8]) -> String {
    let end = bytes.iter().position(|byte| *byte == 0).unwrap_or(bytes.len());
    String::from_utf8_lossy(&bytes[..end]).trim().to_string()
}

/// Decode the stable, mandatory ArtPollReply prefix (207 bytes minimum).
/// Longer Art-Net 4 replies are accepted; fields added after the original
/// mandatory prefix are read only when their complete bytes are present.
pub fn parse_artpoll_reply(
    packet: &[u8],
    source_ip: Ipv4Addr,
) -> Result<ArtNetNode, ArtNetDiscoveryError> {
    if packet.len() < ARTPOLL_REPLY_MIN_LENGTH {
        return Err(ArtNetDiscoveryError::InvalidPacket("ArtPollReply is shorter than 207 bytes"));
    }
    if &packet[..8] != ARTNET_ID {
        return Err(ArtNetDiscoveryError::InvalidPacket("invalid Art-Net identifier"));
    }
    if packet[8..10] != OP_POLL_REPLY {
        return Err(ArtNetDiscoveryError::InvalidPacket("packet is not ArtPollReply"));
    }
    let port = u16::from_le_bytes([packet[14], packet[15]]);
    if port != ARTNET_PORT {
        return Err(ArtNetDiscoveryError::InvalidPacket("ArtPollReply reports an unexpected UDP port"));
    }

    let reported_ip = Ipv4Addr::new(packet[10], packet[11], packet[12], packet[13]);
    let ip = if reported_ip.is_unspecified() { source_ip } else { reported_ip };
    let net_switch = packet[18] & 0x7f;
    let sub_switch = packet[19] & 0x0f;
    let port_types: [u8; 4] = packet[174..178].try_into().expect("fixed ArtPollReply field");
    let good_output: [u8; 4] = packet[182..186].try_into().expect("fixed ArtPollReply field");
    let sw_out: [u8; 4] = packet[190..194].try_into().expect("fixed ArtPollReply field");
    let mut output_port_addresses = Vec::new();

    for index in 0..4 {
        // PortTypes bit 7 identifies an Art-Net output port.
        if port_types[index] & 0x80 != 0 {
            let address = (u16::from(net_switch) << 8)
                | (u16::from(sub_switch) << 4)
                | u16::from(sw_out[index] & 0x0f);
            output_port_addresses.push(address);
        }
    }

    let mac_address = packet[201..207].try_into().expect("fixed ArtPollReply MAC field");
    Ok(ArtNetNode {
        ip,
        bind_index: packet.get(211).copied(),
        firmware_version: u16::from_be_bytes([packet[16], packet[17]]),
        net_switch,
        sub_switch,
        short_name: fixed_string(&packet[26..44]),
        long_name: fixed_string(&packet[44..108]),
        node_report: fixed_string(&packet[108..172]),
        style: packet[200],
        port_types,
        good_output,
        output_port_addresses,
        mac_address,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn reply_fixture() -> [u8; ARTPOLL_REPLY_MIN_LENGTH] {
        let mut packet = [0u8; ARTPOLL_REPLY_MIN_LENGTH];
        packet[..8].copy_from_slice(ARTNET_ID);
        packet[8..10].copy_from_slice(&OP_POLL_REPLY);
        packet[10..14].copy_from_slice(&[192, 168, 1, 50]);
        packet[14..16].copy_from_slice(&ARTNET_PORT.to_le_bytes());
        packet[16..18].copy_from_slice(&[1, 2]);
        packet[18] = 3;
        packet[19] = 4;
        packet[26..34].copy_from_slice(b"DMX Node");
        packet[44..57].copy_from_slice(b"Stage Gateway");
        packet[108..120].copy_from_slice(b"#0001 [0001]");
        packet[174] = 0x80;
        packet[175] = 0x80;
        packet[176] = 0x40; // input-only port: must not be reported as output.
        packet[182] = 0x80;
        packet[190] = 5;
        packet[191] = 6;
        packet[200] = 0;
        packet[201..207].copy_from_slice(&[0, 1, 2, 3, 4, 5]);
        packet
    }

    #[test]
    fn encodes_a_valid_baseline_artpoll_packet() {
        let packet = encode_artpoll();
        assert_eq!(&packet[..8], ARTNET_ID);
        assert_eq!(&packet[8..10], &OP_POLL);
        assert_eq!(packet[10], 0);
        assert_eq!(packet[11], 14);
        assert_eq!(packet.len(), ARTPOLL_PACKET_LENGTH);
        assert!(packet[12..].iter().all(|byte| *byte == 0));
    }

    #[test]
    fn parses_node_identity_output_ports_and_port_addresses() {
        let packet = reply_fixture();
        let node = parse_artpoll_reply(&packet, Ipv4Addr::LOCALHOST).unwrap();
        assert_eq!(node.ip, Ipv4Addr::new(192, 168, 1, 50));
        assert_eq!(node.firmware_version, 0x0102);
        assert_eq!(node.short_name, "DMX Node");
        assert_eq!(node.long_name, "Stage Gateway");
        assert_eq!(node.output_port_addresses, vec![0x0345, 0x0346]);
        assert_eq!(node.mac_address, [0, 1, 2, 3, 4, 5]);
    }

    #[test]
    fn falls_back_to_udp_source_when_node_ip_is_unspecified() {
        let mut packet = reply_fixture();
        packet[10..14].fill(0);
        let source = Ipv4Addr::new(10, 0, 0, 25);
        assert_eq!(parse_artpoll_reply(&packet, source).unwrap().ip, source);
    }

    #[test]
    fn rejects_short_wrong_identifier_wrong_opcode_and_wrong_port() {
        assert!(parse_artpoll_reply(&[0; 20], Ipv4Addr::LOCALHOST).is_err());
        let mut packet = reply_fixture();
        packet[0] = b'X';
        assert!(parse_artpoll_reply(&packet, Ipv4Addr::LOCALHOST).is_err());
        let mut packet = reply_fixture();
        packet[8..10].copy_from_slice(&OP_POLL);
        assert!(parse_artpoll_reply(&packet, Ipv4Addr::LOCALHOST).is_err());
        let mut packet = reply_fixture();
        packet[14..16].copy_from_slice(&1234u16.to_le_bytes());
        assert!(parse_artpoll_reply(&packet, Ipv4Addr::LOCALHOST).is_err());
    }
}
