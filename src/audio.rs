use std::cell::RefCell;
use std::f32::consts::{PI, TAU};
use std::num::NonZero;
use std::time::{Duration, Instant};

use rodio::cpal::traits::HostTrait;
use rodio::{DeviceSinkBuilder, MixerDeviceSink, buffer::SamplesBuffer, cpal};

const SAMPLE_RATE: u32 = 44_100;
const SR: f32 = SAMPLE_RATE as f32;

/// Sound events requested by the behavior state machine.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Sound {
    Grab,
    Nuzzle,
    Poke,
    Protest,
    Chirp,
    Yawn,
    Huff,
    Pat,
    Land,
    Fling,
    Sleep,
    Speak,
}

impl Sound {
    fn is_touch_voice(self) -> bool {
        matches!(self, Self::Nuzzle | Self::Poke | Self::Protest)
    }
}

pub struct Audio {
    state: RefCell<AudioState>,
}

struct AudioState {
    sink: Option<MixerDeviceSink>,
    device_name: Option<String>,
    last_check: Instant,
    last_played: Option<(Sound, Instant)>,
}

impl Audio {
    pub fn new() -> Self {
        let device_name = default_device_name();
        let sink = match open_sink() {
            Ok(sink) => Some(sink),
            Err(err) => {
                crate::logging::error(&format!("audio unavailable: {err}"));
                None
            }
        };
        Self {
            state: RefCell::new(AudioState {
                sink,
                device_name,
                last_check: Instant::now(),
                last_played: None,
            }),
        }
    }

    /// Re-open the default output when Windows switches to another device.
    pub fn play(&self, sound: Sound, volume: f32) {
        let now = Instant::now();
        let mut state = self.state.borrow_mut();
        if volume <= 0.0 || !can_play(state.last_played, sound, now) {
            return;
        }
        if !ensure_device(&mut state) {
            return;
        }
        let Some(sink) = state.sink.as_ref() else {
            return;
        };

        let samples = prepare_samples(sound, volume);
        let source = SamplesBuffer::new(
            NonZero::new(1u16).expect("sample channels must be nonzero"),
            NonZero::new(SAMPLE_RATE).expect("sample rate must be nonzero"),
            samples,
        );
        sink.mixer().add(source);
        state.last_played = Some((sound, now));
    }
}

// A bubble can accompany an action in the very same update. Let the
// more informative gesture win instead of stacking two full-volume cues.
fn can_play(last: Option<(Sound, Instant)>, next: Sound, now: Instant) -> bool {
    let Some((previous, at)) = last else {
        return true;
    };
    let gap_ms = match (previous, next) {
        (_, Sound::Speak) => 800,
        (a, b) if a == b => 160,
        (a, b) if b.is_touch_voice() && !a.is_touch_voice() => 0,
        _ => 55,
    };
    now.saturating_duration_since(at) >= Duration::from_millis(gap_ms)
}

fn ensure_device(state: &mut AudioState) -> bool {
    let now = Instant::now();
    if now.duration_since(state.last_check) < Duration::from_secs(2) {
        return state.sink.is_some();
    }
    state.last_check = now;

    let current = default_device_name();
    if state.sink.is_some() && current == state.device_name {
        return true;
    }

    match open_sink() {
        Ok(sink) => {
            state.sink = Some(sink);
            state.device_name = current;
            crate::logging::info("audio output device re-opened");
            true
        }
        Err(err) => {
            crate::logging::error(&format!("audio output unavailable: {err}"));
            state.sink = None;
            state.device_name = current;
            false
        }
    }
}

fn default_device_name() -> Option<String> {
    cpal::default_host()
        .default_output_device()
        .map(|device| device.to_string())
}

fn open_sink() -> std::result::Result<MixerDeviceSink, rodio::DeviceSinkError> {
    let mut sink = DeviceSinkBuilder::open_default_sink()?;
    // rodio otherwise writes a warning to stderr on drop, which is invalid in a
    // GUI-subsystem release build.
    sink.log_on_drop(false);
    Ok(sink)
}

fn prepare_samples(sound: Sound, volume: f32) -> Vec<f32> {
    let mut samples = synth(sound);
    let gain = volume.clamp(0.0, 1.5);
    for sample in &mut samples {
        *sample = (*sample * gain).clamp(-1.0, 1.0);
    }
    samples
}

