use std::time::Duration;

use crate::acts::{self, ActSpec};
use crate::anim::{Animator, Clip};
use crate::audio::Sound;
use crate::bubble::BubbleKind;
use crate::clips;
use crate::effect::SpriteEffect;
use crate::platform::windows::system::WorkArea;
use crate::surface::Surface;

const WALK_SPEED: f32 = 70.0;
const PLAY_SPEED: f32 = WALK_SPEED * 1.9;
const GRAVITY: f32 = 1600.0;
const MAX_FALL_SPEED: f32 = 2200.0;
const WAKE_DISTANCE: f32 = 150.0;
const SLEEP_AFTER_SECS: f32 = 300.0;
const NAP_AFTER_SECS: f32 = 180.0;
const WAKE_GRACE_SECS: f32 = 45.0;
/// Hold a press on the head for this long to count as a pat instead of a poke.
const PAT_HOLD_SECS: f32 = 0.7;
/// Start a pounce when the mouse is this close.
const POUNCE_DISTANCE: f32 = 90.0;
const POUNCE_SECS: f32 = 0.45;
/// Minimum gap between pounces so the pet does not vibrate in place.
const POUNCE_COOLDOWN: f32 = 1.2;
/// Do not spam the same play bubble while the mouse stays in pounce range.
const PLAY_BUBBLE_COOLDOWN: f32 = 4.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum WalkPurpose {
    Roam,
    Greet,
    Park,
}

#[derive(Debug)]
enum State {
    Idle {
        next: f32,
    },
    Walk {
        target_x: f32,
        purpose: WalkPurpose,
    },
    Sleep,
    Rest,
    Drag {
        grab_dx: f32,
        grab_dy: f32,
        last_cursor: (f32, f32),
        press_cursor: (f32, f32),
        press_at: f32,
        head: bool,
        patted: bool,
        moved: bool,
    },
    Fall,
    Land,
    React,
    Chase,
    Pounce {
        timer: f32,
    },
    Act {
        spec: ActSpec,
        timer: f32,
    },
    Leap {
        start: (f32, f32),
        target: (f32, f32),
        timer: f32,
        duration: f32,
    },
    Dead {
        timer: f32,
    },
}

pub struct Pet {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub anim: Animator,
    state: State,
    half_width: f32,
    facing_right: bool,
    walk_speed: f32,
    stride_scale: f32,
    clock: f32,
    next_act_at: f32,
    last_click_at: f32,
    click_streak: u32,
    drag_vx: f32,
    drag_vy: f32,
    last_work: WorkArea,
    last_surface: Surface,
    sleep_after_secs: f32,
    nap_after_secs: f32,
    last_engaged: f32,
    wake_grace_until: f32,
    bubble_request: Option<BubbleKind>,
    sound_request: Option<Sound>,
    last_play_bubble_at: f32,
    last_pounce_at: f32,
    last_walk_bubble_at: f32,
    last_idle_bubble_at: f32,
    last_drag_bubble_at: f32,
}

impl Pet {
    pub fn new(work: WorkArea, half_width: f32) -> Self {
        Self {
            x: work.center_x(),
            y: work.bottom as f32,
            vx: 0.0,
            vy: 0.0,
            anim: Animator::new(clips::IDLE),
            state: State::Idle { next: 2.5 },
            half_width,
            facing_right: false,
            walk_speed: 0.0,
            stride_scale: 1.0,
            clock: 0.0,
            next_act_at: if dev_fast() {
                5.0
            } else {
                90.0 + fastrand::f32() * 90.0
            },
            last_click_at: -10.0,
            click_streak: 0,
            drag_vx: 0.0,
            drag_vy: 0.0,
            last_work: work,
            last_surface: Surface::desktop(work, half_width),
            sleep_after_secs: env_secs("DESK_PET_SLEEP_SECS", SLEEP_AFTER_SECS),
            nap_after_secs: env_secs("DESK_PET_NAP_SECS", NAP_AFTER_SECS),
            last_engaged: 0.0,
            wake_grace_until: 0.0,
            bubble_request: None,
            sound_request: None,
            last_play_bubble_at: -100.0,
            last_pounce_at: -100.0,
            last_walk_bubble_at: -100.0,
            last_idle_bubble_at: -100.0,
            last_drag_bubble_at: -100.0,
        }
    }

    pub fn frame(&self) -> u32 {
        self.anim.frame
    }

    pub fn row(&self) -> u32 {
        self.anim.clip.row
    }

    pub fn is_dragging(&self) -> bool {
        matches!(&self.state, State::Drag { .. })
    }

    pub fn is_walking(&self) -> bool {
        matches!(&self.state, State::Walk { .. })
    }

    pub fn is_drag_moved(&self) -> bool {
        matches!(&self.state, State::Drag { moved: true, .. })
    }

    pub fn is_sleeping(&self) -> bool {
        matches!(&self.state, State::Sleep | State::Rest)
    }

    pub fn is_dead(&self) -> bool {
        matches!(&self.state, State::Dead { .. })
    }

    pub fn is_airborne(&self) -> bool {
        matches!(&self.state, State::Fall | State::Land)
    }

    pub fn is_playing(&self) -> bool {
        matches!(&self.state, State::Chase | State::Pounce { .. })
    }

    // Keep the paws planted while typing, without changing an ongoing
    // interaction or waking a resting pet.
    pub fn follow_beat(&mut self) {
        if let State::Idle { next } = &mut self.state {
            *next = next.max(0.6);
            self.last_engaged = self.clock;
        }
    }

    pub fn is_idle(&self) -> bool {
        matches!(&self.state, State::Idle { .. })
    }

    pub fn is_greeting(&self) -> bool {
        matches!(
            self.state,
            State::Walk {
                purpose: WalkPurpose::Greet,
                ..
            }
        )
    }

    pub fn cancel_greeting(&mut self) {
        if self.is_greeting() {
            self.enter_idle(1.5, 3.0);
        }
    }

    /// Approach from the nearer side, leaving enough room for the cursor.
    pub fn greet_cursor(&mut self, cursor_x: f32, gap: f32) {
        let (min, max) = self.last_surface.bounds();
        let left = cursor_x - gap;
        let right = cursor_x + gap;
        let target_x = if left >= min && (self.x <= cursor_x || right > max) {
            left
        } else if right <= max {
            right
        } else {
            return;
        };
        self.start_walk(target_x, WalkPurpose::Greet);
    }

    fn start_walk(&mut self, target_x: f32, purpose: WalkPurpose) {
        self.walk_speed = 0.0;
        self.state = State::Walk { target_x, purpose };
    }

    /// A focus transition can interrupt autonomous behavior. A drag or jump
    /// retains control until the pet is back on a stable surface.
    pub fn set_focused(&mut self, focused: bool, surface: Surface) {
        if !focused {
            if matches!(
                self.state,
                State::Rest
                    | State::Walk {
                        purpose: WalkPurpose::Park,
                        ..
                    }
            ) {
                self.enter_idle(2.0, 4.0);
            }
            return;
        }
        if !matches!(
            self.state,
            State::Idle { .. }
                | State::Sleep
                | State::Walk { .. }
                | State::Act { .. }
                | State::Chase
                | State::Rest
        ) {
            return;
        }
        let (min, max) = surface.bounds();
        let target_x = if self.x - min <= max - self.x {
            min
        } else {
            max
        };
        if (self.x - target_x).abs() < 2.0 {
            if !matches!(self.state, State::Rest) {
                self.rest_at_edge(target_x);
            }
        } else if !matches!(self.state, State::Walk { target_x: target, purpose: WalkPurpose::Park } if target == target_x)
        {
            self.start_walk(target_x, WalkPurpose::Park);
        }
    }

