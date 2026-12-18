//! GDTF package inspection foundation.
//!
//! The parser is isolated from the runtime model. This first vertical slice
//! validates archive parsing and produces a transparent inspection report;
//! mapping into canonical fixture profiles is deliberately a separate step.

use std::io::{Read, Seek};
use gdtf::GdtfFile;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GdtfModeSummary {
    pub name: String,
    pub dmx_channel_count: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GdtfFixtureSummary {
    pub manufacturer: String,
    pub model: String,
    pub modes: Vec<GdtfModeSummary>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GdtfImportReport {
    pub data_version: String,
    pub fixture_types: Vec<GdtfFixtureSummary>,
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GdtfImportError(pub String);

pub fn inspect_gdtf<R: Read + Seek + 'static>(reader: R) -> Result<GdtfImportReport, GdtfImportError> {
    let file = GdtfFile::new(reader).map_err(|error| GdtfImportError(format!("{error:?}")))?;
    let data_version = format!("{:?}", file.description.data_version);
    let mut warnings = Vec::new();

    let fixture_types = file.description.fixture_types.iter().map(|fixture| {
        let modes = fixture.dmx_modes.iter().map(|mode| {
            let name = mode.name.as_ref().map(ToString::to_string).unwrap_or_else(|| "Unnamed mode".into());
            if mode.dmx_channels.is_empty() {
                warnings.push(format!("{} / {} has a mode with no DMX channels", fixture.manufacturer, name));
            }
            GdtfModeSummary { name, dmx_channel_count: mode.dmx_channels.len() }
        }).collect::<Vec<_>>();

        if modes.is_empty() {
            warnings.push(format!("{} has no DMX modes", fixture.short_name));
        }
        GdtfFixtureSummary {
            manufacturer: fixture.manufacturer.clone(),
            model: if fixture.long_name.trim().is_empty() { fixture.short_name.clone() } else { fixture.long_name.clone() },
            modes,
        }
    }).collect::<Vec<_>>();

    if fixture_types.is_empty() {
        warnings.push("GDTF package contains no fixture types".into());
    }

    Ok(GdtfImportReport { data_version, fixture_types, warnings })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn invalid_zip_is_reported_as_import_error() {
        let result = inspect_gdtf(std::io::Cursor::new(b"not a gdtf archive".to_vec()));
        assert!(result.is_err());
    }
}
