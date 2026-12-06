mod acts;
mod anim;
mod app;
mod assets;
mod audio;
mod bubble;
mod bubble_lines;
mod config;
mod effect;
mod environment;
mod logging;
mod particles;
mod pet;
mod platform;
mod render;
mod single_instance;
mod species;
mod surface;
mod tray;

use std::collections::HashMap;
use std::rc::Rc;
use std::time::Instant;

use crate::assets::PetSheet;
use crate::audio::Audio;
use crate::bubble::BubbleBank;
use crate::config::Config;
use crate::effect::SpriteEffect;
use crate::environment::Environment;
use crate::particles::Particles;
use crate::pet::Pet;
use crate::platform::windows::LayeredWindow;
use crate::platform::windows::system::WindowRect;
use crate::render::CpuRenderer;
use crate::species::PetKind;
use crate::tray::Tray;
use tray_icon::menu::MenuEvent;
use winit::window::Window;

pub use app::run;

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum PrankKind {
    Tug,
    Sit,
}

#[derive(Copy, Clone, Debug)]
pub struct PrankState {
    pub kind: PrankKind,
    pub until: Instant,
    pub tug_at: Instant,
    pub tug_left: f32,
    pub commanded: Option<(i32, i32)>,
}

#[derive(Copy, Clone, Debug)]
pub struct PerchState {
    pub hwnd: isize,
    pub rect: WindowRect,
    pub until: Instant,
}

enum AppEvent {
    Menu(MenuEvent),
    Recall,
}

struct App {
    window: Option<Window>,
    layered: Option<LayeredWindow>,
    renderer: Option<CpuRenderer>,
    pet: Option<Pet>,
    bubble_bank: Option<Rc<BubbleBank>>,
    active_bubble: Option<usize>,
    bubble_until: Option<Instant>,
    audio: Option<Audio>,
    sound_enabled: bool,
    particles: Particles,
    canvas: Vec<u8>,
    sheet: Option<Rc<PetSheet>>,
    sheets: HashMap<PetKind, Rc<PetSheet>>,
    bubbles: HashMap<PetKind, Rc<BubbleBank>>,
    bubble_scale: f32,
    pet_kind: PetKind,
    last_zzz: Instant,
    last_particles_active: bool,
    sprite_size: (u32, u32),
    sprite_offset: (i32, i32),
    window_size: (u32, u32),
    last_tick: Instant,
    last_render: Option<(u32, u32)>,
    last_effect: SpriteEffect,
    last_position: Option<(i32, i32)>,
    last_active_bubble: Option<usize>,
    config: Config,
    tray: Option<Tray>,
    visible: bool,
    quiet: bool,
    always_on_top: bool,
    autostart: bool,
    base_dpi: u32,
    current_dpi: u32,
    current_physical_scale: u32,
    last_dpi_check: Instant,
    last_save: Instant,
    onboarding_pending: bool,
    bubble_hold_until: Option<Instant>,
    last_tray_status: Option<&'static str>,
    play_until: Option<Instant>,
    play_cooldown_until: Instant,
    prank: Option<PrankState>,
    prank_next_at: Instant,
    perch: Option<PerchState>,
    next_perch_at: Instant,
    environment: Environment,
    auto_hidden: bool,
    last_fullscreen_check: Instant,
    pending_tick: bool,
}
