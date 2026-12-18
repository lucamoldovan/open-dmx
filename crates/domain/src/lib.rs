//! Core DMX domain primitives. This crate has no UI or hardware dependencies.

pub const DMX_SLOTS_PER_UNIVERSE: usize = 512;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct UniverseId(pub u32);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DmxFrame([u8; DMX_SLOTS_PER_UNIVERSE]);

impl Default for DmxFrame {
    fn default() -> Self { Self([0; DMX_SLOTS_PER_UNIVERSE]) }
}

impl DmxFrame {
    pub fn new() -> Self { Self::default() }

    pub fn slots(&self) -> &[u8; DMX_SLOTS_PER_UNIVERSE] { &self.0 }

    /// Reads a one-based DMX address (1..=512).
    pub fn get(&self, address: u16) -> Option<u8> {
        address.checked_sub(1).map(usize::from).and_then(|index| self.0.get(index).copied())
    }

    /// Writes a one-based DMX address (1..=512).
    pub fn set(&mut self, address: u16, value: u8) -> Result<(), AddressError> {
        let index = address.checked_sub(1).map(usize::from)
            .filter(|index| *index < DMX_SLOTS_PER_UNIVERSE)
            .ok_or(AddressError::OutOfRange)?;
        self.0[index] = value;
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PatchAddress {
    start: u16,
    footprint: u16,
}

impl PatchAddress {
    pub fn new(start: u16, footprint: u16) -> Result<Self, AddressError> {
        if footprint == 0 { return Err(AddressError::EmptyFootprint); }
        let end = u32::from(start) + u32::from(footprint) - 1;
        if !(1..=512).contains(&start) || end > 512 {
            return Err(AddressError::OutOfRange);
        }
        Ok(Self { start, footprint })
    }

    pub fn start(self) -> u16 { self.start }
    pub fn footprint(self) -> u16 { self.footprint }
    pub fn end(self) -> u16 { self.start + self.footprint - 1 }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AddressError { OutOfRange, EmptyFootprint }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frame_has_exactly_512_slots() {
        assert_eq!(DmxFrame::new().slots().len(), DMX_SLOTS_PER_UNIVERSE);
    }

    #[test]
    fn frame_uses_one_based_addresses() {
        let mut frame = DmxFrame::new();
        frame.set(1, 255).unwrap();
        frame.set(512, 127).unwrap();
        assert_eq!(frame.get(1), Some(255));
        assert_eq!(frame.get(512), Some(127));
        assert_eq!(frame.get(0), None);
        assert_eq!(frame.get(513), None);
    }

    #[test]
    fn patch_address_accepts_universe_boundaries() {
        let full = PatchAddress::new(1, 512).unwrap();
        assert_eq!(full.start(), 1);
        assert_eq!(full.footprint(), 512);
        assert_eq!(full.end(), 512);
        assert!(PatchAddress::new(512, 1).is_ok());
    }

    #[test]
    fn patch_address_rejects_overflow_and_empty_footprints() {
        assert_eq!(PatchAddress::new(512, 2), Err(AddressError::OutOfRange));
        assert_eq!(PatchAddress::new(1, 0), Err(AddressError::EmptyFootprint));
        assert_eq!(PatchAddress::new(0, 1), Err(AddressError::OutOfRange));
    }
}
