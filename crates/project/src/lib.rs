//! Versioned project document validation and crash-resistant file writes.
//!
//! JSON is the current development codec, not yet the final user-facing
//! container/extension decision. Assets and package layout remain open.

use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    io::Write,
    path::Path,
};

use open_dmx_domain::{EffectDefinition, FixturePatch, FixtureProfile, PatchAddress};
use serde::{Deserialize, Serialize};

pub const CURRENT_SCHEMA_VERSION: u32 = 2;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProjectMetadata {
    pub id: String,
    pub name: String,
    pub created_utc: String,
    pub modified_utc: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ProjectDocument {
    pub schema_version: u32,
    pub metadata: ProjectMetadata,
    pub fixture_profiles: Vec<FixtureProfile>,
    pub patches: Vec<FixturePatch>,
    /// Persisted 2D stage positions in normalized 0..=10000 coordinates.
    #[serde(default)]
    pub fixture_layout: Vec<FixturePlacement>,
    #[serde(default)]
    pub fixture_groups: Vec<FixtureGroup>,
    #[serde(default)]
    pub scenes: Vec<FixtureScene>,
    #[serde(default)]
    pub scene_banks: Vec<SceneBank>,
    #[serde(default)]
    pub effects: Vec<EffectDefinition>,
    #[serde(default)]
    pub show_cues: Vec<ShowCue>,
    #[serde(default)]
    pub touch_pages: Vec<TouchPage>,
    /// Independent timeline lanes for Super Scenes.
    #[serde(default)]
    pub show_tracks: Vec<ShowTrack>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FixturePlacement {
    pub patch_id: String,
    pub x: u16,
    pub y: u16,
    #[serde(default)]
    pub rotation_degrees: u16,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FixtureGroup {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub patch_ids: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FixtureScene {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub values: Vec<SceneChannelValue>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SceneBank {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub scene_ids: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SceneChannelValue {
    pub patch_id: String,
    pub channel_index: usize,
    pub logical_channel_index: usize,
    pub value: u16,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShowCue {
    pub id: String,
    pub name: String,
    pub scene_id: String,
    pub duration_ms: u32,
    pub fade_ms: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShowTrack {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub clips: Vec<ShowClip>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShowClip {
    pub id: String,
    pub scene_id: String,
    pub start_ms: u64,
    pub duration_ms: u32,
    pub fade_in_ms: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TouchPage {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub buttons: Vec<TouchButton>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TouchButton {
    pub id: String,
    pub label: String,
    pub scene_id: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProjectError {
    Io(String),
    Serialization(String),
    UnsupportedSchemaVersion(u32),
    InvalidProject(String),
    AtomicWrite(String),
}

impl ProjectDocument {
    pub fn validate(&self) -> Result<(), ProjectError> {
        if self.schema_version != CURRENT_SCHEMA_VERSION {
            return Err(ProjectError::UnsupportedSchemaVersion(self.schema_version));
        }
        if self.metadata.id.trim().is_empty() || self.metadata.name.trim().is_empty() {
            return Err(ProjectError::InvalidProject("project ID and name are required".into()));
        }

        let mut profiles = BTreeMap::new();
        for profile in &self.fixture_profiles {
            profile.validate().map_err(|error| {
                ProjectError::InvalidProject(format!("profile {}: {error:?}", profile.id))
            })?;
            if profiles.insert(profile.id.as_str(), profile).is_some() {
                return Err(ProjectError::InvalidProject(format!("duplicate fixture profile ID: {}", profile.id)));
            }
        }

        let mut patch_ids = BTreeSet::new();
        for patch in &self.patches {
            if patch.id.trim().is_empty() || !patch_ids.insert(patch.id.as_str()) {
                return Err(ProjectError::InvalidProject(format!("missing or duplicate fixture patch ID: {}", patch.id)));
            }
            if patch.universe.0 == 0 {
                return Err(ProjectError::InvalidProject(format!(
                    "patch {} uses universe 0; application universe IDs start at 1",
                    patch.id
                )));
            }
            let profile = profiles.get(patch.profile_id.as_str())
                .ok_or_else(|| ProjectError::InvalidProject(format!("patch {} references missing profile {}", patch.id, patch.profile_id)))?;
            let mode = profile.modes.iter().find(|mode| mode.name == patch.mode_name)
                .ok_or_else(|| ProjectError::InvalidProject(format!("patch {} references missing mode {}", patch.id, patch.mode_name)))?;
            PatchAddress::new(patch.address.start(), patch.address.footprint())
                .map_err(|error| ProjectError::InvalidProject(format!("patch {} has invalid address: {error:?}", patch.id)))?;
            if patch.address.footprint() != mode.footprint {
                return Err(ProjectError::InvalidProject(format!(
                    "patch {} footprint {} does not match mode footprint {}",
                    patch.id, patch.address.footprint(), mode.footprint
                )));
            }
        }

        let patch_ids: BTreeSet<&str> = self.patches.iter().map(|patch| patch.id.as_str()).collect();
        let mut placed_fixtures = BTreeSet::new();
        for placement in &self.fixture_layout {
            if !patch_ids.contains(placement.patch_id.as_str()) {
                return Err(ProjectError::InvalidProject(format!("stage layout references missing fixture {}", placement.patch_id)));
            }
            if !placed_fixtures.insert(placement.patch_id.as_str()) {
                return Err(ProjectError::InvalidProject(format!("stage layout contains duplicate placement for fixture {}", placement.patch_id)));
            }
            if placement.x > 10_000 || placement.y > 10_000 || placement.rotation_degrees > 359 {
                return Err(ProjectError::InvalidProject(format!("stage placement for fixture {} is outside the supported coordinate/rotation range", placement.patch_id)));
            }
        }

        let mut group_ids = BTreeSet::new();
        for group in &self.fixture_groups {
            if group.id.trim().is_empty() || !group_ids.insert(group.id.as_str()) {
                return Err(ProjectError::InvalidProject(format!("missing or duplicate fixture group ID: {}", group.id)));
            }
            if group.name.trim().is_empty() {
                return Err(ProjectError::InvalidProject(format!("fixture group {} has an empty name", group.id)));
            }
            let mut members = BTreeSet::new();
            for patch_id in &group.patch_ids {
                if !members.insert(patch_id.as_str()) {
                    return Err(ProjectError::InvalidProject(format!("fixture group {} contains duplicate fixture {}", group.id, patch_id)));
                }
                if !patch_ids.contains(patch_id.as_str()) {
                    return Err(ProjectError::InvalidProject(format!("fixture group {} references missing fixture {}", group.id, patch_id)));
                }
            }
        }

        let mut scene_ids = BTreeSet::new();
        for scene in &self.scenes {
            if scene.id.trim().is_empty() || !scene_ids.insert(scene.id.as_str()) {
                return Err(ProjectError::InvalidProject(format!("missing or duplicate scene ID: {}", scene.id)));
            }
            if scene.name.trim().is_empty() {
                return Err(ProjectError::InvalidProject(format!("scene {} has an empty name", scene.id)));
            }
            let mut scene_channels = BTreeSet::new();
            for value in &scene.values {
                let key = (value.patch_id.as_str(), value.channel_index);
                if !scene_channels.insert(key) {
                    return Err(ProjectError::InvalidProject(format!("scene {} contains multiple values for the same physical channel", scene.id)));
                }
                let patch = self.patches.iter().find(|patch| patch.id == value.patch_id)
                    .ok_or_else(|| ProjectError::InvalidProject(format!("scene {} references missing fixture {}", scene.id, value.patch_id)))?;
                let profile = profiles.get(patch.profile_id.as_str()).expect("patch profile validated above");
                let mode = profile.modes.iter().find(|mode| mode.name == patch.mode_name).expect("patch mode validated above");
                let channel = mode.channels.get(value.channel_index)
                    .ok_or_else(|| ProjectError::InvalidProject(format!("scene {} references missing channel {}", scene.id, value.channel_index)))?;
                let logical = channel.logical_channels.get(value.logical_channel_index)
                    .ok_or_else(|| ProjectError::InvalidProject(format!("scene {} references missing logical channel {}", scene.id, value.logical_channel_index)))?;
                if value.value > channel.resolution.maximum() {
                    return Err(ProjectError::InvalidProject(format!("scene {} value exceeds channel resolution", scene.id)));
                }
                let _ = logical;
            }
        }

        let mut bank_ids = BTreeSet::new();
        for bank in &self.scene_banks {
            if bank.id.trim().is_empty() || !bank_ids.insert(bank.id.as_str()) || bank.name.trim().is_empty() {
                return Err(ProjectError::InvalidProject(format!("scene bank {} has an empty name or duplicate/empty ID", bank.id)));
            }
            let mut members = BTreeSet::new();
            for scene_id in &bank.scene_ids {
                if !members.insert(scene_id.as_str()) {
                    return Err(ProjectError::InvalidProject(format!("scene bank {} contains duplicate scene {}", bank.id, scene_id)));
                }
                if !scene_ids.contains(scene_id.as_str()) {
                    return Err(ProjectError::InvalidProject(format!("scene bank {} references missing scene {}", bank.id, scene_id)));
                }
            }
        }

        let mut effect_ids = BTreeSet::new();
        for effect in &self.effects {
            if effect.id.trim().is_empty() || !effect_ids.insert(effect.id.as_str()) || effect.name.trim().is_empty() {
                return Err(ProjectError::InvalidProject(format!("effect {} has an empty name or duplicate/empty ID", effect.id)));
            }
            if effect.attribute.trim().is_empty() || effect.target_patch_ids.is_empty() {
                return Err(ProjectError::InvalidProject(format!("effect {} needs an attribute and at least one target fixture", effect.id)));
            }
            if !effect.rate_hz.is_finite() || effect.rate_hz < 0.0
                || !effect.phase_cycles.is_finite()
                || !effect.fixture_phase_spread_cycles.is_finite()
                || !effect.center.is_finite() || !(0.0..=1.0).contains(&effect.center)
                || !effect.size.is_finite() || !(0.0..=1.0).contains(&effect.size) {
                return Err(ProjectError::InvalidProject(format!("effect {} has invalid waveform parameters", effect.id)));
            }
            let mut targets = BTreeSet::new();
            for patch_id in &effect.target_patch_ids {
                if !targets.insert(patch_id.as_str()) || !patch_ids.contains(patch_id.as_str()) {
                    return Err(ProjectError::InvalidProject(format!("effect {} has a duplicate or missing target fixture {}", effect.id, patch_id)));
                }
                let patch = self.patches.iter().find(|patch| patch.id == *patch_id).expect("patch ID checked above");
                let profile = profiles.get(patch.profile_id.as_str()).expect("patch profile validated above");
                let mode = profile.modes.iter().find(|mode| mode.name == patch.mode_name).expect("patch mode validated above");
                if !mode.channels.iter().flat_map(|channel| &channel.logical_channels).any(|logical| logical.attribute.eq_ignore_ascii_case(&effect.attribute)) {
                    return Err(ProjectError::InvalidProject(format!("effect {} targets fixture {} which has no {} attribute", effect.id, patch_id, effect.attribute)));
                }
            }
        }

        let mut cue_ids = BTreeSet::new();
        let scene_ids: BTreeSet<&str> = self.scenes.iter().map(|scene| scene.id.as_str()).collect();
        for cue in &self.show_cues {
            if cue.id.trim().is_empty() || !cue_ids.insert(cue.id.as_str()) {
                return Err(ProjectError::InvalidProject(format!("missing or duplicate show cue ID: {}", cue.id)));
            }
            if cue.name.trim().is_empty() || !scene_ids.contains(cue.scene_id.as_str()) {
                return Err(ProjectError::InvalidProject(format!("show cue {} has an empty name or references a missing scene", cue.id)));
            }
            if cue.duration_ms == 0 || cue.fade_ms > cue.duration_ms {
                return Err(ProjectError::InvalidProject(format!("show cue {} has invalid duration/fade timing", cue.id)));
            }
        }

        let mut track_ids = BTreeSet::new();
        let mut clip_ids = BTreeSet::new();
        for track in &self.show_tracks {
            if track.id.trim().is_empty() || track.name.trim().is_empty() || !track_ids.insert(track.id.as_str()) {
                return Err(ProjectError::InvalidProject(format!("show track {} has an empty name or duplicate/empty ID", track.id)));
            }
            for clip in &track.clips {
                if clip.id.trim().is_empty() || !clip_ids.insert(clip.id.as_str()) {
                    return Err(ProjectError::InvalidProject(format!("show clip {} has a duplicate/empty ID", clip.id)));
                }
                if !scene_ids.contains(clip.scene_id.as_str()) {
                    return Err(ProjectError::InvalidProject(format!("show clip {} references missing scene {}", clip.id, clip.scene_id)));
                }
                if clip.duration_ms == 0 || clip.fade_in_ms > clip.duration_ms
                    || clip.start_ms.checked_add(u64::from(clip.duration_ms)).is_none() {
                    return Err(ProjectError::InvalidProject(format!("show clip {} has invalid timing", clip.id)));
                }
            }
        }

        let mut touch_page_ids = BTreeSet::new();
        let mut touch_button_ids = BTreeSet::new();
        for page in &self.touch_pages {
            if page.id.trim().is_empty() || !touch_page_ids.insert(page.id.as_str()) || page.name.trim().is_empty() {
                return Err(ProjectError::InvalidProject(format!("touch page {} has an empty name or duplicate/empty ID", page.id)));
            }
            for button in &page.buttons {
                if button.id.trim().is_empty() || !touch_button_ids.insert(button.id.as_str()) || button.label.trim().is_empty() || !scene_ids.contains(button.scene_id.as_str()) {
                    return Err(ProjectError::InvalidProject(format!("touch page {} contains an invalid button or missing scene reference", page.id)));
                }
            }
        }

        for (index, left) in self.patches.iter().enumerate() {
            for right in self.patches.iter().skip(index + 1) {
                if left.universe == right.universe
                    && left.address.start() <= right.address.end()
                    && right.address.start() <= left.address.end()
                {
                    return Err(ProjectError::InvalidProject(format!(
                        "fixture patches {} and {} overlap in universe {}",
                        left.id, right.id, left.universe.0
                    )));
                }
            }
        }
        Ok(())
    }
}

#[derive(Deserialize)]
struct ProjectV0 {
    project_id: String,
    name: String,
    #[serde(default)]
    created_utc: String,
    #[serde(default)]
    fixture_profiles: Vec<FixtureProfile>,
    #[serde(default)]
    patches: Vec<FixturePatch>,
}

pub fn decode_project(bytes: &[u8]) -> Result<ProjectDocument, ProjectError> {
    let value: serde_json::Value = serde_json::from_slice(bytes)
        .map_err(|error| ProjectError::Serialization(error.to_string()))?;
    let raw_version = value.get("schema_version").and_then(serde_json::Value::as_u64)
        .ok_or_else(|| ProjectError::Serialization("missing numeric schema_version".into()))?;
    let version = u32::try_from(raw_version)
        .map_err(|_| ProjectError::Serialization("schema_version exceeds the supported integer range".into()))?;

    let document = match version {
        CURRENT_SCHEMA_VERSION => serde_json::from_value(value)
            .map_err(|error| ProjectError::Serialization(error.to_string()))?,
        1 => {
            let mut migrated: ProjectDocument = serde_json::from_value(value)
                .map_err(|error| ProjectError::Serialization(error.to_string()))?;
            migrated.schema_version = CURRENT_SCHEMA_VERSION;
            migrated
        }
        0 => {
            let old: ProjectV0 = serde_json::from_value(value)
                .map_err(|error| ProjectError::Serialization(error.to_string()))?;
            ProjectDocument {
                schema_version: CURRENT_SCHEMA_VERSION,
                metadata: ProjectMetadata {
                    id: old.project_id,
                    name: old.name,
                    created_utc: old.created_utc.clone(),
                    modified_utc: old.created_utc,
                },
                fixture_profiles: old.fixture_profiles,
                patches: old.patches,
                fixture_layout: Vec::new(),
                fixture_groups: Vec::new(),
                scenes: Vec::new(),
                scene_banks: Vec::new(),
                effects: Vec::new(),
                show_cues: Vec::new(),
                touch_pages: Vec::new(),
                show_tracks: Vec::new(),
            }
        }
        other => return Err(ProjectError::UnsupportedSchemaVersion(other)),
    };

    document.validate()?;
    Ok(document)
}

pub fn encode_project(document: &ProjectDocument) -> Result<Vec<u8>, ProjectError> {
    document.validate()?;
    serde_json::to_vec_pretty(document).map_err(|error| ProjectError::Serialization(error.to_string()))
}

pub fn save_project_atomic(path: &Path, document: &ProjectDocument) -> Result<(), ProjectError> {
    let bytes = encode_project(document)?;
    let parent = path.parent().filter(|parent| !parent.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let mut temporary = tempfile::NamedTempFile::new_in(parent)
        .map_err(|error| ProjectError::Io(error.to_string()))?;
    temporary.write_all(&bytes).map_err(|error| ProjectError::Io(error.to_string()))?;
    temporary.as_file().sync_all().map_err(|error| ProjectError::Io(error.to_string()))?;
    temporary.persist(path).map_err(|error| ProjectError::AtomicWrite(error.to_string()))?;
    Ok(())
}

pub fn load_project(path: &Path) -> Result<ProjectDocument, ProjectError> {
    let bytes = fs::read(path).map_err(|error| ProjectError::Io(error.to_string()))?;
    decode_project(&bytes)
}

#[cfg(test)]
mod tests {
    use super::*;
    use open_dmx_domain::{ChannelResolution, EffectDefinition, EffectKind, EffectWaveform, FixtureChannel, FixtureLogicalChannel, FixtureMode, UniverseId};

    fn sample() -> ProjectDocument {
        let profile = FixtureProfile {
            id: "profile-1".into(), manufacturer: "ACME".into(), model: "Wash".into(),
            source: None,
            modes: vec![FixtureMode {
                name: "Basic".into(), footprint: 2,
                channels: vec![
                    FixtureChannel { name: "Dimmer".into(), offsets: vec![0], resolution: ChannelResolution::EightBit, logical_channels: vec![FixtureLogicalChannel { attribute: "Dimmer".into(), default_value: 0, functions: vec![] }] },
                    FixtureChannel { name: "Red".into(), offsets: vec![1], resolution: ChannelResolution::EightBit, logical_channels: vec![FixtureLogicalChannel { attribute: "ColourAdd_R".into(), default_value: 0, functions: vec![] }] },
                ],
            }],
        };
        ProjectDocument {
            schema_version: CURRENT_SCHEMA_VERSION,
            metadata: ProjectMetadata { id: "project-1".into(), name: "Test show".into(), created_utc: "2026-01-01T00:00:00Z".into(), modified_utc: "2026-01-01T00:00:00Z".into() },
            fixture_profiles: vec![profile],
            patches: vec![FixturePatch { id: "fixture-1".into(), profile_id: "profile-1".into(), mode_name: "Basic".into(), universe: UniverseId(1), address: PatchAddress::new(1, 2).unwrap() }],
            fixture_layout: Vec::new(),
            fixture_groups: Vec::new(),
            scenes: Vec::new(),
            scene_banks: Vec::new(),
            effects: Vec::new(),
            show_cues: Vec::new(),
            touch_pages: Vec::new(),
            show_tracks: Vec::new(),
        }
    }

    #[test]
    fn scene_banks_round_trip_and_validate_scene_membership() {
        let mut document = sample();
        document.scenes.push(FixtureScene { id: "scene-1".into(), name: "Open".into(), values: vec![] });
        document.scene_banks.push(SceneBank { id: "bank-1".into(), name: "Looks".into(), scene_ids: vec!["scene-1".into()] });
        let encoded = encode_project(&document).unwrap();
        assert_eq!(decode_project(&encoded).unwrap(), document);

        document.scene_banks[0].scene_ids.push("missing-scene".into());
        assert!(matches!(document.validate(), Err(ProjectError::InvalidProject(_))));
    }

    #[test]
    fn scene_banks_reject_duplicate_scene_membership() {
        let mut document = sample();
        document.scenes.push(FixtureScene { id: "scene-1".into(), name: "Open".into(), values: vec![] });
        document.scene_banks.push(SceneBank { id: "bank-1".into(), name: "Looks".into(), scene_ids: vec!["scene-1".into(), "scene-1".into()] });
        assert!(matches!(document.validate(), Err(ProjectError::InvalidProject(_))));
    }


    #[test]
    fn effects_round_trip_and_validate_fixture_attribute_targets() {
        let mut document = sample();
        document.effects.push(EffectDefinition {
            id: "fx-1".into(), name: "Dimmer pulse".into(), kind: EffectKind::Value,
            target_patch_ids: vec!["fixture-1".into()], attribute: "Dimmer".into(),
            waveform: EffectWaveform::Sine, rate_hz: 1.25, phase_cycles: 0.0,
            fixture_phase_spread_cycles: 0.5, center: 0.5, size: 0.5, enabled: true,
        });
        let encoded = encode_project(&document).unwrap();
        assert_eq!(decode_project(&encoded).unwrap(), document);

        document.effects[0].attribute = "Pan".into();
        assert!(matches!(document.validate(), Err(ProjectError::InvalidProject(message)) if message.contains("has no Pan attribute")));
    }

    #[test]
    fn effects_reject_missing_duplicate_targets_and_invalid_parameters() {
        let mut document = sample();
        let effect = EffectDefinition {
            id: "fx-1".into(), name: "Pulse".into(), kind: EffectKind::Curve,
            target_patch_ids: vec!["fixture-1".into()], attribute: "Dimmer".into(),
            waveform: EffectWaveform::Triangle, rate_hz: 1.0, phase_cycles: 0.0,
            fixture_phase_spread_cycles: 0.0, center: 0.5, size: 0.5, enabled: false,
        };
        document.effects.push(effect.clone());
        document.effects[0].target_patch_ids.push("fixture-1".into());
        assert!(matches!(document.validate(), Err(ProjectError::InvalidProject(message)) if message.contains("duplicate or missing target")));
        document.effects[0] = effect.clone();
        document.effects[0].target_patch_ids[0] = "missing".into();
        assert!(matches!(document.validate(), Err(ProjectError::InvalidProject(_))));
        document.effects[0] = effect;
        document.effects[0].rate_hz = f64::NAN;
        assert!(matches!(document.validate(), Err(ProjectError::InvalidProject(message)) if message.contains("invalid waveform parameters")));
    }

    #[test]
    fn project_round_trips_through_versioned_json_codec() {
        let original = sample();
        let encoded = encode_project(&original).unwrap();
        assert_eq!(decode_project(&encoded).unwrap(), original);
    }

    #[test]
    fn fixture_layout_round_trips_and_rejects_invalid_or_missing_placements() {
        let mut document = sample();
        document.fixture_layout.push(FixturePlacement { patch_id: "fixture-1".into(), x: 1250, y: 8750, rotation_degrees: 90 });
        let encoded = encode_project(&document).unwrap();
        assert_eq!(decode_project(&encoded).unwrap(), document);
        document.fixture_layout[0].x = 10_001;
        assert!(matches!(document.validate(), Err(ProjectError::InvalidProject(message)) if message.contains("coordinate/rotation")));
        document.fixture_layout[0].x = 100;
        document.fixture_layout[0].patch_id = "missing".into();
        assert!(matches!(document.validate(), Err(ProjectError::InvalidProject(message)) if message.contains("missing fixture")));
    }

    #[test]
    fn migrates_schema_one_document_without_losing_existing_content() {
        let mut original = sample();
        original.fixture_groups.push(FixtureGroup { id: "group-1".into(), name: "Front".into(), patch_ids: vec!["fixture-1".into()] });
        original.scenes.push(FixtureScene { id: "scene-1".into(), name: "Warm".into(), values: vec![SceneChannelValue { patch_id: "fixture-1".into(), channel_index: 0, logical_channel_index: 0, value: 128 }] });
        original.show_cues.push(ShowCue { id: "cue-1".into(), name: "Open".into(), scene_id: "scene-1".into(), duration_ms: 5000, fade_ms: 1000 });
        original.touch_pages.push(TouchPage { id: "page-1".into(), name: "Main".into(), buttons: vec![TouchButton { id: "button-1".into(), label: "Warm".into(), scene_id: "scene-1".into() }] });
        let mut legacy = serde_json::to_value(original.clone()).unwrap();
        legacy["schema_version"] = serde_json::json!(1);
        legacy.as_object_mut().unwrap().remove("fixture_layout");
        let migrated = decode_project(&serde_json::to_vec(&legacy).unwrap()).unwrap();
        assert_eq!(migrated.schema_version, CURRENT_SCHEMA_VERSION);
        assert!(migrated.fixture_layout.is_empty());
        assert_eq!(migrated.patches, original.patches);
        assert_eq!(migrated.fixture_groups, original.fixture_groups);
        assert_eq!(migrated.scenes, original.scenes);
        assert_eq!(migrated.show_cues, original.show_cues);
        assert_eq!(migrated.touch_pages, original.touch_pages);
    }

    #[test]
    fn fixture_groups_round_trip_and_reject_missing_members() {
        let mut document = sample();
        document.fixture_groups.push(FixtureGroup { id: "front-wash".into(), name: "Front Wash".into(), patch_ids: vec!["fixture-1".into()] });
        let encoded = encode_project(&document).unwrap();
        assert_eq!(decode_project(&encoded).unwrap(), document);
        document.fixture_groups[0].patch_ids.push("missing-fixture".into());
        assert!(matches!(document.validate(), Err(ProjectError::InvalidProject(message)) if message.contains("missing fixture")));
    }

    #[test]
    fn scenes_round_trip_and_reject_out_of_range_channel_references() {
        let mut document = sample();
        document.scenes.push(FixtureScene { id: "scene-1".into(), name: "Warm look".into(), values: vec![SceneChannelValue { patch_id: "fixture-1".into(), channel_index: 0, logical_channel_index: 0, value: 128 }] });
        let encoded = encode_project(&document).unwrap();
        assert_eq!(decode_project(&encoded).unwrap(), document);
        document.scenes[0].values[0].channel_index = 99;
        assert!(matches!(document.validate(), Err(ProjectError::InvalidProject(message)) if message.contains("missing channel")));
    }

    #[test]
    fn scenes_reject_multiple_logical_attributes_on_one_physical_channel() {
        let mut document = sample();
        document.fixture_profiles[0].modes[0].channels[0].logical_channels.push(
            FixtureLogicalChannel { attribute: "Shutter".into(), default_value: 0, functions: vec![] }
        );
        document.scenes.push(FixtureScene {
            id: "scene-physical-conflict".into(),
            name: "Conflicting look".into(),
            values: vec![
                SceneChannelValue { patch_id: "fixture-1".into(), channel_index: 0, logical_channel_index: 0, value: 128 },
                SceneChannelValue { patch_id: "fixture-1".into(), channel_index: 0, logical_channel_index: 1, value: 255 },
            ],
        });
        assert!(matches!(
            document.validate(),
            Err(ProjectError::InvalidProject(message)) if message.contains("same physical channel")
        ));
    }

    #[test]
    fn show_cues_round_trip_and_validate_scene_and_timing() {
        let mut document = sample();
        document.scenes.push(FixtureScene { id: "scene-1".into(), name: "Warm look".into(), values: vec![] });
        document.show_cues.push(ShowCue { id: "cue-1".into(), name: "Open".into(), scene_id: "scene-1".into(), duration_ms: 5000, fade_ms: 1000 });
        let encoded = encode_project(&document).unwrap();
        assert_eq!(decode_project(&encoded).unwrap(), document);
        document.show_cues[0].fade_ms = 6000;
        assert!(matches!(document.validate(), Err(ProjectError::InvalidProject(message)) if message.contains("duration/fade")));
    }

    #[test]
    fn show_tracks_round_trip_and_validate_clip_timing_and_scene_references() {
        let mut document = sample_project();
        document.scenes.push(FixtureScene { id: "scene-1".into(), name: "Warm".into(), values: vec![] });
        document.show_tracks.push(ShowTrack { id: "track-1".into(), name: "Looks".into(), clips: vec![ShowClip {
            id: "clip-1".into(), scene_id: "scene-1".into(), start_ms: 2500, duration_ms: 5000, fade_in_ms: 1200,
        }] });
        let decoded = decode_project(&encode_project(&document).unwrap()).unwrap();
        assert_eq!(decoded.show_tracks, document.show_tracks);
        let mut invalid = document.clone();
        invalid.show_tracks[0].clips[0].fade_in_ms = 6000;
        assert!(invalid.validate().is_err());
        invalid = document;
        invalid.show_tracks[0].clips[0].scene_id = "missing".into();
        assert!(invalid.validate().is_err());
    }

    #[test]
    fn touch_pages_round_trip_and_require_valid_scene_buttons() {
        let mut document = sample();
        document.scenes.push(FixtureScene { id: "scene-1".into(), name: "Warm look".into(), values: vec![] });
        document.touch_pages.push(TouchPage { id: "page-1".into(), name: "Main".into(), buttons: vec![TouchButton { id: "button-1".into(), label: "Warm".into(), scene_id: "scene-1".into() }] });
        let encoded = encode_project(&document).unwrap();
        assert_eq!(decode_project(&encoded).unwrap(), document);
        document.touch_pages[0].buttons[0].scene_id = "missing-scene".into();
        assert!(matches!(document.validate(), Err(ProjectError::InvalidProject(message)) if message.contains("missing scene")));
    }

    #[test]
    fn rejects_overlapping_patches() {
        let mut document = sample();
        document.patches.push(FixturePatch {
            id: "fixture-2".into(), profile_id: "profile-1".into(), mode_name: "Basic".into(),
            universe: UniverseId(1), address: PatchAddress::new(2, 2).unwrap(),
        });
        assert!(matches!(document.validate(), Err(ProjectError::InvalidProject(message)) if message.contains("overlap")));
    }

    #[test]
    fn migrates_schema_zero_document() {
        let legacy = serde_json::json!({
            "schema_version": 0,
            "project_id": "project-1",
            "name": "Legacy show",
            "created_utc": "2026-01-01T00:00:00Z",
            "fixture_profiles": [],
            "patches": []
        });
        let migrated = decode_project(&serde_json::to_vec(&legacy).unwrap()).unwrap();
        assert_eq!(migrated.schema_version, CURRENT_SCHEMA_VERSION);
        assert_eq!(migrated.metadata.name, "Legacy show");
    }

    #[test]
    fn rejects_unknown_future_schema() {
        let future = br#"{ "schema_version": 99 }"#;
        assert_eq!(decode_project(future), Err(ProjectError::UnsupportedSchemaVersion(99)));
    }


    #[test]
    fn rejects_zero_based_universe_ids_in_persisted_projects() {
        let mut document = sample();
        document.patches[0].universe = UniverseId(0);
        assert!(matches!(
            document.validate(),
            Err(ProjectError::InvalidProject(message)) if message.contains("universe 0")
        ));
    }

    #[test]
    fn rejects_schema_versions_that_overflow_the_supported_integer_type() {
        let invalid = br#"{ "schema_version": 4294967296 }"#;
        assert!(matches!(
            decode_project(invalid),
            Err(ProjectError::Serialization(message)) if message.contains("integer range")
        ));
    }

    #[test]
    fn atomic_save_creates_and_replaces_existing_project() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("show.open-dmx-project.json");
        let mut document = sample();

        save_project_atomic(&path, &document).unwrap();
        assert_eq!(load_project(&path).unwrap(), document);

        document.metadata.name = "Updated show".into();
        save_project_atomic(&path, &document).unwrap();
        assert_eq!(load_project(&path).unwrap().metadata.name, "Updated show");
    }
}
