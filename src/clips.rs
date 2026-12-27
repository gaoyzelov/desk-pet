//! Row order matches tools/prepare_assets.ps1. Directional rows are mirrored at build time.
use crate::anim::Clip;

pub const COLUMNS: u32 = 8;
pub const CELL: u32 = 144;

// Slow breathing with a quick smile at the end of each cycle.
pub const IDLE: Clip = Clip::timed(0, &[0.65, 0.48, 0.62, 0.55, 0.82, 0.12], true);
pub const WALK_RIGHT: Clip = Clip::new(1, COLUMNS, 8.0, true);
pub const WALK_LEFT: Clip = Clip::new(2, COLUMNS, 8.0, true);
pub const SLEEP_RIGHT: Clip = Clip::new(3, 6, 2.0, true);
pub const SLEEP_LEFT: Clip = Clip::new(4, 6, 2.0, true);
pub const JUMP_RIGHT: Clip = Clip::new(5, 6, 10.0, true);
pub const JUMP_LEFT: Clip = Clip::new(6, 6, 10.0, true);
pub const DRAG: Clip = Clip::new(7, 6, 6.0, true);
pub const LAND: Clip = Clip::timed(8, &[0.05, 0.055, 0.04, 0.045, 0.05, 0.06], false);
pub const HUFF: Clip = Clip::new(9, 6, 10.0, false);
pub const YAWN: Clip = Clip::new(10, 6, 6.0, false);
pub const CHIRP: Clip = Clip::new(11, 6, 9.0, false);
pub const PAT: Clip = Clip::new(12, 6, 12.0, false);
pub const DEAD: Clip = Clip::new(13, 6, 8.0, false);

// A pat leans left, raises the chin, then holds the smile until release.
pub const NUZZLE: Clip = Clip::timed(
    14,
    &[0.04, 0.055, 0.09, 0.135, 0.11, 0.18, 0.11, 0.12],
    false,
);

// Contact, weight transfer, passing and lift for each lead paw. The runtime
// advances the gait by distance, and plays the pivot on its own clock.
pub const TURN_LEFT: Clip = Clip::timed(15, &[0.050, 0.070, 0.065, 0.055], false);
pub const TURN_RIGHT: Clip = Clip::timed(16, &[0.050, 0.070, 0.065, 0.055], false);
pub const IDLE_RIGHT: Clip = Clip::timed(17, &[0.65, 0.48, 0.62, 0.55, 0.82, 0.12], true);

pub const SETTLE_RIGHT: Clip = Clip::timed(18, &[0.06, 0.07, 0.065, 0.09], false);
pub const SETTLE_LEFT: Clip = Clip::timed(19, &[0.06, 0.07, 0.065, 0.09], false);

// A brief flinch, a guarding paw, then a red panda's full two-paw bluff.
pub const STARTLE: Clip = Clip::timed(
    20,
    &[0.055, 0.055, 0.055, 0.08, 0.10, 0.09, 0.095, 0.07],
    false,
);
pub const GUARD: Clip = Clip::timed(21, &[0.05, 0.07, 0.08, 0.12, 0.13, 0.08], false);
pub const PROTEST: Clip = Clip::timed(
    22,
    &[0.055, 0.075, 0.08, 0.12, 0.09, 0.13, 0.10, 0.09],
    false,
);
pub const RELAX: Clip = Clip::timed(23, &[0.055, 0.07, 0.08, 0.10], false);

// The red panda turns its cheek toward the hand without swapping the
// direction of the scarf and tail halfway through an interaction.
pub const NUZZLE_RIGHT: Clip = NUZZLE.mirrored(24);
pub const STARTLE_RIGHT: Clip = STARTLE.mirrored(25);
pub const GUARD_RIGHT: Clip = GUARD.mirrored(26);
pub const PROTEST_RIGHT: Clip = PROTEST.mirrored(27);
pub const RELAX_RIGHT: Clip = RELAX.mirrored(28);

pub const ALL: [Clip; 29] = [
    IDLE,
    WALK_RIGHT,
    WALK_LEFT,
    SLEEP_RIGHT,
    SLEEP_LEFT,
    JUMP_RIGHT,
    JUMP_LEFT,
    DRAG,
    LAND,
    HUFF,
    YAWN,
    CHIRP,
    PAT,
    DEAD,
    NUZZLE,
    TURN_LEFT,
    TURN_RIGHT,
    IDLE_RIGHT,
    SETTLE_RIGHT,
    SETTLE_LEFT,
    STARTLE,
    GUARD,
    PROTEST,
    RELAX,
    NUZZLE_RIGHT,
    STARTLE_RIGHT,
    GUARD_RIGHT,
    PROTEST_RIGHT,
    RELAX_RIGHT,
];

