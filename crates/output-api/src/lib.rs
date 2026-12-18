//! Hardware-independent contracts shared by DMX output drivers.

use open_dmx_domain::{DmxFrame, UniverseId};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DriverState { Stopped, Running, Faulted }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UniverseLimit {
    /// The backend does not impose a fixed software universe limit.
    Unbounded,
    /// The backend can output no more than this many universes.
    Limited(usize),
    /// The backend limit has not been established.
    Unknown,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DriverCapabilities {
    pub output: bool,
    pub input: bool,
    pub rdm: bool,
    pub universe_limit: UniverseLimit,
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
