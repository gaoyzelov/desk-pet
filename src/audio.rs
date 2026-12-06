use std::cell::RefCell;
use std::f32::consts::{PI, TAU};
use std::num::NonZero;
use std::time::{Duration, Instant};

use rodio::cpal::traits::HostTrait;
use rodio::{DeviceSinkBuilder, MixerDeviceSink, buffer::SamplesBuffer, cpal};

use crate::species::PetKind;

/// Semantic sound events. The actual timbre is chosen by [`PetKind`], so the
/// behavior FSM can keep using the same events for every pet.
#[derive(Copy, Clone, Debug)]
pub enum Sound {
    Grab,
    Meow,
    Yawn,
    Hiss,
    Scratch,
    Land,
    Fling,
    Sleep,
    Speak,
}

pub struct Audio {
    state: RefCell<AudioState>,
}

struct AudioState {
    sink: Option<MixerDeviceSink>,
    device_name: Option<String>,
    last_check: Instant,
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
            }),
        }
    }

    /// Re-open the default output when Windows switches to another device.
    pub fn play(&self, sound: Sound, volume: f32, pet: PetKind) {
        let mut state = self.state.borrow_mut();
        if !ensure_device(&mut state) {
            return;
        }
        let Some(sink) = state.sink.as_ref() else {
            return;
        };

        let samples = prepare_samples(sound, pet, volume);
        let source = SamplesBuffer::new(
            NonZero::new(1u16).expect("sample channels must be nonzero"),
            NonZero::new(44_100u32).expect("sample rate must be nonzero"),
            samples,
        );
        sink.mixer().add(source);
    }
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

fn prepare_samples(sound: Sound, pet: PetKind, volume: f32) -> Vec<f32> {
    let mut samples = synth(sound, pet);
    let volume = volume.clamp(0.0, 1.5);
    for sample in &mut samples {
        *sample = (*sample * volume).clamp(-1.0, 1.0);
    }
    samples
}

fn synth(sound: Sound, pet: PetKind) -> Vec<f32> {
    match pet {
        PetKind::GumBot => synth_gum_bot(sound),
        PetKind::Mimic => synth_mimic(sound),
        PetKind::LastTick => synth_cat(sound),
        PetKind::MintDango => synth_mint(sound),
    }
}

fn envelope(u: f32) -> f32 {
    (u / 0.008).min(1.0) * ((1.0 - u) / 0.3).clamp(0.0, 1.0)
}

fn advance(phase: &mut f32, freq: f32) {
    *phase += TAU * freq / 44_100.0;
}

fn square(phase: f32) -> f32 {
    if phase.sin() >= 0.0 { 1.0 } else { -1.0 }
}

