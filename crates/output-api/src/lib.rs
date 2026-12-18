//! Hardware-independent contracts shared by DMX output drivers.

use open_dmx_domain::{DmxFrame, UniverseId};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DriverState { Stopped, Running, Faulted }

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DriverCapabilities {
    pub output: bool,
    pub input: bool,
    pub rdm: bool,
    /// None means the driver does not impose a known software limit.
    pub max_output_universes: Option<usize>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DriverHealth {
    pub state: DriverState,
    pub last_error: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OutputError {
    NotRunning,
    AlreadyRunning,
    DriverFault(String),
}

pub trait OutputDriver {
    fn capabilities(&self) -> DriverCapabilities;
    fn start(&mut self) -> Result<(), OutputError>;
    fn submit_frame(&mut self, universe: UniverseId, frame: DmxFrame) -> Result<(), OutputError>;
    fn health(&self) -> DriverHealth;
    fn stop(&mut self) -> Result<(), OutputError>;
}
