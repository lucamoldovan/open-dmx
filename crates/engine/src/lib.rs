//! Profile-driven fixture value compilation into complete DMX universe frames.
//!
//! This crate is deliberately independent of the UI and output protocols. It
//! translates fixture patches plus explicit logical-channel values into
//! deterministic 512-slot frames. Output timing and transport remain owned by
//! the output scheduler and drivers.

pub mod effects;

use std::collections::{BTreeMap, BTreeSet};

use serde::Deserialize;
use open_dmx_domain::{
    DmxFrame, EffectDefinition, EffectWaveform as DomainEffectWaveform, FixturePatch, FixtureProfile, PatchAddress, UniverseId,
};

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FixtureControl {
    pub patch_id: String,
    /// Zero-based index into the selected fixture mode's physical channels.
    pub channel_index: usize,
    /// Zero-based logical-channel index on that physical channel.
    pub logical_channel_index: usize,
    /// 8-bit values are 0..=255; 16-bit values are 0..=65535.
    pub value: u16,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EngineError {
    InvalidProfile(String),
    DuplicateProfileId(String),
    DuplicatePatchId(String),
    MissingProfile { patch_id: String, profile_id: String },
    MissingMode { patch_id: String, mode_name: String },
    InvalidPatchFootprint(String),
    InvalidUniverse { patch_id: String, universe: u32 },
    OverlappingPatches { first: String, second: String, universe: u32 },
    UnknownPatch(String),
    ChannelOutOfRange { patch_id: String, channel_index: usize },
    LogicalChannelOutOfRange { patch_id: String, channel_index: usize, logical_channel_index: usize },
    ValueOutOfRange { patch_id: String, channel_index: usize, value: u16, maximum: u16 },
    ConflictingPhysicalChannelControl { patch_id: String, channel_index: usize },
    InvalidEffect(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MergeMode {
    /// Highest-priority source wins; equal-priority sources use the highest DMX value.
    HighestTakesPrecedence,
    /// Highest-priority source wins; equal-priority sources use the most recently ordered source.
    LatestTakesPrecedence,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ControlLayer {
    pub priority: u8,
    /// Monotonically increasing source order; larger values are newer.
    pub order: u64,
    pub controls: Vec<FixtureControl>,
}

/// Merge sparse programmer/scene layers by physical fixture channel.
/// Missing controls are OFF (no contribution), never an implicit zero.
/// Priority is resolved before HTP/LTP. HTP chooses the greatest value among
/// equal-priority sources; LTP chooses the newest source among equal priority.
pub fn merge_fixture_control_layers(layers: &[ControlLayer], mode: MergeMode) -> Result<Vec<FixtureControl>, EngineError> {
    type Key = (String, usize);
    let mut candidates: BTreeMap<Key, Vec<(u8, u64, FixtureControl)>> = BTreeMap::new();
    for layer in layers {
        let mut seen = BTreeSet::new();
        for control in &layer.controls {
            let key = (control.patch_id.clone(), control.channel_index);
            if !seen.insert(key.clone()) {
                return Err(EngineError::ConflictingPhysicalChannelControl { patch_id: control.patch_id.clone(), channel_index: control.channel_index });
            }
            candidates.entry(key).or_default().push((layer.priority, layer.order, control.clone()));
        }
    }
    let mut merged = Vec::with_capacity(candidates.len());
    for ((patch_id, channel_index), mut values) in candidates {
        let highest_priority = values.iter().map(|item| item.0).max().unwrap_or(0);
        values.retain(|item| item.0 == highest_priority);
        let winner = match mode {
            MergeMode::HighestTakesPrecedence => values.into_iter().max_by_key(|item| (item.2.value, item.1)),
            MergeMode::LatestTakesPrecedence => values.into_iter().max_by_key(|item| item.1),
        };
        if let Some((_, _, control)) = winner {
            debug_assert_eq!(control.patch_id, patch_id);
            debug_assert_eq!(control.channel_index, channel_index);
            merged.push(control);
        }
    }
    Ok(merged)
}
#[derive(Debug, Clone)]
struct ResolvedPatch<'a> {
    patch: &'a FixturePatch,
    mode: &'a open_dmx_domain::FixtureMode,
}

fn resolve_patches<'a>(
    profiles: &'a [FixtureProfile],
    patches: &'a [FixturePatch],
) -> Result<Vec<ResolvedPatch<'a>>, EngineError> {
    let mut profile_map = BTreeMap::new();
    for profile in profiles {
        profile.validate().map_err(|error| EngineError::InvalidProfile(format!("{}: {error:?}", profile.id)))?;
        if profile_map.insert(profile.id.as_str(), profile).is_some() {
            return Err(EngineError::DuplicateProfileId(profile.id.clone()));
        }
    }

    let mut patch_ids = BTreeSet::new();
    let mut resolved = Vec::with_capacity(patches.len());
    for patch in patches {
        if !patch_ids.insert(patch.id.as_str()) {
            return Err(EngineError::DuplicatePatchId(patch.id.clone()));
        }
        let profile = profile_map.get(patch.profile_id.as_str()).ok_or_else(|| {
            EngineError::MissingProfile {
                patch_id: patch.id.clone(),
                profile_id: patch.profile_id.clone(),
            }
        })?;
        if patch.universe.0 == 0 {
            return Err(EngineError::InvalidUniverse { patch_id: patch.id.clone(), universe: 0 });
        }
        PatchAddress::new(patch.address.start(), patch.address.footprint())
            .map_err(|_| EngineError::InvalidPatchFootprint(patch.id.clone()))?;
        let mode = profile.modes.iter().find(|mode| mode.name == patch.mode_name)
            .ok_or_else(|| EngineError::MissingMode {
                patch_id: patch.id.clone(),
                mode_name: patch.mode_name.clone(),
            })?;
        if patch.address.footprint() != mode.footprint {
            return Err(EngineError::InvalidPatchFootprint(patch.id.clone()));
        }
        resolved.push(ResolvedPatch { patch, mode });
    }

    for (index, left) in resolved.iter().enumerate() {
        for right in resolved.iter().skip(index + 1) {
            if left.patch.universe == right.patch.universe
                && left.patch.address.start() <= right.patch.address.end()
                && right.patch.address.start() <= left.patch.address.end()
            {
                return Err(EngineError::OverlappingPatches {
                    first: left.patch.id.clone(),
                    second: right.patch.id.clone(),
                    universe: left.patch.universe.0,
                });
            }
        }
    }
    Ok(resolved)
}

/// Deterministically interpolate a complete programmer state between two looks.
///
/// Controls are keyed by fixture/physical channel/logical channel. A channel
/// absent from one side is held at the value supplied by the other side; this
/// makes partial snapshots safe to transition without implicitly zeroing
/// unrelated channels. The function is pure: callers provide elapsed time,
/// and no wall-clock timer or output side effect is used here.
pub fn interpolate_fixture_controls(
    from: &[FixtureControl],
    to: &[FixtureControl],
    elapsed_ms: u32,
    fade_ms: u32,
) -> Result<Vec<FixtureControl>, EngineError> {
    // One physical channel can expose several logical attributes. During a
    // transition, key by physical channel and use the destination logical
    // attribute where present so the result never contains conflicting values.
    type Key = (String, usize);
    let mut starts: BTreeMap<Key, (usize, u16)> = BTreeMap::new();
    let mut targets: BTreeMap<Key, (usize, u16)> = BTreeMap::new();

    for control in from {
        let key = (control.patch_id.clone(), control.channel_index);
        if starts.insert(key, (control.logical_channel_index, control.value)).is_some() {
            return Err(EngineError::ConflictingPhysicalChannelControl {
                patch_id: control.patch_id.clone(),
                channel_index: control.channel_index,
            });
        }
    }
    for control in to {
        let key = (control.patch_id.clone(), control.channel_index);
        if targets.insert(key, (control.logical_channel_index, control.value)).is_some() {
            return Err(EngineError::ConflictingPhysicalChannelControl {
                patch_id: control.patch_id.clone(),
                channel_index: control.channel_index,
            });
        }
    }

    let progress = elapsed_ms.min(fade_ms);
    let mut keys: BTreeSet<Key> = starts.keys().cloned().collect();
    keys.extend(targets.keys().cloned());

    let controls = keys.into_iter().map(|(patch_id, channel_index)| {
        let start = starts.get(&(patch_id.clone(), channel_index)).copied()
            .or_else(|| targets.get(&(patch_id.clone(), channel_index)).copied())
            .unwrap_or((0, 0));
        let target = targets.get(&(patch_id.clone(), channel_index)).copied()
            .unwrap_or(start);
        let value = if fade_ms == 0 || progress >= fade_ms {
            target.1
        } else {
            let delta = i64::from(target.1) - i64::from(start.1);
            let scaled = delta * i64::from(progress) / i64::from(fade_ms);
            (i64::from(start.1) + scaled).clamp(0, i64::from(u16::MAX)) as u16
        };
        FixtureControl {
            patch_id,
            channel_index,
            logical_channel_index: target.0,
            value,
        }
    }).collect();
    Ok(controls)
}

/// Compile a full frame for every universe containing a patched fixture.
///
/// Each physical channel defaults to the first logical channel's declared
/// default. A control explicitly selects one logical channel on that physical
/// channel. At most one control may target a physical channel per fixture;
/// callers must resolve mutually exclusive logical-channel selection before
/// rendering. 16-bit values are written coarse/MSB first, then fine/LSB.
pub fn compile_universe_frames(
    profiles: &[FixtureProfile],
    patches: &[FixturePatch],
    controls: &[FixtureControl],
) -> Result<BTreeMap<UniverseId, DmxFrame>, EngineError> {
    let resolved = resolve_patches(profiles, patches)?;
    let mut profile_frames: BTreeMap<UniverseId, DmxFrame> = BTreeMap::new();

    let mut controls_by_patch: BTreeMap<&str, Vec<&FixtureControl>> = BTreeMap::new();
    let known_patch_ids: BTreeSet<&str> = resolved.iter().map(|item| item.patch.id.as_str()).collect();
    for control in controls {
        if !known_patch_ids.contains(control.patch_id.as_str()) {
            return Err(EngineError::UnknownPatch(control.patch_id.clone()));
        }
        controls_by_patch.entry(control.patch_id.as_str()).or_default().push(control);
    }

    for item in resolved {
        let frame = profile_frames.entry(item.patch.universe).or_insert_with(DmxFrame::new);
        let fixture_controls = controls_by_patch.get(item.patch.id.as_str()).cloned().unwrap_or_default();

        for (channel_index, channel) in item.mode.channels.iter().enumerate() {
            let matching = fixture_controls.iter().copied()
                .filter(|control| control.channel_index == channel_index)
                .collect::<Vec<_>>();
            if matching.len() > 1 {
                return Err(EngineError::ConflictingPhysicalChannelControl {
                    patch_id: item.patch.id.clone(),
                    channel_index,
                });
            }

            let value = if let Some(control) = matching.first() {
                channel.logical_channels.get(control.logical_channel_index)
                    .ok_or_else(|| EngineError::LogicalChannelOutOfRange {
                        patch_id: item.patch.id.clone(),
                        channel_index,
                        logical_channel_index: control.logical_channel_index,
                    })?;
                let maximum = channel.resolution.maximum();
                if control.value > maximum {
                    return Err(EngineError::ValueOutOfRange {
                        patch_id: item.patch.id.clone(),
                        channel_index,
                        value: control.value,
                        maximum,
                    });
                }
                control.value
            } else {
                channel.logical_channels[0].default_value
            };

            let coarse_address = item.patch.address.start() + channel.offsets[0];
            frame.set(coarse_address, (value >> if channel.offsets.len() == 2 { 8 } else { 0 }) as u8)
                .map_err(|_| EngineError::InvalidPatchFootprint(item.patch.id.clone()))?;
            if channel.offsets.len() == 2 {
                let fine_address = item.patch.address.start() + channel.offsets[1];
                frame.set(fine_address, (value & 0xff) as u8)
                    .map_err(|_| EngineError::InvalidPatchFootprint(item.patch.id.clone()))?;
            }
        }

        if let Some(extra) = fixture_controls.iter().find(|control| control.channel_index >= item.mode.channels.len()) {
            return Err(EngineError::ChannelOutOfRange {
                patch_id: item.patch.id.clone(),
                channel_index: extra.channel_index,
            });
        }
    }

    Ok(profile_frames)
}


/// Evaluate enabled project effects into sparse fixture controls.
///
/// Each definition's target_patch_ids order defines fixture phase order. The
/// function is pure: callers provide elapsed time and decide how/when to merge
/// the returned layer into output. Disabled definitions contribute nothing.
pub fn evaluate_effect_controls(
    profiles: &[FixtureProfile],
    patches: &[FixturePatch],
    effects: &[EffectDefinition],
    elapsed_seconds: f64,
) -> Result<Vec<FixtureControl>, EngineError> {
    use effects::{evaluate_effect, EffectParameters, EffectWaveform};

    let mut profile_map = BTreeMap::new();
    for profile in profiles {
        profile_map.insert(profile.id.as_str(), profile);
    }
    let mut patch_map = BTreeMap::new();
    for patch in patches {
        patch_map.insert(patch.id.as_str(), patch);
    }
    let mut controls = Vec::new();
    let mut seen = BTreeSet::new();

    for effect in effects.iter().filter(|effect| effect.enabled) {
        let waveform = match effect.waveform {
            DomainEffectWaveform::Sine => EffectWaveform::Sine,
            DomainEffectWaveform::Triangle => EffectWaveform::Triangle,
            DomainEffectWaveform::Square => EffectWaveform::Square,
            DomainEffectWaveform::SawtoothForward => EffectWaveform::SawtoothForward,
            DomainEffectWaveform::SawtoothReverse => EffectWaveform::SawtoothReverse,
        };
        let parameters = EffectParameters {
            rate_hz: effect.rate_hz,
            phase_cycles: effect.phase_cycles,
            fixture_phase_spread_cycles: effect.fixture_phase_spread_cycles,
            center: effect.center,
            size: effect.size,
        };

        for (fixture_index, patch_id) in effect.target_patch_ids.iter().enumerate() {
            let patch = patch_map.get(patch_id.as_str()).ok_or_else(|| EngineError::InvalidEffect(
                format!("effect {} references missing fixture {}", effect.id, patch_id)
            ))?;
            let profile = profile_map.get(patch.profile_id.as_str()).ok_or_else(|| EngineError::MissingProfile {
                patch_id: patch.id.clone(), profile_id: patch.profile_id.clone()
            })?;
            let mode = profile.modes.iter().find(|mode| mode.name == patch.mode_name)
                .ok_or_else(|| EngineError::MissingMode { patch_id: patch.id.clone(), mode_name: patch.mode_name.clone() })?;

            let mut matched = false;
            for (channel_index, channel) in mode.channels.iter().enumerate() {
                for (logical_channel_index, logical) in channel.logical_channels.iter().enumerate() {
                    if !logical.attribute.eq_ignore_ascii_case(&effect.attribute) { continue; }
                    matched = true;
                    let key = (patch.id.clone(), channel_index);
                    if !seen.insert(key) {
                        return Err(EngineError::ConflictingPhysicalChannelControl {
                            patch_id: patch.id.clone(), channel_index
                        });
                    }
                    let normalized = evaluate_effect(
                        waveform, parameters, elapsed_seconds, fixture_index, effect.target_patch_ids.len()
                    ).map_err(|error| EngineError::InvalidEffect(format!("{}: {:?}", effect.id, error)))?;
                    let maximum = channel.resolution.maximum();
                    let value = (normalized * f64::from(maximum)).round() as u16;
                    controls.push(FixtureControl {
                        patch_id: patch.id.clone(), channel_index, logical_channel_index, value
                    });
                }
            }
            if !matched {
                return Err(EngineError::InvalidEffect(format!(
                    "effect {} targets fixture {} without attribute {}", effect.id, patch.id, effect.attribute
                )));
            }
        }
    }
    Ok(controls)
}

#[cfg(test)]
mod tests {
    use super::*;
    use open_dmx_domain::{
        ChannelResolution, FixtureChannel, FixtureLogicalChannel, FixtureMode,
        PatchAddress,
    };

    fn profile() -> FixtureProfile {
        FixtureProfile {
            id: "profile-wash".into(),
            manufacturer: "Example".into(),
            model: "Wash".into(),
            source: None,
            modes: vec![FixtureMode {
                name: "Basic".into(),
                footprint: 3,
                channels: vec![
                    FixtureChannel {
                        name: "Dimmer".into(),
                        offsets: vec![0],
                        resolution: ChannelResolution::EightBit,
                        logical_channels: vec![FixtureLogicalChannel {
                            attribute: "Dimmer".into(), default_value: 10, functions: vec![],
                        }],
                    },
                    FixtureChannel {
                        name: "Pan".into(),
                        offsets: vec![1, 2],
                        resolution: ChannelResolution::SixteenBit,
                        logical_channels: vec![
                            FixtureLogicalChannel { attribute: "Pan".into(), default_value: 0x1234, functions: vec![] },
                            FixtureLogicalChannel { attribute: "PanFine".into(), default_value: 0x5678, functions: vec![] },
                        ],
                    },
                ],
            }],
        }
    }

    fn patch(id: &str, universe: u32, address: u16) -> FixturePatch {
        FixturePatch {
            id: id.into(), profile_id: "profile-wash".into(), mode_name: "Basic".into(),
            universe: UniverseId(universe), address: PatchAddress::new(address, 3).unwrap(),
        }
    }


    fn effect(id: &str, attribute: &str, enabled: bool, targets: Vec<String>) -> EffectDefinition {
        EffectDefinition {
            id: id.into(), name: id.into(), kind: open_dmx_domain::EffectKind::Value,
            target_patch_ids: targets, attribute: attribute.into(),
            waveform: DomainEffectWaveform::Square, rate_hz: 1.0, phase_cycles: 0.0,
            fixture_phase_spread_cycles: 0.0, center: 0.5, size: 0.5, enabled,
        }
    }

    #[test]
    fn enabled_effects_compile_to_profile_aware_eight_and_sixteen_bit_controls() {
        let effects = vec![
            effect("dimmer", "Dimmer", true, vec!["f1".into()]),
            effect("pan", "Pan", true, vec!["f1".into()]),
        ];
        let controls = evaluate_effect_controls(&[profile()], &[patch("f1", 1, 1)], &effects, 0.0).unwrap();
        assert_eq!(controls.len(), 2);
        assert_eq!(controls[0], FixtureControl { patch_id: "f1".into(), channel_index: 0, logical_channel_index: 0, value: 255 });
        assert_eq!(controls[1], FixtureControl { patch_id: "f1".into(), channel_index: 1, logical_channel_index: 0, value: 65535 });
    }

    #[test]
    fn disabled_effects_contribute_nothing_and_target_order_drives_phase() {
        let disabled = effect("off", "Dimmer", false, vec!["f1".into()]);
        assert!(evaluate_effect_controls(&[profile()], &[patch("f1", 1, 1)], &[disabled], 0.0).unwrap().is_empty());

        let mut spread = effect("spread", "Dimmer", true, vec!["f1".into(), "f2".into()]);
        spread.waveform = DomainEffectWaveform::SawtoothForward;
        spread.fixture_phase_spread_cycles = 0.5;
        let controls = evaluate_effect_controls(
            &[profile()], &[patch("f1", 1, 1), patch("f2", 1, 4)], &[spread], 0.0
        ).unwrap();
        assert_eq!(controls.iter().map(|control| control.value).collect::<Vec<_>>(), vec![0, 128]);
    }

    #[test]
    fn effect_compilation_rejects_missing_attribute_and_duplicate_effect_writes() {
        let missing = effect("bad", "Gobo", true, vec!["f1".into()]);
        assert!(matches!(evaluate_effect_controls(&[profile()], &[patch("f1", 1, 1)], &[missing], 0.0), Err(EngineError::InvalidEffect(_))));

        let effects = vec![effect("a", "Dimmer", true, vec!["f1".into()]), effect("b", "Dimmer", true, vec!["f1".into()])];
        assert!(matches!(evaluate_effect_controls(&[profile()], &[patch("f1", 1, 1)], &effects, 0.0), Err(EngineError::ConflictingPhysicalChannelControl { .. })));
    }

    #[test]
    fn htp_merge_uses_highest_priority_then_highest_value_and_ignores_off() {
        let layers = vec![
            ControlLayer { priority: 100, order: 1, controls: vec![FixtureControl { patch_id: "f1".into(), channel_index: 0, logical_channel_index: 0, value: 180 }] },
            ControlLayer { priority: 100, order: 2, controls: vec![FixtureControl { patch_id: "f1".into(), channel_index: 0, logical_channel_index: 0, value: 220 }] },
            ControlLayer { priority: 90, order: 3, controls: vec![FixtureControl { patch_id: "f1".into(), channel_index: 0, logical_channel_index: 0, value: 255 }] },
            ControlLayer { priority: 100, order: 4, controls: vec![] },
        ];
        let merged = merge_fixture_control_layers(&layers, MergeMode::HighestTakesPrecedence).unwrap();
        assert_eq!(merged.len(), 1); assert_eq!(merged[0].value, 220);
    }
    #[test]
    fn ltp_merge_uses_latest_order_after_priority_filter() {
        let layers = vec![
            ControlLayer { priority: 100, order: 1, controls: vec![FixtureControl { patch_id: "f1".into(), channel_index: 0, logical_channel_index: 0, value: 50 }] },
            ControlLayer { priority: 100, order: 2, controls: vec![FixtureControl { patch_id: "f1".into(), channel_index: 0, logical_channel_index: 0, value: 20 }] },
            ControlLayer { priority: 110, order: 0, controls: vec![FixtureControl { patch_id: "f1".into(), channel_index: 0, logical_channel_index: 0, value: 10 }] },
        ];
        let merged = merge_fixture_control_layers(&layers, MergeMode::LatestTakesPrecedence).unwrap();
        assert_eq!(merged[0].value, 10);
    }
    #[test]
    fn merge_rejects_duplicate_physical_channel_inside_one_layer() {
        let layers = vec![ControlLayer { priority: 100, order: 1, controls: vec![
            FixtureControl { patch_id: "f1".into(), channel_index: 0, logical_channel_index: 0, value: 10 },
            FixtureControl { patch_id: "f1".into(), channel_index: 0, logical_channel_index: 1, value: 20 },
        ] }];
        assert!(matches!(merge_fixture_control_layers(&layers, MergeMode::HighestTakesPrecedence), Err(EngineError::ConflictingPhysicalChannelControl { .. })));
    }
    #[test]
    fn cue_interpolation_is_deterministic_for_eight_and_sixteen_bit_values() {
        let from = vec![
            FixtureControl { patch_id: "f1".into(), channel_index: 0, logical_channel_index: 0, value: 0 },
            FixtureControl { patch_id: "f1".into(), channel_index: 1, logical_channel_index: 0, value: 0x1000 },
        ];
        let to = vec![
            FixtureControl { patch_id: "f1".into(), channel_index: 0, logical_channel_index: 0, value: 200 },
            FixtureControl { patch_id: "f1".into(), channel_index: 1, logical_channel_index: 0, value: 0xF000 },
        ];
        let start = interpolate_fixture_controls(&from, &to, 0, 1000).unwrap();
        assert_eq!(start[0].value, 0);
        assert_eq!(start[1].value, 0x1000);
        let middle = interpolate_fixture_controls(&from, &to, 500, 1000).unwrap();
        assert_eq!(middle[0].value, 100);
        assert_eq!(middle[1].value, 0x8000);
        let end = interpolate_fixture_controls(&from, &to, 1500, 1000).unwrap();
        assert_eq!(end[0].value, 200);
        assert_eq!(end[1].value, 0xF000);
    }

    #[test]
    fn cue_interpolation_holds_channels_missing_from_either_partial_look() {
        let from = vec![FixtureControl { patch_id: "f1".into(), channel_index: 0, logical_channel_index: 0, value: 42 }];
        let to = vec![FixtureControl { patch_id: "f1".into(), channel_index: 1, logical_channel_index: 0, value: 200 }];
        let middle = interpolate_fixture_controls(&from, &to, 50, 100).unwrap();
        assert_eq!(middle.len(), 2);
        assert_eq!(middle[0].value, 42);
        assert_eq!(middle[1].value, 200);
    }

    #[test]
    fn cue_interpolation_switches_logical_attribute_without_duplicate_physical_controls() {
        let from = vec![FixtureControl { patch_id: "f1".into(), channel_index: 0, logical_channel_index: 0, value: 10 }];
        let to = vec![FixtureControl { patch_id: "f1".into(), channel_index: 0, logical_channel_index: 1, value: 240 }];
        let middle = interpolate_fixture_controls(&from, &to, 50, 100).unwrap();
        assert_eq!(middle.len(), 1);
        assert_eq!(middle[0].logical_channel_index, 1);
        assert_eq!(middle[0].value, 125);
    }

    #[test]
    fn cue_interpolation_rejects_duplicate_physical_channel_controls() {
        let duplicate = vec![
            FixtureControl { patch_id: "f1".into(), channel_index: 0, logical_channel_index: 0, value: 10 },
            FixtureControl { patch_id: "f1".into(), channel_index: 0, logical_channel_index: 1, value: 20 },
        ];
        assert!(matches!(
            interpolate_fixture_controls(&duplicate, &[], 50, 100),
            Err(EngineError::ConflictingPhysicalChannelControl { .. })
        ));
    }

    #[test]
    fn zero_duration_cue_transition_applies_target_immediately() {
        let from = vec![FixtureControl { patch_id: "f1".into(), channel_index: 0, logical_channel_index: 0, value: 10 }];
        let to = vec![FixtureControl { patch_id: "f1".into(), channel_index: 0, logical_channel_index: 0, value: 240 }];
        assert_eq!(interpolate_fixture_controls(&from, &to, 0, 0).unwrap()[0].value, 240);
    }

    #[test]
    fn compiles_defaults_and_msb_first_sixteen_bit_values() {
        let frames = compile_universe_frames(&[profile()], &[patch("f1", 1, 10)], &[]).unwrap();
        let frame = &frames[&UniverseId(1)];
        assert_eq!(frame.get(10), Some(10));
        assert_eq!(frame.get(11), Some(0x12));
        assert_eq!(frame.get(12), Some(0x34));
    }

    #[test]
    fn applies_explicit_logical_channel_value_and_keeps_universe_isolation() {
        let frames = compile_universe_frames(
            &[profile()],
            &[patch("f1", 1, 1), patch("f2", 2, 20)],
            &[FixtureControl { patch_id: "f2".into(), channel_index: 1, logical_channel_index: 1, value: 0xABCD }],
        ).unwrap();
        assert_eq!(frames[&UniverseId(1)].get(2), Some(0x12));
        assert_eq!(frames[&UniverseId(2)].get(21), Some(0xAB));
        assert_eq!(frames[&UniverseId(2)].get(22), Some(0xCD));
    }

    #[test]
    fn rejects_invalid_values_and_conflicting_controls() {
        let invalid = FixtureControl { patch_id: "f1".into(), channel_index: 0, logical_channel_index: 0, value: 256 };
        assert!(matches!(
            compile_universe_frames(&[profile()], &[patch("f1", 1, 1)], &[invalid]),
            Err(EngineError::ValueOutOfRange { .. })
        ));

        let controls = [
            FixtureControl { patch_id: "f1".into(), channel_index: 0, logical_channel_index: 0, value: 1 },
            FixtureControl { patch_id: "f1".into(), channel_index: 0, logical_channel_index: 0, value: 2 },
        ];
        assert!(matches!(
            compile_universe_frames(&[profile()], &[patch("f1", 1, 1)], &controls),
            Err(EngineError::ConflictingPhysicalChannelControl { .. })
        ));
    }

    #[test]
    fn rejects_unknown_fixture_channel_and_patch_references() {
        let unknown_patch = FixtureControl { patch_id: "missing".into(), channel_index: 0, logical_channel_index: 0, value: 1 };
        assert!(matches!(
            compile_universe_frames(&[profile()], &[patch("f1", 1, 1)], &[unknown_patch]),
            Err(EngineError::UnknownPatch(_))
        ));

        let bad_channel = FixtureControl { patch_id: "f1".into(), channel_index: 8, logical_channel_index: 0, value: 1 };
        assert!(matches!(
            compile_universe_frames(&[profile()], &[patch("f1", 1, 1)], &[bad_channel]),
            Err(EngineError::ChannelOutOfRange { .. })
        ));
    }

    #[test]
    fn rejects_zero_universe_and_invalid_deserialized_patch_address() {
        let zero_universe = patch("f1", 0, 1);
        assert!(matches!(
            compile_universe_frames(&[profile()], &[zero_universe], &[]),
            Err(EngineError::InvalidUniverse { .. })
        ));

        let mut invalid_address = patch("f1", 1, 1);
        invalid_address.address = serde_json::from_str(r#"{"start":511,"footprint":3}"#)
            .unwrap_or_else(|_| PatchAddress::new(510, 3).unwrap());
        assert!(matches!(
            compile_universe_frames(&[profile()], &[invalid_address], &[]),
            Err(EngineError::InvalidPatchFootprint(_))
        ));
    }

    #[test]
    fn rejects_overlapping_patches_before_writing_frames() {
        assert!(matches!(
            compile_universe_frames(&[profile()], &[patch("f1", 1, 1), patch("f2", 1, 3)], &[]),
            Err(EngineError::OverlappingPatches { .. })
        ));
    }
}
