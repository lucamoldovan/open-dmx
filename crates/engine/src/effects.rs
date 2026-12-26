//! Deterministic, clock-independent primitives for procedural lighting effects.
//!
//! The caller owns the clock and fixture ordering. This module only evaluates
//! a normalized modulation sample, so it can be tested without hardware and
//! later shared by preview, live playback and the native output pipeline.

use std::f64::consts::TAU;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EffectWaveform {
    Sine,
    Triangle,
    Square,
    SawtoothForward,
    SawtoothReverse,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EffectParameters {
    /// Oscillation rate in cycles per second. Zero freezes the effect.
    pub rate_hz: f64,
    /// Starting phase in cycles; 1.0 is one complete revolution.
    pub phase_cycles: f64,
    /// Additional phase spread from the first to last fixture in selection order.
    pub fixture_phase_spread_cycles: f64,
    /// Normalized midpoint of the output range.
    pub center: f64,
    /// Normalized half-range around center, clamped to 0..=1.
    pub size: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EffectError {
    NonFiniteParameter,
    InvalidRange,
    InvalidFixtureIndex,
}

fn wrap_phase(phase: f64) -> f64 {
    phase.rem_euclid(1.0)
}

/// Evaluate one normalized waveform sample for any finite phase.
pub fn sample_waveform(waveform: EffectWaveform, phase_cycles: f64) -> f64 {
    let phase = wrap_phase(phase_cycles);
    match waveform {
        EffectWaveform::Sine => 0.5 + 0.5 * (TAU * phase).sin(),
        EffectWaveform::Triangle => 1.0 - (2.0 * phase - 1.0).abs(),
        EffectWaveform::Square => if phase < 0.5 { 1.0 } else { 0.0 },
        EffectWaveform::SawtoothForward => phase,
        EffectWaveform::SawtoothReverse => 1.0 - phase,
    }
}

/// Evaluate a fixture-specific effect value in the normalized 0..=1 range.
///
/// Fixture phase is distributed by the caller-provided selection index, never
/// by screen position or patch address. The function has no wall-clock or
/// output side effects; identical inputs always produce identical output.
pub fn evaluate_effect(
    waveform: EffectWaveform,
    parameters: EffectParameters,
    elapsed_seconds: f64,
    fixture_index: usize,
    fixture_count: usize,
) -> Result<f64, EffectError> {
    if !parameters.rate_hz.is_finite()
        || !parameters.phase_cycles.is_finite()
        || !parameters.fixture_phase_spread_cycles.is_finite()
        || !parameters.center.is_finite()
        || !parameters.size.is_finite()
        || !elapsed_seconds.is_finite()
    {
        return Err(EffectError::NonFiniteParameter);
    }
    if parameters.rate_hz < 0.0
        || !(0.0..=1.0).contains(&parameters.center)
        || !(0.0..=1.0).contains(&parameters.size)
        || fixture_count == 0
    {
        return Err(EffectError::InvalidRange);
    }
    if fixture_index >= fixture_count {
        return Err(EffectError::InvalidFixtureIndex);
    }

    let fixture_position = if fixture_count <= 1 {
        0.0
    } else {
        fixture_index as f64 / (fixture_count - 1) as f64
    };
    let phase = elapsed_seconds * parameters.rate_hz
        + parameters.phase_cycles
        + fixture_position * parameters.fixture_phase_spread_cycles;
    let sample = sample_waveform(waveform, phase);
    Ok((parameters.center + (sample - 0.5) * 2.0 * parameters.size).clamp(0.0, 1.0))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parameters() -> EffectParameters {
        EffectParameters {
            rate_hz: 1.0,
            phase_cycles: 0.0,
            fixture_phase_spread_cycles: 0.0,
            center: 0.5,
            size: 0.5,
        }
    }

    #[test]
    fn waveforms_have_stable_reference_points() {
        assert!((sample_waveform(EffectWaveform::Sine, 0.0) - 0.5).abs() < 1e-10);
        assert!((sample_waveform(EffectWaveform::Sine, 0.25) - 1.0).abs() < 1e-10);
        assert_eq!(sample_waveform(EffectWaveform::Triangle, 0.0), 0.0);
        assert_eq!(sample_waveform(EffectWaveform::Triangle, 0.5), 1.0);
        assert_eq!(sample_waveform(EffectWaveform::Square, 0.0), 1.0);
        assert_eq!(sample_waveform(EffectWaveform::Square, 0.5), 0.0);
        assert_eq!(sample_waveform(EffectWaveform::SawtoothForward, 0.25), 0.25);
        assert_eq!(sample_waveform(EffectWaveform::SawtoothReverse, 0.25), 0.75);
    }

    #[test]
    fn effect_is_deterministic_and_clamps_to_normalized_range() {
        let p = parameters();
        let first = evaluate_effect(EffectWaveform::Sine, p, 0.25, 0, 1).unwrap();
        let second = evaluate_effect(EffectWaveform::Sine, p, 0.25, 0, 1).unwrap();
        assert_eq!(first, second);
        assert!((first - 1.0).abs() < 1e-10);

        let mut wide = p;
        wide.center = 0.9;
        wide.size = 1.0;
        assert_eq!(evaluate_effect(EffectWaveform::Square, wide, 0.0, 0, 1).unwrap(), 1.0);
    }

    #[test]
    fn fixture_phase_uses_selection_order_not_patch_metadata() {
        let mut p = parameters();
        p.fixture_phase_spread_cycles = 0.5;
        let first = evaluate_effect(EffectWaveform::SawtoothForward, p, 0.0, 0, 3).unwrap();
        let middle = evaluate_effect(EffectWaveform::SawtoothForward, p, 0.0, 1, 3).unwrap();
        let last = evaluate_effect(EffectWaveform::SawtoothForward, p, 0.0, 2, 3).unwrap();
        assert!((first - 0.0).abs() < 1e-10);
        assert!((middle - 0.25).abs() < 1e-10);
        assert!((last - 0.5).abs() < 1e-10);
    }

    #[test]
    fn rejects_non_finite_values_and_invalid_fixture_indexes() {
        let mut p = parameters();
        p.rate_hz = f64::NAN;
        assert_eq!(evaluate_effect(EffectWaveform::Sine, p, 0.0, 0, 1), Err(EffectError::NonFiniteParameter));
        assert_eq!(evaluate_effect(EffectWaveform::Sine, parameters(), 0.0, 1, 1), Err(EffectError::InvalidFixtureIndex));
        assert_eq!(evaluate_effect(EffectWaveform::Sine, parameters(), 0.0, 0, 0), Err(EffectError::InvalidRange));
    }

    #[test]
    fn negative_phase_wraps_consistently() {
        assert_eq!(
            sample_waveform(EffectWaveform::SawtoothForward, -0.25),
            sample_waveform(EffectWaveform::SawtoothForward, 0.75)
        );
    }
}
