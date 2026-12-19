//! Post-processing DSP for rendered audio: BS.1770 loudness, loudness
//! normalization with a lookahead limiter, and a Freeverb-style reverb.
//!
//! Std-only, from scratch. Samples are interleaved `f32`; a trailing
//! partial frame (`samples.len() % channels != 0`) is ignored by the
//! consumers that work frame by frame and documented where relevant.
//!
//! Approximations / limitations (deliberate):
//! - Loudness: 400 ms blocks stepped every 100 ms (75% overlap). Input
//!   shorter than one block is measured as a single block. Channel
//!   weights are 1.0 for L/R/C and 1.41 for Ls/Rs (1.0 beyond that).
//! - True peak: 4x oversampling with a 16-tap Blackman-windowed sinc
//!   interpolator (not the BS.1770 polyphase filter exactly), combined
//!   with the plain sample peak (the result is the max of the two, so
//!   it never reports below the sample peak).
//! - Normalization: makeup gain is applied in up to 6 measure/gain/
//!   limit passes so limiting a loud crest does not leave the result
//!   measurably under the target. A target that is unreachable under
//!   the ceiling (very high crest factor) ends below target, with
//!   peaks at the ceiling, after those passes rather than looping forever.
//! - Reverb: the tail is not extended past the end of the buffer;
//!   callers wanting the decaying tail audible should append silence.
//!   For more than 2 channels only the first two are processed (as
//!   stereo); the rest pass through dry and untouched.

use std::collections::VecDeque;

/// Result of [`measure_loudness`].
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Loudness {
    /// ITU-R BS.1770 gated integrated loudness in LUFS. `-70.0` for
    /// empty or silent input instead of `-inf`, so callers can do
    /// arithmetic on it without special-casing.
    pub integrated_lufs: f64,
    /// Oversampled true peak in dBFS. `-inf` when there is no
    /// non-zero sample at all.
    pub true_peak_db: f64,
}

fn clamp_f64(x: f64, lo: f64, hi: f64, fallback: f64) -> f64 {
    if x.is_nan() {
        fallback
    } else if x == f64::INFINITY {
        hi
    } else if x == f64::NEG_INFINITY {
        lo
    } else {
        x.clamp(lo, hi)
    }
}

fn clamp_f32(x: f32, lo: f32, hi: f32, fallback: f32) -> f32 {
    if x.is_nan() {
        fallback
    } else if x == f32::INFINITY {
        hi
    } else if x == f32::NEG_INFINITY {
        lo
    } else {
        x.clamp(lo, hi)
    }
}

// ---------------------------------------------------------------------
// K-weighting (BS.1770 pre-filter + RLB), RBJ/bilinear forms as used
// by pyloudnorm / ffmpeg's loudnorm.
// ---------------------------------------------------------------------

#[derive(Clone, Copy)]
struct Biquad {
    b0: f64,
    b1: f64,
    b2: f64,
    a1: f64,
    a2: f64,
    x1: f64,
    x2: f64,
    y1: f64,
    y2: f64,
}

impl Biquad {
    fn new(c: [f64; 5]) -> Self {
        Self { b0: c[0], b1: c[1], b2: c[2], a1: c[3], a2: c[4], x1: 0.0, x2: 0.0, y1: 0.0, y2: 0.0 }
    }

    fn process(&mut self, x: f64) -> f64 {
        let y = self.b0 * x + self.b1 * self.x1 + self.b2 * self.x2 - self.a1 * self.y1 - self.a2 * self.y2;
        self.x2 = self.x1;
        self.x1 = x;
        self.y2 = self.y1;
        self.y1 = y;
        y
    }
}

