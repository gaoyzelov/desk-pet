//! Local beat animation. No text, key identity, event queue or input history.
use std::time::{Duration, Instant};

use crate::{assets::Rect, clips};

#[derive(Default)]
pub struct Rhythm {
    beat: Option<Instant>,
    right: bool,
    tempo: f32,
    // Height of the other paw on contact, not a queue of taps.
    release: f32,
}

impl Rhythm {
    pub fn tap(&mut self, now: Instant) {
        let gap = self.beat.map(|last| now.saturating_duration_since(last));
        self.release = gap.map_or(0.0, |elapsed| self.lift_at(elapsed));
        // Blend between a full tap at 5 Hz and a shorter one at 12.5 Hz.
        self.tempo = gap.map_or(0.0, |dt| ((0.2 - dt.as_secs_f32()) / 0.12).clamp(0.0, 1.0));
        self.right = !self.right;
        self.beat = Some(now);
    }

    pub fn active(&self) -> bool {
        self.beat.is_some()
    }

    fn period(&self) -> Duration {
        Duration::from_millis(230 - (100.0 * self.tempo).round() as u64)
    }

    pub fn finish_if_due(&mut self, now: Instant) -> bool {
        if self
            .beat
            .is_some_and(|t| now.duration_since(t) >= self.period())
        {
            self.beat = None;
            self.tempo = 0.0;
            self.release = 0.0;
            return true;
        }
        false
    }

    pub fn motion(&self, row: u32, focused: bool) -> Option<Motion> {
        self.pose_at(Instant::now(), row, focused)
    }

    fn pose_at(&self, now: Instant, row: u32, focused: bool) -> Option<Motion> {
        let elapsed = now.saturating_duration_since(self.beat?);
        let lift = self.lift_at(elapsed);
        let strength = if focused { 0.7 } else { 1.0 };
        // Anchors are in the original 144px atlas cell. In focus mode
        // the curled pose keeps the paws visible under the chin.
        let sitting = row == clips::IDLE.row || row == clips::IDLE_RIGHT.row;
        let curled = row == clips::SLEEP_RIGHT.row || row == clips::SLEEP_LEFT.row;
        let mirrored = row == clips::IDLE_RIGHT.row || row == clips::SLEEP_LEFT.row;
        let mirror = |x| if mirrored { clips::CELL as f32 - x } else { x };
        let paws = sitting || (curled && focused);
        let (center, y, rx, ry, amplitude) = if sitting {
            (mirror(59.0), 130.0, 13.0, 23.0, 8.5)
        } else if curled && focused {
            (mirror(55.0), 126.0, 13.0, 16.0, 5.5)
        } else if curled {
            // The outside ear has space to flick without disturbing the eyes.
            (mirror(28.0), 76.0, 17.0, 21.0, 5.0)
        } else {
            // Keep the feet planted while the shoulders bounce.
            (72.0, 73.0, 110.0, 75.0, 3.5)
        };
        let side = if self.right { 9.0 } else { -9.0 };
        let x = if paws { center + side } else { center };
        let other = if paws {
            let remaining = (1.0 - elapsed.as_secs_f32() / 0.070).max(0.0);
            self.release * remaining * remaining * amplitude * strength
        } else {
            0.0
        };
        Some(Motion {
            other_x: center - side,
            other,
            x,
            y,
            rx,
            ry,
            lift: amplitude * strength * lift,
        })
    }

    fn lift_at(&self, elapsed: Duration) -> f32 {
        if elapsed >= self.period() {
            return 0.0;
        }
        let phase = elapsed.as_secs_f32() / self.period().as_secs_f32();
        // Start with a visible lift, touch down, then let the wrist rebound.
        let lift = if phase < 0.25 {
            0.52 + 0.48 * (phase * std::f32::consts::TAU).sin()
        } else if phase < 0.68 {
            let t = (phase - 0.25) / 0.43;
            1.0 - t * t * (3.0 - 2.0 * t)
        } else {
            0.14 * ((phase - 0.68) * std::f32::consts::PI / 0.32)
                .sin()
                .max(0.0)
        };
        lift * (1.0 - 0.35 * self.tempo)
    }
}

#[derive(Debug)]
pub struct Motion {
    x: f32,
    y: f32,
    rx: f32,
    ry: f32,
    lift: f32,
    other_x: f32,
    other: f32,
}

