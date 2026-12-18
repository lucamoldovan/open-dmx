//! Hardware-independent Open DMX domain primitives and fixture definitions.

use serde::{Deserialize, Serialize};

pub const DMX_SLOTS_PER_UNIVERSE: usize = 512;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct UniverseId(pub u32);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DmxFrame([u8; DMX_SLOTS_PER_UNIVERSE]);

impl Default for DmxFrame {
    fn default() -> Self { Self([0; DMX_SLOTS_PER_UNIVERSE]) }
}

impl DmxFrame {
    pub fn new() -> Self { Self::default() }
    pub fn slots(&self) -> &[u8; DMX_SLOTS_PER_UNIVERSE] { &self.0 }
    pub fn get(&self, address: u16) -> Option<u8> {
        address.checked_sub(1).map(usize::from).and_then(|index| self.0.get(index).copied())
    }
    pub fn set(&mut self, address: u16, value: u8) -> Result<(), AddressError> {
        let index = address.checked_sub(1).map(usize::from)
            .filter(|index| *index < DMX_SLOTS_PER_UNIVERSE)
            .ok_or(AddressError::OutOfRange)?;
        self.0[index] = value;
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct PatchAddress {
    start: u16,
    footprint: u16,
}

impl PatchAddress {
    pub fn new(start: u16, footprint: u16) -> Result<Self, AddressError> {
        if footprint == 0 { return Err(AddressError::EmptyFootprint); }
        let end = u32::from(start) + u32::from(footprint) - 1;
        if !(1..=512).contains(&start) || end > 512 { return Err(AddressError::OutOfRange); }
        Ok(Self { start, footprint })
    }
    pub fn start(self) -> u16 { self.start }
    pub fn footprint(self) -> u16 { self.footprint }
    pub fn end(self) -> u16 { self.start + self.footprint - 1 }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AddressError { OutOfRange, EmptyFootprint }

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ChannelResolution { EightBit, SixteenBit }

impl ChannelResolution {
    pub fn maximum(self) -> u16 {
        match self { Self::EightBit => u8::MAX as u16, Self::SixteenBit => u16::MAX }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChannelFunction {
    pub name: String,
    pub dmx_min: u16,
    pub dmx_max: u16,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FixtureChannel {
    pub name: String,
    /// Canonical semantic attribute, e.g. Dimmer, Pan, ColourAdd_R.
    pub attribute: String,
    /// Zero-based offset from the fixture's one-based patch start.
    pub coarse_offset: u16,
    /// Optional zero-based fine byte offset for a 16-bit attribute.
    pub fine_offset: Option<u16>,
    pub resolution: ChannelResolution,
    pub default_value: u16,
    pub functions: Vec<ChannelFunction>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FixtureMode {
    pub name: String,
    pub footprint: u16,
    pub channels: Vec<FixtureChannel>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProfileSourceFormat { Gdtf, Native }

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProfileSource {
    pub format: ProfileSourceFormat,
    pub file_name: Option<String>,
    pub data_version: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FixtureProfile {
    pub id: String,
    pub manufacturer: String,
    pub model: String,
    pub source: Option<ProfileSource>,
    pub modes: Vec<FixtureMode>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FixturePatch {
    pub id: String,
    pub profile_id: String,
    pub mode_name: String,
    pub universe: UniverseId,
    pub address: PatchAddress,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProfileValidationError {
    MissingProfileId,
    MissingManufacturer,
    MissingModel,
    NoModes,
    MissingModeName,
    DuplicateModeName(String),
    InvalidFootprint(String),
    MissingChannelName(String),
    MissingChannelAttribute(String),
    ChannelOffsetOutOfRange(String),
    DuplicateChannelSlot(u16),
    InvalidResolution(String),
    DefaultOutOfRange(String),
    InvalidFunctionRange(String),
}

impl FixtureProfile {
    pub fn validate(&self) -> Result<(), ProfileValidationError> {
        if self.id.trim().is_empty() { return Err(ProfileValidationError::MissingProfileId); }
        if self.manufacturer.trim().is_empty() { return Err(ProfileValidationError::MissingManufacturer); }
        if self.model.trim().is_empty() { return Err(ProfileValidationError::MissingModel); }
        if self.modes.is_empty() { return Err(ProfileValidationError::NoModes); }

        let mut mode_names = std::collections::BTreeSet::new();
        for mode in &self.modes {
            if mode.name.trim().is_empty() { return Err(ProfileValidationError::MissingModeName); }
            if !mode_names.insert(mode.name.to_lowercase()) {
                return Err(ProfileValidationError::DuplicateModeName(mode.name.clone()));
            }
            if mode.footprint == 0 || mode.footprint > 512 {
                return Err(ProfileValidationError::InvalidFootprint(mode.name.clone()));
            }

            let mut used_slots = std::collections::BTreeSet::new();
            for channel in &mode.channels {
                if channel.name.trim().is_empty() {
                    return Err(ProfileValidationError::MissingChannelName(mode.name.clone()));
                }
                if channel.attribute.trim().is_empty() {
                    return Err(ProfileValidationError::MissingChannelAttribute(channel.name.clone()));
                }
                if channel.coarse_offset >= mode.footprint {
                    return Err(ProfileValidationError::ChannelOffsetOutOfRange(channel.name.clone()));
                }
                if !used_slots.insert(channel.coarse_offset) {
                    return Err(ProfileValidationError::DuplicateChannelSlot(channel.coarse_offset));
                }
                match (channel.resolution, channel.fine_offset) {
                    (ChannelResolution::EightBit, None) => {}
                    (ChannelResolution::SixteenBit, Some(fine)) => {
                        if fine >= mode.footprint || fine == channel.coarse_offset {
                            return Err(ProfileValidationError::ChannelOffsetOutOfRange(channel.name.clone()));
                        }
                        if !used_slots.insert(fine) {
                            return Err(ProfileValidationError::DuplicateChannelSlot(fine));
                        }
                    }
                    _ => return Err(ProfileValidationError::InvalidResolution(channel.name.clone())),
                }
                if channel.default_value > channel.resolution.maximum() {
                    return Err(ProfileValidationError::DefaultOutOfRange(channel.name.clone()));
                }
                for function in &channel.functions {
                    if function.dmx_min > function.dmx_max
                        || function.dmx_max > channel.resolution.maximum()
                    {
                        return Err(ProfileValidationError::InvalidFunctionRange(channel.name.clone()));
                    }
                }
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn profile() -> FixtureProfile {
        FixtureProfile {
            id: "acme-wash".into(),
            manufacturer: "ACME".into(),
            model: "Wash 100".into(),
            source: None,
            modes: vec![FixtureMode {
                name: "16-channel".into(),
                footprint: 4,
                channels: vec![
                    FixtureChannel {
                        name: "Dimmer".into(), attribute: "Dimmer".into(),
                        coarse_offset: 0, fine_offset: None, resolution: ChannelResolution::EightBit,
                        default_value: 0, functions: vec![],
                    },
                    FixtureChannel {
                        name: "Pan".into(), attribute: "Pan".into(),
                        coarse_offset: 1, fine_offset: Some(2), resolution: ChannelResolution::SixteenBit,
                        default_value: 32768, functions: vec![],
                    },
                ],
            }],
        }
    }

    #[test]
    fn validates_eight_and_sixteen_bit_channel_layouts() {
        assert!(profile().validate().is_ok());
    }

    #[test]
    fn rejects_overlapping_channel_slots() {
        let mut item = profile();
        item.modes[0].channels[1].coarse_offset = 0;
        assert!(matches!(item.validate(), Err(ProfileValidationError::DuplicateChannelSlot(0))));
    }

    #[test]
    fn rejects_16_bit_channel_without_fine_byte() {
        let mut item = profile();
        item.modes[0].channels[1].fine_offset = None;
        assert!(matches!(item.validate(), Err(ProfileValidationError::InvalidResolution(_))));
    }
}
