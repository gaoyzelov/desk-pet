use crate::anim::Clip;
use crate::audio::Sound;
use crate::clips;
use crate::effect::SpriteEffect;

#[derive(Copy, Clone, Debug)]
pub struct ActSpec {
    pub clip: Clip,
    pub duration: f32,
    pub effect: SpriteEffect,
    pub flattened: bool,
    pub sound: Sound,
}

pub fn random_act(facing_right: bool) -> ActSpec {
    match fastrand::u8(0..3) {
        0 => ActSpec {
            clip: if facing_right {
                clips::SLEEP_RIGHT
            } else {
                clips::SLEEP_LEFT
            },
            duration: 10.0,
            effect: SpriteEffect::squashed(100, 76),
            flattened: true,
            sound: Sound::Sleep,
        },
        1 => ActSpec {
            clip: clips::CHIRP,
            duration: 1.8,
            effect: SpriteEffect::tinted([255, 222, 195]),
            flattened: false,
            sound: Sound::Speak,
        },
        _ => ActSpec {
            clip: clips::PAT.repeating(),
            duration: 2.0,
            effect: SpriteEffect::default(),
            flattened: false,
            sound: Sound::Chirp,
        },
    }
}