    fn rest_at_edge(&mut self, x: f32) {
        self.x = x;
        self.facing_right = x <= self.last_work.center_x();
        self.anim.set(if self.facing_right {
            clips::SLEEP_RIGHT
        } else {
            clips::SLEEP_LEFT
        });
        self.state = State::Rest;
    }

    fn is_striding(&self) -> bool {
        self.row() == clips::WALK_RIGHT.row || self.row() == clips::WALK_LEFT.row
    }

    fn settle(&mut self) {
        let idle = if self.facing_right {
            clips::IDLE_RIGHT
        } else {
            clips::IDLE
        };
        if self.is_striding() {
            self.anim.set(if self.facing_right {
                clips::SETTLE_RIGHT
            } else {
                clips::SETTLE_LEFT
            });
        } else if self.anim.finished()
            || self.row() != clips::SETTLE_RIGHT.row && self.row() != clips::SETTLE_LEFT.row
        {
            self.anim.set(idle);
        }
    }

    /// Pivot on planted feet. Finish a committed turn before responding to
    /// another reversal, so a trembling pointer cannot restart it every tick.
    fn pivoting(&mut self, right: bool, from_rest: bool) -> bool {
        let row = self.row();
        if row == clips::TURN_RIGHT.row || row == clips::TURN_LEFT.row {
            if !self.anim.finished() {
                return true;
            }
            self.facing_right = row == clips::TURN_RIGHT.row;
        }
        if from_rest && (row == clips::IDLE.row || row == clips::IDLE_RIGHT.row) {
            self.anim.set(if right {
                clips::TURN_RIGHT
            } else {
                clips::TURN_LEFT
            });
            // Start at the front-facing pose, omitting the opposite profile.
            self.anim.frame = 2;
            return true;
        }
        if right != self.facing_right {
            self.walk_speed = 0.0;
            self.anim.set(if right {
                clips::TURN_RIGHT
            } else {
                clips::TURN_LEFT
            });
            return true;
        }
        false
    }

    fn step_toward(&mut self, dx: f32, speed: f32, dt: f32) -> bool {
        if dx.abs() <= 1.0 {
            return true;
        }
        let right = dx > 0.0;
        if self.pivoting(right, true) {
            return false;
        }
        let row = self.row();
        let clip = if right {
            clips::WALK_RIGHT
        } else {
            clips::WALK_LEFT
        };
        if row != clip.row {
            self.anim.set(clip);
        }
        let speed = speed * self.stride_scale;
        let acceleration = speed * 6.0;
        let brake_limit = (2.0 * acceleration * dx.abs()).sqrt();
        self.walk_speed = (self.walk_speed + acceleration * dt)
            .min(speed)
            .min(brake_limit);
        let distance = (self.walk_speed * dt).min(dx.abs());
        self.x += dx.signum() * distance;
        // A stride is the same length whether wandering or chasing the cursor.
        self.anim
            .advance(distance / (WALK_SPEED * self.stride_scale));
        distance >= dx.abs()
    }

    pub fn is_leaping(&self) -> bool {
        matches!(&self.state, State::Leap { .. })
    }

    pub fn begin_leap(&mut self, surface: Surface, target_x: f32) {
        let (min_x, max_x) = surface.bounds();
        let target_x = target_x.clamp(min_x, max_x);
        self.facing_right = target_x >= self.x;
        self.anim.set(if self.facing_right {
            clips::JUMP_RIGHT
        } else {
            clips::JUMP_LEFT
        });
        self.sound_request = Some(Sound::Fling);
        self.state = State::Leap {
            start: (self.x, self.y),
            target: (target_x, surface.ground_y),
            timer: 0.0,
            duration: 0.45,
        };
    }

    /// Leave a window surface and fall back to the desktop.
    pub fn detach_to_desktop(&mut self, work: WorkArea) {
        if matches!(self.state, State::Drag { .. } | State::Fall) {
            return;
        }
        self.last_work = work;
        self.last_surface = Surface::desktop(work, self.half_width);
        self.vx = 0.0;
        self.vy = 0.0;
        self.anim.set(if self.facing_right {
            clips::JUMP_RIGHT
        } else {
            clips::JUMP_LEFT
        });
        self.state = State::Fall;
    }

    pub fn is_acting(&self) -> bool {
        matches!(&self.state, State::Act { .. })
    }

    pub fn is_flattened(&self) -> bool {
        matches!(&self.state, State::Act { spec, .. } if spec.flattened)
    }

    pub fn effect(&self) -> SpriteEffect {
        match &self.state {
            State::Act { spec, .. } => spec.effect,
            _ => SpriteEffect::default(),
        }
    }

    /// How long the event loop may sleep before this pet needs another update.
    /// Idle animations run at 1-8 fps, so waking at 20 Hz only burns CPU.
    pub fn next_wake(&self) -> Duration {
        const MIN_WAKE: Duration = Duration::from_millis(16);
        const MAX_IDLE_WAKE: Duration = Duration::from_millis(250);
        match &self.state {
            State::Idle { next } => {
                let state_wait = Duration::from_secs_f32(next.max(0.0));
                self.anim
                    .time_to_next_frame()
                    .unwrap_or(MAX_IDLE_WAKE)
                    .min(state_wait)
                    .min(MAX_IDLE_WAKE)
                    .max(MIN_WAKE)
            }
            State::Sleep => Duration::from_millis(100),
            State::Rest => self
                .anim
                .time_to_next_frame()
                .unwrap_or(MAX_IDLE_WAKE)
                .clamp(MIN_WAKE, MAX_IDLE_WAKE),
            State::Land | State::React => self
                .anim
                .time_to_next_frame()
                .unwrap_or(Duration::from_millis(100))
                .min(Duration::from_millis(100))
                .max(MIN_WAKE),
            State::Dead { timer } => Duration::from_secs_f32(timer.max(0.0))
                .min(Duration::from_millis(100))
                .max(MIN_WAKE),
            State::Act { timer, .. } => self
                .anim
                .time_to_next_frame()
                .unwrap_or(MAX_IDLE_WAKE)
                .min(Duration::from_secs_f32(timer.max(0.0)))
                .min(MAX_IDLE_WAKE)
                .max(MIN_WAKE),
            _ => MIN_WAKE,
        }
    }

    /// Keep the distance covered by one paw cycle proportional to the artwork.
    pub fn set_sprite_height(&mut self, height: u32) {
        self.stride_scale = (height as f32 / clips::CELL as f32).clamp(0.5, 3.0);
    }

    pub fn set_half_width(&mut self, half_width: f32) {
        self.half_width = half_width;
    }

    pub fn recall(&mut self, work: WorkArea) {
        self.last_work = work;
        self.last_surface = Surface::desktop(work, self.half_width);
        self.x = work.center_x();
        self.y = self.last_surface.ground_y;
        self.vx = 0.0;
        self.vy = 0.0;
        self.drag_vx = 0.0;
        self.drag_vy = 0.0;
        self.last_engaged = self.clock;
        self.wake_grace_until = self.clock + WAKE_GRACE_SECS;
        self.bubble_request = None;
        self.sound_request = None;
        self.enter_idle(1.5, 3.0);
    }