/// Returns (shelf, RLB high-pass) coefficients `[b0, b1, b2, a1, a2]`
/// with `a0` normalized to 1.
fn k_weighting_coeffs(sample_rate: f64) -> ([f64; 5], [f64; 5]) {
    // Stage 1: high shelf (pre-filter).
    let fc = 1681.974450955533;
    let gain_db = 3.999843853973347;
    let q = 0.7071752369554196;
    let k = (std::f64::consts::PI * fc / sample_rate).tan();
    let vh = 10f64.powf(gain_db / 20.0);
    let vb = vh.powf(0.4996667741545416);
    let a0 = 1.0 + k / q + k * k;
    let shelf = [
        (vh + vb * k / q + k * k) / a0,
        2.0 * (k * k - vh) / a0,
        (vh - vb * k / q + k * k) / a0,
        2.0 * (k * k - 1.0) / a0,
        (1.0 - k / q + k * k) / a0,
    ];

    // Stage 2: RLB high-pass.
    let fc = 38.13547087602444;
    let q = 0.5003270373238773;
    let k = (std::f64::consts::PI * fc / sample_rate).tan();
    let a0 = 1.0 + k / q + k * k;
    let rlb = [
        1.0 / a0,
        -2.0 / a0,
        1.0 / a0,
        2.0 * (k * k - 1.0) / a0,
        (1.0 - k / q + k * k) / a0,
    ];
    (shelf, rlb)
}

fn channel_weight(ch: usize) -> f64 {
    match ch {
        3 | 4 => 1.41,
        _ => 1.0,
    }
}

/// Measure BS.1770 (K-weighted, absolutely and relatively gated)
/// integrated loudness and an oversampled true peak.
///
/// Empty input, zero channels, zero sample rate, or silence yields
/// `integrated_lufs == -70.0` (never panics, never returns NaN in
/// `integrated_lufs`); `true_peak_db` is `-inf` when no non-zero
/// sample exists.
pub fn measure_loudness(samples: &[f32], channels: usize, sample_rate: u32) -> Loudness {
    let silent = Loudness { integrated_lufs: -70.0, true_peak_db: f64::NEG_INFINITY };
    if channels == 0 || sample_rate == 0 || samples.is_empty() {
        return silent;
    }
    let frames = samples.len() / channels;
    if frames == 0 {
        return silent;
    }
    let sr = sample_rate as f64;
    let (shelf_c, rlb_c) = k_weighting_coeffs(sr);
    let mut filters: Vec<(Biquad, Biquad)> = (0..channels).map(|_| (Biquad::new(shelf_c), Biquad::new(rlb_c))).collect();

    // Per-frame weighted sum of squared K-weighted samples.
    let mut frame_z: Vec<f64> = Vec::with_capacity(frames);
    for f in 0..frames {
        let mut z = 0.0f64;
        for ch in 0..channels {
            let raw = samples[f * channels + ch];
            let x = if raw.is_finite() { (raw as f64).clamp(-1.0e4, 1.0e4) } else { 0.0 };
            let (shelf, rlb) = &mut filters[ch];
            let y = rlb.process(shelf.process(x));
            if y.is_finite() {
                z += channel_weight(ch) * y * y;
            }
        }
        frame_z.push(z);
    }

    let true_peak_db = true_peak_db(samples, channels, frames);

    // 400 ms blocks, 100 ms hop; a single block for shorter input.
    let block_len = ((sr * 0.4).round() as usize).max(1);
    let mut block_z: Vec<f64> = Vec::new();
    if frames < block_len {
        let sum: f64 = frame_z.iter().sum();
        block_z.push(sum / frames as f64);
    } else {
        let hop = ((sr * 0.1).round() as usize).max(1);
        let mut window: f64 = frame_z[..block_len].iter().sum();
        let mut start = 0usize;
        loop {
            block_z.push(window / block_len as f64);
            if start + hop + block_len > frames {
                break;
            }
            for i in start..start + hop {
                window -= frame_z[i];
            }
            for i in start + block_len..start + block_len + hop {
                window += frame_z[i];
            }
            start += hop;
        }
    }

    let block_loudness = |z: f64| -> f64 {
        if z > 0.0 && z.is_finite() {
            -0.691 + 10.0 * z.log10()
        } else {
            f64::NEG_INFINITY
        }
    };

    // Absolute gate at -70 LUFS.
    let abs_gated: Vec<f64> = block_z.iter().copied().filter(|&z| block_loudness(z) > -70.0).collect();
    if abs_gated.is_empty() {
        return Loudness { integrated_lufs: -70.0, true_peak_db };
    }
    let mean_abs = abs_gated.iter().sum::<f64>() / abs_gated.len() as f64;
    let ungated = block_loudness(mean_abs);

    // Relative gate 10 LU below the absolutely-gated loudness.
    let rel_threshold = ungated - 10.0;
    let rel_gated: Vec<f64> = abs_gated.iter().copied().filter(|&z| block_loudness(z) > rel_threshold).collect();
    if rel_gated.is_empty() {
        return Loudness { integrated_lufs: -70.0, true_peak_db };
    }
    let mean_rel = rel_gated.iter().sum::<f64>() / rel_gated.len() as f64;
    let integrated = block_loudness(mean_rel);
    Loudness {
        integrated_lufs: if integrated.is_finite() { integrated } else { -70.0 },
        true_peak_db,
    }
}