fn synth_gum_bot(sound: Sound) -> Vec<f32> {
    let duration = match sound {
        Sound::Grab => 0.08,
        Sound::Meow => 0.22,
        Sound::Yawn => 0.45,
        Sound::Hiss => 0.22,
        Sound::Scratch => 0.18,
        Sound::Land => 0.12,
        Sound::Fling => 0.25,
        Sound::Sleep => 0.55,
        Sound::Speak => 0.09,
    };
    let count = (duration * 44_100.0) as usize;
    let mut out = Vec::with_capacity(count);
    let mut phase = 0.0f32;
    let mut noise_state = 0x51A7_2B9Du32;
    let mut filtered = 0.0f32;

    for i in 0..count {
        let t = i as f32 / 44_100.0;
        let u = (t / duration).clamp(0.0, 1.0);
        let n = next_noise(&mut noise_state);

        let sample = match sound {
            Sound::Grab => {
                let freq = 780.0 + 420.0 * (PI * u).sin();
                advance(&mut phase, freq);
                let gate = (TAU * 18.0 * t).sin().max(0.0).powi(2);
                square(phase) * gate * 0.55
            }
            Sound::Meow => {
                let freq = 680.0 + 430.0 * (PI * u).sin() + 35.0 * (TAU * 18.0 * t).sin();
                advance(&mut phase, freq);
                (phase.sin() + 0.25 * (2.0 * phase).sin()) * 0.55
            }
            Sound::Yawn => {
                let freq = 520.0 - 360.0 * u;
                advance(&mut phase, freq);
                (phase.sin() * 0.6 + square(phase) * 0.15) * 0.7
            }
            Sound::Hiss => {
                filtered = filtered * 0.82 + n * 0.18;
                let gate = (TAU * 27.0 * t).sin().max(0.0).powi(2);
                ((n - filtered) * 0.8 + square(phase) * 0.1) * gate
            }
            Sound::Scratch => {
                filtered = filtered * 0.55 + n * 0.45;
                let gate = (TAU * 38.0 * t).sin().max(0.0).powi(3);
                (n - filtered) * gate
            }
            Sound::Land => {
                let freq = 110.0 - 70.0 * u;
                advance(&mut phase, freq);
                phase.sin() * 0.85 + n * 0.08
            }
            Sound::Fling => {
                filtered = filtered * 0.72 + n * 0.28;
                let freq = 900.0 - 600.0 * u;
                advance(&mut phase, freq);
                (filtered * 0.6 + square(phase) * 0.15) * 0.8
            }
            Sound::Sleep => {
                let freq = 430.0 - 330.0 * u;
                advance(&mut phase, freq);
                let pulse = (TAU * 1.6 * t - PI * 0.5).sin().max(0.0).powi(2);
                phase.sin() * pulse * 0.9
            }
            Sound::Speak => {
                let freq = 760.0 + 260.0 * (PI * u).sin();
                advance(&mut phase, freq);
                square(phase) * 0.35
            }
        };

        out.push(sample * envelope(u) * 0.32);
    }
    out
}

fn synth_mimic(sound: Sound) -> Vec<f32> {
    let duration = match sound {
        Sound::Grab => 0.18,
        Sound::Meow => 0.32,
        Sound::Yawn => 0.42,
        Sound::Hiss => 0.38,
        Sound::Scratch => 0.24,
        Sound::Land => 0.15,
        Sound::Fling => 0.3,
        Sound::Sleep => 0.52,
        Sound::Speak => 0.16,
    };
    let count = (duration * 44_100.0) as usize;
    let mut out = Vec::with_capacity(count);
    let mut phase = 0.0f32;
    let mut noise_state = 0x9E37_79B9u32;
    let mut lowpass = 0.0f32;

    for i in 0..count {
        let t = i as f32 / 44_100.0;
        let u = (t / duration).clamp(0.0, 1.0);
        let n = next_noise(&mut noise_state);
        lowpass = lowpass * 0.88 + n * 0.12;

        let sample = match sound {
            Sound::Grab => {
                let freq = 120.0 + 40.0 * (TAU * 7.0 * t).sin();
                advance(&mut phase, freq);
                let creak = (0.55 + 0.45 * (TAU * 23.0 * t).sin()) * lowpass;
                (phase.sin() * 0.25 + creak * 0.5) * 0.8
            }
            Sound::Meow => {
                let freq = 150.0 - 45.0 * u + 12.0 * (TAU * 9.0 * t).sin();
                advance(&mut phase, freq);
                (phase.sin() + 0.35 * (2.0 * phase).sin()) * 0.55
            }
            Sound::Yawn => {
                let freq = 190.0 - 105.0 * u;
                advance(&mut phase, freq);
                let creak = (0.5 + 0.5 * (TAU * 17.0 * t).sin()) * lowpass;
                (phase.sin() * 0.4 + creak * 0.4) * 0.8
            }
            Sound::Hiss => {
                let freq = 85.0 + 18.0 * (TAU * 5.0 * t).sin();
                advance(&mut phase, freq);
                (phase.sin() * 0.45 + (n - lowpass) * 0.45) * 0.9
            }
            Sound::Scratch => {
                let bite = (TAU * 16.0 * t).sin().max(0.0).powi(5);
                let freq = 130.0 - 75.0 * u;
                advance(&mut phase, freq);
                (n - lowpass) * bite * 0.9 + phase.sin() * bite * 0.3
            }
            Sound::Land => {
                let freq = 95.0 - 55.0 * u;
                advance(&mut phase, freq);
                let thud = (-t * 24.0).exp();
                (phase.sin() * thud + lowpass * 0.35) * 0.9
            }
            Sound::Fling => {
                let freq = 250.0 - 180.0 * u;
                advance(&mut phase, freq);
                (lowpass * 0.8 + phase.sin() * 0.12) * 0.9
            }
            Sound::Sleep => {
                let freq = 100.0 - 35.0 * u;
                advance(&mut phase, freq);
                let breath = (TAU * 1.2 * t - PI * 0.5).sin().max(0.0).powi(2);
                (phase.sin() * breath * 0.7 + lowpass * breath * 0.3) * 0.8
            }
            Sound::Speak => {
                let freq = 170.0 + 25.0 * (PI * u).sin();
                advance(&mut phase, freq);
                (phase.sin() * 0.5 + lowpass * 0.35) * 0.8
            }
        };

        out.push(sample * envelope(u) * 0.32);
    }
    out
}

