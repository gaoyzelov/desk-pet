use std::time::Duration;

use crate::anim::{Animator, Clip};
use crate::audio::Sound;
use crate::bubble::BubbleKind;
use crate::platform::windows::system::WorkArea;
use crate::species::{PetAnimations, PetKind};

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

/// Interaction events the app turns into stats, affection and achievements.
#[derive(Copy, Clone, Debug, PartialEq)]
pub enum PetEvent {
    Pat,
    Poke,
    Fling,
    Landed { distance: f32 },
    FakeDeath,
}

#[derive(Debug)]
enum State {
    Idle {
        next: f32,
    },
    Walk {
        target_x: f32,
    },
    Sleep,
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
    Land {
        timer: f32,
    },
    React,
    Chase,
    Pounce {
        timer: f32,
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
    anims: PetAnimations,
    state: State,
    half_width: f32,
    facing_right: bool,
    clock: f32,
    last_click_at: f32,
    click_streak: u32,
    drag_vx: f32,
    drag_vy: f32,
    last_work: WorkArea,
    sleep_after_secs: f32,
    nap_after_secs: f32,
    last_engaged: f32,
    wake_grace_until: f32,
    bubble_request: Option<BubbleKind>,
    sound_request: Option<Sound>,
    events: Vec<PetEvent>,
    pickup_x: f32,
    clingy: bool,
    last_play_bubble_at: f32,
    last_pounce_at: f32,
    last_walk_bubble_at: f32,
    last_idle_bubble_at: f32,
    last_drag_bubble_at: f32,
}

impl Pet {
    pub fn new(work: WorkArea, half_width: f32, kind: PetKind) -> Self {
        let anims = kind.animations();
        Self {
            x: work.center_x(),
            y: work.bottom as f32,
            vx: 0.0,
            vy: 0.0,
            anim: Animator::new(anims.idle),
            anims,
            state: State::Idle { next: 2.5 },
            half_width,
            facing_right: true,
            clock: 0.0,
            last_click_at: -10.0,
            click_streak: 0,
            drag_vx: 0.0,
            drag_vy: 0.0,
            last_work: work,
            sleep_after_secs: env_secs("DESK_PET_SLEEP_SECS", SLEEP_AFTER_SECS),
            nap_after_secs: env_secs("DESK_PET_NAP_SECS", NAP_AFTER_SECS),
            last_engaged: 0.0,
            wake_grace_until: 0.0,
            bubble_request: None,
            sound_request: None,
            events: Vec::new(),
            pickup_x: work.center_x(),
            clingy: false,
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
        matches!(&self.state, State::Sleep)
    }

    pub fn is_dead(&self) -> bool {
        matches!(&self.state, State::Dead { .. })
    }

    pub fn is_airborne(&self) -> bool {
        matches!(&self.state, State::Fall | State::Land { .. })
    }

    pub fn is_playing(&self) -> bool {
        matches!(&self.state, State::Chase | State::Pounce { .. })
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
            State::React => self
                .anim
                .time_to_next_frame()
                .unwrap_or(Duration::from_millis(100))
                .min(Duration::from_millis(100))
                .max(MIN_WAKE),
            State::Dead { timer } => Duration::from_secs_f32(timer.max(0.0))
                .min(Duration::from_millis(100))
                .max(MIN_WAKE),
            _ => MIN_WAKE,
        }
    }

    pub fn set_clingy(&mut self, clingy: bool) {
        self.clingy = clingy;
    }

    /// Drain interaction events for stats and achievements.
    pub fn take_events(&mut self) -> Vec<PetEvent> {
        std::mem::take(&mut self.events)
    }

    pub fn set_half_width(&mut self, half_width: f32) {
        self.half_width = half_width;
    }

    pub fn set_profile(&mut self, kind: PetKind) {
        self.anims = kind.animations();
        self.state = State::Idle { next: 1.2 };
        self.anim.set(self.anims.idle);
        self.bubble_request = None;
        self.sound_request = None;
        self.events.clear();
        self.click_streak = 0;
    }

