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
    pub fn from_slots(slots: [u8; DMX_SLOTS_PER_UNIVERSE]) -> Self { Self(slots) }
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
pub struct PatchAddress { start: u16, footprint: u16 }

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
    pub fn byte_count(self) -> usize {
        match self { Self::EightBit => 1, Self::SixteenBit => 2 }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChannelFunction { pub name: String, pub dmx_min: u16, pub dmx_max: u16 }

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FixtureLogicalChannel {
    pub attribute: String,
    pub default_value: u16,
    pub functions: Vec<ChannelFunction>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FixtureChannel {
    pub name: String,
    pub offsets: Vec<u16>,
    pub resolution: ChannelResolution,
    pub logical_channels: Vec<FixtureLogicalChannel>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FixtureMode { pub name: String, pub footprint: u16, pub channels: Vec<FixtureChannel> }

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProfileSourceFormat { Gdtf, Native }

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProfileSource { pub format: ProfileSourceFormat, pub file_name: Option<String>, pub data_version: Option<String> }

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FixtureProfile {
    pub id: String,
    pub manufacturer: String,
    pub model: String,
    pub source: Option<ProfileSource>,
    pub modes: Vec<FixtureMode>,
}


#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EffectKind { Value, Curve }

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EffectWaveform { Sine, Triangle, Square, SawtoothForward, SawtoothReverse }

/// Persistable effect configuration. Runtime timing and output are external.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EffectDefinition {
    pub id: String,
    pub name: String,
    pub kind: EffectKind,
    pub target_patch_ids: Vec<String>,
    pub attribute: String,
    pub waveform: EffectWaveform,
    pub rate_hz: f64,
    pub phase_cycles: f64,
    pub fixture_phase_spread_cycles: f64,
    pub center: f64,
    pub size: f64,
    #[serde(default)]
    pub enabled: bool,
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
    MissingProfileId, MissingManufacturer, MissingModel, NoModes, MissingModeName,
    DuplicateModeName(String), InvalidFootprint(String), MissingChannelName(String),
    InvalidChannelOffsets(String), DuplicateChannelSlot(u16), MissingLogicalChannels(String),
    MissingChannelAttribute(String), DefaultOutOfRange(String), InvalidFunctionRange(String),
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
            if !mode_names.insert(mode.name.to_lowercase()) { return Err(ProfileValidationError::DuplicateModeName(mode.name.clone())); }
            if mode.footprint == 0 || mode.footprint > 512 { return Err(ProfileValidationError::InvalidFootprint(mode.name.clone())); }

            let mut used_slots = std::collections::BTreeSet::new();
            for channel in &mode.channels {
                if channel.name.trim().is_empty() { return Err(ProfileValidationError::MissingChannelName(mode.name.clone())); }
                if channel.offsets.len() != channel.resolution.byte_count() { return Err(ProfileValidationError::InvalidChannelOffsets(channel.name.clone())); }
                for offset in &channel.offsets {
                    if *offset >= mode.footprint { return Err(ProfileValidationError::InvalidChannelOffsets(channel.name.clone())); }
                    if !used_slots.insert(*offset) { return Err(ProfileValidationError::DuplicateChannelSlot(*offset)); }
                }
                if channel.logical_channels.is_empty() { return Err(ProfileValidationError::MissingLogicalChannels(channel.name.clone())); }
                for logical in &channel.logical_channels {
                    if logical.attribute.trim().is_empty() { return Err(ProfileValidationError::MissingChannelAttribute(channel.name.clone())); }
                    if logical.default_value > channel.resolution.maximum() { return Err(ProfileValidationError::DefaultOutOfRange(channel.name.clone())); }
                    for function in &logical.functions {
                        if function.dmx_min > function.dmx_max || function.dmx_max > channel.resolution.maximum() {
                            return Err(ProfileValidationError::InvalidFunctionRange(channel.name.clone()));
                        }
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
            id: "acme-wash".into(), manufacturer: "ACME".into(), model: "Wash 100".into(), source: None,
            modes: vec![FixtureMode { name: "16-channel".into(), footprint: 4, channels: vec![
                FixtureChannel { name: "Dimmer".into(), offsets: vec![0], resolution: ChannelResolution::EightBit,
                    logical_channels: vec![FixtureLogicalChannel { attribute: "Dimmer".into(), default_value: 0, functions: vec![] }] },
                FixtureChannel { name: "Pan".into(), offsets: vec![1, 2], resolution: ChannelResolution::SixteenBit,
                    logical_channels: vec![
                        FixtureLogicalChannel { attribute: "Pan".into(), default_value: 32768, functions: vec![] },
                        FixtureLogicalChannel { attribute: "PanFineControl".into(), default_value: 0, functions: vec![] },
                    ] },
            ] }],
        }
    }
    #[test] fn validates_eight_sixteen_bit_and_multiple_logical_channels() {
        assert!(profile().validate().is_ok());
        assert_eq!(profile().modes[0].channels[1].logical_channels.len(), 2);
    }
    #[test] fn rejects_overlapping_physical_channel_slots() {
        let mut item = profile(); item.modes[0].channels[1].offsets[0] = 0;
        assert!(matches!(item.validate(), Err(ProfileValidationError::DuplicateChannelSlot(0))));
    }
    #[test] fn rejects_16_bit_channel_with_one_offset() {
        let mut item = profile(); item.modes[0].channels[1].offsets = vec![1];
        assert!(matches!(item.validate(), Err(ProfileValidationError::InvalidChannelOffsets(_))));
    }
    #[test] fn frame_can_be_created_from_complete_slot_array() {
        let mut slots = [0u8; DMX_SLOTS_PER_UNIVERSE]; slots[0] = 42; slots[511] = 255;
        let frame = DmxFrame::from_slots(slots);
        assert_eq!(frame.get(1), Some(42)); assert_eq!(frame.get(512), Some(255));
    }
}