fn synth(sound: Sound) -> Vec<f32> {
    // Duration, attack, decay and relative gain. Background reactions sit
    // below direct touches; a landing has a short contact and a longer release.
    let (duration, attack, decay, gain): (f32, f32, f32, f32) = match sound {
        Sound::Grab => (0.110, 0.005, 3.2, 0.17),
        Sound::Chirp | Sound::Nuzzle | Sound::Poke | Sound::Protest => (0.245, 0.012, 1.6, 0.14),
        Sound::Yawn => (0.460, 0.052, 1.0, 0.105),
        Sound::Huff => (0.175, 0.012, 2.1, 0.48),
        Sound::Pat => (0.160, 0.005, 2.5, 0.72),
        Sound::Land => (0.175, 0.003, 4.2, 0.20),
        Sound::Fling => (0.225, 0.018, 1.3, 0.42),
        Sound::Sleep => (0.490, 0.044, 1.0, 0.085),
        Sound::Speak => (0.100, 0.005, 4.0, 0.095),
    };
    let release_secs = duration * 0.32;
    let count = (duration * SR) as usize;
    let mut out = Vec::with_capacity(count);
    let mut phase = 0.0f32;
    let mut noise_state = 0xA3C5_9E17u32;
    let mut lowpass = 0.0f32;

    for i in 0..count {
        let t = i as f32 / SR;
        let u = (t / duration).clamp(0.0, 1.0);
        let noise = next_noise(&mut noise_state);
        lowpass += 0.17 * (noise - lowpass);
        // Use the same attack and release curve across the existing voice,
        // movement and impact sounds. Both endpoints are exactly silent.
        let attack_gain = (t / attack).min(1.0);
        let remaining = (count - 1 - i) as f32 / SR;
        let release_gain = (remaining / release_secs).min(1.0);
        let envelope = attack_gain * release_gain * (-decay * u).exp();

        let sample = match sound {
            Sound::Grab => {
                let hz = 360.0 + 155.0 * (PI * u).sin();
                phase += TAU * hz / SR;
                0.78 * phase.sin() + 0.32 * lowpass
            }
            Sound::Chirp | Sound::Nuzzle | Sound::Poke | Sound::Protest => {
                // Softer, shorter vibrato; a little upper harmonic at the crest.
                let arch = (PI * u).sin();
                let hz = 365.0 + 184.0 * arch + 13.0 * (TAU * 9.0 * t).sin();
                phase += TAU * hz / SR;
                phase.sin() + 0.18 * arch * (2.0 * phase).sin()
            }
            Sound::Yawn => {
                phase += TAU * (265.0 - 105.0 * u) / SR;
                phase.sin() * 0.80 + 0.23 * lowpass
            }
            Sound::Huff => lowpass * (1.0 - u),
            Sound::Pat => {
                // Two soft paw contacts, with less energy on the second one.
                let gate = (TAU * 13.0 * t).sin().max(0.0).powi(2);
                lowpass * gate
            }
            Sound::Land => {
                phase += TAU * (175.0 - 87.0 * u) / SR;
                phase.sin() * 0.84 + 0.35 * lowpass * (1.0 - u)
            }
            Sound::Fling => lowpass * (PI * u).sin(),
            Sound::Sleep => {
                phase += TAU * (182.0 - 40.0 * u) / SR;
                let pulse = (PI * u).sin().powi(2);
                (phase.sin() * 0.82 + lowpass * 0.34) * pulse
            }
            Sound::Speak => {
                phase += TAU * (430.0 - 160.0 * u) / SR;
                phase.sin() * 0.85
            }
        };
        out.push(sample * envelope * gain);
    }

    if sound.is_touch_voice() {
        return shape_touch(&out, &synth(Sound::Huff), sound);
    }

    out
}

/// Playback edits of the existing chirp and soft huff. The two sources
/// keep their own timing: breath starts ahead of the voiced response and
/// remains audible after the mouth closes. No additional oscillator.
fn shape_touch(chirp: &[f32], huff: &[f32], sound: Sound) -> Vec<f32> {
    // The control points are source playback rates, not pitches. They are
    // intentionally uneven so the voice catches a little as the animal exhales.
    let (rates, breath, level): (&[f32], f32, f32) = match sound {
        Sound::Nuzzle => (
            &[
                0.88, 0.65, 0.51, 0.54, 0.48, 0.42, 0.57, 0.59, 0.46, 0.48, 0.44, 0.39,
            ],
            0.19,
            1.05,
        ),
        Sound::Poke => (
            &[1.19, 1.44, 1.26, 1.08, 1.04, 1.31, 1.53, 1.39, 1.16],
            0.24,
            0.96,
        ),
        _ => (
            &[1.48, 1.19, 0.87, 0.75, 0.91, 0.76, 0.63, 0.69],
            0.38,
            0.88,
        ),
    };
    let read_at = |samples: &[f32], u: f32| {
        let pos = u.clamp(0.0, 1.0) * (samples.len() - 1) as f32;
        let index = pos as usize;
        let a = samples[index];
        let b = samples[(index + 1).min(samples.len() - 1)];
        a + (b - a) * pos.fract()
    };
    // Integrate the linear interpolation exactly, so lowering the last
    // pitch still lands on the natural end of the original call.
    let avg_rate = rates
        .windows(2)
        .map(|pair| (pair[0] + pair[1]) * 0.5)
        .sum::<f32>()
        / (rates.len() - 1) as f32;
    let len = (chirp.len() as f32 / avg_rate).round() as usize;
    let mut pcm = Vec::with_capacity(len);
    let mut position = 0.0;
    let mut smooth = 0.0;
    let mut throat = 0.0;
    for i in 0..len {
        let u = i as f32 / (len - 1) as f32;
        let p = u * (rates.len() - 1) as f32;
        let a = p as usize;
        let rate = rates[a] + p.fract() * (rates[(a + 1).min(rates.len() - 1)] - rates[a]);
        let air = read_at(huff, u);
        let tone = read_at(chirp, position);
        position += rate / chirp.len() as f32;
        let pressure = match sound {
            Sound::Nuzzle => 1.0 - 0.74 * (1.0 - (u - 0.44).abs() / 0.12).max(0.0),
            Sound::Poke => 1.0 - 0.43 * u,
            _ => 0.95 - 0.58 * u,
        };
        // Soft saturation makes the middle of the call fuller, and the
        // low-pass takes the edge off both the breath and the original chirp.
        let voiced = (tone * 14.0).tanh() * 0.145 * pressure;
        let input = voiced + air * breath;
        smooth += 0.28 * (input - smooth);
        throat += 0.12 * (smooth - throat);
        let fade = (i.min(len - 1 - i) as f32 / (0.006 * SR)).min(1.0);
        pcm.push((0.63 * smooth + 0.37 * throat) * level * fade);
    }
    pcm
}