impl Motion {
    /// Bend only the moving part. Interpolate premultiplied BGRA to keep the
    /// outline smooth at fractional DPI, leaving cached atlas frames untouched.
    pub fn apply(&self, source: &[u8], (width, height): (u32, u32), crop: Rect) -> Vec<u8> {
        let mut pixels = source.to_vec();
        let scale = height as f32 / crop.height as f32;
        let scale_x = width as f32 / crop.width as f32;
        let stride = width as usize * 4;
        let (min_x, max_x) = if self.other > 0.0 {
            (self.x.min(self.other_x), self.x.max(self.other_x))
        } else {
            (self.x, self.x)
        };
        let left = ((min_x - self.rx - crop.x as f32) * scale_x) as u32;
        let right = (((max_x + self.rx - crop.x as f32) * scale_x).ceil() as u32).min(width);
        let top = ((self.y - self.ry - crop.y as f32) * scale) as u32;
        let bottom = (((self.y + self.ry - crop.y as f32) * scale).ceil() as u32).min(height);
        for y in top..bottom {
            let dy = (((y as f32 + 0.5) / scale + crop.y as f32 - self.y) / self.ry).powi(2);
            for x in left..right {
                let offset = |anchor: f32, lift: f32| {
                    let dx =
                        (((x as f32 + 0.5) / scale_x + crop.x as f32 - anchor) / self.rx).powi(2);
                    let weight = (1.0 - dx - dy).max(0.0);
                    lift * weight * weight * (3.0 - 2.0 * weight)
                };
                let mut travel = offset(self.x, self.lift);
                if self.other > 0.0 {
                    travel += offset(self.other_x, self.other);
                }
                if travel == 0.0 {
                    continue;
                }
                let sample = y as f32 + travel * scale;
                let dst = y as usize * stride + x as usize * 4;
                let src = sample as usize * stride + x as usize * 4;
                let fraction = (sample.fract() * 256.0) as u32;
                for c in 0..4 {
                    let a = source.get(src + c).copied().unwrap_or(0) as u32;
                    let b = source.get(src + stride + c).copied().unwrap_or(0) as u32;
                    pixels[dst + c] = ((a * (256 - fraction) + b * fraction + 128) >> 8) as u8;
                }
            }
        }
        pixels
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn switching_paws_eases_the_previous_wrist_down() {
        let mut rhythm = Rhythm::default();
        let first = Instant::now();
        let second = first + Duration::from_millis(60);
        rhythm.tap(first);
        let raised = rhythm.pose_at(second, clips::IDLE.row, false).unwrap();
        rhythm.tap(second);
        let next = rhythm.pose_at(second, clips::IDLE.row, false).unwrap();
        assert_eq!(next.other_x, raised.x);
        assert_eq!(next.other, raised.lift);
        assert!(next.lift > 0.0);
        let settled = rhythm
            .pose_at(second + Duration::from_millis(80), clips::IDLE.row, false)
            .unwrap();
        assert_eq!(settled.other, 0.0);
    }

    #[test]
    fn single_tap_starts_immediately_and_requests_one_restore() {
        let t = Instant::now();
        let mut rhythm = Rhythm::default();
        assert!(!rhythm.active());
        rhythm.tap(t);
        let pose = rhythm.pose_at(t, clips::IDLE.row, false).unwrap();
        assert!(pose.lift > 3.0);
        assert!(!rhythm.finish_if_due(t + Duration::from_millis(200)));
        assert!(rhythm.finish_if_due(t + Duration::from_millis(230)));
        assert!(!rhythm.finish_if_due(t + Duration::from_millis(260)));
        assert!(rhythm.motion(clips::IDLE.row, false).is_none());
        let later = t + Duration::from_secs(3);
        rhythm.tap(later);
        let next = rhythm.pose_at(later, clips::IDLE.row, false).unwrap();
        assert_eq!(next.x, pose.other_x);
        assert_eq!(next.lift, pose.lift);
    }

    #[test]
    fn fast_taps_switch_sides_and_end_without_a_queue() {
        let mut rhythm = Rhythm::default();
        let t = Instant::now();
        rhythm.tap(t);
        let first = rhythm.pose_at(t, clips::IDLE.row, false).unwrap();
        let mut now = t;
        for _ in 0..99 {
            now += Duration::from_millis(40);
            rhythm.tap(now);
        }
        let last = rhythm.pose_at(now, clips::IDLE.row, false).unwrap();
        assert!(last.x < first.x);
        assert!(last.lift > 0.0 && last.lift < first.lift);
        assert!(rhythm.finish_if_due(now + Duration::from_millis(130)));
        assert!(!rhythm.active());
    }

    #[test]
    fn focus_is_gentler_and_sleep_targets_the_ear() {
        let mut beat = Rhythm::default();
        let now = Instant::now();
        beat.tap(now);
        let ear = beat.pose_at(now, clips::SLEEP_RIGHT.row, false).unwrap();
        let paw = beat.pose_at(now, clips::SLEEP_RIGHT.row, true).unwrap();
        let other = beat.pose_at(now, clips::SLEEP_LEFT.row, false).unwrap();
        assert!(paw.y > 110.0 && paw.lift > 0.0 && paw.lift < ear.lift);
        assert_eq!(ear.x + other.x, clips::CELL as f32);
        assert!(ear.y < 90.0);
    }

    #[test]
    fn real_paws_and_ears_move_at_all_display_scales_without_touching_the_cache() {
        let sheet = crate::assets::load_pet().unwrap();
        let mut renderer = crate::render::CpuRenderer::new(144, 144, sheet).unwrap();
        let mut rhythm = Rhythm::default();
        let now = Instant::now();
        rhythm.tap(now);
        for size in [96, 144, 252] {
            let crop = renderer.crop();
            let width = (size as f32 * crop.width as f32 / crop.height as f32).round() as u32;
            renderer.resize(width, size);
            for clip in [
                clips::IDLE,
                clips::IDLE_RIGHT,
                clips::SLEEP_RIGHT,
                clips::SLEEP_LEFT,
            ] {
                for frame in 0..clip.frames {
                    let base = renderer.render_frame(frame, clip.row).unwrap();
                    let source = base.to_vec();
                    let motion = rhythm.pose_at(now, clip.row, false).unwrap();
                    let rendered = motion.apply(&base, (width, size), crop);
                    assert_eq!(source.as_slice(), &*base);
                    assert!(rendered != source, "row {} frame {}", clip.row, frame);
                    assert!(
                        rendered
                            .as_chunks::<4>()
                            .0
                            .iter()
                            .all(|p| p[0] <= p[3] && p[1] <= p[3] && p[2] <= p[3])
                    );
                }
            }
        }
    }
}