    pub fn take_bubble_request(&mut self) -> Option<BubbleKind> {
        self.bubble_request.take()
    }

    pub fn take_sound_request(&mut self) -> Option<Sound> {
        self.sound_request.take()
    }

    #[allow(clippy::too_many_arguments)]
    pub fn update(
        &mut self,
        dt: f32,
        work: WorkArea,
        surface: Surface,
        cursor: Option<(f32, f32)>,
        system_idle_secs: f32,
        playing: bool,
    ) {
        self.clock += dt;
        self.last_work = work;
        self.last_surface = surface;
        if !self.is_striding() {
            self.anim.advance(dt);
        }

        if let Some((cx, cy)) = cursor
            && distance((self.x, self.y - 40.0), (cx, cy)) < WAKE_DISTANCE
        {
            self.last_engaged = self.clock;
        }

        let state = std::mem::replace(&mut self.state, State::Idle { next: 0.0 });
        let next_state = match state {
            State::Idle { next } => {
                if self.anim.finished() {
                    self.settle();
                }
                if playing {
                    self.enter_chase();
                    return;
                }
                if system_idle_secs >= self.sleep_after_secs && self.clock >= self.wake_grace_until
                {
                    self.y = self.last_surface.ground_y;
                    self.enter_sleep();
                    return;
                }
                if self.clock - self.last_engaged >= self.nap_after_secs
                    && self.clock >= self.wake_grace_until
                {
                    self.y = self.last_surface.ground_y;
                    self.enter_sleep();
                    return;
                }
                if next <= dt {
                    if self.try_start_antics() {
                        return;
                    }
                    self.choose_idle_behavior(work, cursor);
                    return;
                }
                State::Idle { next: next - dt }
            }
            State::Walk { target_x, purpose } => {
                if playing {
                    self.enter_chase();
                    return;
                }
                if purpose == WalkPurpose::Greet && system_idle_secs < 1.0 {
                    self.enter_idle(1.5, 3.0);
                    return;
                }
                if purpose != WalkPurpose::Park
                    && system_idle_secs >= self.sleep_after_secs
                    && self.clock >= self.wake_grace_until
                {
                    self.y = self.last_surface.ground_y;
                    self.enter_sleep();
                    return;
                }

                let (min_x, max_x) = surface.bounds();
                let target_x = target_x.clamp(min_x, max_x);
                let dx = target_x - self.x;
                let speed = if purpose == WalkPurpose::Park {
                    WALK_SPEED * 1.6
                } else {
                    WALK_SPEED
                };
                if self.step_toward(dx, speed, dt) {
                    self.x = target_x;
                    match purpose {
                        WalkPurpose::Park => self.rest_at_edge(target_x),
                        WalkPurpose::Greet => {
                            self.bubble_request = Some(BubbleKind::Prank);
                            self.enter_react(clips::PAT, Sound::Pat);
                        }
                        WalkPurpose::Roam => self.enter_idle(1.5, 4.0),
                    }
                    return;
                }
                State::Walk { target_x, purpose }
            }
            State::Rest => State::Rest,
            State::Sleep => {
                if playing {
                    self.wake_grace_until = self.clock + WAKE_GRACE_SECS;
                    self.enter_chase();
                    return;
                }
                if system_idle_secs < self.sleep_after_secs
                    && let Some((cx, cy)) = cursor
                    && distance((self.x, self.y - 40.0), (cx, cy)) < WAKE_DISTANCE
                {
                    self.last_engaged = self.clock;
                    self.wake_grace_until = self.clock + WAKE_GRACE_SECS;
                    self.enter_react(clips::YAWN, Sound::Yawn);
                    return;
                }
                self.y = self.last_surface.ground_y;
                State::Sleep
            }
            State::Drag {
                grab_dx,
                grab_dy,
                last_cursor,
                press_cursor,
                press_at,
                head,
                mut patted,
                mut moved,
            } => {
                let was_moved = moved;
                let mut next_cursor = last_cursor;
                // A still press should leave both the pose and the feet in place.
                if let Some((cx, cy)) = cursor
                    && (moved || distance(press_cursor, (cx, cy)) > 4.0)
                {
                    moved = true;
                    let (min_x, max_x) = x_bounds(work, self.half_width);
                    self.x = (cx + grab_dx).clamp(min_x, max_x);
                    let min_y = (work.top as f32 + 16.0).min(work.bottom as f32);
                    self.y = (cy + grab_dy).clamp(min_y, work.bottom as f32);

                    let vx = (cx - last_cursor.0) / dt.max(0.001);
                    let vy = (cy - last_cursor.1) / dt.max(0.001);
                    // Smooth over elapsed time rather than a fixed number of frames.
                    let blend = 1.0 - (-dt / 0.045).exp();
                    self.drag_vx += (vx - self.drag_vx) * blend;
                    self.drag_vy += (vy - self.drag_vy) * blend;
                    next_cursor = (cx, cy);
                }

                if !was_moved && moved {
                    self.anim.set(clips::DRAG);
                    self.click_streak = 0;
                    self.sound_request = Some(Sound::Grab);
                    if self.clock - self.last_drag_bubble_at >= 5.0 {
                        self.bubble_request = Some(BubbleKind::Drag);
                        self.last_drag_bubble_at = self.clock;
                    }
                }

                let grounded = (self.y - surface.ground_y).abs() < 1.5;
                if head && grounded && !moved {
                    if !patted && self.clock - press_at >= PAT_HOLD_SECS {
                        patted = true;
                        self.accept_pat();
                    } else if patted && self.anim.finished() {
                        // Let the cheek rock gently under a resting hand. Skip the
                        // initial open eyes and keep the single pat's sound and text.
                        self.anim.set(self.pat_clip());
                        self.anim.frame = 2;
                    }
                }

                State::Drag {
                    grab_dx,
                    grab_dy,
                    last_cursor: next_cursor,
                    press_cursor,
                    press_at,
                    head,
                    patted,
                    moved,
                }
            }
            State::Fall => {
                self.vy = (self.vy + GRAVITY * dt).min(MAX_FALL_SPEED);
                self.x += self.vx * dt;
                self.y += self.vy * dt;

                let (min_x, max_x) = surface.bounds();
                if self.x < min_x {
                    self.x = min_x;
                    self.vx = -self.vx * 0.4;
                } else if self.x > max_x {
                    self.x = max_x;
                    self.vx = -self.vx * 0.4;
                }

                if self.y >= surface.ground_y {
                    self.y = surface.ground_y;
                    self.vx = 0.0;
                    self.vy = 0.0;
                    self.anim.set(clips::LAND);
                    self.sound_request = Some(Sound::Land);
                    State::Land
                } else {
                    State::Fall
                }
            }
            State::Land => {
                if self.anim.finished() {
                    self.enter_idle(1.5, 4.0);
                    return;
                }
                State::Land
            }
            State::React => {
                self.y = self.last_surface.ground_y;
                if playing {
                    self.enter_chase();
                    return;
                }
                if self.anim.finished() {
                    if self.row() == clips::NUZZLE.row || self.row() == clips::NUZZLE_RIGHT.row {
                        self.anim.set(if self.facing_right {
                            clips::RELAX_RIGHT
                        } else {
                            clips::RELAX
                        });
                        self.state = State::React;
                        return;
                    }
                    self.enter_idle(1.5, 4.0);
                    return;
                }
                State::React
            }
            State::Chase => {
                if !playing {
                    self.enter_idle(1.0, 2.5);
                    return;
                }
                let Some((cursor_x, _)) = cursor else {
                    self.enter_idle(1.0, 2.5);
                    return;
                };
                let (min_x, max_x) = surface.bounds();
                let target_x = cursor_x.clamp(min_x, max_x);
                let dx = target_x - self.x;

                // Let the pet plant its feet before a close-range pounce, too.
                if dx.abs() > 12.0 && dx.abs() <= POUNCE_DISTANCE && self.pivoting(dx > 0.0, false)
                {
                    self.state = State::Chase;
                    return;
                }

                if dx.abs() <= POUNCE_DISTANCE
                    && self.clock - self.last_play_bubble_at >= PLAY_BUBBLE_COOLDOWN
                {
                    self.last_play_bubble_at = self.clock;
                    self.bubble_request = Some(BubbleKind::Play);
                    self.sound_request = Some(Sound::Chirp);
                }

                if dx.abs() <= POUNCE_DISTANCE
                    && self.clock - self.last_pounce_at >= POUNCE_COOLDOWN
                {
                    self.last_pounce_at = self.clock;
                    if dx.abs() > 12.0 {
                        self.facing_right = dx > 0.0;
                    }
                    self.anim.set(if self.facing_right {
                        clips::JUMP_RIGHT
                    } else {
                        clips::JUMP_LEFT
                    });
                    self.y = self.last_surface.ground_y;
                    self.state = State::Pounce { timer: POUNCE_SECS };
                    return;
                }

                if dx.abs() <= POUNCE_DISTANCE {
                    self.walk_speed = 0.0;
                    if self.row() != clips::IDLE.row && self.row() != clips::IDLE_RIGHT.row {
                        self.settle();
                    }
                    self.y = self.last_surface.ground_y;
                    State::Chase
                } else {
                    self.step_toward(dx, PLAY_SPEED, dt);
                    self.y = self.last_surface.ground_y;
                    State::Chase
                }
            }
            State::Pounce { timer } => {
                self.y = self.last_surface.ground_y;
                if timer - dt <= 0.0 {
                    if playing {
                        self.enter_chase();
                    } else {
                        self.enter_idle(1.0, 2.5);
                    }
                    return;
                }
                State::Pounce { timer: timer - dt }
            }
            State::Act { spec, mut timer } => {
                if playing {
                    self.enter_chase();
                    return;
                }
                if system_idle_secs >= self.sleep_after_secs && self.clock >= self.wake_grace_until
                {
                    self.enter_sleep();
                    return;
                }
                self.y = self.last_surface.ground_y;
                timer -= dt;
                if timer <= 0.0 {
                    self.enter_idle(1.2, 2.8);
                    return;
                }
                State::Act { spec, timer }
            }
            State::Leap {
                start,
                target,
                mut timer,
                duration,
            } => {
                timer += dt;
                let progress = (timer / duration).clamp(0.0, 1.0);
                self.x = start.0 + (target.0 - start.0) * progress;
                self.y = start.1 + (target.1 - start.1) * progress;
                if progress >= 1.0 {
                    self.y = surface.ground_y;
                    self.enter_idle(1.5, 3.0);
                    return;
                }
                State::Leap {
                    start,
                    target,
                    timer,
                    duration,
                }
            }
            State::Dead { timer } => {
                self.y = self.last_surface.ground_y;
                if timer - dt <= 0.0 {
                    self.enter_idle(2.0, 4.0);
                    return;
                }
                State::Dead { timer: timer - dt }
            }
        };

        if !matches!(
            &next_state,
            State::Drag { .. } | State::Fall | State::Leap { .. }
        ) {
            self.y = self.last_surface.ground_y;
        }
        self.state = next_state;
    }