/// 4x oversampled true peak via a 16-tap Blackman-windowed sinc,
/// never below the plain sample peak.
fn true_peak_db(samples: &[f32], channels: usize, frames: usize) -> f64 {
    if frames == 0 || channels == 0 {
        return f64::NEG_INFINITY;
    }
    let mut peak = 0.0f64;
    for &s in samples {
        if s.is_finite() {
            peak = peak.max((s as f64).abs());
        }
    }

    const TAPS: usize = 16;
    const HALF: f64 = 8.0;
    // weights[phase][tap], tap contributors are frames n-8 ..= n+7.
    let mut weights = [[0.0f64; TAPS]; 4];
    for (phase, w) in weights.iter_mut().enumerate() {
        let frac = phase as f64 / 4.0;
        let mut sum = 0.0f64;
        for (tap, slot) in w.iter_mut().enumerate() {
            let d = tap as f64 - HALF - frac;
            let value = if d.abs() >= HALF {
                0.0
            } else {
                let u = d / HALF;
                let blackman = 0.42 + 0.5 * (std::f64::consts::PI * u).cos() + 0.08 * (2.0 * std::f64::consts::PI * u).cos();
                let sinc = if d.abs() < 1.0e-12 {
                    1.0
                } else {
                    (std::f64::consts::PI * d).sin() / (std::f64::consts::PI * d)
                };
                sinc * blackman
            };
            *slot = value;
            sum += value;
        }
        if sum != 0.0 {
            for slot in w.iter_mut() {
                *slot /= sum;
            }
        }
    }

    for ch in 0..channels {
        for n in 0..frames {
            for w in weights.iter().skip(1) {
                let mut acc = 0.0f64;
                for (tap, &weight) in w.iter().enumerate() {
                    let idx = n as i64 + tap as i64 - 8;
                    if idx < 0 || idx as usize >= frames {
                        continue; // zero padding outside the buffer
                    }
                    let s = samples[idx as usize * channels + ch];
                    if s.is_finite() {
                        acc += weight * s as f64;
                    }
                }
                peak = peak.max(acc.abs());
            }
        }
    }

    if peak > 0.0 && peak.is_finite() {
        20.0 * peak.log10()
    } else {
        f64::NEG_INFINITY
    }
}

// ---------------------------------------------------------------------
// Loudness normalization + linked lookahead limiter
// ---------------------------------------------------------------------