fn next_noise(state: &mut u32) -> f32 {
    *state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
    ((*state >> 8) as f32 / 16_777_215.0) * 2.0 - 1.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn repeat_gate_keeps_the_action_and_suppresses_a_simultaneous_caption() {
        let start = Instant::now();
        let action = Some((Sound::Chirp, start));
        assert!(can_play(None, Sound::Chirp, start));
        assert!(!can_play(action, Sound::Speak, start));
        assert!(!can_play(
            action,
            Sound::Chirp,
            start + Duration::from_millis(80)
        ));
        assert!(can_play(
            action,
            Sound::Pat,
            start + Duration::from_millis(100)
        ));
        assert!(can_play(
            action,
            Sound::Chirp,
            start + Duration::from_millis(160)
        ));
        assert!(can_play(
            action,
            Sound::Speak,
            start + Duration::from_millis(800)
        ));
    }

    #[test]
    fn touch_edits_have_distinct_timing_and_headroom() {
        let nuzzle = prepare_samples(Sound::Nuzzle, 1.0);
        let poke = prepare_samples(Sound::Poke, 1.0);
        let protest = prepare_samples(Sound::Protest, 1.0);
        assert!(nuzzle.len() > poke.len() * 2);
        assert!(poke.len() < protest.len());
        assert!(protest.len() < nuzzle.len());
        let rms =
            |data: &[f32]| (data.iter().map(|x| x * x).sum::<f32>() / data.len() as f32).sqrt();
        for data in [&nuzzle, &poke, &protest] {
            assert!((0.015..0.09).contains(&rms(data)));
            assert!(data.iter().all(|x| x.abs() < 0.25));
            assert_eq!(data[0], 0.0);
            assert_eq!(data[data.len() - 1], 0.0);
        }
        let background = Some((Sound::Speak, Instant::now()));
        let now = Instant::now();
        assert!(can_play(background, Sound::Nuzzle, now));
        assert!(can_play(background, Sound::Poke, now));
        assert!(!can_play(Some((Sound::Poke, now)), Sound::Protest, now));
    }

    #[test]
    fn every_sound_is_finite_and_non_silent() {
        for sound in [
            Sound::Grab,
            Sound::Nuzzle,
            Sound::Poke,
            Sound::Protest,
            Sound::Chirp,
            Sound::Yawn,
            Sound::Huff,
            Sound::Pat,
            Sound::Land,
            Sound::Fling,
            Sound::Sleep,
            Sound::Speak,
        ] {
            let samples = synth(sound);
            assert!(!samples.is_empty(), "{sound:?}");
            assert_eq!(samples.first(), Some(&0.0), "{sound:?} begins with a click");
            assert_eq!(samples.last(), Some(&0.0), "{sound:?} ends with a click");
            assert!(
                samples.len() <= SAMPLE_RATE as usize / 2,
                "{sound:?} lasts over 500 ms"
            );
            assert!(
                samples.iter().all(|s| s.abs() <= 0.25),
                "{sound:?} lacks headroom"
            );
            assert!(samples.iter().all(|sample| sample.is_finite()));
            assert!(
                samples.iter().any(|sample| sample.abs() > 0.001),
                "{sound:?} is silent"
            );
        }
    }

    #[test]
    fn background_voice_and_sleep_stay_below_tactile_feedback() {
        let power = |sound| {
            let pcm = synth(sound);
            pcm.iter().map(|v| v * v).sum::<f32>() / pcm.len() as f32
        };
        assert!(power(Sound::Speak) < power(Sound::Pat));
        assert!(power(Sound::Sleep) < power(Sound::Chirp));
    }

    #[test]
    fn playback_samples_are_clamped_for_extreme_volumes() {
        for volume in [-1.0, 0.0, 1.5, 8.0] {
            let samples = prepare_samples(Sound::Chirp, volume);
            assert!(samples.iter().all(|sample| sample.is_finite()));
            assert!(samples.iter().all(|sample| (-1.0..=1.0).contains(sample)));
        }
        assert!(
            prepare_samples(Sound::Chirp, 0.0)
                .iter()
                .all(|sample| *sample == 0.0)
        );
    }
}
