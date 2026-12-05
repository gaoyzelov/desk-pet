#[derive(Copy, Clone, Debug)]
pub struct Clip {
    pub row: u32,
    pub frames: u32,
    pub fps: f32,
    pub looping: bool,
}

impl Clip {
    pub const fn new(row: u32, frames: u32, fps: f32, looping: bool) -> Self {
        Self {
            row,
            frames,
            fps,
            looping,
        }
    }

    fn frame_duration(self) -> f32 {
        1.0 / self.fps.max(0.001)
    }
}

pub struct Animator {
    pub clip: Clip,
    pub frame: u32,
    time: f32,
}

impl Animator {
    pub fn new(clip: Clip) -> Self {
        Self {
            clip,
            frame: 0,
            time: 0.0,
        }
    }

    pub fn set(&mut self, clip: Clip) {
        self.clip = clip;
        self.frame = 0;
        self.time = 0.0;
    }

    /// Advance the clip. Returns true when the displayed frame index changed.
    pub fn advance(&mut self, dt: f32) -> bool {
        let frame_duration = self.clip.frame_duration();
        self.time += dt;
        let mut changed = false;

        loop {
            if self.time < frame_duration {
                break;
            }
            self.time -= frame_duration;

            if self.frame + 1 < self.clip.frames {
                self.frame += 1;
                changed = true;
            } else if self.clip.looping {
                self.frame = 0;
                changed = true;
            } else {
                // Hold on the last frame.
                self.time = frame_duration;
                break;
            }
        }

        changed
    }

    pub fn finished(&self) -> bool {
        !self.clip.looping
            && self.frame + 1 >= self.clip.frames
            && self.time >= self.clip.frame_duration()
    }
}

// Last tick 64x64 cat rows (see assets/CREDITS.md).
pub const IDLE: Clip = Clip::new(19, 5, 7.0, true); // tail wag, sit front
// The art's row 4 faces left and row 5 faces right, the opposite of their titles.
// This swap is intentional: the cat moonwalks. Flip these two rows to make it walk normally.
pub const WALK_RIGHT: Clip = Clip::new(4, 6, 10.0, true);
pub const WALK_LEFT: Clip = Clip::new(5, 6, 10.0, true);
pub const SLEEP_LEFT: Clip = Clip::new(44, 2, 2.0, true);
pub const SLEEP_RIGHT: Clip = Clip::new(45, 2, 2.0, true);
pub const JUMP_RIGHT: Clip = Clip::new(64, 5, 10.0, true);
pub const JUMP_LEFT: Clip = Clip::new(63, 5, 10.0, true);
pub const DRAG: Clip = Clip::new(65, 4, 8.0, true); // on hind legs
pub const LAND: Clip = Clip::new(62, 3, 12.0, false);
pub const HISS: Clip = Clip::new(60, 3, 8.0, false);
pub const YAWN: Clip = Clip::new(43, 7, 8.0, false);
pub const MEOW: Clip = Clip::new(14, 3, 6.0, false);
pub const SCRATCH: Clip = Clip::new(17, 8, 12.0, false);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn looping_clip_wraps() {
        let mut animator = Animator::new(Clip::new(0, 2, 10.0, true));
        assert!(!animator.advance(0.05));
        assert_eq!(animator.frame, 0);
        assert!(animator.advance(0.06));
        assert_eq!(animator.frame, 1);
        assert!(animator.advance(0.1));
        assert_eq!(animator.frame, 0);
    }

    #[test]
    fn one_shot_holds_last_frame() {
        let mut animator = Animator::new(Clip::new(0, 3, 10.0, false));
        assert!(!animator.finished());
        assert!(animator.advance(0.1));
        assert_eq!(animator.frame, 1);
        assert!(animator.advance(0.1));
        assert_eq!(animator.frame, 2);
        assert!(!animator.finished());
        assert!(!animator.advance(0.1));
        assert_eq!(animator.frame, 2);
        assert!(animator.finished());
        assert!(!animator.advance(0.3));
        assert_eq!(animator.frame, 2);
        assert!(animator.finished());
    }

    #[test]
    fn set_resets_playback() {
        let mut animator = Animator::new(Clip::new(0, 3, 10.0, true));
        animator.advance(0.21);
        assert_ne!(animator.frame, 0);
        animator.set(Clip::new(5, 4, 8.0, true));
        assert_eq!(animator.frame, 0);
        assert!(!animator.finished());
    }
}