/// Normalize `samples` toward `target_lufs`, limiting so the true
/// peak stays at or below `ceiling_db` (clamped to at most 0 dBFS).
///
/// The limiter is linked across all channels (one gain for every
/// channel of a frame), so stereo balance / channel permutation is
/// preserved. Up to 6 measure/gain/limit passes run; silence and
/// empty input are left alone (apart from non-finite samples, which
/// are zeroed). Parameters are clamped: a NaN target/ceiling falls
/// back to -14 LUFS / -1 dB.
pub fn normalize_loudness(samples: &mut [f32], channels: usize, sample_rate: u32, target_lufs: f64, ceiling_db: f64) {
    if channels == 0 || sample_rate == 0 || samples.is_empty() {
        return;
    }
    let target = clamp_f64(target_lufs, -70.0, 0.0, -14.0);
    let ceiling = clamp_f64(ceiling_db, -24.0, 0.0, -1.0);
    let ceiling_lin = 10f64.powf(ceiling / 20.0);

    for s in samples.iter_mut() {
        if !s.is_finite() {
            *s = 0.0;
        }
    }

    for _ in 0..6 {
        let measured = measure_loudness(samples, channels, sample_rate);
        if !measured.integrated_lufs.is_finite() || measured.integrated_lufs <= -69.9 {
            break; // silence / nothing to gain up (also avoids huge gains)
        }
        let error = target - measured.integrated_lufs;
        let peak_ok = measured.true_peak_db <= ceiling + 0.05;
        if error.abs() < 0.05 && peak_ok {
            break;
        }
        let gain_db = error.clamp(-36.0, 48.0);
        let gain = 10f64.powf(gain_db / 20.0) as f32;
        for s in samples.iter_mut() {
            // Internal safety clamp well above full scale protects the
            // limiter arithmetic; the limiter itself brings every
            // frame back under the ceiling right after this.
            *s = (*s * gain).clamp(-4.0, 4.0);
        }
        limit_in_place(samples, channels, sample_rate, ceiling_lin);
    }
}

/// Linked lookahead limiter. Gain drops are anticipated 5 ms ahead
/// (sliding-window minimum of the desired gain), smoothed with an
/// ~1 ms attack / ~100 ms release, and a final per-frame safety pass
/// guarantees the sample peak (hence, for band-limited content, the
/// true peak to within oversampling error) never exceeds `ceiling`.
fn limit_in_place(samples: &mut [f32], channels: usize, sample_rate: u32, ceiling_lin: f64) {
    let frames = samples.len() / channels;
    if frames == 0 {
        return;
    }
    let ceiling = ceiling_lin as f32;
    let sr = sample_rate as f64;

    let mut peaks: Vec<f32> = Vec::with_capacity(frames);
    let mut desired: Vec<f32> = Vec::with_capacity(frames);
    for f in 0..frames {
        let mut peak = 0.0f32;
        for ch in 0..channels {
            let s = samples[f * channels + ch];
            if s.is_finite() {
                peak = peak.max(s.abs());
            }
        }
        peaks.push(peak);
        desired.push(if peak > ceiling && peak > 0.0 { ceiling / peak } else { 1.0 });
    }

    // Sliding-window minimum of `desired` over [i, i + lookahead].
    let lookahead = ((sr * 0.005).round() as usize).max(1);
    let mut ahead: Vec<f32> = Vec::with_capacity(frames);
    let mut deque: VecDeque<usize> = VecDeque::new();
    let mut next_to_add = 0usize;
    for i in 0..frames {
        let limit = (i + lookahead + 1).min(frames);
        while next_to_add < limit {
            while let Some(&back) = deque.back() {
                if desired[back] >= desired[next_to_add] {
                    deque.pop_back();
                } else {
                    break;
                }
            }
            deque.push_back(next_to_add);
            next_to_add += 1;
        }
        while let Some(&front) = deque.front() {
            if front < i {
                deque.pop_front();
            } else {
                break;
            }
        }
        ahead.push(match deque.front() {
            Some(&idx) => desired[idx],
            None => 1.0,
        });
    }

    // Attack/release smoothing (forward pass).
    let attack_alpha = (-1.0 / (0.001 * sr)).exp() as f32;
    let release_alpha = (-1.0 / (0.100 * sr)).exp() as f32;
    let mut gain: Vec<f32> = Vec::with_capacity(frames);
    let mut prev = ahead[0];
    for (i, &target_gain) in ahead.iter().enumerate() {
        let smoothed = if i == 0 {
            target_gain
        } else {
            let alpha = if target_gain < prev { attack_alpha } else { release_alpha };
            alpha * prev + (1.0 - alpha) * target_gain
        };
        gain.push(smoothed);
        prev = smoothed;
    }

    for f in 0..frames {
        let mut g = gain[f];
        if peaks[f] > ceiling && peaks[f] * g > ceiling {
            g = ceiling / peaks[f];
        }
        if g != 1.0 {
            for ch in 0..channels {
                let s = &mut samples[f * channels + ch];
                *s *= g;
            }
        }
    }
}