    pub fn on_pointer_down(&mut self, cursor: (f32, f32), head: bool) -> bool {
        self.last_engaged = self.clock;
        self.wake_grace_until = self.clock + WAKE_GRACE_SECS;

        if matches!(&self.state, State::Sleep) {
            self.enter_react(clips::YAWN, Sound::Yawn);
            return false;
        }
        if matches!(&self.state, State::Drag { .. }) {
            return false;
        }

        if !self.is_airborne() && !self.is_leaping() {
            self.vx = 0.0;
            self.vy = 0.0;
        }
        self.state = State::Drag {
            grab_dx: self.x - cursor.0,
            grab_dy: self.y - cursor.1,
            last_cursor: cursor,
            press_cursor: cursor,
            press_at: self.clock,
            head,
            patted: false,
            moved: false,
        };
        self.drag_vx = 0.0;
        self.drag_vy = 0.0;
        true
    }

    pub fn on_pointer_up(&mut self) {
        let State::Drag {
            moved,
            head,
            press_at,
            patted,
            ..
        } = self.state
        else {
            return;
        };
        self.last_engaged = self.clock;
        self.wake_grace_until = self.clock + WAKE_GRACE_SECS;

        if !moved {
            // Catching a jump briefly must not teleport the pet to the floor.
            if self.y < self.last_surface.ground_y - 1.5 {
                self.state = State::Fall;
                return;
            }
            if patted || (head && self.clock - press_at >= PAT_HOLD_SECS) {
                // A release exactly at the threshold can arrive before the drag tick.
                if !patted {
                    self.accept_pat();
                }
                self.state = State::React;
                return;
            }

            self.click_streak = if self.clock - self.last_click_at < 1.2 {
                self.click_streak + 1
            } else {
                1
            };
            self.last_click_at = self.clock;

            // Direct feedback must not depend on the random idle reaction pool.
            let (pose, sound, kind) = match self.click_streak {
                1 => (clips::STARTLE, Sound::Poke, BubbleKind::Poke),
                2 => (clips::GUARD, Sound::Protest, BubbleKind::Guard),
                3 => (clips::PROTEST, Sound::Huff, BubbleKind::Angry),
                _ => {
                    self.click_streak = 0;
                    self.enter_dead();
                    return;
                }
            };
            let clip = if self.facing_right {
                clips::face_right(pose)
            } else {
                pose
            };
            self.bubble_request = Some(kind);
            self.enter_react(clip, sound);
        } else {
            const THROW_SPEED: f32 = 100.0;
            let speed = self.drag_vx.hypot(self.drag_vy);
            if speed < THROW_SPEED && (self.y - self.last_surface.ground_y).abs() < 2.0 {
                self.y = self.last_surface.ground_y;
                self.enter_idle(1.2, 3.0);
                return;
            }
            self.vx = self.drag_vx.clamp(-900.0, 900.0);
            self.vy = self.drag_vy.clamp(-800.0, 800.0);
            let clip = if self.vx >= 0.0 {
                clips::JUMP_RIGHT
            } else {
                clips::JUMP_LEFT
            };
            self.anim.set(clip);
            if speed >= THROW_SPEED {
                self.bubble_request = Some(BubbleKind::Fall);
                self.sound_request = Some(Sound::Fling);
            }
            self.state = State::Fall;
        }
    }