pub fn face_right(clip: Clip) -> Clip {
    match clip.row {
        r if r == STARTLE.row => STARTLE_RIGHT,
        r if r == GUARD.row => GUARD_RIGHT,
        r if r == PROTEST.row => PROTEST_RIGHT,
        _ => clip,
    }
}

/// Centers and radii in normalized atlas crop coordinates, before DPI scaling.
/// The tail occupies the upper-right corner of several poses.
pub fn is_head(row: u32, frame: u32, x: f32, y: f32) -> bool {
    if (NUZZLE_RIGHT.row..=RELAX_RIGHT.row).contains(&row) {
        let original = if row == NUZZLE_RIGHT.row {
            NUZZLE.row
        } else {
            row - (STARTLE_RIGHT.row - STARTLE.row)
        };
        return is_head(original, frame, 1.0 - x, y);
    }
    let (cx, cy, rx, ry) = match row {
        r if r == STARTLE.row && (3..=4).contains(&frame) => (0.43, 0.48, 0.32, 0.29),
        r if r == NUZZLE.row => (0.38, 0.46, 0.32, 0.30),
        r if r == IDLE_RIGHT.row || r == SETTLE_RIGHT.row => (0.62, 0.44, 0.32, 0.30),
        r if r == TURN_LEFT.row || r == TURN_RIGHT.row => {
            let phase = if row == TURN_LEFT.row {
                frame
            } else {
                3 - frame.min(3)
            };
            ([0.67, 0.57, 0.43, 0.33][phase as usize], 0.44, 0.28, 0.29)
        }
        r if r == WALK_RIGHT.row || r == JUMP_RIGHT.row => (0.72, 0.44, 0.24, 0.28),
        r if r == WALK_LEFT.row || r == JUMP_LEFT.row => (0.28, 0.44, 0.24, 0.28),
        r if r == DRAG.row || r == DEAD.row || r == LAND.row && frame < 3 => return false,
        r if r == SLEEP_RIGHT.row => (0.37, 0.64, 0.28, 0.22),
        r if r == SLEEP_LEFT.row => (0.63, 0.64, 0.28, 0.22),
        _ => (0.38, 0.44, 0.32, 0.30),
    };
    let dx = (x - cx) / rx;
    let dy = (y - cy) / ry;
    dx * dx + dy * dy <= 1.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_gestures_keep_the_head_area_aligned_in_both_directions() {
        for (left, right) in [
            (NUZZLE, NUZZLE_RIGHT),
            (STARTLE, STARTLE_RIGHT),
            (GUARD, GUARD_RIGHT),
            (PROTEST, PROTEST_RIGHT),
            (RELAX, RELAX_RIGHT),
        ] {
            for frame in 0..left.frames {
                assert!(is_head(left.row, frame, 0.36, 0.45));
                assert!(is_head(right.row, frame, 0.64, 0.45));
                assert!(!is_head(right.row, frame, 0.10, 0.65));
            }
        }
    }

    #[test]
    fn petting_follows_the_face_and_excludes_the_tail_and_paws() {
        assert!(is_head(IDLE.row, 0, 0.36, 0.55));
        assert!(!is_head(IDLE.row, 0, 0.86, 0.45));
        assert!(!is_head(IDLE.row, 0, 0.35, 0.91));
        assert!(is_head(SLEEP_RIGHT.row, 0, 0.37, 0.64));
        assert!(!is_head(SLEEP_RIGHT.row, 0, 0.82, 0.68));
        assert!(is_head(SLEEP_LEFT.row, 0, 0.63, 0.64));
        for right in [WALK_RIGHT, JUMP_RIGHT] {
            assert!(is_head(right.row, 0, 0.72, 0.46));
            assert!(!is_head(right.row, 0, 0.22, 0.46));
        }
        for left in [WALK_LEFT, JUMP_LEFT] {
            assert!(is_head(left.row, 0, 0.28, 0.46));
            assert!(!is_head(left.row, 0, 0.78, 0.46));
        }
    }
}
