use std::f32::consts::{PI, TAU};
use std::num::NonZero;

use rodio::{DeviceSinkBuilder, MixerDeviceSink, buffer::SamplesBuffer};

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
    sink: MixerDeviceSink,
}

impl Audio {
    pub fn new() -> Option<Self> {
        match DeviceSinkBuilder::open_default_sink() {
            Ok(sink) => Some(Self { sink }),
            Err(err) => {
                crate::logging::error(&format!("audio unavailable: {err}"));
                None
            }
        }
    }

    pub fn play(&self, sound: Sound, volume: f32) {
        let mut samples = synth(sound);
        let volume = volume.clamp(0.0, 1.5);
        for sample in &mut samples {
            *sample *= volume;
        }
        let source = SamplesBuffer::new(
            NonZero::new(1u16).unwrap(),
            NonZero::new(44_100u32).unwrap(),
            samples,
        );
        self.sink.mixer().add(source);
    }
}

fn synth(sound: Sound) -> Vec<f32> {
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

fn next_noise(state: &mut u32) -> f32 {
    *state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
    ((*state >> 8) as f32 / 16_777_215.0) * 2.0 - 1.0
}