    fn choose_idle_behavior(&mut self, work: WorkArea, cursor: Option<(f32, f32)>) {
        let roll = fastrand::f32();
        if roll < 0.55 {
            self.enter_walk(work, cursor);
        } else if roll < 0.72 {
            let (clip, sound) = self.random_idle_react();
            self.enter_react(clip, sound);
            self.request_idle_bubble();
        } else if roll < 0.76 {
            self.enter_dead();
        } else {
            self.enter_idle(2.0, 5.0);
        }
    }

    fn request_idle_bubble(&mut self) {
        if self.clock - self.last_idle_bubble_at >= 20.0 {
            let roll = fastrand::f32();
            let kind = if roll < 0.4 {
                BubbleKind::Cheeky
            } else if roll < 0.7 {
                BubbleKind::Flirty
            } else {
                BubbleKind::Idle
            };
            self.bubble_request = Some(kind);
            self.last_idle_bubble_at = self.clock;
        }
    }

    fn random_idle_react(&self) -> (Clip, Sound) {
        let roll = fastrand::f32();
        if roll < 0.35 {
            (clips::CHIRP, Sound::Chirp)
        } else if roll < 0.65 {
            (clips::YAWN, Sound::Yawn)
        } else if roll < 0.85 {
            (clips::PAT, Sound::Pat)
        } else {
            (clips::HUFF, Sound::Huff)
        }
    }

    fn try_start_antics(&mut self) -> bool {
        if self.clock < self.next_act_at {
            return false;
        }
        let spec = acts::random_act(self.facing_right);
        self.bubble_request = Some(if spec.flattened {
            BubbleKind::Flatten
        } else {
            BubbleKind::Act
        });
        self.sound_request = Some(spec.sound);
        self.anim.set(spec.clip);
        self.state = State::Act {
            spec,
            timer: spec.duration,
        };
        self.next_act_at = self.clock
            + if dev_fast() {
                8.0 + fastrand::f32() * 7.0
            } else {
                120.0 + fastrand::f32() * 180.0
            };
        true
    }

    fn enter_idle(&mut self, min: f32, max: f32) {
        self.state = State::Idle {
            next: min + fastrand::f32() * (max - min),
        };
        self.settle();
    }

    fn enter_walk(&mut self, work: WorkArea, cursor: Option<(f32, f32)>) {
        let (min_x, max_x) = self.last_surface.bounds();
        let toward_cursor = 0.55;
        let target_x = if let Some((cursor_x, _)) = cursor
            && fastrand::f32() < toward_cursor
        {
            // Ordinary walks should not cover the user's next click.
            let clearance = self.half_width + 12.0;
            let offset = if cursor_x > self.x {
                -clearance
            } else {
                clearance
            };
            (cursor_x + offset).clamp(min_x, max_x)
        } else if max_x > min_x {
            min_x + fastrand::f32() * (max_x - min_x)
        } else {
            work.center_x()
        };

        if (target_x - self.x).abs() < 8.0 {
            self.enter_idle(1.5, 3.0);
            return;
        }

        self.start_walk(target_x, WalkPurpose::Roam);

        // Limit chatter when several short walks happen in succession.
        if self.clock - self.last_walk_bubble_at >= 12.0 {
            self.bubble_request = Some(BubbleKind::Walk);
            self.last_walk_bubble_at = self.clock;
        }
    }

    fn enter_chase(&mut self) {
        self.walk_speed = 0.0;
        self.state = State::Chase;
    }

    fn enter_dead(&mut self) {
        self.bubble_request = Some(BubbleKind::Dead);
        self.sound_request = Some(Sound::Land);
        self.anim.set(clips::DEAD);
        self.state = State::Dead { timer: 2.8 };
    }

    fn enter_sleep(&mut self) {
        self.bubble_request = Some(BubbleKind::Sleep);
        self.sound_request = Some(Sound::Sleep);
        self.anim.set(if self.facing_right {
            clips::SLEEP_RIGHT
        } else {
            clips::SLEEP_LEFT
        });
        self.state = State::Sleep;
    }

    fn pat_clip(&self) -> Clip {
        if self.facing_right {
            clips::NUZZLE_RIGHT
        } else {
            clips::NUZZLE
        }
    }

    fn accept_pat(&mut self) {
        self.click_streak = 0;
        self.bubble_request = Some(BubbleKind::Pet);
        self.sound_request = Some(Sound::Nuzzle);
        self.anim.set(self.pat_clip());
    }

    fn enter_react(&mut self, clip: Clip, sound: Sound) {
        debug_assert!(!clip.looping, "a reaction must end on its own");
        self.sound_request = Some(sound);
        self.anim.set(clip);
        self.state = State::React;
    }
}

fn env_secs(name: &str, default: f32) -> f32 {
    parse_secs(std::env::var(name).ok().as_deref(), default)
}

fn parse_secs(value: Option<&str>, default: f32) -> f32 {
    value
        .and_then(|value| value.parse::<f32>().ok())
        .filter(|value| value.is_finite() && *value > 0.0)
        .unwrap_or(default)
}

pub(crate) fn x_bounds(work: WorkArea, half_width: f32) -> (f32, f32) {
    let min = work.left as f32 + half_width;
    let max = work.right as f32 - half_width;
    if min > max {
        let center = work.center_x();
        (center, center)
    } else {
        (min, max)
    }
}

fn distance(a: (f32, f32), b: (f32, f32)) -> f32 {
    let dx = a.0 - b.0;
    let dy = a.1 - b.1;
    (dx * dx + dy * dy).sqrt()
}

