//! GDTF archive inspection and first-pass canonical profile conversion.
//!
//! Only single-break 8/16-bit channel layouts are converted in this slice.
//! Unsupported GDTF structures are reported as warnings rather than silently
//! treated as if they were fully imported.

use std::io::{Cursor, Read, Seek};
use serde::Serialize;

use gdtf::{dmx_mode::DmxBreak, GdtfFile};
use open_dmx_domain::{
    ChannelFunction, ChannelResolution, FixtureChannel, FixtureLogicalChannel,
    FixtureMode, FixtureProfile, ProfileSource, ProfileSourceFormat,
};

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct GdtfModeSummary {
    pub name: String,
    pub dmx_channel_count: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct GdtfFixtureSummary {
    pub manufacturer: String,
    pub model: String,
    pub modes: Vec<GdtfModeSummary>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct GdtfImportReport {
    pub data_version: String,
    pub fixture_types: Vec<GdtfFixtureSummary>,
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct GdtfImportResult {
    pub data_version: String,
    pub profiles: Vec<FixtureProfile>,
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GdtfImportError(pub String);

fn slug(value: &str) -> String {
    let mut result = String::new();
    let mut previous_dash = false;
    for character in value.chars() {
        if character.is_ascii_alphanumeric() {
            result.push(character.to_ascii_lowercase());
            previous_dash = false;
        } else if !previous_dash && !result.is_empty() {
            result.push('-');
            previous_dash = true;
        }
    }
    result.trim_matches('-').to_string()
}

fn convert_offsets(raw: &[i32]) -> Result<(Vec<u16>, ChannelResolution), String> {
    let resolution = match raw.len() {
        1 => ChannelResolution::EightBit,
        2 => ChannelResolution::SixteenBit,
        count => return Err(format!("unsupported DMX channel width: {count} bytes")),
    };

    let mut offsets = Vec::with_capacity(raw.len());
    for address in raw {
        if *address <= 0 {
            return Err(format!("DMX relative offset must be one-based, got {address}"));
        }
        let offset = u16::try_from(*address - 1)
            .map_err(|_| format!("DMX relative offset {address} is too large"))?;
        if offset >= 512 {
            return Err(format!("DMX relative offset {address} exceeds the 512-slot footprint"));
        }
        offsets.push(offset);
    }
    Ok((offsets, resolution))
}

fn convert_fixture_type(
    fixture: &gdtf::fixture_type::FixtureType,
    data_version: &str,
    file_name: Option<&str>,
    warnings: &mut Vec<String>,
) -> Option<FixtureProfile> {
    let manufacturer = if fixture.manufacturer.trim().is_empty() {
        "Unknown manufacturer".to_string()
    } else {
        fixture.manufacturer.clone()
    };
    let model = if fixture.long_name.trim().is_empty() {
        fixture.short_name.clone()
    } else {
        fixture.long_name.clone()
    };
    let id = format!(
        "gdtf-{}-{}-{}",
        slug(&manufacturer),
        slug(&fixture.short_name),
        fixture.fixture_type_id
    );

    if !fixture.geometries.is_empty() {
        warnings.push(format!(
            "{}: geometry tree is not structurally imported yet; DMX channel names retain their GDTF geometry prefix.",
            fixture.short_name
        ));
    }
    if !fixture.wheels.is_empty() || !fixture.models.is_empty() {
        warnings.push(format!(
            "{}: wheel/model resources are not yet imported into the canonical profile.",
            fixture.short_name
        ));
    }

    let mut modes = Vec::new();
    for source_mode in &fixture.dmx_modes {
        let mode_name = source_mode.name.as_ref()
            .map(ToString::to_string)
            .unwrap_or_else(|| "Unnamed mode".into());
        let mut channels = Vec::new();
        let mut footprint = 0u16;

        if source_mode.geometry.is_some() {
            warnings.push(format!(
                "{} / {}: mode-level geometry selection is not represented yet.",
                fixture.short_name, mode_name
            ));
        }
        if !source_mode.relations.is_empty() || !source_mode.ft_macros.is_empty() {
            warnings.push(format!(
                "{} / {}: GDTF relations or fixture macros are not represented yet.",
                fixture.short_name, mode_name
            ));
        }

        for source_channel in &source_mode.dmx_channels {
            if source_channel.dmx_break != DmxBreak::Value(1) {
                warnings.push(format!(
                    "{} / {}: skipped channel on unsupported DMX break {:?}.",
                    fixture.short_name, mode_name, source_channel.dmx_break
                ));
                continue;
            }

            let Some(raw_offsets) = source_channel.offset.as_deref() else {
                warnings.push(format!(
                    "{} / {}: skipped channel without DMX offsets.",
                    fixture.short_name, mode_name
                ));
                continue;
            };

            let (offsets, resolution) = match convert_offsets(raw_offsets) {
                Ok(value) => value,
                Err(reason) => {
                    warnings.push(format!(
                        "{} / {}: skipped channel: {reason}.",
                        fixture.short_name, mode_name
                    ));
                    continue;
                }
            };

            if source_channel.logical_channels.is_empty() {
                warnings.push(format!(
                    "{} / {}: skipped physical channel with no logical channels.",
                    fixture.short_name, mode_name
                ));
                continue;
            }

            let byte_count = resolution.byte_count() as u8;
            let maximum = resolution.maximum();
            let mut logical_channels = Vec::new();

            for logical in &source_channel.logical_channels {
                let attribute = logical.attribute.to_string();
                let mut source_functions = logical.channel_functions.iter().collect::<Vec<_>>();
                source_functions.sort_by_key(|function| function.dmx_from.to(byte_count));

                let mut functions = Vec::new();
                for (index, function) in source_functions.iter().enumerate() {
                    let start = function.dmx_from.to(byte_count);
                    let end = source_functions.get(index + 1)
                        .map(|next| next.dmx_from.to(byte_count).saturating_sub(1))
                        .unwrap_or(u64::from(maximum));

                    if start > u64::from(maximum) || end > u64::from(maximum) {
                        warnings.push(format!(
                            "{} / {} / {}: skipped a function with a DMX range outside the channel resolution.",
                            fixture.short_name, mode_name, attribute
                        ));
                        continue;
                    }

                    let function_name = function.name.as_ref()
                        .map(ToString::to_string)
                        .unwrap_or_else(|| format!("{attribute} function {}", index + 1));
                    functions.push(ChannelFunction {
                        name: function_name,
                        dmx_min: start as u16,
                        dmx_max: end as u16,
                    });

                    if !function.channel_sets.is_empty() || !function.sub_channel_sets.is_empty() {
                        warnings.push(format!(
                            "{} / {} / {}: channel sets/sub-channel sets need a richer canonical representation.",
                            fixture.short_name, mode_name, attribute
                        ));
                    }
                    if function.custom_name.is_some()
                        || function.wheel.is_some()
                        || function.emitter.is_some()
                        || function.filter.is_some()
                        || function.color_space.is_some()
                        || function.gamut.is_some()
                        || function.dmx_profile.is_some()
                        || function.mode_master.is_some()
                    {
                        warnings.push(format!(
                            "{} / {} / {}: function metadata (custom names, physical resources, profiles or mode masters) is not fully mapped.",
                            fixture.short_name, mode_name, attribute
                        ));
                    }
                }

                let default_value = logical.channel_functions.first()
                    .map(|function| function.default.to(byte_count).min(u64::from(maximum)) as u16)
                    .unwrap_or(0);
                if logical.snap || logical.mib_fade != 0.0 || logical.dmx_change_time_limit != 0.0 {
                    warnings.push(format!(
                        "{} / {} / {}: snap/fade timing metadata is not yet represented.",
                        fixture.short_name, mode_name, attribute
                    ));
                }

                logical_channels.push(FixtureLogicalChannel {
                    attribute,
                    default_value,
                    functions,
                });
            }

            let channel_name = source_channel.name().to_string();
            if source_channel.initial_function.is_some() {
                warnings.push(format!(
                    "{} / {} / {}: explicit initial-function selection is not preserved yet.",
                    fixture.short_name, mode_name, channel_name
                ));
            }
            footprint = footprint.max(offsets.iter().copied().max().unwrap_or(0) + 1);
            channels.push(FixtureChannel {
                name: channel_name,
                offsets,
                resolution,
                logical_channels,
            });

            if source_channel.highlight.is_some() {
                warnings.push(format!(
                    "{} / {}: channel highlight values are not yet mapped.",
                    fixture.short_name, mode_name
                ));
            }
        }

        if channels.is_empty() || footprint == 0 {
            warnings.push(format!(
                "{}: skipped mode '{}' because no supported channels remained.",
                fixture.short_name, mode_name
            ));
            continue;
        }

        modes.push(FixtureMode { name: mode_name, footprint, channels });
    }

    if modes.is_empty() {
        warnings.push(format!(
            "{}: no modes could be converted to the current canonical model.",
            fixture.short_name
        ));
        return None;
    }

    let profile = FixtureProfile {
        id,
        manufacturer,
        model,
        source: Some(ProfileSource {
            format: ProfileSourceFormat::Gdtf,
            file_name: file_name.map(str::to_string),
            data_version: Some(data_version.to_string()),
        }),
        modes,
    };

    if let Err(error) = profile.validate() {
        warnings.push(format!(
            "{}: converted profile failed canonical validation and was skipped: {error:?}.",
            fixture.short_name
        ));
        return None;
    }

    Some(profile)
}

pub fn import_gdtf<R: Read + Seek + 'static>(
    reader: R,
    file_name: Option<&str>,
) -> Result<GdtfImportResult, GdtfImportError> {
    let file = GdtfFile::new(reader)
        .map_err(|error| GdtfImportError(format!("{error:?}")))?;
    let data_version = format!("{:?}", file.description.data_version);
    let mut warnings = Vec::new();

    let profiles = file.description.fixture_types.iter()
        .filter_map(|fixture| convert_fixture_type(fixture, &data_version, file_name, &mut warnings))
        .collect::<Vec<_>>();

    if file.description.fixture_types.is_empty() {
        warnings.push("GDTF package contains no fixture types".into());
    }
    if profiles.is_empty() && !file.description.fixture_types.is_empty() {
        warnings.push("No fixture types could be converted; inspect the warnings before using this package.".into());
    }

    Ok(GdtfImportResult { data_version, profiles, warnings })
}

pub fn inspect_gdtf<R: Read + Seek + 'static>(
    reader: R,
) -> Result<GdtfImportReport, GdtfImportError> {
    let result = import_gdtf(reader, None)?;
    let fixture_types = result.profiles.iter().map(|profile| GdtfFixtureSummary {
        manufacturer: profile.manufacturer.clone(),
        model: profile.model.clone(),
        modes: profile.modes.iter().map(|mode| GdtfModeSummary {
            name: mode.name.clone(),
            dmx_channel_count: mode.channels.len(),
        }).collect(),
    }).collect();

    Ok(GdtfImportReport {
        data_version: result.data_version,
        fixture_types,
        warnings: result.warnings,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn invalid_zip_is_reported_as_import_error() {
        let result = import_gdtf(std::io::Cursor::new(b"not a gdtf archive".to_vec()), None);
        assert!(result.is_err());
    }

    #[test]
    fn converts_gdtf_offsets_to_zero_based_canonical_offsets() {
        let (offsets, resolution) = convert_offsets(&[1, 2]).unwrap();
        assert_eq!(offsets, vec![0, 1]);
        assert_eq!(resolution, ChannelResolution::SixteenBit);
        assert!(convert_offsets(&[0]).is_err());
        assert!(convert_offsets(&[1, 2, 3]).is_err());
    }

    #[test]
    fn creates_stable_lowercase_profile_slug_parts() {
        assert_eq!(slug("ACME Lighting / Co."), "acme-lighting-co");
    }
}
