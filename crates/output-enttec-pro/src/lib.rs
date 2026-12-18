//! Output driver for the single-universe ENTTEC DMX USB Pro widget protocol.
//!
//! This driver supports the buffered DMX USB Pro serial-widget API only. It
//! does not claim compatibility with Open DMX USB, Pro Mk2 dual-port mode, or
//! unrelated FTDI/libusb adapters.

use std::{io::Write, time::Duration};

use open_dmx_domain::{DmxFrame, UniverseId};
use open_dmx_output_api::{
    DriverCapabilities, DriverHealth, DriverState, OutputDriver, OutputError, UniverseLimit,
};

pub const ENTTEC_PRO_BAUD_RATE: u32 = 57_600;
pub const ENTTEC_PRO_START: u8 = 0x7e;
pub const ENTTEC_PRO_LABEL_SEND_DMX: u8 = 0x06;
pub const ENTTEC_PRO_END: u8 = 0xe7;
pub const ENTTEC_PRO_PAYLOAD_LENGTH: u16 = 513;

#[derive(Debug, Clone)]
pub struct EnttecProConfig {
    pub port_name: String,
    pub universe: UniverseId,
}

impl EnttecProConfig {
    pub fn validate(&self) -> Result<(), String> {
        if self.port_name.trim().is_empty() {
            return Err("serial port name must not be empty".into());
        }
        if self.universe.0 == 0 {
            return Err("application universe IDs start at 1".into());
        }
        Ok(())
    }
}

fn frame_needs_transmission(last_frame: Option<&DmxFrame>, next_frame: &DmxFrame) -> bool {
    last_frame != Some(next_frame)
}

/// Encode one full DMX512 frame as an ENTTEC USB Pro widget message.
/// Payload = Null START Code (0) + 512 DMX slots.
pub fn encode_dmx_packet(frame: &DmxFrame) -> Vec<u8> {
    let mut packet = Vec::with_capacity(4 + usize::from(ENTTEC_PRO_PAYLOAD_LENGTH) + 1);
    packet.push(ENTTEC_PRO_START);
    packet.push(ENTTEC_PRO_LABEL_SEND_DMX);
    packet.extend_from_slice(&ENTTEC_PRO_PAYLOAD_LENGTH.to_le_bytes());
    packet.push(0);
    packet.extend_from_slice(frame.slots());
    packet.push(ENTTEC_PRO_END);
    packet
}

pub struct EnttecProOutput {
    config: EnttecProConfig,
    port: Option<Box<dyn serialport::SerialPort>>,
    state: DriverState,
    last_error: Option<String>,
    last_frame: Option<DmxFrame>,
}

impl EnttecProOutput {
    pub fn new(config: EnttecProConfig) -> Result<Self, String> {
        config.validate()?;
        Ok(Self {
            config,
            port: None,
            state: DriverState::Stopped,
            last_error: None,
            last_frame: None,
        })
    }
}

impl OutputDriver for EnttecProOutput {
    fn capabilities(&self) -> DriverCapabilities {
        DriverCapabilities {
            output: true,
            input: false,
            rdm: false,
            universe_limit: UniverseLimit::Limited(1),
        }
    }

    fn start(&mut self) -> Result<(), OutputError> {
        if self.port.is_some() {
            return Err(OutputError::AlreadyRunning);
        }
        let port = serialport::new(&self.config.port_name, ENTTEC_PRO_BAUD_RATE)
            .timeout(Duration::from_millis(500))
            .open()
            .map_err(|error| {
                self.state = DriverState::Faulted;
                self.last_error = Some(error.to_string());
                OutputError::DriverFault(format!(
                    "Could not open ENTTEC DMX USB Pro serial port {}: {error}",
                    self.config.port_name
                ))
            })?;
        self.port = Some(port);
        self.last_frame = None;
        self.state = DriverState::Running;
        self.last_error = None;
        Ok(())
    }

    fn submit_frame(&mut self, universe: UniverseId, frame: DmxFrame) -> Result<(), OutputError> {
        if universe != self.config.universe {
            return Err(OutputError::DriverFault(format!(
                "ENTTEC DMX USB Pro is a single-universe output mapped to application universe {}",
                self.config.universe.0
            )));
        }
        if !frame_needs_transmission(self.last_frame.as_ref(), &frame) {
            return Ok(());
        }
        let port = self.port.as_mut().ok_or(OutputError::NotRunning)?;
        let write_result = port.write_all(&encode_dmx_packet(&frame));
        if let Err(error) = write_result {
            let message = format!(
                "ENTTEC DMX USB Pro write failed on {}: {error}",
                self.config.port_name
            );
            self.last_error = Some(message.clone());
            self.state = DriverState::Faulted;
            self.port = None;
            return Err(OutputError::DriverFault(message));
        }
        self.last_frame = Some(frame);
        Ok(())
    }

    fn health(&self) -> DriverHealth {
        DriverHealth { state: self.state, last_error: self.last_error.clone() }
    }

    fn stop(&mut self) -> Result<(), OutputError> {
        // Do not silently inject a blackout: stop/hold/blackout policy remains
        // an explicit operator decision. Dropping the serial handle releases it.
        self.port = None;
        self.last_frame = None;
        self.state = DriverState::Stopped;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_full_512_slot_usb_pro_message() {
        let mut frame = DmxFrame::new();
        frame.set(1, 0x12).unwrap();
        frame.set(512, 0xfe).unwrap();

        let packet = encode_dmx_packet(&frame);
        assert_eq!(packet.len(), 518);
        assert_eq!(packet[0], ENTTEC_PRO_START);
        assert_eq!(packet[1], ENTTEC_PRO_LABEL_SEND_DMX);
        assert_eq!(&packet[2..4], &[0x01, 0x02]);
        assert_eq!(packet[4], 0);
        assert_eq!(packet[5], 0x12);
        assert_eq!(packet[516], 0xfe);
        assert_eq!(packet[517], ENTTEC_PRO_END);
    }


    #[test]
    fn buffered_output_skips_identical_frames_but_retransmits_changes() {
        let first = DmxFrame::new();
        assert!(frame_needs_transmission(None, &first));
        assert!(!frame_needs_transmission(Some(&first), &first));

        let mut changed = first.clone();
        changed.set(1, 1).unwrap();
        assert!(frame_needs_transmission(Some(&first), &changed));
    }

    #[test]
    fn validates_port_and_one_based_application_universe() {
        assert!(EnttecProConfig {
            port_name: "COM3".into(),
            universe: UniverseId(1),
        }.validate().is_ok());
        assert!(EnttecProConfig {
            port_name: " ".into(),
            universe: UniverseId(1),
        }.validate().is_err());
        assert!(EnttecProConfig {
            port_name: "COM3".into(),
            universe: UniverseId(0),
        }.validate().is_err());
    }
}