    pub fn recall(&mut self, work: WorkArea) {
        self.last_work = work;
        self.x = work.center_x();
        self.y = work.bottom as f32;
        self.vx = 0.0;
        self.vy = 0.0;
        self.drag_vx = 0.0;
        self.drag_vy = 0.0;
        self.last_engaged = self.clock;
        self.wake_grace_until = self.clock + WAKE_GRACE_SECS;
        self.bubble_request = None;
        self.sound_request = None;
        self.events.clear();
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
        cursor: Option<(f32, f32)>,
        system_idle_secs: f32,
        playing: bool,
    ) {
        self.clock += dt;
        self.last_work = work;
        self.anim.advance(dt);

        if let Some((cx, cy)) = cursor
            && distance((self.x, self.y - 40.0), (cx, cy)) < WAKE_DISTANCE
        {
            self.last_engaged = self.clock;
        }

        let state = std::mem::replace(&mut self.state, State::Idle { next: 0.0 });
        let next_state = match state {
            State::Idle { next } => {
                if playing {
                    self.enter_chase(cursor);
                    return;
                }
                if system_idle_secs >= self.sleep_after_secs && self.clock >= self.wake_grace_until
                {
                    self.y = work.bottom as f32;
                    self.enter_sleep();
                    return;
                }
                if self.clock - self.last_engaged >= self.nap_after_secs
                    && self.clock >= self.wake_grace_until
                {
                    self.y = work.bottom as f32;
                    self.enter_sleep();
                    return;
                }
                if next <= dt {
                    self.choose_idle_behavior(work, cursor);
                    return;
                }
                State::Idle { next: next - dt }
            }
            State::Walk { target_x } => {
                if playing {
                    self.enter_chase(cursor);
                    return;
                }
                if system_idle_secs >= self.sleep_after_secs && self.clock >= self.wake_grace_until
                {
                    self.y = work.bottom as f32;
                    self.enter_sleep();
                    return;
                }

                let dx = target_x - self.x;
                let step = WALK_SPEED * dt;
                if dx.abs() <= step + 2.0 {
                    self.x = target_x;
                    self.enter_idle(1.5, 4.0);
                    return;
                }

                let direction = dx.signum();
                self.x += direction * step;
                self.facing_right = direction > 0.0;
                let clip = if self.facing_right {
                    self.anims.walk_right
                } else {
                    self.anims.walk_left
                };
                if self.anim.clip.row != clip.row {
                    self.anim.set(clip);
                }
                self.y = work.bottom as f32;
                State::Walk { target_x }
            }
            State::Sleep => {
                if playing {
                    self.wake_grace_until = self.clock + WAKE_GRACE_SECS;
                    self.enter_chase(cursor);
                    return;
                }
                if system_idle_secs < self.sleep_after_secs
                    && let Some((cx, cy)) = cursor
                    && distance((self.x, self.y - 40.0), (cx, cy)) < WAKE_DISTANCE
                {
                    self.last_engaged = self.clock;
                    self.wake_grace_until = self.clock + WAKE_GRACE_SECS;
                    self.enter_react(self.anims.yawn, Sound::Yawn);
                    return;
                }
                self.y = work.bottom as f32;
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
                if let Some((cx, cy)) = cursor {
                    if distance(press_cursor, (cx, cy)) > 4.0 {
                        moved = true;
                    }

                    let (min_x, max_x) = x_bounds(work, self.half_width);
                    self.x = (cx + grab_dx).clamp(min_x, max_x);
                    let min_y = (work.top as f32 + 16.0).min(work.bottom as f32);
                    self.y = (cy + grab_dy).clamp(min_y, work.bottom as f32);

                    let vx = (cx - last_cursor.0) / dt.max(0.001);
                    let vy = (cy - last_cursor.1) / dt.max(0.001);
                    self.drag_vx = self.drag_vx * 0.7 + vx * 0.3;
                    self.drag_vy = self.drag_vy * 0.7 + vy * 0.3;
                    next_cursor = (cx, cy);
                }

                if !was_moved && moved {
                    self.sound_request = Some(Sound::Grab);
                    if self.clock - self.last_drag_bubble_at >= 5.0 {
                        self.bubble_request = Some(BubbleKind::Drag);
                        self.last_drag_bubble_at = self.clock;
                    }
                }

                // A long, still press on the head is a pat. Fire it while the
                // button is held so the pet reacts immediately. Petting only
                // works while it is standing on the ground.
                let grounded = (self.y - work.bottom as f32).abs() < 1.5;
                if head && grounded && !moved && !patted && self.clock - press_at >= PAT_HOLD_SECS {
                    patted = true;
                    self.bubble_request = Some(BubbleKind::Pet);
                    self.sound_request = Some(Sound::Meow);
                    self.anim.set(self.anims.meow);
                    self.events.push(PetEvent::Pat);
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

                let (min_x, max_x) = x_bounds(work, self.half_width);
                if self.x < min_x {
                    self.x = min_x;
                    self.vx = -self.vx * 0.4;
                } else if self.x > max_x {
                    self.x = max_x;
                    self.vx = -self.vx * 0.4;
                }

                if self.y >= work.bottom as f32 {
                    self.y = work.bottom as f32;
                    self.vx = 0.0;
                    self.vy = 0.0;
                    self.anim.set(self.anims.land);
                    self.sound_request = Some(Sound::Land);
                    let distance = (self.x - self.pickup_x).abs();
                    if distance >= 1.0 {
                        self.events.push(PetEvent::Landed { distance });
                    }
                    State::Land { timer: 0.22 }
                } else {
                    State::Fall
                }
            }
            State::Land { timer } => {
                self.y = work.bottom as f32;
                if timer - dt <= 0.0 {
                    self.enter_idle(1.5, 4.0);
                    return;
                }
                State::Land { timer: timer - dt }
            }
            State::React => {
                self.y = work.bottom as f32;
                if playing {
                    self.enter_chase(cursor);
                    return;
                }
                if self.anim.finished() {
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
                let (min_x, max_x) = x_bounds(work, self.half_width);
                let target_x = cursor_x.clamp(min_x, max_x);
                let dx = target_x - self.x;

                if dx.abs() <= POUNCE_DISTANCE
                    && self.clock - self.last_play_bubble_at >= PLAY_BUBBLE_COOLDOWN
                {
                    self.last_play_bubble_at = self.clock;
                    self.bubble_request = Some(BubbleKind::Play);
                    self.sound_request = Some(Sound::Meow);
                }

                if dx.abs() <= POUNCE_DISTANCE
                    && self.clock - self.last_pounce_at >= POUNCE_COOLDOWN
                {
                    self.last_pounce_at = self.clock;
                    self.facing_right = dx >= 0.0;
                    self.anim.set(if self.facing_right {
                        self.anims.jump_right
                    } else {
                        self.anims.jump_left
                    });
                    self.y = work.bottom as f32;
                    self.state = State::Pounce { timer: POUNCE_SECS };
                    return;
                }

                if dx.abs() <= POUNCE_DISTANCE {
                    self.facing_right = dx >= 0.0;
                    if self.anim.clip.row != self.anims.idle.row {
                        self.anim.set(self.anims.idle);
                    }
                    self.y = work.bottom as f32;
                    State::Chase
                } else {
                    let step = (PLAY_SPEED * dt).min(dx.abs());
                    self.x += dx.signum() * step;
                    self.facing_right = dx > 0.0;
                    let clip = if self.facing_right {
                        self.anims.walk_right
                    } else {
                        self.anims.walk_left
                    };
                    if self.anim.clip.row != clip.row {
                        self.anim.set(clip);
                    }
                    self.y = work.bottom as f32;
                    State::Chase
                }
            }
            State::Pounce { timer } => {
                self.y = work.bottom as f32;
                if timer - dt <= 0.0 {
                    if playing {
                        self.enter_chase(cursor);
                    } else {
                        self.enter_idle(1.0, 2.5);
                    }
                    return;
                }
                State::Pounce { timer: timer - dt }
            }
            State::Dead { timer } => {
                self.y = work.bottom as f32;
                if timer - dt <= 0.0 {
                    self.enter_idle(2.0, 4.0);
                    return;
                }
                State::Dead { timer: timer - dt }
            }
        };

        if !matches!(&next_state, State::Drag { .. } | State::Fall) {
            self.y = work.bottom as f32;
        }
        self.state = next_state;
    }

    pub fn on_pointer_down(&mut self, cursor: (f32, f32), head: bool) -> bool {
        self.last_engaged = self.clock;
        self.wake_grace_until = self.clock + WAKE_GRACE_SECS;

        if matches!(&self.state, State::Sleep) {
            self.enter_react(self.anims.yawn, Sound::Yawn);
            return false;
        }
        if matches!(&self.state, State::Drag { .. }) {
            return false;
        }

        self.pickup_x = self.x;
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
        self.anim.set(self.anims.drag);
        true
    }

    pub fn on_pointer_up(&mut self) {
        self.last_engaged = self.clock;
        self.wake_grace_until = self.clock + WAKE_GRACE_SECS;

        let (moved, head, press_at, patted) = match &self.state {
            State::Drag {
                moved,
                head,
                press_at,
                patted,
                ..
            } => (*moved, *head, *press_at, *patted),
            _ => return,
        };

        if !moved {
            self.y = self.last_work.bottom as f32;

            if patted {
                // The pet already reacted when the hold threshold was reached.
                self.click_streak = 0;
                self.enter_idle(1.2, 3.0);
                return;
            }

            if head
                && (self.y - self.last_work.bottom as f32).abs() < 1.5
                && self.clock - press_at >= PAT_HOLD_SECS
            {
                self.bubble_request = Some(BubbleKind::Pet);
                self.sound_request = Some(Sound::Meow);
                self.events.push(PetEvent::Pat);
                self.click_streak = 0;
                self.enter_react(self.anims.meow, Sound::Meow);
                return;
            }

            self.click_streak = if self.clock - self.last_click_at < 1.2 {
                self.click_streak + 1
            } else {
                1
            };
            self.last_click_at = self.clock;
            self.events.push(PetEvent::Poke);

            if self.click_streak >= 4 {
                self.enter_dead();
                return;
            }

            let (clip, sound, kind) = if self.click_streak >= 3 {
                (self.anims.hiss, Sound::Hiss, BubbleKind::Angry)
            } else if self.click_streak == 2 {
                (self.anims.scratch, Sound::Scratch, BubbleKind::Poke)
            } else {
                let roll = fastrand::f32();
                let kind = if roll < 0.4 {
                    BubbleKind::Poke
                } else if roll < 0.7 {
                    BubbleKind::Cheeky
                } else if roll < 0.9 {
                    BubbleKind::Flirty
                } else {
                    BubbleKind::Idle
                };
                let (clip, sound) = self.random_idle_react();
                (clip, sound, kind)
            };
            self.bubble_request = Some(kind);
            self.enter_react(clip, sound);
        } else {
            self.vx = self.drag_vx.clamp(-900.0, 900.0);
            self.vy = self.drag_vy.clamp(-800.0, 800.0);
            let clip = if self.vx >= 0.0 {
                self.anims.jump_right
            } else {
                self.anims.jump_left
            };
            self.anim.set(clip);
            self.bubble_request = Some(BubbleKind::Fall);
            self.sound_request = Some(Sound::Fling);
            self.events.push(PetEvent::Fling);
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
            (self.anims.meow, Sound::Meow)
        } else if roll < 0.65 {
            (self.anims.yawn, Sound::Yawn)
        } else if roll < 0.85 {
            (self.anims.scratch, Sound::Scratch)
        } else {
            (self.anims.hiss, Sound::Hiss)
        }
    }

    fn enter_idle(&mut self, min: f32, max: f32) {
        self.state = State::Idle {
            next: min + fastrand::f32() * (max - min),
        };
        self.anim.set(self.anims.idle);
    }

    fn enter_walk(&mut self, work: WorkArea, cursor: Option<(f32, f32)>) {
        let (min_x, max_x) = x_bounds(work, self.half_width);
        let toward_cursor = if self.clingy { 0.8 } else { 0.55 };
        let target_x = if let Some((cursor_x, _)) = cursor
            && fastrand::f32() < toward_cursor
        {
            let offset = if cursor_x > self.x { -55.0 } else { 55.0 };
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

        self.facing_right = target_x > self.x;
        self.anim.set(if self.facing_right {
            self.anims.walk_right
        } else {
            self.anims.walk_left
        });
        self.state = State::Walk { target_x };

        // Each pet has its own walking quirk; show its signature line on a cooldown.
        if self.clock - self.last_walk_bubble_at >= 12.0 {
            self.bubble_request = Some(BubbleKind::Moonwalk);
            self.last_walk_bubble_at = self.clock;
        }
    }

    fn enter_chase(&mut self, cursor: Option<(f32, f32)>) {
        if let Some((cursor_x, _)) = cursor {
            self.facing_right = cursor_x >= self.x;
        }
        self.anim.set(if self.facing_right {
            self.anims.walk_right
        } else {
            self.anims.walk_left
        });
        self.state = State::Chase;
    }

    fn enter_dead(&mut self) {
        self.bubble_request = Some(BubbleKind::Dead);
        self.sound_request = Some(Sound::Land);
        self.anim.set(self.anims.dead);
        self.events.push(PetEvent::FakeDeath);
        self.state = State::Dead { timer: 2.8 };
    }

    fn enter_sleep(&mut self) {
        self.bubble_request = Some(BubbleKind::Sleep);
        self.sound_request = Some(Sound::Sleep);
        self.anim.set(if self.facing_right {
            self.anims.sleep_right
        } else {
            self.anims.sleep_left
        });
        self.state = State::Sleep;
    }

    fn enter_react(&mut self, clip: Clip, sound: Sound) {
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
    fn bounds_keep_pet_inside_work_area() {
        let (min, max) = x_bounds(work_area(), 80.0);
        assert_eq!(min, 80.0);
        assert_eq!(max, 1840.0);
    }

    #[test]
    fn neglected_pet_takes_a_nap() {
        let work = work_area();
        let mut pet = Pet::new(work, 80.0, PetKind::GumBot);
        pet.nap_after_secs = 0.0;
        pet.update(0.016, work, None, 0.0, false);
        assert!(pet.is_sleeping());
    }

    #[test]
    fn near_cursor_wakes_sleeping_pet_without_dragging() {
        let work = work_area();
        let mut pet = Pet::new(work, 80.0, PetKind::GumBot);
        pet.nap_after_secs = 0.0;
        pet.update(0.016, work, None, 0.0, false);
        assert!(pet.is_sleeping());

        let cursor = (pet.x, pet.y - 40.0);
        pet.update(0.016, work, Some(cursor), 0.0, false);
        assert!(!pet.is_sleeping());
        assert!(!pet.is_dragging());
    }

    #[test]
    fn sleeping_pet_is_not_draggable() {
        let work = work_area();
        let mut pet = Pet::new(work, 80.0, PetKind::GumBot);
        pet.nap_after_secs = 0.0;
        pet.update(0.016, work, None, 0.0, false);
        assert!(pet.is_sleeping());

        let started_drag = pet.on_pointer_down((pet.x, pet.y), false);
        assert!(!started_drag);
        assert!(!pet.is_dragging());
        assert!(!pet.is_sleeping());
    }

    #[test]
    fn four_pokes_trigger_play_dead() {
        let work = work_area();
        let mut pet = Pet::new(work, 80.0, PetKind::GumBot);
        for _ in 0..4 {
            assert!(pet.on_pointer_down((pet.x, pet.y), false));
            pet.on_pointer_up();
            pet.clock += 0.2;
        }
        assert!(pet.is_dead());
    }

    #[test]
    fn drag_release_flies_and_lands() {
        let work = work_area();
        let mut pet = Pet::new(work, 80.0, PetKind::GumBot);
        let start = (pet.x, pet.y);
        assert!(pet.on_pointer_down(start, false));
        pet.update(
            0.016,
            work,
            Some((start.0 + 30.0, start.1 - 40.0)),
            0.0,
            false,
        );
        assert!(pet.is_drag_moved());
        pet.on_pointer_up();

        for _ in 0..200 {
            pet.update(0.016, work, None, 0.0, false);
        }
        assert!(!pet.is_dragging());
        assert!(!pet.is_airborne());
    }

    #[test]
    fn recall_centers_pet_on_primary_work_area() {
        let work = work_area();
        let mut pet = Pet::new(work, 80.0, PetKind::GumBot);
        pet.x = 0.0;
        pet.recall(work);
        assert_eq!(pet.x, work.center_x());
        assert_eq!(pet.y, work.bottom as f32);
        assert!(!pet.is_sleeping());
    }

    #[test]
    fn holding_the_head_counts_as_a_pat_not_a_poke() {
        let work = work_area();
        let mut pet = Pet::new(work, 80.0, PetKind::GumBot);
        let cursor = (pet.x, pet.y - 100.0);
        assert!(pet.on_pointer_down(cursor, true));

        for _ in 0..50 {
            pet.update(0.016, work, Some(cursor), 0.0, false);
        }
        let events = pet.take_events();
        assert!(events.iter().any(|event| matches!(event, PetEvent::Pat)));

        pet.on_pointer_up();
        assert!(
            !pet.take_events()
                .iter()
                .any(|event| matches!(event, PetEvent::Poke))
        );
    }

    #[test]
    fn tapping_the_head_is_still_a_poke() {
        let work = work_area();
        let mut pet = Pet::new(work, 80.0, PetKind::GumBot);
        assert!(pet.on_pointer_down((pet.x, pet.y - 100.0), true));
        pet.on_pointer_up();
        assert!(
            pet.take_events()
                .iter()
                .any(|event| matches!(event, PetEvent::Poke))
        );
    }

    #[test]
    fn play_mode_chases_the_cursor_and_ends_when_stopped() {
        let work = work_area();
        let mut pet = Pet::new(work, 80.0, PetKind::GumBot);
        let start_x = pet.x;
        let target = (start_x + 400.0, pet.y - 40.0);

        for _ in 0..120 {
            pet.update(0.016, work, Some(target), 0.0, true);
        }
        assert!(pet.x > start_x + 100.0);
        assert!(pet.is_playing());

        for _ in 0..60 {
            pet.update(0.016, work, Some(target), 0.0, false);
        }
        assert!(!pet.is_playing());
    }

    #[test]
    fn landing_reports_the_flight_distance() {
        let work = work_area();
        let mut pet = Pet::new(work, 80.0, PetKind::GumBot);
        let start = (pet.x, pet.y);
        assert!(pet.on_pointer_down(start, false));
        pet.update(
            0.016,
            work,
            Some((start.0 + 300.0, start.1 - 50.0)),
            0.0,
            false,
        );
        pet.on_pointer_up();

        let mut distance = None;
        for _ in 0..300 {
            pet.update(0.016, work, None, 0.0, false);
            for event in pet.take_events() {
                if let PetEvent::Landed { distance: value } = event {
                    distance = Some(value);
                }
            }
        }
        assert!(distance.unwrap_or(0.0) > 100.0);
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
    fn idle_wake_follows_animation_speed() {
        let work = work_area();
        let gum_bot = Pet::new(work, 80.0, PetKind::GumBot);
        assert_eq!(gum_bot.next_wake(), Duration::from_millis(250));

        let mimic = Pet::new(work, 80.0, PetKind::Mimic);
        assert!(mimic.next_wake() <= Duration::from_millis(130));
    }

    #[test]
    fn sleeping_pet_still_wakes_for_the_cursor() {
        let work = work_area();
        let mut pet = Pet::new(work, 80.0, PetKind::GumBot);
        pet.nap_after_secs = 0.0;
        pet.update(0.016, work, None, 0.0, false);
        assert!(pet.is_sleeping());
        assert_eq!(pet.next_wake(), Duration::from_millis(100));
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
