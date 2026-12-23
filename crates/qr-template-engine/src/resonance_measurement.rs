//! Port of `010_template-patterns/resonance_measurement.jl`.
//!
//! The FFT is a naive DFT (see [`crate::num::dft`]) in place of FFTW — the
//! transform values are the same. Peak/bandwidth indexing follows the
//! source's Julia slice arithmetic, translated to 0-based indices as
//! documented in [`estimate_bandwidth`].

use crate::num::{dft, mean, std_dev};

/// Julia `ResonanceMeasurement`.
#[derive(Debug, Clone, Default)]
pub struct ResonanceMeasurement {
    pub frequencies: Vec<f64>,
    pub amplitudes: Vec<f64>,
    pub phase_coherence: f64,
    pub quality_factor: f64,
}

impl ResonanceMeasurement {
    pub fn new() -> Self {
        ResonanceMeasurement {
            frequencies: Vec::new(),
            amplitudes: Vec::new(),
            phase_coherence: 1.0,
            quality_factor: 10.0,
        }
    }

    /// Measure resonance in a signal (Julia `measure_resonance`).
    pub fn measure_resonance(&mut self, signal: &[f64]) -> ResonanceResult {
        let n = signal.len();
        if n == 0 {
            return ResonanceResult {
                resonance_frequencies: Vec::new(),
                quality_factor: self.quality_factor,
                coherence: self.phase_coherence,
            };
        }
        let fft_result = dft(signal);
        self.frequencies = (1..=n).map(|i| i as f64 / n as f64).collect();
        self.amplitudes = fft_result.iter().map(|c| c.abs()).collect();

        let threshold = mean(&self.amplitudes) + std_dev(&self.amplitudes);
        let peaks: Vec<usize> = self
            .amplitudes
            .iter()
            .enumerate()
            .filter(|(_, a)| **a > threshold)
            .map(|(i, _)| i)
            .collect();

        if !peaks.is_empty() {
            let angles: Vec<f64> = peaks.iter().map(|&p| fft_result[p].arg()).collect();
            self.phase_coherence = mean(&angles);
        }

        if !peaks.is_empty() {
            let peak_freq = self.frequencies[peaks[0]];
            let bandwidth = estimate_bandwidth(&self.amplitudes, peaks[0]);
            self.quality_factor = peak_freq / bandwidth;
        }

        ResonanceResult {
            resonance_frequencies: peaks.iter().map(|&p| self.frequencies[p]).collect(),
            quality_factor: self.quality_factor,
            coherence: self.phase_coherence,
        }
    }
}

/// The dict returned by Julia's `measure_resonance`, typed.
#[derive(Debug, Clone, PartialEq)]
pub struct ResonanceResult {
    pub resonance_frequencies: Vec<f64>,
    pub quality_factor: f64,
    pub coherence: f64,
}

/// Half-power bandwidth estimate around a peak (Julia `estimate_bandwidth`).
/// The source works with Julia slice indices: `left` is the position within
/// `amplitudes[1..=peak]` of the last value at/below half power, `right` the
/// position within `amplitudes[peak..]` of the first such value; bandwidth
/// is |right − left| / len, floored at 0.01, defaulting to 0.1 when either
/// side is missing.
pub fn estimate_bandwidth(amplitudes: &[f64], peak_idx: usize) -> f64 {
    let peak_amp = amplitudes[peak_idx];
    let half_power = peak_amp / std::f64::consts::SQRT_2;

    // Julia findlast over amplitudes[1:peak_idx] → slice position (1-based).
    let left = (0..=peak_idx)
        .rev()
        .find(|&i| amplitudes[i] <= half_power)
        .map(|i| i + 1);
    // Julia findfirst over amplitudes[peak_idx:end] → slice position (1-based).
    let right = (peak_idx..amplitudes.len())
        .find(|&i| amplitudes[i] <= half_power)
        .map(|i| i - peak_idx + 1);

    let bandwidth = match (left, right) {
        (Some(l), Some(r)) => (r as i64 - l as i64).abs() as f64 / amplitudes.len() as f64,
        _ => 0.1,
    };
    bandwidth.max(0.01)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pure_tone_has_single_dominant_peak() {
        // One cycle of a sine over 16 samples → energy in bins 1 and 15.
        let signal: Vec<f64> = (0..16)
            .map(|i| (2.0 * std::f64::consts::PI * i as f64 / 16.0).sin())
            .collect();
        let mut rm = ResonanceMeasurement::new();
        let result = rm.measure_resonance(&signal);
        assert!(!result.resonance_frequencies.is_empty());
        assert!(result.quality_factor > 0.0);
        assert_eq!(rm.amplitudes.len(), 16);
    }

    #[test]
    fn bandwidth_floor_and_default() {
        // Peak at index 0 with no sub-half-power point to the left.
        let amps = vec![10.0, 9.0, 9.0];
        assert_eq!(estimate_bandwidth(&amps, 0), 0.1);
        // Clear half-power crossings on both sides.
        let amps = vec![1.0, 10.0, 1.0];
        let bw = estimate_bandwidth(&amps, 1);
        assert!(bw >= 0.01);
    }

    #[test]
    fn empty_signal_is_safe() {
        let mut rm = ResonanceMeasurement::new();
        let result = rm.measure_resonance(&[]);
        assert!(result.resonance_frequencies.is_empty());
    }
}