// ---------------------------------------------------------------------
// Freeverb-style algorithmic reverb (Schroeder/Freeverb topology)
// ---------------------------------------------------------------------

const COMB_BASE: [i32; 8] = [1116, 1188, 1277, 1356, 1422, 1491, 1557, 1617];
const ALLPASS_BASE: [i32; 4] = [556, 441, 341, 225];
const STEREO_SPREAD: i32 = 23;

struct Comb {
    buf: Vec<f32>,
    pos: usize,
    store: f32,
}

impl Comb {
    fn new(len: usize) -> Self {
        Self { buf: vec![0.0; len.max(1)], pos: 0, store: 0.0 }
    }

    fn process(&mut self, input: f32, feedback: f32, damp1: f32, damp2: f32) -> f32 {
        let out = self.buf[self.pos];
        self.store = out * damp2 + self.store * damp1;
        self.buf[self.pos] = input + self.store * feedback;
        self.pos += 1;
        if self.pos >= self.buf.len() {
            self.pos = 0;
        }
        out
    }
}

struct Allpass {
    buf: Vec<f32>,
    pos: usize,
}

impl Allpass {
    fn new(len: usize) -> Self {
        Self { buf: vec![0.0; len.max(1)], pos: 0 }
    }

    fn process(&mut self, input: f32) -> f32 {
        let buf_out = self.buf[self.pos];
        let out = -input + buf_out;
        self.buf[self.pos] = input + buf_out * 0.5;
        self.pos += 1;
        if self.pos >= self.buf.len() {
            self.pos = 0;
        }
        out
    }
}

struct ChannelReverb {
    combs: Vec<Comb>,
    allpasses: Vec<Allpass>,
}

impl ChannelReverb {
    fn new(sample_rate: u32, extra: usize) -> Self {
        let scaled = |base: i32| -> usize {
            let v = (base as f64 * sample_rate as f64 / 44100.0).round() as i64 + extra as i64;
            v.max(1) as usize
        };
        Self {
            combs: COMB_BASE.iter().map(|&b| Comb::new(scaled(b))).collect(),
            allpasses: ALLPASS_BASE.iter().map(|&b| Allpass::new(scaled(b))).collect(),
        }
    }

    fn process(&mut self, input: f32, feedback: f32, damp1: f32, damp2: f32) -> f32 {
        // The 8 combs run in parallel on the same input; averaging
        // their sum keeps an impulse's tail near the input level
        // instead of 8x it.
        let mut sum = 0.0f32;
        for comb in self.combs.iter_mut() {
            sum += comb.process(input, feedback, damp1, damp2);
        }
        let mut out = sum / self.combs.len() as f32;
        for ap in self.allpasses.iter_mut() {
            out = ap.process(out);
        }
        out
    }
}

