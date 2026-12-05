mod anim;
mod app;
mod assets;
mod audio;
mod bubble;
mod bubble_lines;
mod config;
mod logging;
mod particles;
mod pet;
mod platform;
mod render;
mod single_instance;
mod species;
mod tray;

use std::collections::HashMap;
use std::rc::Rc;
use std::time::Instant;

use crate::assets::PetSheet;
use crate::audio::Audio;
use crate::bubble::BubbleBank;
use crate::config::Config;
use crate::particles::Particles;
use crate::pet::Pet;
use crate::platform::windows::LayeredWindow;
use crate::render::CpuRenderer;
#[cfg(feature = "gpu")]
use crate::render::GpuRenderer;
use crate::species::PetKind;
use crate::tray::Tray;
use tray_icon::menu::MenuEvent;
use winit::window::Window;

pub use app::run;

enum AppEvent {
    Menu(MenuEvent),
    Recall,
}

enum Renderer {
    Cpu(CpuRenderer),
    #[cfg(feature = "gpu")]
    Gpu(GpuRenderer),
}

struct App {
    window: Option<Window>,
    layered: Option<LayeredWindow>,
    renderer: Option<Renderer>,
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
}