fn synth_cat(sound: Sound) -> Vec<f32> {
    const SR: f32 = 44_100.0;
    let duration = match sound {
        Sound::Grab => 0.16,
        Sound::Meow => 0.42,
        Sound::Yawn => 0.45,
        Sound::Hiss => 0.28,
        Sound::Scratch => 0.22,
        Sound::Land => 0.16,
        Sound::Fling => 0.28,
        Sound::Sleep => 0.5,
        Sound::Speak => 0.14,
    };
    let count = (duration * SR) as usize;
    let mut out = Vec::with_capacity(count);
    let mut phase = 0.0f32;
    let mut noise_state = 0x9E37_79B9u32;
    let mut lowpass = 0.0f32;

    for i in 0..count {
        let t = i as f32 / SR;
        let u = (t / duration).clamp(0.0, 1.0);
        let envelope = (u / 0.06).min(1.0) * ((1.0 - u) / 0.28).clamp(0.0, 1.0);
        let noise = next_noise(&mut noise_state);

        let sample = match sound {
            Sound::Meow => {
                let freq =
                    560.0 + 320.0 * (PI * u).sin() + 110.0 * u + 22.0 * (TAU * 23.0 * t).sin();
                phase += TAU * freq / SR;
                phase.sin() + 0.30 * (2.0 * phase).sin() + 0.12 * (3.0 * phase).sin()
            }
            Sound::Yawn => {
                let freq = 340.0 - 160.0 * u + 10.0 * (TAU * 5.0 * t).sin();
                phase += TAU * freq / SR;
                phase.sin() * 0.9
            }
            Sound::Hiss => noise - lowpass * 0.92,
            Sound::Scratch => {
                lowpass = lowpass * 0.6 + noise * 0.4;
                let gate = (TAU * 31.0 * t).sin().max(0.0).powi(3);
                (noise - lowpass) * gate
            }
            Sound::Grab => {
                let freq = 150.0 + 38.0 * (TAU * 9.0 * t).sin();
                phase += TAU * freq / SR;
                phase.sin() * 0.8 + noise * 0.15
            }
            Sound::Land => {
                let freq = 100.0 - 60.0 * u;
                phase += TAU * freq / SR;
                phase.sin() * 0.9 + noise * 0.12
            }
            Sound::Fling => {
                lowpass = lowpass * 0.82 + noise * 0.18;
                noise - lowpass
            }
            Sound::Sleep => {
                let freq = 235.0 - 40.0 * u;
                phase += TAU * freq / SR;
                let pulse = (TAU * 1.8 * t - PI * 0.5).sin().max(0.0).powi(3);
                phase.sin() * pulse
            }
            Sound::Speak => {
                let freq = 520.0 + 300.0 * (PI * u).sin();
                phase += TAU * freq / SR;
                phase.sin() * 0.9
            }
        };

        out.push(sample * envelope * 0.28);
    }

    out
}