/// Apply a Schroeder/Freeverb-style reverb in place: 8 parallel
/// feedback comb filters into 4 series allpass filters per channel,
/// with the right channel decorrelated by slightly longer delays.
///
/// - `wet` 0..=1 is the wet/dry mix amount: output is
///   `dry * (1 - wet) + reverberated * wet`. `wet == 0` (or NaN,
///   clamped to 0) returns immediately, leaving the buffer
///   bit-identical.
/// - `room_size` 0..=1 maps comb feedback linearly over 0.7..=0.9.
/// - `damping` 0..=1 is the one-pole lowpass coefficient inside the
///   comb loop, scaled to 0..=0.9 so the extreme does not freeze
///   the loop store at zero (0 = brightest). NaN falls back to 0.
/// - Delay lengths are designed at 44100 Hz and scaled by
///   `sample_rate / 44100`; the right channel adds a scaled
///   23-sample spread to every delay.
/// - Mono input is processed as a single channel. For more than
///   2 channels only the first two are processed (as stereo); the
///   rest pass through dry and untouched.
/// - The tail is not extended beyond the buffer (see module docs).
///   Non-finite input samples on processed channels are read as 0.
pub fn apply_reverb(samples: &mut [f32], channels: usize, sample_rate: u32, wet: f32, room_size: f32, damping: f32) {
    if channels == 0 || sample_rate == 0 || samples.is_empty() {
        return;
    }
    let wet = clamp_f32(wet, 0.0, 1.0, 0.0);
    if wet <= 0.0 {
        return; // bypass: buffer stays bit-identical
    }
    let room = clamp_f32(room_size, 0.0, 1.0, 0.0);
    let damping = clamp_f32(damping, 0.0, 1.0, 0.0);
    let feedback = 0.7 + 0.2 * room;
    let damp1 = damping * 0.9;
    let damp2 = 1.0 - damp1;

    let frames = samples.len() / channels;
    let active = channels.min(2);
    let spread = ((STEREO_SPREAD as f64 * sample_rate as f64 / 44100.0).round() as i64).max(0) as usize;
    let mut reverbs: Vec<ChannelReverb> = (0..active)
        .map(|ch| ChannelReverb::new(sample_rate, if ch == 1 { spread } else { 0 }))
        .collect();

    let dry_mix = 1.0 - wet;
    for f in 0..frames {
        for ch in 0..active {
            let idx = f * channels + ch;
            let raw = samples[idx];
            let dry = if raw.is_finite() { raw } else { 0.0 };
            let wet_signal = reverbs[ch].process(dry, feedback, damp1, damp2);
            samples[idx] = dry * dry_mix + wet_signal * wet;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SR: u32 = 44100;

    fn stereo_sine(sr: u32, seconds: f64, amp: f32, freq: f64) -> Vec<f32> {
        let frames = (sr as f64 * seconds) as usize;
        let mut out = Vec::with_capacity(frames * 2);
        for n in 0..frames {
            let s = amp * (2.0 * std::f64::consts::PI * freq * n as f64 / sr as f64).sin() as f32;
            out.push(s);
            out.push(s);
        }
        out
    }

    fn rms_between(samples: &[f32], channels: usize, sr: u32, start_s: f64, end_s: f64) -> f64 {
        let first = (start_s * sr as f64) as usize;
        let last = ((end_s * sr as f64) as usize).min(samples.len() / channels);
        if last <= first {
            return 0.0;
        }
        let mut sum = 0.0f64;
        let mut count = 0usize;
        for f in first..last {
            for ch in 0..channels {
                let s = samples[f * channels + ch] as f64;
                sum += s * s;
                count += 1;
            }
        }
        (sum / count as f64).sqrt()
    }

    #[test]
    fn silence_and_empty_do_not_panic() {
        let silence = vec![0.0f32; SR as usize * 2];
        let loud = measure_loudness(&silence, 2, SR);
        assert!(loud.integrated_lufs <= -70.0, "silence LUFS {}", loud.integrated_lufs);

        assert!(measure_loudness(&[], 2, SR).integrated_lufs <= -70.0);
        assert!(measure_loudness(&[0.25], 0, 0).integrated_lufs <= -70.0);
        assert!(measure_loudness(&[0.25], 4, SR).integrated_lufs <= -70.0); // < 1 frame
        // Short (<< 400 ms) non-silent input: single-block path.
        let short = vec![0.1f32; 100];
        assert!(measure_loudness(&short, 1, SR).integrated_lufs.is_finite());
    }

    #[test]
    fn stereo_1khz_sine_matches_ffmpeg_loudnorm() {
        // Reference: stereo 1 kHz sine, 0.1 amplitude per channel
        // (-20 dBFS), rendered to WAV and measured with
        // `ffmpeg -af loudnorm=print_format=json` on this machine:
        // input_i = -20.05 LUFS, input_tp = -20.00 dBTP (checked at
        // both 44100 and 48000 Hz).
        let samples = stereo_sine(SR, 3.0, 0.1, 1000.0);
        let loud = measure_loudness(&samples, 2, SR);
        assert!(
            (loud.integrated_lufs - (-20.05)).abs() < 0.5,
            "integrated {} LUFS, expected -20.05 +- 0.5",
            loud.integrated_lufs
        );
        assert!(
            (loud.true_peak_db - (-20.0)).abs() < 0.5,
            "true peak {} dB, expected -20.0 +- 0.5",
            loud.true_peak_db
        );
    }

    #[test]
    fn normalize_quiet_mixed_signal_to_target_under_ceiling() {
        // Quiet continuous 440 Hz sine plus louder short 1 kHz bursts
        // every 0.5 s: a crest factor high enough that plain makeup
        // gain would push the bursts over the -1 dB ceiling, so the
        // limiter has real work to do, while the continuous bed keeps
        // the -14 LUFS target reachable under the ceiling.
        let frames = (SR as f64 * 3.0) as usize;
        let mut samples = Vec::with_capacity(frames * 2);
        for n in 0..frames {
            let t = n as f64 / SR as f64;
            let mut s = 0.03 * (2.0 * std::f64::consts::PI * 440.0 * t).sin();
            if t.rem_euclid(0.5) < 0.02 {
                s += 0.6 * (2.0 * std::f64::consts::PI * 1000.0 * t).sin();
            }
            let s = s as f32;
            samples.push(s);
            samples.push(s);
        }
        let before = measure_loudness(&samples, 2, SR);
        assert!(before.integrated_lufs < -16.0, "starts quiet: {}", before.integrated_lufs);

        normalize_loudness(&mut samples, 2, SR, -14.0, -1.0);

        let after = measure_loudness(&samples, 2, SR);
        assert!(
            (after.integrated_lufs - (-14.0)).abs() < 0.5,
            "normalized to {} LUFS, expected -14 +- 0.5",
            after.integrated_lufs
        );
        assert!(after.true_peak_db <= -0.9, "true peak {} dB exceeds -0.9 dB", after.true_peak_db);
        assert!(samples.iter().all(|s| s.is_finite()));
    }

    #[test]
    fn reverb_wet_zero_is_bit_identical_and_tail_decays() {
        let mut dry = stereo_sine(SR, 0.25, 0.4, 330.0);
        let original = dry.clone();
        apply_reverb(&mut dry, 2, SR, 0.0, 0.8, 0.3);
        assert_eq!(dry, original, "wet=0 must leave the buffer bit-identical");

        // Impulse through the reverb: tail present at ~0.5 s and
        // clearly decayed by ~3 s, with decorrelated L/R tails.
        let frames = (SR as f64 * 4.0) as usize;
        let mut buf = vec![0.0f32; frames * 2];
        buf[0] = 1.0;
        buf[1] = 1.0;
        apply_reverb(&mut buf, 2, SR, 0.32, 0.8, 0.3);

        let rms_early = rms_between(&buf, 2, SR, 0.45, 0.55);
        let rms_late = rms_between(&buf, 2, SR, 2.95, 3.05);
        assert!(rms_early > 0.0, "tail at 0.5 s inaudible: rms {rms_early:e}");
        assert!(rms_late < rms_early, "tail does not decay: 0.5 s {rms_early:e} vs 3 s {rms_late:e}");

        // Stereo decorrelation: identical impulse in both channels,
        // tails must differ somewhere after the initial reflection.
        let start = (0.1 * SR as f64) as usize;
        let mut max_diff = 0.0f32;
        for f in start..frames {
            max_diff = max_diff.max((buf[f * 2] - buf[f * 2 + 1]).abs());
        }
        assert!(max_diff > 0.0, "L/R tails are identical (no decorrelation)");
    }

    #[test]
    fn reverb_mono_and_extra_channels_and_edges() {
        // Mono impulse produces a finite decaying tail, no panic.
        let mut mono = vec![0.0f32; SR as usize];
        mono[0] = 1.0;
        apply_reverb(&mut mono, 1, SR, 0.32, 0.8, 0.3);
        assert!(mono.iter().all(|s| s.is_finite()));
        assert!(rms_between(&mono, 1, SR, 0.45, 0.55) > 0.0);

        // >2 channels: only the first two are processed, the rest
        // pass through untouched.
        let mut quad = vec![0.0f32; 4 * 4096];
        quad[0] = 1.0;
        quad[1] = 1.0;
        quad[2] = 0.5;
        quad[3] = -0.5;
        let tail_ch2: Vec<f32> = quad.iter().skip(2).step_by(4).copied().collect();
        let tail_ch3: Vec<f32> = quad.iter().skip(3).step_by(4).copied().collect();
        apply_reverb(&mut quad, 4, SR, 0.5, 0.8, 0.3);
        let after_ch2: Vec<f32> = quad.iter().skip(2).step_by(4).copied().collect();
        let after_ch3: Vec<f32> = quad.iter().skip(3).step_by(4).copied().collect();
        assert_eq!(after_ch2, tail_ch2);
        assert_eq!(after_ch3, tail_ch3);

        // Degenerate parameters must not panic.
        let mut tiny = vec![0.1f32; 7];
        apply_reverb(&mut tiny, 2, 0, f32::NAN, f32::NAN, f32::INFINITY);
        apply_reverb(&mut tiny, 0, SR, 0.5, 2.0, -1.0);
        apply_reverb(&mut [], 2, SR, 0.5, 0.5, 0.5);
        let mut buf = vec![0.1f32; 16];
        normalize_loudness(&mut buf, 2, SR, f64::NAN, f64::INFINITY);
        normalize_loudness(&mut buf, 0, 0, -14.0, -1.0);
        assert!(buf.iter().all(|s| s.is_finite()));
    }
}

/// Apply reverb and/or loudness normalization to a 16-bit PCM WAV
/// file in place (temp file + rename). Reverb tails get 1 s of
/// appended silence so the decay is audible past the last note
/// (file grows by ~1 s when reverb is requested; loudness-only
/// processing preserves length exactly). Errors are returned as
/// ready-to-print strings.
pub fn apply_in_place(
    path: &std::path::Path,
    reverb_wet: Option<f64>,
    loudnorm_target: Option<f64>,
) -> Result<(), String> {
    let display = path.display().to_string();
    let err = |m: String| format!("rsn audio: post: {}: {}", display, m);
    let bytes = std::fs::read(path).map_err(|e| err(e.to_string()))?;
    let (rate, channels, off, len) = crate::audiocfg::parse_wav(&bytes, &display)?;
    let ch = channels as usize;
    if ch == 0 || rate == 0 {
        return Err(err("bad WAV parameters".to_string()));
    }
    let mut samples: Vec<f32> = Vec::with_capacity(len / 2);
    let mut i = off;
    let end = off + len;
    while i + 1 < end {
        samples.push(
            i16::from_le_bytes([bytes[i], bytes[i + 1]]) as f32 / 32768.0,
        );
        i += 2;
    }
    let frames = samples.len() / ch;
    samples.truncate(frames * ch);
    if let Some(wet) = reverb_wet {
        samples.resize((frames + rate as usize) * ch, 0.0);
        apply_reverb(&mut samples, ch, rate, wet as f32, 0.72, 0.45);
    }
    if let Some(target) = loudnorm_target {
        normalize_loudness(&mut samples, ch, rate, target, -1.0);
    }
    let data_len = samples.len() * 2;
    let mut out: Vec<u8> = Vec::with_capacity(44 + data_len);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&((36 + data_len) as u32).to_le_bytes());
    out.extend_from_slice(b"WAVEfmt ");
    out.extend_from_slice(&16u32.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&(ch as u16).to_le_bytes());
    out.extend_from_slice(&rate.to_le_bytes());
    out.extend_from_slice(&(rate * ch as u32 * 2).to_le_bytes());
    out.extend_from_slice(&(ch as u16 * 2).to_le_bytes());
    out.extend_from_slice(&16u16.to_le_bytes());
    out.extend_from_slice(b"data");
    out.extend_from_slice(&(data_len as u32).to_le_bytes());
    for s in &samples {
        let v = (s.clamp(-1.0, 1.0) * 32767.0).round() as i16;
        out.extend_from_slice(&v.to_le_bytes());
    }
    let tmp = path.with_extension("post-tmp.wav");
    std::fs::write(&tmp, &out).map_err(|e| err(e.to_string()))?;
    std::fs::rename(&tmp, path).map_err(|e| {
        let _ = std::fs::remove_file(&tmp);
        err(e.to_string())
    })?;
    Ok(())
}
