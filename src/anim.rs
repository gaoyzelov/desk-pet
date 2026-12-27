use std::time::Duration;

#[derive(Copy, Clone, Debug)]
pub struct Clip {
    pub row: u32,
    pub frames: u32,
    fps: f32,
    durations: &'static [f32],
    pub looping: bool,
}

impl Clip {
    pub const fn new(row: u32, frames: u32, fps: f32, looping: bool) -> Self {
        Self {
            row,
            frames,
            fps,
            durations: &[],
            looping,
        }
    }

    pub const fn mirrored(self, row: u32) -> Self {
        Self { row, ..self }
    }

    pub const fn repeating(mut self) -> Self {
        self.looping = true;
        self
    }

    /// Durations in seconds, for poses with uneven timing such as blinks.
    pub const fn timed(row: u32, durations: &'static [f32], looping: bool) -> Self {
        Self {
            row,
            frames: durations.len() as u32,
            fps: 0.0,
            durations,
            looping,
        }
    }

    fn frame_duration(self, frame: u32) -> f32 {
        if self.durations.is_empty() {
            1.0 / self.fps.max(0.001)
        } else {
            self.durations[frame as usize].max(0.001)
        }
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
        self.time += dt;
        let mut changed = false;

        loop {
            let frame_duration = self.clip.frame_duration(self.frame);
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
            && self.time >= self.clip.frame_duration(self.frame)
    }

    /// How long until this animation would show a different frame. `None` when
    /// the clip has stopped on its last frame.
    pub fn time_to_next_frame(&self) -> Option<Duration> {
        if !self.clip.looping && self.frame + 1 >= self.clip.frames {
            return None;
        }
        let remaining = (self.clip.frame_duration(self.frame) - self.time).max(0.0);
        Some(Duration::from_secs_f32(remaining))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn variable_timing_carries_remainder_across_frames_and_loops() {
        let mut anim = Animator::new(Clip::timed(0, &[0.5, 0.125, 0.25], true));
        anim.advance(0.5625);
        assert_eq!(anim.frame, 1);
        assert_eq!(
            anim.time_to_next_frame(),
            Some(Duration::from_micros(62_500))
        );
        anim.advance(0.375);
        assert_eq!(anim.frame, 0);
        assert_eq!(
            anim.time_to_next_frame(),
            Some(Duration::from_micros(437_500))
        );
    }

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

    #[test]
    fn time_to_next_frame_tracks_playback() {
        let mut animator = Animator::new(Clip::new(0, 2, 10.0, true));
        let first = animator.time_to_next_frame().unwrap();
        assert!(first >= Duration::from_millis(99));
        assert!(first <= Duration::from_millis(101));
        animator.advance(0.05);
        let remaining = animator.time_to_next_frame().unwrap();
        assert!(remaining <= Duration::from_millis(51));
        assert!(remaining >= Duration::from_millis(49));

        let finished = Animator::new(Clip::new(0, 1, 10.0, false));
        assert_eq!(finished.time_to_next_frame(), None);
    }
}
