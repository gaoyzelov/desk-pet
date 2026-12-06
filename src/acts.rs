use crate::anim::Clip;
use crate::audio::Sound;
use crate::bubble::BubbleKind;
use crate::effect::SpriteEffect;
use crate::species::PetKind;

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum ActKind {
    GumDance,
    MimicBite,
    MimicTongue,
    MimicReveal,
    CatBeg,
    CatGroom,
    CatStretch,
    MintWiggle,
    MintRoll,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum FormKind {
    MimicDisguise,
    GumGlitch,
    CatLiquid,
    MintPuddle,
}

#[derive(Copy, Clone, Debug)]
pub struct ActSpec {
    pub clip: Clip,
    pub duration: f32,
    pub effect: SpriteEffect,
    pub bubble: BubbleKind,
    pub sound: Option<Sound>,
}

#[derive(Copy, Clone, Debug)]
pub struct FormSpec {
    pub kind: FormKind,
    pub clip: Clip,
    pub duration: f32,
    pub effect: SpriteEffect,
    pub bubble: BubbleKind,
    pub sound: Option<Sound>,
}

pub fn act_spec(kind: ActKind, facing_right: bool) -> ActSpec {
    match kind {
        ActKind::GumDance => ActSpec {
            clip: Clip::new(0, 6, 12.0, true),
            duration: 2.4,
            effect: SpriteEffect::default(),
            bubble: BubbleKind::Act,
            sound: Some(Sound::Meow),
        },
        ActKind::MimicBite => ActSpec {
            clip: if facing_right {
                Clip::new(6, 14, 10.0, false)
            } else {
                Clip::new(12, 14, 10.0, false)
            },
            duration: 1.4,
            effect: SpriteEffect::squashed(110, 95),
            bubble: BubbleKind::Act,
            sound: Some(Sound::Scratch),
        },
        ActKind::MimicTongue => ActSpec {
            clip: if facing_right {
                Clip::new(7, 13, 8.0, false)
            } else {
                Clip::new(13, 13, 8.0, false)
            },
            duration: 1.7,
            effect: SpriteEffect::tinted([255, 180, 210]),
            bubble: BubbleKind::Act,
            sound: Some(Sound::Meow),
        },
        ActKind::MimicReveal => ActSpec {
            clip: Clip::new(1, 6, 8.0, false),
            duration: 0.85,
            effect: SpriteEffect::tinted([255, 170, 150]),
            bubble: BubbleKind::Form,
            sound: Some(Sound::Hiss),
        },
        ActKind::CatBeg => ActSpec {
            clip: Clip::new(12, 4, 8.0, true),
            duration: 2.2,
            effect: SpriteEffect::default(),
            bubble: BubbleKind::Act,
            sound: Some(Sound::Meow),
        },
        ActKind::CatGroom => ActSpec {
            clip: Clip::new(3, 8, 12.0, false),
            duration: 1.6,
            effect: SpriteEffect::default(),
            bubble: BubbleKind::Act,
            sound: Some(Sound::Scratch),
        },
        ActKind::CatStretch => ActSpec {
            clip: Clip::new(5, 7, 8.0, false),
            duration: 1.4,
            effect: SpriteEffect::squashed(105, 95),
            bubble: BubbleKind::Act,
            sound: Some(Sound::Yawn),
        },
        ActKind::MintWiggle => ActSpec {
            clip: Clip::new(11, 6, 10.0, true),
            duration: 2.4,
            effect: SpriteEffect::default(),
            bubble: BubbleKind::Act,
            sound: Some(Sound::Meow),
        },
        ActKind::MintRoll => ActSpec {
            clip: Clip::new(9, 6, 12.0, true),
            duration: 1.8,
            effect: SpriteEffect::default(),
            bubble: BubbleKind::Act,
            sound: Some(Sound::Speak),
        },
    }
}

pub fn form_spec(kind: FormKind) -> FormSpec {
    match kind {
        FormKind::MimicDisguise => FormSpec {
            kind,
            clip: Clip::new(0, 1, 1.0, true),
            duration: 25.0,
            effect: SpriteEffect::default(),
            bubble: BubbleKind::Form,
            sound: None,
        },
        FormKind::GumGlitch => FormSpec {
            kind,
            clip: Clip::new(2, 4, 10.0, true),
            duration: 12.0,
            effect: SpriteEffect {
                tint: Some([170, 255, 210]),
                ..SpriteEffect::glitched(4, 0)
            },
            bubble: BubbleKind::Form,
            sound: Some(Sound::Speak),
        },
        FormKind::CatLiquid => FormSpec {
            kind,
            clip: Clip::new(4, 5, 7.0, true),
            duration: 18.0,
            effect: SpriteEffect::squashed(130, 55),
            bubble: BubbleKind::Form,
            sound: Some(Sound::Yawn),
        },
        FormKind::MintPuddle => FormSpec {
            kind,
            clip: Clip::new(0, 5, 6.0, true),
            duration: 14.0,
            effect: SpriteEffect::squashed(130, 60),
            bubble: BubbleKind::Form,
            sound: Some(Sound::Meow),
        },
    }
}

pub fn random_form(pet: PetKind, roll: f32) -> Option<FormKind> {
    let forms: &[FormKind] = match pet {
        PetKind::GumBot => &[FormKind::GumGlitch],
        PetKind::Mimic => &[FormKind::MimicDisguise],
        PetKind::LastTick => &[FormKind::CatLiquid],
        PetKind::MintDango => &[FormKind::MintPuddle],
    };
    if forms.is_empty() {
        None
    } else {
        Some(forms[(roll * forms.len() as f32) as usize % forms.len()])
    }
}

pub fn random_act(pet: PetKind, roll: f32) -> Option<ActKind> {
    let acts: &[ActKind] = match pet {
        PetKind::GumBot => &[ActKind::GumDance],
        PetKind::Mimic => &[ActKind::MimicBite, ActKind::MimicTongue],
        PetKind::LastTick => &[ActKind::CatBeg, ActKind::CatGroom, ActKind::CatStretch],
        PetKind::MintDango => &[ActKind::MintWiggle, ActKind::MintRoll],
    };
    if acts.is_empty() {
        None
    } else {
        Some(acts[(roll * acts.len() as f32) as usize % acts.len()])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::assets::load_pet;

    #[test]
    fn act_clips_fit_the_pet_sheets() {
        for pet in [
            PetKind::GumBot,
            PetKind::Mimic,
            PetKind::LastTick,
            PetKind::MintDango,
        ] {
            let sheet = load_pet(pet).unwrap();
            let acts: &[ActKind] = match pet {
                PetKind::GumBot => &[ActKind::GumDance],
                PetKind::Mimic => &[
                    ActKind::MimicBite,
                    ActKind::MimicTongue,
                    ActKind::MimicReveal,
                ],
                PetKind::LastTick => &[ActKind::CatBeg, ActKind::CatGroom, ActKind::CatStretch],
                PetKind::MintDango => &[ActKind::MintWiggle, ActKind::MintRoll],
            };
            for kind in acts {
                let spec = act_spec(*kind, true);
                assert!(spec.clip.row < sheet.rows, "{kind:?} row");
                assert!(spec.clip.frames > 0, "{kind:?} frames");
                assert!(spec.clip.frames <= sheet.columns, "{kind:?} columns");
            }
        }
    }

    #[test]
    fn form_clips_fit_the_pet_sheets() {
        for pet in [
            PetKind::GumBot,
            PetKind::Mimic,
            PetKind::LastTick,
            PetKind::MintDango,
        ] {
            let sheet = load_pet(pet).unwrap();
            let forms: &[FormKind] = match pet {
                PetKind::GumBot => &[FormKind::GumGlitch],
                PetKind::Mimic => &[FormKind::MimicDisguise],
                PetKind::LastTick => &[FormKind::CatLiquid],
                PetKind::MintDango => &[FormKind::MintPuddle],
            };
            for kind in forms {
                let spec = form_spec(*kind);
                assert!(spec.clip.row < sheet.rows, "{kind:?} row");
                assert!(spec.clip.frames > 0, "{kind:?} frames");
                assert!(spec.clip.frames <= sheet.columns, "{kind:?} columns");
            }
        }
    }
}