fn synth_mint(sound: Sound) -> Vec<f32> {
    const SR: f32 = 44_100.0;
    let duration = match sound {
        Sound::Grab => 0.12,
        Sound::Meow => 0.3,
        Sound::Yawn => 0.5,
        Sound::Hiss => 0.26,
        Sound::Scratch => 0.2,
        Sound::Land => 0.14,
        Sound::Fling => 0.26,
        Sound::Sleep => 0.55,
        Sound::Speak => 0.12,
    };
    let count = (duration * SR) as usize;
    let mut out = Vec::with_capacity(count);
    let mut phase = 0.0f32;
    let mut noise_state = 0xA3C5_9E17u32;
    let mut lowpass = 0.0f32;

    for i in 0..count {
        let t = i as f32 / SR;
        let u = (t / duration).clamp(0.0, 1.0);
        let envelope = (u / 0.012).min(1.0) * ((1.0 - u) / 0.3).clamp(0.0, 1.0);
        let noise = next_noise(&mut noise_state);
        lowpass = lowpass * 0.86 + noise * 0.14;

        let sample = match sound {
            Sound::Grab => {
                let freq = 540.0 + 260.0 * (PI * u).sin();
                phase += TAU * freq / SR;
                phase.sin() * 0.85
            }
            Sound::Meow => {
                let freq = 480.0 + 280.0 * (PI * u).sin() + 35.0 * (TAU * 16.0 * t).sin();
                phase += TAU * freq / SR;
                phase.sin() + 0.22 * (2.0 * phase).sin()
            }
            Sound::Yawn => {
                let freq = 300.0 - 120.0 * u;
                phase += TAU * freq / SR;
                phase.sin() * 0.9
            }
            Sound::Hiss => (noise - lowpass) * 0.9,
            Sound::Scratch => {
                let gate = (TAU * 28.0 * t).sin().max(0.0).powi(3);
                (noise - lowpass) * gate
            }
            Sound::Land => {
                let freq = 130.0 - 60.0 * u;
                phase += TAU * freq / SR;
                phase.sin() * 0.9 + noise * 0.08
            }
            Sound::Fling => (noise - lowpass) * 0.85,
            Sound::Sleep => {
                let freq = 180.0 - 35.0 * u;
                phase += TAU * freq / SR;
                let pulse = (TAU * 1.6 * t - PI * 0.5).sin().max(0.0).powi(3);
                phase.sin() * pulse
            }
            Sound::Speak => {
                let freq = 600.0 + 180.0 * (PI * u).sin();
                phase += TAU * freq / SR;
                phase.sin() * 0.9
            }
        };

        out.push(sample * envelope * 0.3);
    }

    out
}

fn next_noise(state: &mut u32) -> f32 {
    *state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
    ((*state >> 8) as f32 / 16_777_215.0) * 2.0 - 1.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_pet_sound_is_finite_and_non_silent() {
        for pet in [
            PetKind::GumBot,
            PetKind::Mimic,
            PetKind::LastTick,
            PetKind::MintDango,
        ] {
            for sound in [
                Sound::Grab,
                Sound::Meow,
                Sound::Yawn,
                Sound::Hiss,
                Sound::Scratch,
                Sound::Land,
                Sound::Fling,
                Sound::Sleep,
                Sound::Speak,
            ] {
                let samples = synth(sound, pet);
                assert!(!samples.is_empty(), "{pet:?}/{sound:?}");
                assert!(samples.iter().all(|sample| sample.is_finite()));
                assert!(
                    samples.iter().any(|sample| sample.abs() > 0.001),
                    "{pet:?}/{sound:?} is silent"
                );
            }
        }
    }

    #[test]
    fn playback_samples_are_clamped_for_extreme_volumes() {
        for volume in [-1.0, 0.0, 1.5, 8.0] {
            let samples = prepare_samples(Sound::Meow, PetKind::Mimic, volume);
            assert!(samples.iter().all(|sample| sample.is_finite()));
            assert!(samples.iter().all(|sample| (-1.0..=1.0).contains(sample)));
        }
        assert!(
            prepare_samples(Sound::Meow, PetKind::Mimic, 0.0)
                .iter()
                .all(|sample| *sample == 0.0)
        );
    }

    #[test]
    fn pets_have_distinct_voices() {
        assert_ne!(
            synth(Sound::Speak, PetKind::GumBot),
            synth(Sound::Speak, PetKind::Mimic)
        );
    }
}