fn dev_fast() -> bool {
    std::env::var_os("DESK_PET_FAST").is_some()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn work_area() -> WorkArea {
        WorkArea {
            left: 0,
            top: 0,
            right: 1920,
            bottom: 1040,
        }
    }

    #[test]
    fn typing_keeps_idle_paws_available_without_interrupting_rest_or_dragging() {
        let work = work_area();
        let mut pet = Pet::new(work, 80.0);
        let surface = Surface::desktop(work, 80.0);
        for _ in 0..150 {
            pet.follow_beat();
            pet.update(0.05, work, surface, None, 0.0, false);
            assert!(pet.is_idle());
        }
        pet.enter_sleep();
        pet.follow_beat();
        assert!(pet.is_sleeping());
        pet.x = surface.min_x + 180.0;
        pet.set_focused(true, surface);
        assert!(pet.is_walking());
        for _ in 0..150 {
            pet.set_focused(true, surface);
            pet.follow_beat();
            pet.update(0.025, work, surface, None, 0.0, false);
        }
        assert_eq!(pet.x, surface.min_x);
        assert!(pet.is_sleeping());
        pet.set_focused(false, surface);
        assert!(pet.on_pointer_down((pet.x, pet.y), true));
        pet.follow_beat();
        assert!(pet.is_dragging());
    }

    #[test]
    fn a_parked_pet_can_be_petted_and_resettles_after_play() {
        let work = work_area();
        let surface = Surface::desktop(work, 80.0);
        let mut pet = Pet::new(work, 80.0);
        pet.x = surface.bounds().0;
        pet.set_focused(true, surface);
        let hand = (pet.x, pet.y - 65.0);
        assert!(pet.on_pointer_down(hand, true));
        for _ in 0..48 {
            pet.set_focused(true, surface);
            pet.update(0.016, work, surface, Some(hand), 0.0, false);
        }
        assert_eq!(pet.take_bubble_request(), Some(BubbleKind::Pet));
        pet.on_pointer_up();
        for _ in 0..70 {
            pet.set_focused(true, surface);
            pet.update(0.016, work, surface, Some(hand), 0.0, false);
        }
        assert!(pet.is_sleeping());
        pet.set_focused(false, surface);
        pet.update(
            0.016,
            work,
            surface,
            Some((pet.x + 400.0, pet.y)),
            0.0,
            true,
        );
        assert!(pet.is_playing());
        pet.set_focused(true, surface);
        assert!(pet.is_sleeping());
    }

    #[test]
    fn focus_replans_once_when_the_workspace_changes() {
        let work = work_area();
        let mut pet = Pet::new(work, 80.0);
        let wide = Surface::desktop(work, 80.0);
        pet.x = wide.max_x - 200.0;
        pet.set_focused(true, wide);
        let narrower = Surface::desktop(work, 180.0);
        for _ in 0..120 {
            pet.set_focused(true, narrower);
            pet.update(0.025, work, narrower, None, 0.0, false);
        }
        assert_eq!(pet.x, narrower.max_x);
        assert!(pet.is_sleeping());
    }

    #[test]
    fn focus_walks_to_the_nearer_edge_and_stays_there_until_released() {
        let work = work_area();
        let surface = Surface::desktop(work, 80.0);
        let (left, right) = surface.bounds();
        for (start, edge) in [(left + 180.0, left), (right - 180.0, right)] {
            let mut pet = Pet::new(work, 80.0);
            pet.x = start;
            pet.set_focused(true, surface);
            assert!(pet.is_walking());
            assert_eq!(pet.x, start);
            for _ in 0..140 {
                pet.set_focused(true, surface);
                pet.update(0.05, work, surface, None, 0.0, false);
                assert!(pet.take_sound_request().is_none());
                assert!(pet.take_bubble_request().is_none());
            }
            assert_eq!(pet.x, edge);
            assert!(pet.is_sleeping());
            assert!(pet.next_wake() >= Duration::from_millis(100));
            pet.set_focused(false, surface);
            assert!(pet.is_idle());
            assert_eq!(pet.x, edge);
        }
    }

    #[test]
    fn focus_never_steals_a_drag_or_continues_parking_after_cancel() {
        let work = work_area();
        let mut pet = Pet::new(work, 80.0);
        pet.set_focused(true, Surface::desktop(work, 80.0));
        pet.set_focused(false, Surface::desktop(work, 80.0));
        assert!(pet.is_idle());
        assert!(pet.on_pointer_down((pet.x, pet.y), true));
        pet.set_focused(true, Surface::desktop(work, 80.0));
        assert!(pet.is_dragging());
        pet.on_pointer_up();
        assert!(!pet.is_dragging());
    }

    #[test]
    fn planted_turn_plays_once_before_moving_in_the_other_direction() {
        let mut pet = Pet::new(work_area(), 80.0);
        pet.anim.set(clips::WALK_RIGHT);
        pet.facing_right = true;
        let start = pet.x;
        pet.step_toward(-300.0, WALK_SPEED, 0.016);
        assert_eq!(pet.row(), clips::TURN_LEFT.row);
        let mut seen = [false; 4];
        for _ in 0..24 {
            if pet.row() == clips::WALK_LEFT.row {
                break;
            }
            assert_eq!(pet.x, start);
            seen[pet.frame() as usize] = true;
            pet.anim.advance(0.016);
            pet.step_toward(-300.0, WALK_SPEED, 0.016);
        }
        assert_eq!(seen, [true; 4]);
        assert!(pet.x < start);
        assert_eq!(pet.row(), clips::WALK_LEFT.row);
        pet.enter_idle(1.0, 2.0);
        assert_eq!(pet.row(), clips::SETTLE_LEFT.row);
        let work = work_area();
        pet.update(0.32, work, Surface::desktop(work, 80.0), None, 0.0, false);
        assert_eq!(pet.row(), clips::IDLE.row);
    }

    #[test]
    fn feet_follow_distance_at_different_sizes_and_frame_rates() {
        let progress = |scale: u32, frames: u32| {
            let mut pet = Pet::new(work_area(), 80.0);
            pet.set_sprite_height(clips::CELL * scale);
            pet.anim.set(clips::WALK_RIGHT);
            pet.facing_right = true;
            let start = pet.x;
            for _ in 0..frames {
                pet.step_toward(400.0, WALK_SPEED, 0.8 / frames as f32);
            }
            ((pet.x - start) / scale as f32, pet.frame())
        };
        let (regular, phase) = progress(1, 48);
        let (large, large_phase) = progress(2, 48);
        let (slow, _) = progress(1, 24);
        assert_eq!(phase, large_phase);
        assert!((regular - large).abs() < 0.01);
        assert!((regular - slow).abs() < 1.0);
    }

    #[test]
    fn bounds_keep_pet_inside_work_area() {
        let (min, max) = x_bounds(work_area(), 80.0);
        assert_eq!(min, 80.0);
        assert_eq!(max, 1840.0);
    }

    #[test]
    fn neglected_pet_takes_a_nap() {
        let work = work_area();
        let mut pet = Pet::new(work, 80.0);
        pet.nap_after_secs = 0.0;
        pet.update(0.016, work, Surface::desktop(work, 80.0), None, 0.0, false);
        assert!(pet.is_sleeping());
    }

    #[test]
    fn near_cursor_wakes_sleeping_pet_without_dragging() {
        let work = work_area();
        let mut pet = Pet::new(work, 80.0);
        pet.nap_after_secs = 0.0;
        pet.update(0.016, work, Surface::desktop(work, 80.0), None, 0.0, false);
        assert!(pet.is_sleeping());

        let cursor = (pet.x, pet.y - 40.0);
        pet.update(
            0.016,
            work,
            Surface::desktop(work, 80.0),
            Some(cursor),
            0.0,
            false,
        );
        assert!(!pet.is_sleeping());
        assert!(!pet.is_dragging());
    }

    #[test]
    fn sleeping_pet_is_not_draggable() {
        let work = work_area();
        let mut pet = Pet::new(work, 80.0);
        pet.nap_after_secs = 0.0;
        pet.update(0.016, work, Surface::desktop(work, 80.0), None, 0.0, false);
        assert!(pet.is_sleeping());

        let started_drag = pet.on_pointer_down((pet.x, pet.y), false);
        assert!(!started_drag);
        assert!(!pet.is_dragging());
        assert!(!pet.is_sleeping());
    }

    #[test]
    fn pokes_progress_from_surprise_to_a_guard_and_a_bluff() {
        let mut pet = Pet::new(work_area(), 80.0);
        for (clip, sound, line) in [
            (clips::STARTLE, Sound::Poke, BubbleKind::Poke),
            (clips::GUARD, Sound::Protest, BubbleKind::Guard),
            (clips::PROTEST, Sound::Huff, BubbleKind::Angry),
            (clips::DEAD, Sound::Land, BubbleKind::Dead),
        ] {
            assert!(pet.on_pointer_down((pet.x, pet.y), false));
            pet.on_pointer_up();
            assert_eq!(pet.row(), clip.row);
            assert_eq!(pet.take_sound_request(), Some(sound));
            assert_eq!(pet.take_bubble_request(), Some(line));
            pet.clock += 0.21;
        }
    }

    #[test]
    fn petting_resets_a_poke_streak_even_if_the_hold_ends_between_ticks() {
        let mut pet = Pet::new(work_area(), 80.0);
        let cursor = (pet.x, pet.y - 90.0);
        assert!(pet.on_pointer_down(cursor, true));
        pet.on_pointer_up();
        assert_eq!(pet.take_sound_request(), Some(Sound::Poke));
        assert!(pet.on_pointer_down(cursor, true));
        pet.clock += PAT_HOLD_SECS;
        pet.on_pointer_up();
        assert_eq!(pet.take_sound_request(), Some(Sound::Nuzzle));
        assert_eq!(pet.take_bubble_request(), Some(BubbleKind::Pet));
        assert!(pet.on_pointer_down(cursor, true));
        pet.on_pointer_up();
        assert_eq!(pet.take_sound_request(), Some(Sound::Poke));
    }

    #[test]
    fn a_long_pat_rocks_gently_then_opens_its_eyes_without_retriggering() {
        let work = work_area();
        let mut pet = Pet::new(work, 80.0);
        let cursor = (pet.x, pet.y - 90.0);
        let surface = Surface::desktop(work, 80.0);
        assert!(pet.on_pointer_down(cursor, true));
        let mut calls = 0;
        let mut hearts = 0;
        for _ in 0..190 {
            pet.update(0.016, work, surface, Some(cursor), 0.0, false);
            if pet.take_sound_request() == Some(Sound::Nuzzle) {
                calls += 1;
            }
            if pet.take_bubble_request() == Some(BubbleKind::Pet) {
                hearts += 1;
            }
        }
        assert_eq!((calls, hearts), (1, 1));
        assert_eq!(pet.row(), clips::NUZZLE.row);
        pet.on_pointer_up();
        let mut relaxed = false;
        for _ in 0..85 {
            pet.update(0.016, work, surface, Some(cursor), 0.0, false);
            relaxed |= pet.row() == clips::RELAX.row;
            assert_eq!(pet.take_sound_request(), None);
        }
        assert!(relaxed && pet.is_idle());
    }

    #[test]
    fn pokes_expire_and_both_faces_keep_their_tail_on_the_same_side() {
        for right in [false, true] {
            let mut pet = Pet::new(work_area(), 80.0);
            pet.facing_right = right;
            let finger = (pet.x, pet.y - 70.0);
            for _ in 0..2 {
                pet.on_pointer_down(finger, true);
                pet.on_pointer_up();
            }
            assert_eq!(
                pet.row(),
                if right {
                    clips::GUARD_RIGHT
                } else {
                    clips::GUARD
                }
                .row
            );
            pet.clock += 1.3;
            pet.on_pointer_down(finger, true);
            pet.on_pointer_up();
            assert_eq!(
                pet.row(),
                if right {
                    clips::STARTLE_RIGHT
                } else {
                    clips::STARTLE
                }
                .row
            );
            assert_eq!(pet.take_sound_request(), Some(Sound::Poke));
            pet.on_pointer_down(finger, true);
            pet.clock += PAT_HOLD_SECS + 0.01;
            pet.on_pointer_up();
            assert_eq!(
                pet.row(),
                if right {
                    clips::NUZZLE_RIGHT
                } else {
                    clips::NUZZLE
                }
                .row
            );
            assert_eq!(pet.take_sound_request(), Some(Sound::Nuzzle));
        }
    }

    #[test]
    fn moving_off_the_head_before_the_threshold_is_only_a_drag() {
        let work = work_area();
        let floor = Surface::desktop(work, 80.0);
        let mut pet = Pet::new(work, 80.0);
        let cursor = (pet.x, pet.y - 75.0);
        pet.on_pointer_down(cursor, true);
        pet.update(PAT_HOLD_SECS - 0.05, work, floor, Some(cursor), 0.0, false);
        assert_eq!(pet.take_sound_request(), None);
        let pull = (cursor.0 + 30.0, cursor.1 - 20.0);
        pet.update(0.1, work, floor, Some(pull), 0.0, false);
        assert!(pet.is_drag_moved());
        assert_eq!(pet.take_sound_request(), Some(Sound::Grab));
        assert_ne!(pet.take_bubble_request(), Some(BubbleKind::Pet));
        pet.on_pointer_up();
        assert_eq!(pet.click_streak, 0);
    }

    #[test]
    fn four_pokes_trigger_play_dead() {
        let work = work_area();
        let mut pet = Pet::new(work, 80.0);
        for _ in 0..4 {
            assert!(pet.on_pointer_down((pet.x, pet.y), false));
            pet.on_pointer_up();
            pet.clock += 0.2;
        }
        assert!(pet.is_dead());
    }

    #[test]
    fn second_poke_lowers_its_paw_and_returns_to_idle() {
        let work = work_area();
        let mut pet = Pet::new(work, 80.0);
        for _ in 0..2 {
            assert!(pet.on_pointer_down((pet.x, pet.y), false));
            pet.on_pointer_up();
        }
        assert_eq!(pet.row(), clips::GUARD.row);
        for _ in 0..40 {
            pet.update(0.016, work, Surface::desktop(work, 80.0), None, 0.0, false);
        }
        assert!(pet.is_idle());
        assert!(matches!(pet.row(), r if r == clips::IDLE.row || r == clips::IDLE_RIGHT.row));
    }

    #[test]
    fn a_shaky_hold_pets_once_without_lifting_or_sliding() {
        let work = work_area();
        let mut pet = Pet::new(work, 80.0);
        let feet = (pet.x, pet.y);
        let hand = (pet.x, pet.y - 100.0);
        assert!(pet.on_pointer_down(hand, true));
        assert!(matches!(pet.row(), r if r == clips::IDLE.row || r == clips::IDLE_RIGHT.row));
        for n in 0..46 {
            let dx = if n % 2 == 0 { 3.0 } else { -3.0 };
            pet.update(
                0.016,
                work,
                Surface::desktop(work, 80.0),
                Some((hand.0 + dx, hand.1 - 2.0)),
                0.0,
                false,
            );
        }
        assert_eq!((pet.x, pet.y), feet);
        assert!(!pet.is_drag_moved());
        assert_eq!(pet.take_bubble_request(), Some(BubbleKind::Pet));
        pet.on_pointer_up();
        assert_eq!(pet.row(), clips::NUZZLE.row);
        assert_eq!(pet.take_bubble_request(), None);
        assert_eq!(pet.click_streak, 0);
    }

    #[test]
    fn releasing_a_stationary_drag_on_the_ground_does_not_fling() {
        let work = work_area();
        let mut pet = Pet::new(work, 80.0);
        let start = (pet.x, pet.y);
        let target = (pet.x + 40.0, pet.y);
        pet.on_pointer_down(start, false);
        for _ in 0..20 {
            pet.update(
                0.016,
                work,
                Surface::desktop(work, 80.0),
                Some(target),
                0.0,
                false,
            );
        }
        assert_eq!(pet.row(), clips::DRAG.row);
        pet.take_sound_request();
        pet.on_pointer_up();
        assert_eq!((pet.x, pet.y), target);
        assert!(pet.is_idle());
        assert!(pet.take_sound_request().is_none());
    }

    #[test]
    fn greeting_leaves_room_for_the_cursor_and_stops_on_input() {
        let work = work_area();
        let surface = Surface::desktop(work, 80.0);
        let mut pet = Pet::new(work, 80.0);
        pet.greet_cursor(pet.x + 300.0, 120.0);
        let start = pet.x;
        pet.update(0.016, work, surface, None, 0.0, false);
        assert_eq!(pet.x, start);
        assert!(pet.is_idle());
        for cursor_x in [work.right as f32 - 3.0, work.left as f32 + 3.0] {
            pet.x = if cursor_x < 100.0 {
                200.0
            } else {
                work.right as f32 - 200.0
            };
            pet.greet_cursor(cursor_x, 120.0);
            for _ in 0..50 {
                pet.update(0.05, work, surface, None, 95.0, false);
                if !pet.is_greeting() {
                    break;
                }
            }
            assert_eq!((pet.x - cursor_x).abs(), 120.0);
            assert_eq!(pet.row(), clips::PAT.row);
            assert_eq!(pet.take_bubble_request(), Some(BubbleKind::Prank));
        }
    }

    #[test]
    fn drag_release_flies_and_lands() {
        let work = work_area();
        let mut pet = Pet::new(work, 80.0);
        let start = (pet.x, pet.y);
        assert!(pet.on_pointer_down(start, false));
        pet.update(
            0.016,
            work,
            Surface::desktop(work, 80.0),
            Some((start.0 + 30.0, start.1 - 40.0)),
            0.0,
            false,
        );
        assert!(pet.is_drag_moved());
        pet.on_pointer_up();

        for _ in 0..200 {
            pet.update(0.016, work, Surface::desktop(work, 80.0), None, 0.0, false);
        }
        assert!(!pet.is_dragging());
        assert!(!pet.is_airborne());
    }

    #[test]
    fn recall_centers_pet_on_primary_work_area() {
        let work = work_area();
        let mut pet = Pet::new(work, 80.0);
        pet.x = 0.0;
        pet.recall(work);
        assert_eq!(pet.x, work.center_x());
        assert_eq!(pet.y, work.bottom as f32);
        assert!(!pet.is_sleeping());
    }

    #[test]
    fn holding_the_head_counts_as_a_pat_not_a_poke() {
        let work = work_area();
        let mut pet = Pet::new(work, 80.0);
        let cursor = (pet.x, pet.y - 100.0);
        assert!(pet.on_pointer_down(cursor, true));

        for _ in 0..50 {
            pet.update(
                0.016,
                work,
                Surface::desktop(work, 80.0),
                Some(cursor),
                0.0,
                false,
            );
        }
        assert_eq!(pet.take_bubble_request(), Some(BubbleKind::Pet));

        pet.on_pointer_up();
        assert_eq!(pet.take_bubble_request(), None);
    }

    #[test]
    fn tapping_the_head_is_still_a_poke() {
        let work = work_area();
        let mut pet = Pet::new(work, 80.0);
        assert!(pet.on_pointer_down((pet.x, pet.y - 100.0), true));
        pet.on_pointer_up();
        assert!(pet.take_bubble_request().is_some());
    }

    #[test]
    fn play_mode_chases_the_cursor_and_ends_when_stopped() {
        let work = work_area();
        let mut pet = Pet::new(work, 80.0);
        let start_x = pet.x;
        let target = (start_x + 400.0, pet.y - 40.0);

        for _ in 0..120 {
            pet.update(
                0.016,
                work,
                Surface::desktop(work, 80.0),
                Some(target),
                0.0,
                true,
            );
        }
        assert!(pet.x > start_x + 100.0);
        assert!(pet.is_playing());

        for _ in 0..60 {
            pet.update(
                0.016,
                work,
                Surface::desktop(work, 80.0),
                Some(target),
                0.0,
                false,
            );
        }
        assert!(!pet.is_playing());
    }

    #[test]
    fn invalid_env_seconds_fall_back_to_defaults() {
        assert_eq!(parse_secs(Some("10"), 300.0), 10.0);
        assert_eq!(parse_secs(Some("NaN"), 300.0), 300.0);
        assert_eq!(parse_secs(Some("inf"), 300.0), 300.0);
        assert_eq!(parse_secs(Some("0"), 300.0), 300.0);
        assert_eq!(parse_secs(Some("-5"), 300.0), 300.0);
        assert_eq!(parse_secs(None, 300.0), 300.0);
    }

    #[test]
    fn acts_wake_for_the_next_frame_or_the_end_of_the_action() {
        let mut pet = Pet::new(work_area(), 80.0);
        let spec = ActSpec {
            clip: clips::PAT,
            duration: 2.0,
            effect: SpriteEffect::default(),
            flattened: false,
            sound: Sound::Pat,
        };
        pet.anim.set(spec.clip);
        pet.state = State::Act { spec, timer: 2.0 };
        assert_eq!(pet.next_wake(), pet.anim.time_to_next_frame().unwrap());
        pet.state = State::Act { spec, timer: 0.025 };
        assert_eq!(pet.next_wake(), Duration::from_secs_f32(0.025));
    }

    #[test]
    fn idle_wake_follows_animation_speed() {
        let work = work_area();
        let pet = Pet::new(work, 80.0);
        assert_eq!(pet.next_wake(), Duration::from_millis(250));
    }

    #[test]
    fn sleeping_pet_still_wakes_for_the_cursor() {
        let work = work_area();
        let mut pet = Pet::new(work, 80.0);
        pet.nap_after_secs = 0.0;
        pet.update(0.016, work, Surface::desktop(work, 80.0), None, 0.0, false);
        assert!(pet.is_sleeping());
        assert_eq!(pet.next_wake(), Duration::from_millis(100));
    }

    #[test]
    fn leap_lands_on_the_window_surface() {
        let work = work_area();
        let mut pet = Pet::new(work, 80.0);
        let surface = Surface::window_top(300, 1300, 500, 80.0).unwrap();
        pet.begin_leap(surface, 900.0);
        assert!(pet.is_leaping());
        for _ in 0..60 {
            pet.update(0.016, work, surface, None, 0.0, false);
        }
        assert!(!pet.is_leaping());
        assert_eq!(pet.y, surface.ground_y);
    }

    #[test]
    fn detaching_from_a_window_falls_to_the_desktop() {
        let work = work_area();
        let mut pet = Pet::new(work, 80.0);
        let surface = Surface::window_top(300, 1300, 500, 80.0).unwrap();
        pet.begin_leap(surface, 900.0);
        for _ in 0..40 {
            pet.update(0.016, work, surface, None, 0.0, false);
        }
        pet.detach_to_desktop(work);
        assert!(pet.is_airborne());
        for _ in 0..200 {
            pet.update(0.016, work, Surface::desktop(work, 80.0), None, 0.0, false);
        }
        assert_eq!(pet.y, work.bottom as f32);
    }

    #[test]
    fn narrow_work_area_falls_back_to_center() {
        let work = WorkArea {
            left: 0,
            top: 0,
            right: 100,
            bottom: 100,
        };
        let (min, max) = x_bounds(work, 80.0);
        assert_eq!(min, work.center_x());
        assert_eq!(max, work.center_x());
        // A clamped value must not panic when min == max.
        let x = 900.0f32.clamp(min, max);
        assert_eq!(x, 50.0);
    }
}
