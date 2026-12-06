use std::sync::Arc;
use std::time::{Duration, Instant};

use anyhow::{Context, Result, bail};

use crate::{App, AppEvent};

use crate::audio::{Audio, Sound};
use crate::bubble::{BubbleBank, BubbleImage, BubbleKind};
use crate::config::{self, Config};
use crate::effect::{SpriteEffect, apply_effect};
use crate::environment::{EnvSignal, Environment};
use crate::particles::{ParticleKind, Particles};
use crate::pet::{self, Pet};
use crate::platform::windows::{
    LayeredWindow, autostart, hwnd_from_window, set_always_on_top, system,
};
use crate::render::CpuRenderer;
use crate::species::PetKind;
use crate::surface::Surface;
use crate::tray::{self, Tray, TrayAction, TrayState};
use crate::{PerchState, PrankKind, PrankState, assets, logging, single_instance};
use tray_icon::menu::{MenuEvent, MenuId};
use winit::application::ApplicationHandler;
use winit::dpi::PhysicalSize;
use winit::event::{ElementState, MouseButton, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::platform::windows::WindowAttributesExtWindows;
use winit::window::{Window, WindowId, WindowLevel};

#[cfg(windows)]
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, ReleaseCapture, SetCapture, VK_LBUTTON,
};
#[cfg(windows)]
use windows::Win32::UI::WindowsAndMessaging::{
    IDOK, MB_ICONERROR, MB_ICONINFORMATION, MB_ICONWARNING, MB_OK, MB_OKCANCEL, MessageBoxW,
};
#[cfg(windows)]
use windows::core::PCWSTR;

const TICK: Duration = Duration::from_millis(16);
const HIDDEN_TICK: Duration = Duration::from_secs(1);
const SAVE_INTERVAL: Duration = Duration::from_secs(10);
const PLAY_DURATION: Duration = Duration::from_secs(20);
const PLAY_COOLDOWN: Duration = Duration::from_secs(20);

pub fn run() {
    if let Err(err) = run_inner() {
        logging::error(&format!("DeskPet stopped unexpectedly: {err:#}"));
        show_fatal_box(&format!("{err:#}"));
    }
}

fn run_inner() -> Result<()> {
    let Some(mut single_instance) = single_instance::acquire()? else {
        if !single_instance::request_recall() {
            show_fatal_box(
                "DeskPet 已经在运行，但无法召回已有实例。
                 如果它以管理员权限启动，请用同样的权限再试一次。",
            );
        }
        return Ok(());
    };
    logging::init();

    let event_loop = EventLoop::<AppEvent>::with_user_event().build()?;
    let proxy = event_loop.create_proxy();
    MenuEvent::set_event_handler(Some(Arc::new({
        let proxy = proxy.clone();
        move |event| {
            let _ = proxy.send_event(AppEvent::Menu(event));
        }
    })));

    let recall_proxy = proxy.clone();
    single_instance.spawn_recall_listener(move || {
        let _ = recall_proxy.send_event(AppEvent::Recall);
    })?;

    event_loop.set_control_flow(ControlFlow::Wait);
    let mut app = App::default();
    event_loop.run_app(&mut app)?;
    Ok(())
}

impl Default for App {
    fn default() -> Self {
        Self {
            window: None,
            layered: None,
            renderer: None,
            pet: None,
            bubble_bank: None,
            active_bubble: None,
            bubble_until: None,
            audio: None,
            sound_enabled: true,
            particles: Particles::new(),
            canvas: Vec::new(),
            sheet: None,
            sheets: std::collections::HashMap::new(),
            bubbles: std::collections::HashMap::new(),
            bubble_scale: 1.0,
            pet_kind: PetKind::default(),
            last_zzz: Instant::now(),
            last_particles_active: false,
            sprite_size: (0, 0),
            sprite_offset: (0, 0),
            window_size: (0, 0),
            last_tick: Instant::now(),
            last_render: None,
            last_effect: SpriteEffect::default(),
            last_position: None,
            last_active_bubble: None,
            config: Config::default(),
            tray: None,
            visible: true,
            quiet: false,
            always_on_top: true,
            autostart: false,
            base_dpi: 0,
            current_dpi: 0,
            current_physical_scale: 0,
            last_dpi_check: Instant::now(),
            last_save: Instant::now(),
            onboarding_pending: false,
            bubble_hold_until: None,
            last_tray_status: None,
            play_until: None,
            play_cooldown_until: Instant::now(),
            prank: None,
            prank_next_at: Instant::now()
                + Duration::from_secs(if std::env::var_os("DESK_PET_FAST").is_some() {
                    10
                } else {
                    150
                }),
            perch: None,
            next_perch_at: Instant::now()
                + Duration::from_secs(if std::env::var_os("DESK_PET_FAST").is_some() {
                    10
                } else {
                    180
                }),
            environment: Environment::new(),
            auto_hidden: false,
            last_fullscreen_check: Instant::now(),
            pending_tick: false,
        }
    }
}

impl ApplicationHandler<AppEvent> for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_some() {
            return;
        }
        if let Err(err) = self.start(event_loop) {
            let message = format!("DeskPet failed to start: {err:#}");
            logging::error(&message);
            show_fatal_box(&message);
            event_loop.exit();
        }
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        match event {
            WindowEvent::CloseRequested | WindowEvent::Destroyed => {
                self.save_state();
                event_loop.exit();
            }
            WindowEvent::MouseInput { state, button, .. } => {
                match (button, state) {
                    (MouseButton::Right, ElementState::Pressed) => {
                        if !self.show_context_menu() {
                            logging::warn("tray context menu unavailable");
                            if confirm_exit_without_tray() {
                                self.save_state();
                                event_loop.exit();
                            }
                        }
                    }
                    (MouseButton::Left, ElementState::Pressed) => self.pointer_down(),
                    (MouseButton::Left, ElementState::Released) => self.pointer_up(),
                    _ => {}
                }
                // Idle ticks can be slow; react to clicks immediately.
                self.pending_tick = true;
            }
            _ => {}
        }
    }

    fn user_event(&mut self, event_loop: &ActiveEventLoop, event: AppEvent) {
        match event {
            AppEvent::Menu(event) => self.handle_menu(event_loop, event.id()),
            AppEvent::Recall => self.recall_pet(),
        }
    }

    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        let now = Instant::now();
        let interval = if self.pending_tick {
            Duration::ZERO
        } else {
            self.tick_interval()
        };
        self.pending_tick = false;
        let next_tick = self.last_tick + interval;
        if now >= next_tick {
            let dt = (now - self.last_tick).as_secs_f32().clamp(0.001, 0.5);
            self.last_tick = now;
            self.tick(dt);
            event_loop.set_control_flow(ControlFlow::WaitUntil(
                Instant::now() + self.tick_interval(),
            ));
        } else {
            event_loop.set_control_flow(ControlFlow::WaitUntil(next_tick));
        }
    }

    fn exiting(&mut self, _event_loop: &ActiveEventLoop) {
        if self.pet.is_some() {
            self.save_state();
        }
    }
}

impl App {
    fn start(&mut self, event_loop: &ActiveEventLoop) -> Result<()> {
        let mut config = Config::load();
        config.scale = config.scale.clamp(3, 5);
        let pet_kind = config.pet;
        let sheet = std::rc::Rc::new(assets::load_pet(pet_kind)?);

        let work = match (config.last_x, config.last_y) {
            (Some(x), Some(y)) => system::work_area_at(x, y),
            _ => system::primary_work_area(),
        };
        let current_dpi = system::dpi_at(work.center_x() as i32, work.bottom - 2);
        let base_dpi = if config.base_dpi == 0 {
            config.base_dpi = current_dpi;
            config.save();
            current_dpi
        } else {
            config.base_dpi
        };
        let physical_scale = effective_scale(config.scale, current_dpi, base_dpi);
        let ui_scale = ui_scale(physical_scale);
        let render_factor = pet_kind.render_factor();
        let sprite_size = (
            (sheet.crop.width as f32 * physical_scale as f32 * render_factor)
                .round()
                .max(1.0) as u32,
            (sheet.crop.height as f32 * physical_scale as f32 * render_factor)
                .round()
                .max(1.0) as u32,
        );

        let bubble_bank = std::rc::Rc::new(
            BubbleBank::render(pet_kind, ui_scale).context("render speech bubbles")?,
        );
        let window_width = sprite_size.0.max(bubble_bank.max_width + 24);
        let window_height = sprite_size.1 + bubble_bank.max_height + 10;
        let window_size = (window_width, window_height);
        let sprite_offset = (
            ((window_width - sprite_size.0) / 2) as i32,
            (window_height - sprite_size.1) as i32,
        );

        let attributes = Window::default_attributes()
            .with_title("DeskPet")
            .with_decorations(false)
            .with_resizable(false)
            .with_visible(false)
            .with_transparent(false)
            .with_window_level(if config.always_on_top {
                WindowLevel::AlwaysOnTop
            } else {
                WindowLevel::Normal
            })
            .with_inner_size(PhysicalSize::new(window_width, window_height))
            .with_skip_taskbar(true);

        let window = event_loop
            .create_window(attributes)
            .context("create winit window")?;
        let hwnd = hwnd_from_window(&window)?;

        let mut layered = LayeredWindow::new(hwnd, window_width, window_height)?;
        if !config.always_on_top {
            set_always_on_top(hwnd, false)?;
        }

        let tray_icon =
            match tray::icon_from_sheet(&sheet, pet_kind.animations().idle.row, pet_kind) {
                Ok(icon) => Some(icon),
                Err(err) => {
                    logging::error(&format!("failed to create tray icon: {err:#}"));
                    None
                }
            };
        let renderer = CpuRenderer::new(sprite_size.0, sprite_size.1, std::rc::Rc::clone(&sheet))?;

        match autostart::repair_if_stale() {
            Ok(true) => logging::info("repaired stale autostart path"),
            Ok(false) => {}
            Err(err) => logging::error(&format!("failed to check autostart path: {err:#}")),
        }
        let autostart_enabled = autostart::is_enabled();
        let audio = Audio::new();
        let tray = tray_icon.and_then(|icon| {
            let state = TrayState {
                visible: true,
                scale: config.scale,
                sound: config.sound,
                volume: config.volume,
                quiet: config.quiet,
                always_on_top: config.always_on_top,
                hide_on_fullscreen: config.hide_on_fullscreen,
                mischief: config.mischief,
                perch: config.perch,
                env_aware: config.env_aware,
                autostart: autostart_enabled,
                pet: pet_kind,
                status: "摸鱼中",
                playing: false,
            };
            match Tray::new(icon, state) {
                Ok(tray) => Some(tray),
                Err(err) => {
                    logging::error(&format!("tray icon unavailable: {err:#}"));
                    None
                }
            }
        });

        let half_width = window_width as f32 * 0.5;
        let mut pet = Pet::new(work, half_width, pet_kind);
        if let Some(saved_x) = config.last_x {
            let (min_x, max_x) = pet::x_bounds(work, half_width);
            pet.x = (saved_x as f32).clamp(min_x, max_x);
        }
        pet.y = work.bottom as f32;

        let frame = pet.frame();
        let row = pet.row();
        let sprite = renderer.render_frame(frame, row)?;
        let mut canvas = Vec::new();
        compose_frame(
            &mut canvas,
            &sprite,
            sprite_size,
            sprite_offset,
            window_size,
            None,
            None,
        )?;
        layered.write_bgra(&canvas)?;

        let position = window_position(pet.x, pet.y, window_size);
        layered.present(position.0, position.1)?;
        layered.show();

        let start_position = (pet.x, pet.y);
        self.window = Some(window);
        self.layered = Some(layered);
        self.renderer = Some(renderer);
        self.pet = Some(pet);
        self.bubble_bank = Some(std::rc::Rc::clone(&bubble_bank));
        self.active_bubble = None;
        self.bubble_until = None;
        self.audio = Some(audio);
        self.canvas = canvas;
        self.sheets.insert(pet_kind, std::rc::Rc::clone(&sheet));
        self.bubbles
            .insert(pet_kind, std::rc::Rc::clone(&bubble_bank));
        self.bubble_scale = ui_scale;
        self.sheet = Some(sheet);
        self.pet_kind = pet_kind;
        self.sprite_size = sprite_size;
        self.sprite_offset = sprite_offset;
        self.window_size = window_size;
        self.last_tick = Instant::now();
        self.last_render = Some((row, frame));
        self.last_position = Some(position);
        self.last_active_bubble = None;
        self.config = config;
        self.tray = tray;
        self.visible = true;
        self.sound_enabled = self.config.sound;
        self.quiet = self.config.quiet;
        self.always_on_top = self.config.always_on_top;
        self.autostart = autostart_enabled;
        self.base_dpi = base_dpi;
        self.current_dpi = current_dpi;
        self.current_physical_scale = physical_scale;
        self.last_dpi_check = Instant::now();
        self.last_fullscreen_check = Instant::now()
            .checked_sub(Duration::from_secs(2))
            .unwrap_or_else(Instant::now);
        self.particles.set_scale(ui_scale);
        self.onboarding_pending = !self.config.onboarded;
        self.bubble_hold_until = None;
        self.last_tray_status = Some("摸鱼中");
        self.last_save = Instant::now();
        self.maybe_check_fullscreen();
        logging::info(&format!(
            "started at scale {physical_scale}, dpi {current_dpi}, position ({:.0}, {:.0})",
            start_position.0, start_position.1
        ));
        Ok(())
    }

    fn pointer_down(&mut self) {
        self.cancel_prank(Instant::now());
        let Some((cx, cy)) = system::cursor_pos() else {
            return;
        };
        if self.bubble_hit_test(cx, cy) {
            self.active_bubble = None;
            self.bubble_until = None;
            self.bubble_hold_until = None;
            return;
        }

        let Some(pet) = self.pet.as_ref() else {
            return;
        };
        let window_pos = window_position(pet.x, pet.y, self.window_size);
        if cy - window_pos.1 < self.sprite_offset.1 {
            return;
        }
        // The upper part of the sprite is the head: holding there pets the
        // character, holding anywhere else still starts a drag.
        let head = is_head_area(cy, window_pos.1, self.sprite_offset.1, self.sprite_size.1);

        let Some(pet) = self.pet.as_mut() else {
            return;
        };
        if !pet.on_pointer_down((cx as f32, cy as f32), head) {
            return;
        }
        if let Some(layered) = self.layered.as_ref() {
            unsafe {
                let _ = SetCapture(layered.hwnd());
            }
        }
    }

    fn pointer_up(&mut self) {
        let moved = self.pet.as_ref().is_some_and(Pet::is_drag_moved);
        if let Some(pet) = self.pet.as_mut() {
            pet.on_pointer_up();
        }
        unsafe {
            let _ = ReleaseCapture();
        }
        if moved {
            self.save_state();
            self.last_save = Instant::now();
        }
    }

    fn bubble_hit_test(&self, cursor_x: i32, cursor_y: i32) -> bool {
        let Some(index) = self.active_bubble else {
            return false;
        };
        let Some(bank) = self.bubble_bank.as_ref() else {
            return false;
        };
        let Some(image) = bank.images.get(index) else {
            return false;
        };
        let Some(pet) = self.pet.as_ref() else {
            return false;
        };

        let window_pos = window_position(pet.x, pet.y, self.window_size);
        let bubble_offset = (
            ((self.window_size.0 - image.width) / 2) as i32,
            (bank.max_height - image.height) as i32,
        );
        bubble_alpha_hit(image, bubble_offset, window_pos, (cursor_x, cursor_y))
    }

    fn tick(&mut self, dt: f32) {
        if !self.visible || self.auto_hidden {
            self.hidden_tick();
            return;
        }

        self.maybe_check_fullscreen();
        if self.auto_hidden {
            self.hidden_tick();
            return;
        }

        self.maybe_adjust_dpi();
        self.particles.update(dt);
        let quiet = self.quiet;
        let now = Instant::now();
        let playing = self.play_active_at(now);
        self.update_perch(now);
        let mut lost_release = false;
        let (frame, row, position, effect, bubble_request, sound_request) = {
            let Some(pet) = self.pet.as_mut() else {
                return;
            };

            let work = system::work_area_at(pet.x.round() as i32, pet.y.round() as i32);
            let half_width = self.window_size.0 as f32 * 0.5;
            let surface = self
                .perch
                .and_then(|perch| {
                    Surface::window_top(
                        perch.rect.left,
                        perch.rect.right,
                        perch.rect.top,
                        half_width,
                    )
                })
                .unwrap_or_else(|| Surface::desktop(work, half_width));
            let cursor = system::cursor_pos().map(|(x, y)| (x as f32, y as f32));
            let system_idle = system::system_idle().as_secs_f32();

            pet.update(dt, work, surface, cursor, system_idle, playing);

            // Fallback for a lost mouse-up while dragging.
            if !left_button_down() && pet.is_dragging() {
                lost_release = pet.is_drag_moved();
                pet.on_pointer_up();
                unsafe {
                    let _ = ReleaseCapture();
                }
            }

            let frame = pet.frame();
            let row = pet.row();
            let position = window_position(pet.x, pet.y, self.window_size);
            let effect = pet.effect();
            let requested_bubble = pet.take_bubble_request();
            let requested_sound = pet.take_sound_request();
            (
                frame,
                row,
                position,
                effect,
                if quiet { None } else { requested_bubble },
                requested_sound,
            )
        };
        if self.play_until.is_some_and(|until| until <= now) {
            self.play_until = None;
            if let Some(tray) = self.tray.as_ref() {
                tray.set_state(self.tray_state());
            }
        }
        if self.prank.is_some() {
            self.update_prank(now);
        } else {
            self.maybe_start_prank(now);
        }
        if self.perch.is_none() {
            self.maybe_start_perch(now);
        }

        if !self.config.env_aware {
            self.environment.set_enabled(false);
        }
        let env_ready = self.config.env_aware
            && !self.quiet
            && !self.prank_active()
            && !self.onboarding_pending
            && bubble_request.is_none()
            && self.active_bubble.is_none()
            && self.pet.as_ref().is_some_and(|pet| {
                !pet.is_dragging()
                    && !pet.is_airborne()
                    && !pet.is_dead()
                    && !pet.is_sleeping()
                    && !pet.is_in_form()
            });
        let env_signal = if env_ready {
            self.environment.update(now, system::system_idle())
        } else {
            None
        };
        if lost_release {
            self.save_state();
            self.last_save = Instant::now();
        }

        if self.onboarding_pending {
            self.onboarding_pending = false;
            self.config.onboarded = true;
            self.config.save();
            if !self.quiet && self.show_bubble(BubbleKind::Onboard, now) {
                self.bubble_hold_until = Some(now + Duration::from_secs(5));
            }
        }

        if let Some(sound) = sound_request {
            if self.sound_enabled
                && let Some(audio) = self.audio.as_ref()
            {
                audio.play(sound, self.volume_factor(), self.pet_kind);
            }
            self.spawn_particles_for_sound(sound);
        }

        let env_shown = if let Some(signal) = env_signal {
            logging::info(&format!("environment signal: {signal:?}"));
            let kind = match signal {
                EnvSignal::Cpu => BubbleKind::EnvCpu,
                EnvSignal::Battery => BubbleKind::EnvBattery,
                EnvSignal::Tired => BubbleKind::EnvTired,
            };
            self.show_bubble(kind, now)
        } else {
            false
        };

        if !env_shown && let Some(kind) = bubble_request {
            let held = self
                .bubble_hold_until
                .map(|until| until > now)
                .unwrap_or(false);
            if !held {
                let kind = self.night_aware_kind(kind);
                self.show_bubble(kind, now);
            }
        }

        let sleeping = self.pet.as_ref().map(Pet::is_sleeping).unwrap_or(false);
        if sleeping {
            if self.last_zzz.elapsed() >= Duration::from_millis(1100) {
                let (cx, head, _) = self.particle_anchors();
                self.particles
                    .spawn_burst(ParticleKind::Zzz, cx + 18.0, head, 1);
                self.last_zzz = now;
            }
        } else {
            self.last_zzz = now;
        }
        if let Some(until) = self.bubble_until
            && until <= now
        {
            self.active_bubble = None;
            self.bubble_until = None;
        }

        let bubble_changed = self.active_bubble != self.last_active_bubble;
        let particles_active = !self.particles.is_empty();
        let particles_changed = particles_active || self.last_particles_active;
        let frame_changed = self.last_render != Some((row, frame))
            || self.last_effect != effect
            || bubble_changed
            || particles_changed;
        let position_changed = self.last_position != Some(position);

        if frame_changed || position_changed {
            let rendered = if frame_changed {
                self.render_pixels(frame, row, position, effect)
            } else if let Some(layered) = self.layered.as_mut() {
                match layered.present(position.0, position.1) {
                    Ok(()) => true,
                    Err(err) => {
                        logging::error(&format!("failed to present pet frame: {err:#}"));
                        false
                    }
                }
            } else {
                false
            };

            if rendered {
                self.last_render = Some((row, frame));
                self.last_effect = effect;
                self.last_position = Some(position);
                self.last_active_bubble = self.active_bubble;
                self.last_particles_active = particles_active;
            }
        }

        if self.last_save.elapsed() >= SAVE_INTERVAL {
            self.save_state();
            self.last_save = Instant::now();
        }
        self.refresh_tray_status();
    }

    fn hidden_tick(&mut self) {
        self.maybe_check_fullscreen();
        self.maybe_adjust_dpi();
        self.particles.clear();
        self.active_bubble = None;
        self.bubble_until = None;
        self.bubble_hold_until = None;
        self.play_until = None;
        self.prank = None;
        self.perch = None;

        if self.last_save.elapsed() >= SAVE_INTERVAL {
            self.save_state();
            self.last_save = Instant::now();
        }
        self.refresh_tray_status();
    }

    fn tick_interval(&self) -> Duration {
        if !self.visible || self.auto_hidden {
            return HIDDEN_TICK;
        }
        if self.perch_active() {
            return Duration::from_millis(50);
        }
        if self.play_active() || self.prank_active() {
            return TICK;
        }
        if let Some(pet) = self.pet.as_ref()
            && (pet.is_dragging()
                || pet.is_walking()
                || pet.is_playing()
                || pet.is_acting()
                || pet.is_in_form()
                || pet.is_airborne()
                || !self.particles.is_empty())
        {
            return TICK;
        }
        if let Some(pet) = self.pet.as_ref() {
            return pet.next_wake();
        }
        Duration::from_millis(50)
    }

    fn render_pixels(
        &mut self,
        frame: u32,
        row: u32,
        position: (i32, i32),
        effect: SpriteEffect,
    ) -> bool {
        let sprite_size = self.sprite_size;
        let sprite_offset = self.sprite_offset;
        let window_size = self.window_size;
        let bubble = self.active_bubble.and_then(|index| {
            let bank = self.bubble_bank.as_ref()?;
            let image = bank.images.get(index)?;
            let x = ((window_size.0 - image.width) / 2) as i32;
            let y = (bank.max_height - image.height) as i32;
            Some((image, (x, y)))
        });

        let Some(renderer) = self.renderer.as_ref() else {
            return false;
        };
        let Some(layered) = self.layered.as_mut() else {
            return false;
        };

        let sprite = match renderer.render_frame(frame, row) {
            Ok(sprite) => sprite,
            Err(err) => {
                logging::error(&format!("failed to render pet frame: {err:#}"));
                return false;
            }
        };
        let transformed = if effect.is_identity() {
            None
        } else {
            Some(apply_effect(&sprite, sprite_size.0, sprite_size.1, effect))
        };
        let sprite: &[u8] = transformed.as_deref().unwrap_or(&sprite);
        if let Err(err) = compose_frame(
            &mut self.canvas,
            sprite,
            sprite_size,
            sprite_offset,
            window_size,
            bubble,
            Some(&self.particles),
        ) {
            logging::error(&format!("failed to compose pet frame: {err:#}"));
            return false;
        }
        if let Err(err) = layered.write_bgra(&self.canvas) {
            logging::error(&format!("failed to upload pet frame: {err:#}"));
            return false;
        }
        if let Err(err) = layered.present(position.0, position.1) {
            logging::error(&format!("failed to present pet frame: {err:#}"));
            return false;
        }
        true
    }

    fn tray_state(&self) -> TrayState {
        TrayState {
            visible: self.visible,
            scale: self.config.scale,
            sound: self.sound_enabled,
            volume: self.config.volume,
            quiet: self.quiet,
            always_on_top: self.always_on_top,
            hide_on_fullscreen: self.config.hide_on_fullscreen,
            mischief: self.config.mischief,
            perch: self.config.perch,
            env_aware: self.config.env_aware,
            autostart: self.autostart,
            pet: self.pet_kind,
            status: self.pet_status(),
            playing: self.play_active(),
        }
    }

    fn play_active(&self) -> bool {
        self.play_active_at(Instant::now())
    }

    fn play_active_at(&self, now: Instant) -> bool {
        self.play_until.is_some_and(|until| until > now)
    }

    fn pet_status(&self) -> &'static str {
        if !self.visible {
            return "已隐藏";
        }
        if self.auto_hidden {
            return "全屏让位";
        }
        let Some(pet) = self.pet.as_ref() else {
            return "启动中";
        };
        if pet.is_dragging() {
            "被绑架中"
        } else if pet.is_dead() {
            "装死中"
        } else if pet.is_airborne() {
            "飞行中"
        } else if self.play_active() {
            "陪玩中"
        } else if self.prank_active() {
            "捣蛋中"
        } else if pet.is_acting() {
            "整活中"
        } else if pet.is_in_form() {
            "变身中"
        } else if self.perch_active() || pet.is_leaping() {
            "爬窗中"
        } else if pet.is_sleeping() {
            "睡觉中"
        } else if pet.is_walking() {
            "巡逻中"
        } else {
            "摸鱼中"
        }
    }

    fn refresh_tray_status(&mut self) {
        let status = self.pet_status();
        if self.last_tray_status == Some(status) {
            return;
        }
        self.last_tray_status = Some(status);
        if let Some(tray) = self.tray.as_ref() {
            tray.set_status(self.pet_kind, status);
        }
    }

    fn show_context_menu(&mut self) -> bool {
        let Some(hwnd) = self.layered.as_ref().map(|layered| layered.hwnd()) else {
            return false;
        };
        let Some(tray) = self.tray.as_ref() else {
            return false;
        };
        tray.show_context_menu(hwnd.0 as isize);
        true
    }

    fn handle_menu(&mut self, event_loop: &ActiveEventLoop, id: &MenuId) {
        let Some(action) = self.tray.as_ref().and_then(|tray| tray.action_for(id)) else {
            return;
        };

        match action {
            TrayAction::ToggleVisible => {
                self.visible = !self.visible;
                if self.visible {
                    self.auto_hidden = self.fullscreen_now();
                    self.last_fullscreen_check = Instant::now();
                } else {
                    self.play_until = None;
                    self.prank = None;
                    self.perch = None;
                    self.auto_hidden = false;
                }
                let show = self.visible && !self.auto_hidden;
                if let Some(layered) = self.layered.as_mut() {
                    if show {
                        layered.show();
                    } else {
                        layered.hide();
                    }
                }
                if show {
                    self.last_tick = Instant::now();
                    self.last_dpi_check = Instant::now()
                        .checked_sub(Duration::from_secs(2))
                        .unwrap_or_else(Instant::now);
                    self.last_render = None;
                    self.last_position = None;
                    self.last_active_bubble = None;
                    self.last_particles_active = false;
                    self.particles.clear();
                    self.active_bubble = None;
                    self.bubble_until = None;
                    self.bubble_hold_until = None;
                }
                self.save_state();
                self.last_save = Instant::now();
            }
            TrayAction::SetSize(scale) => {
                if scale != self.config.scale {
                    let physical = effective_scale(scale, self.current_dpi, self.base_dpi);
                    match self.apply_physical_scale(physical) {
                        Ok(()) => {
                            self.config.scale = scale;
                            self.config.save();
                        }
                        Err(err) => logging::error(&format!("failed to resize pet: {err:#}")),
                    }
                }
            }
            TrayAction::SelectPet(kind) => {
                if kind != self.pet_kind {
                    match self.apply_pet_kind(kind) {
                        Ok(()) => {
                            self.config.pet = kind;
                            self.config.save();
                            logging::info(&format!("switched pet to {}", kind.label()));
                        }
                        Err(err) => logging::error(&format!("failed to switch pet: {err:#}")),
                    }
                }
            }
            TrayAction::ToggleSound => {
                self.sound_enabled = !self.sound_enabled;
                self.config.sound = self.sound_enabled;
                self.config.save();
                if self.sound_enabled
                    && let Some(audio) = self.audio.as_ref()
                {
                    audio.play(Sound::Speak, self.volume_factor(), self.pet_kind);
                }
            }
            TrayAction::SetVolume(volume) => {
                if volume != self.config.volume {
                    self.config.volume = volume;
                    self.config.save();
                    if self.sound_enabled
                        && let Some(audio) = self.audio.as_ref()
                    {
                        audio.play(Sound::Speak, self.volume_factor(), self.pet_kind);
                    }
                }
            }
            TrayAction::ToggleQuiet => {
                self.quiet = !self.quiet;
                self.config.quiet = self.quiet;
                if self.quiet {
                    self.active_bubble = None;
                    self.bubble_until = None;
                }
                self.config.save();
            }
            TrayAction::ToggleAlwaysOnTop => {
                let next = !self.always_on_top;
                let Some(layered) = self.layered.as_ref() else {
                    logging::error("cannot toggle always-on-top: window unavailable");
                    return;
                };
                match set_always_on_top(layered.hwnd(), next) {
                    Ok(()) => {
                        self.always_on_top = next;
                        self.config.always_on_top = next;
                        self.config.save();
                    }
                    Err(err) => {
                        logging::error(&format!("failed to toggle always-on-top: {err:#}"));
                    }
                }
            }
            TrayAction::ToggleFullscreenHide => {
                self.config.hide_on_fullscreen = !self.config.hide_on_fullscreen;
                self.config.save();
                if !self.config.hide_on_fullscreen {
                    if self.auto_hidden {
                        self.set_auto_hidden(false);
                    }
                } else {
                    self.last_fullscreen_check = Instant::now()
                        .checked_sub(Duration::from_secs(2))
                        .unwrap_or_else(Instant::now);
                    self.maybe_check_fullscreen();
                }
            }
            TrayAction::ToggleMischief => {
                self.config.mischief = !self.config.mischief;
                if !self.config.mischief {
                    self.cancel_prank(Instant::now());
                }
                self.config.save();
            }
            TrayAction::TogglePerch => {
                self.config.perch = !self.config.perch;
                if !self.config.perch && self.perch.is_some() {
                    self.detach_perch(Instant::now());
                }
                self.config.save();
            }
            TrayAction::ToggleEnvAware => {
                self.config.env_aware = !self.config.env_aware;
                self.environment.set_enabled(self.config.env_aware);
                self.config.save();
            }
            TrayAction::ToggleAutostart => {
                let enabled = !autostart::is_enabled();
                match autostart::set_enabled(enabled) {
                    Ok(()) => {
                        self.autostart = autostart::is_enabled();
                        logging::info(&format!("autostart enabled={enabled}"));
                    }
                    Err(err) => {
                        self.autostart = autostart::is_enabled();
                        logging::error(&format!("failed to update autostart: {err:#}"));
                    }
                }
            }
            TrayAction::OpenConfigDir => {
                let dir = config::config_dir();
                if let Err(err) = std::fs::create_dir_all(&dir) {
                    logging::warn(&format!("failed to create config dir: {err:#}"));
                }
                match std::process::Command::new("explorer.exe").arg(&dir).spawn() {
                    Ok(_) => logging::info(&format!("opened config dir {}", dir.display())),
                    Err(err) => logging::warn(&format!("failed to open config dir: {err:#}")),
                }
            }
            TrayAction::About => self.show_about_box(),
            TrayAction::Play => self.toggle_play(),
            TrayAction::Quit => {
                self.save_state();
                event_loop.exit();
                return;
            }
        }

        let state = self.tray_state();
        if let Some(tray) = self.tray.as_ref() {
            tray.set_state(state);
        }
        self.last_tray_status = Some(state.status);
        self.pending_tick = true;
    }

    fn recall_pet(&mut self) {
        let work = system::primary_work_area();
        if let Some(pet) = self.pet.as_mut() {
            pet.recall(work);
        }
        if !self.visible {
            self.visible = true;
        }
        self.auto_hidden = self.fullscreen_now();
        if let Some(layered) = self.layered.as_mut() {
            if self.visible && !self.auto_hidden {
                layered.show();
            } else {
                layered.hide();
            }
        }
        self.last_fullscreen_check = Instant::now();
        self.particles.clear();
        self.active_bubble = None;
        self.bubble_until = None;
        self.bubble_hold_until = None;
        self.play_until = None;
        self.prank = None;
        self.perch = None;
        self.last_tick = Instant::now();
        self.last_dpi_check = Instant::now()
            .checked_sub(Duration::from_secs(2))
            .unwrap_or_else(Instant::now);
        self.last_render = None;
        self.last_position = None;
        self.last_active_bubble = None;
        self.last_particles_active = false;
        self.save_state();
        self.last_save = Instant::now();
        if let Some(tray) = self.tray.as_ref() {
            tray.set_state(self.tray_state());
        }
        let state = self.tray_state();
        self.last_tray_status = Some(state.status);
    }

    fn fullscreen_now(&self) -> bool {
        if !self.config.hide_on_fullscreen {
            return false;
        }
        let Some(pet) = self.pet.as_ref() else {
            return false;
        };
        let Some(layered) = self.layered.as_ref() else {
            return false;
        };
        system::foreground_is_fullscreen_at(
            pet.x.round() as i32,
            (pet.y - 2.0).round() as i32,
            layered.hwnd().0 as isize,
        )
    }

    /// Hide the pet without touching the user's own show/hide preference, so a
    /// fullscreen app never makes the pet "pop back" after the app closes.
    fn set_auto_hidden(&mut self, hidden: bool) {
        if hidden == self.auto_hidden {
            return;
        }
        self.auto_hidden = hidden;

        if hidden {
            if let Some(layered) = self.layered.as_mut() {
                layered.hide();
            }
            self.play_until = None;
            self.prank = None;
            self.perch = None;
            self.particles.clear();
            self.active_bubble = None;
            self.bubble_until = None;
            self.bubble_hold_until = None;
            logging::info("pet hidden while a fullscreen app is in the foreground");
        } else {
            if self.visible
                && let Some(layered) = self.layered.as_mut()
            {
                layered.show();
            }
            self.last_render = None;
            self.last_position = None;
            self.last_active_bubble = None;
            self.last_particles_active = false;
            self.last_tick = Instant::now();
            logging::info("pet restored after fullscreen");
        }

        let state = self.tray_state();
        if let Some(tray) = self.tray.as_ref() {
            tray.set_state(state);
        }
        self.last_tray_status = Some(state.status);
    }

    fn maybe_check_fullscreen(&mut self) {
        if self.last_fullscreen_check.elapsed() < Duration::from_millis(1000) {
            return;
        }
        self.last_fullscreen_check = Instant::now();

        if !self.visible {
            return;
        }
        if !self.config.hide_on_fullscreen {
            if self.auto_hidden {
                self.set_auto_hidden(false);
            }
            return;
        }
        // Do not yank the pet away from the mouse mid-drag.
        if self.pet.as_ref().is_some_and(Pet::is_dragging) {
            return;
        }

        let fullscreen = self.fullscreen_now();
        if fullscreen && self.visible && !self.auto_hidden {
            self.set_auto_hidden(true);
        } else if !fullscreen && self.auto_hidden {
            self.set_auto_hidden(false);
        }
    }

    fn maybe_adjust_dpi(&mut self) {
        if self.last_dpi_check.elapsed() < Duration::from_millis(1000) {
            return;
        }
        self.last_dpi_check = Instant::now();

        let Some(pet) = self.pet.as_ref() else {
            return;
        };
        if pet.is_dragging() || pet.is_airborne() {
            return;
        }
        let dpi = system::dpi_at(pet.x.round() as i32, pet.y.round() as i32);
        if dpi == self.current_dpi {
            return;
        }

        let physical = effective_scale(self.config.scale, dpi, self.base_dpi);
        if physical == self.current_physical_scale {
            self.current_dpi = dpi;
            return;
        }

        let previous_dpi = self.current_dpi;
        match self.apply_physical_scale(physical) {
            Ok(()) => self.current_dpi = dpi,
            Err(err) => {
                self.current_dpi = previous_dpi;
                logging::error(&format!("failed to adapt to DPI {dpi}: {err:#}"));
            }
        }
    }

    fn apply_physical_scale(&mut self, scale: u32) -> Result<()> {
        self.rebuild_layout(self.pet_kind, scale)
    }

    fn apply_pet_kind(&mut self, kind: PetKind) -> Result<()> {
        let scale = self.current_physical_scale.max(1);
        self.rebuild_layout(kind, scale)
    }

    fn rebuild_layout(&mut self, kind: PetKind, scale: u32) -> Result<()> {
        if self.window.is_none() || self.layered.is_none() {
            bail!("pet window is not ready");
        }
        self.perch = None;
        let scale = scale.clamp(1, 10);
        let ui_scale = ui_scale(scale);
        if (self.bubble_scale - ui_scale).abs() > 0.001 {
            self.bubbles.clear();
            self.bubble_scale = ui_scale;
        }
        let same_kind = kind == self.pet_kind;
        let sheet = if let Some(sheet) = self.sheets.get(&kind) {
            std::rc::Rc::clone(sheet)
        } else {
            let sheet = std::rc::Rc::new(assets::load_pet(kind)?);
            self.sheets.insert(kind, std::rc::Rc::clone(&sheet));
            sheet
        };
        let new_bank = if let Some(bank) = self.bubbles.get(&kind)
            && (bank.font_scale - ui_scale).abs() < 0.001
        {
            std::rc::Rc::clone(bank)
        } else {
            let bank = std::rc::Rc::new(
                BubbleBank::render(kind, ui_scale).context("render speech bubbles")?,
            );
            self.bubbles.insert(kind, std::rc::Rc::clone(&bank));
            bank
        };
        let (bank_width, bank_height) = (new_bank.max_width, new_bank.max_height);

        let render_factor = kind.render_factor();
        let sprite_size = (
            (sheet.crop.width as f32 * scale as f32 * render_factor)
                .round()
                .max(1.0) as u32,
            (sheet.crop.height as f32 * scale as f32 * render_factor)
                .round()
                .max(1.0) as u32,
        );
        let window_width = sprite_size.0.max(bank_width + 24);
        let window_height = sprite_size.1 + bank_height + 10;
        let window_size = (window_width, window_height);
        let sprite_offset = (
            ((window_width - sprite_size.0) / 2) as i32,
            (window_height - sprite_size.1) as i32,
        );

        // Build the new renderer first: if this fails, the old layout is untouched.
        let renderer = CpuRenderer::new(sprite_size.0, sprite_size.1, std::rc::Rc::clone(&sheet))?;

        if let Some(layered) = self.layered.as_mut() {
            // LayeredWindow::resize leaves the previous DIB in place on failure.
            layered.resize(window_width, window_height)?;
        }
        if let Some(window) = self.window.as_ref() {
            let _ = window.request_inner_size(PhysicalSize::new(window_width, window_height));
        }

        self.renderer = Some(renderer);
        self.sheet = Some(std::rc::Rc::clone(&sheet));
        self.bubble_bank = Some(std::rc::Rc::clone(&new_bank));
        self.sprite_size = sprite_size;
        self.sprite_offset = sprite_offset;
        self.window_size = window_size;
        self.current_physical_scale = scale;
        self.pet_kind = kind;
        self.particles.set_scale(ui_scale);
        self.particles.clear();

        if !same_kind {
            if let Some(pet) = self.pet.as_mut() {
                pet.set_profile(kind);
            }
            self.active_bubble = None;
            self.bubble_until = None;
            self.bubble_hold_until = None;
            if let Some(tray) = self.tray.as_ref() {
                match tray::icon_from_sheet(&sheet, kind.animations().idle.row, kind) {
                    Ok(icon) => tray.set_icon(icon),
                    Err(err) => {
                        logging::warn(&format!("failed to update tray icon: {err:#}"));
                    }
                }
            }
        }

        if let Some(pet) = self.pet.as_mut() {
            let half = window_width as f32 * 0.5;
            pet.set_half_width(half);
            let work = system::work_area_at(pet.x.round() as i32, pet.y.round() as i32);
            let (min_x, max_x) = pet::x_bounds(work, half);
            pet.x = pet.x.clamp(min_x, max_x);
            pet.y = work.bottom as f32;
        }

        self.last_render = None;
        self.last_position = None;
        self.last_active_bubble = None;
        self.last_particles_active = false;

        let (frame, row, position) = {
            let Some(pet) = self.pet.as_ref() else {
                return Ok(());
            };
            (
                pet.frame(),
                pet.row(),
                window_position(pet.x, pet.y, window_size),
            )
        };
        if self.render_pixels(frame, row, position, SpriteEffect::default()) {
            self.last_render = Some((row, frame));
            self.last_position = Some(position);
            self.last_active_bubble = self.active_bubble;
        }
        Ok(())
    }

    fn night_aware_kind(&self, kind: BubbleKind) -> BubbleKind {
        let hour = system::local_hour();
        if (0..5).contains(&hour)
            && matches!(
                kind,
                BubbleKind::Moonwalk | BubbleKind::Idle | BubbleKind::Cheeky | BubbleKind::Flirty
            )
            && fastrand::f32() < 0.35
        {
            BubbleKind::Night
        } else {
            kind
        }
    }

    fn toggle_play(&mut self) {
        let now = Instant::now();
        if self.play_active_at(now) {
            self.play_until = None;
            logging::info("play session stopped");
        } else if now < self.play_cooldown_until {
            logging::info("play session requested during cooldown");
            return;
        } else {
            if !self.visible {
                self.visible = true;
                if let Some(layered) = self.layered.as_mut() {
                    layered.show();
                }
                self.last_position = None;
            }
            self.play_until = Some(now + PLAY_DURATION);
            self.play_cooldown_until = now + PLAY_DURATION + PLAY_COOLDOWN;
            self.prank = None;
            if self.perch.is_some() {
                self.detach_perch(now);
            }
            self.last_render = None;
            self.last_tick = now;
            logging::info("play session started");
        }

        let state = self.tray_state();
        if let Some(tray) = self.tray.as_ref() {
            tray.set_state(state);
        }
        self.last_tray_status = Some(state.status);
    }

    fn prank_active(&self) -> bool {
        self.prank.is_some()
    }

    fn cancel_prank(&mut self, now: Instant) {
        if self.prank.take().is_some() {
            self.prank_next_at = now + Duration::from_secs(240);
            logging::info("mischief prank cancelled");
        }
    }

    fn maybe_start_prank(&mut self, now: Instant) {
        if !self.config.mischief
            || self.auto_hidden
            || !self.visible
            || self.prank.is_some()
            || self.perch.is_some()
        {
            return;
        }
        let prank_idle = if std::env::var_os("DESK_PET_FAST").is_some() {
            3
        } else {
            90
        };
        if now < self.prank_next_at || system::system_idle() < Duration::from_secs(prank_idle) {
            return;
        }
        let Some((cursor_x, cursor_y)) = system::cursor_pos() else {
            return;
        };
        let Some(pet) = self.pet.as_ref() else {
            return;
        };
        if !pet.is_idle() {
            return;
        }
        let work = system::work_area_at(pet.x.round() as i32, pet.y.round() as i32);
        if cursor_x < work.left
            || cursor_x > work.right
            || cursor_y < work.top
            || cursor_y > work.bottom
        {
            return;
        }
        let horizontal = (pet.x - cursor_x as f32).abs();
        if horizontal > 600.0 {
            return;
        }
        let kind = if cursor_y >= work.bottom - 100 && horizontal <= 200.0 {
            PrankKind::Sit
        } else {
            PrankKind::Tug
        };
        if let Some(pet) = self.pet.as_mut() {
            pet.walk_toward(cursor_x as f32);
        }
        self.prank = Some(PrankState {
            kind,
            until: now + Duration::from_secs(4),
            tug_at: now + Duration::from_millis(1400),
            tug_left: 96.0,
            commanded: None,
        });
        self.prank_next_at = now + Duration::from_secs(240);
        if self.sound_enabled
            && let Some(audio) = self.audio.as_ref()
        {
            let sound = if kind == PrankKind::Tug {
                Sound::Scratch
            } else {
                Sound::Speak
            };
            audio.play(sound, self.volume_factor(), self.pet_kind);
        }
        if !self.quiet {
            self.show_bubble(BubbleKind::Prank, now);
        }
        logging::info("mischief prank started");
    }

    fn update_prank(&mut self, now: Instant) {
        let Some(mut prank) = self.prank.take() else {
            return;
        };
        let mut cancel = left_button_down() || system::system_idle() < Duration::from_secs(1);
        if let Some(pet) = self.pet.as_ref() {
            if pet.is_dragging()
                || pet.is_playing()
                || pet.is_sleeping()
                || pet.is_acting()
                || pet.is_in_form()
            {
                cancel = true;
            }
        } else {
            cancel = true;
        }

        if cancel {
            self.cancel_prank(now);
            return;
        }

        if now >= prank.until {
            self.prank_next_at = now + Duration::from_secs(240);
            return;
        }

        if prank.kind == PrankKind::Tug && now >= prank.tug_at && prank.tug_left > 0.0 {
            let Some((cursor_x, cursor_y)) = system::cursor_pos() else {
                self.cancel_prank(now);
                return;
            };
            if let Some((last_x, last_y)) = prank.commanded
                && ((cursor_x - last_x).abs() > 4 || (cursor_y - last_y).abs() > 4)
            {
                self.cancel_prank(now);
                return;
            }

            let Some(pet) = self.pet.as_ref() else {
                self.cancel_prank(now);
                return;
            };
            let work = system::work_area_at(pet.x.round() as i32, pet.y.round() as i32);
            let target_x = pet.x.round() as i32;
            let target_y = (work.bottom - 24).max(work.top);
            let dx = target_x - cursor_x;
            let dy = target_y - cursor_y;
            let distance = ((dx * dx + dy * dy) as f32).sqrt();
            let step = prank_tug_step(distance, prank.tug_left);
            if step <= 0.0 {
                prank.tug_left = 0.0;
            } else {
                let next_x = cursor_x + (dx as f32 / distance * step).round() as i32;
                let next_y = cursor_y + (dy as f32 / distance * step).round() as i32;
                if !system::set_cursor_pos(next_x, next_y) {
                    self.cancel_prank(now);
                    return;
                }
                prank.tug_left -= step;
                prank.commanded = Some((next_x, next_y));
                prank.tug_at = now + Duration::from_millis(50);
            }
        }

        self.prank = Some(prank);
    }

    fn perch_active(&self) -> bool {
        self.perch.is_some()
    }

    fn clear_perch(&mut self, now: Instant) {
        self.perch = None;
        self.next_perch_at = now + Duration::from_secs(240);
    }

    fn detach_perch(&mut self, now: Instant) {
        if let Some(pet) = self.pet.as_mut() {
            let work = system::work_area_at(pet.x.round() as i32, pet.y.round() as i32);
            pet.detach_to_desktop(work);
        }
        self.perch = None;
        self.next_perch_at = now + Duration::from_secs(240);
        logging::info("pet dropped from window perch");
    }

    fn maybe_start_perch(&mut self, now: Instant) {
        let half_width = self.window_size.0 as f32 * 0.5;
        if !self.config.perch
            || self.auto_hidden
            || !self.visible
            || self.perch.is_some()
            || self.prank_active()
            || self.play_active()
            || now < self.next_perch_at
            || system::system_idle() > Duration::from_secs(60)
        {
            return;
        }
        let Some(pet) = self.pet.as_ref() else {
            return;
        };
        if !pet.is_idle() {
            return;
        }
        let Some(layered) = self.layered.as_ref() else {
            return;
        };
        let window = system::foreground_window_for_perch(
            layered.hwnd().0 as isize,
            std::process::id(),
            self.window_size.0,
            self.window_size.1,
        );
        let Some(window) = window else {
            return;
        };
        let pet_x = pet.x.round() as i32;
        let pet_y = pet.y.round() as i32;
        if pet_x < window.monitor_left
            || pet_x > window.monitor_right
            || pet_y < window.monitor_top
            || pet_y > window.monitor_bottom
        {
            return;
        }
        if system::dpi_at((window.left + window.right) / 2, window.top + 2) != self.current_dpi {
            return;
        }
        let Some(surface) = Surface::window_top(window.left, window.right, window.top, half_width)
        else {
            return;
        };
        let target_x = (window.left + window.right) as f32 * 0.5;
        if let Some(pet) = self.pet.as_mut() {
            pet.begin_leap(surface, target_x);
        }
        self.perch = Some(PerchState {
            hwnd: window.hwnd,
            rect: window,
            until: now + Duration::from_secs(12),
        });
        self.next_perch_at = now + Duration::from_secs(300);
        if !self.quiet {
            self.show_bubble(BubbleKind::Perch, now);
        }
        logging::info("pet leaping onto a window perch");
    }

    fn update_perch(&mut self, now: Instant) {
        let Some(perch) = self.perch else {
            return;
        };
        if !self.config.perch || !self.visible || self.auto_hidden {
            self.detach_perch(now);
            return;
        }
        if let Some(pet) = self.pet.as_ref()
            && ((pet.is_dragging() && pet.is_drag_moved())
                || pet.is_playing()
                || pet.is_airborne() && !pet.is_leaping())
        {
            self.clear_perch(now);
            return;
        }
        if now >= perch.until {
            self.detach_perch(now);
            return;
        }
        let Some(layered) = self.layered.as_ref() else {
            self.clear_perch(now);
            return;
        };
        let Some(window) = system::foreground_window_for_perch(
            layered.hwnd().0 as isize,
            std::process::id(),
            self.window_size.0,
            self.window_size.1,
        ) else {
            self.detach_perch(now);
            return;
        };
        if window.hwnd != perch.hwnd {
            self.detach_perch(now);
            return;
        }

        let dx = window.left - perch.rect.left;
        let dy = window.top - perch.rect.top;
        if dx.abs() > 300 || dy.abs() > 300 {
            self.detach_perch(now);
            return;
        }
        let Some(surface) = Surface::window_top(
            window.left,
            window.right,
            window.top,
            self.window_size.0 as f32 * 0.5,
        ) else {
            self.detach_perch(now);
            return;
        };
        if let Some(pet) = self.pet.as_mut() {
            pet.x += dx as f32;
            let (min_x, max_x) = surface.bounds();
            pet.x = pet.x.clamp(min_x, max_x);
        }
        self.perch = Some(PerchState {
            hwnd: window.hwnd,
            rect: window,
            until: perch.until,
        });
    }

    fn particle_anchors(&self) -> (f32, f32, f32) {
        particle_anchors_for(self.window_size, self.sprite_offset, self.sprite_size)
    }

    fn show_bubble(&mut self, kind: BubbleKind, now: Instant) -> bool {
        let index = {
            let Some(bank) = self.bubble_bank.as_ref() else {
                return false;
            };
            bank.random_for(kind)
        };
        let Some(index) = index else {
            return false;
        };

        self.active_bubble = Some(index);
        self.bubble_until = Some(now + Duration::from_secs_f32(kind.duration_secs()));
        self.spawn_particles_for_bubble(kind);
        if self.sound_enabled
            && matches!(
                kind,
                BubbleKind::Moonwalk | BubbleKind::Night | BubbleKind::Onboard
            )
            && let Some(audio) = self.audio.as_ref()
        {
            audio.play(Sound::Speak, self.volume_factor(), self.pet_kind);
        }
        true
    }

    fn spawn_particles_for_bubble(&mut self, kind: BubbleKind) {
        let (cx, head, feet) = self.particle_anchors();
        match kind {
            BubbleKind::Flirty => self.particles.spawn_burst(ParticleKind::Heart, cx, head, 5),
            BubbleKind::Cheeky | BubbleKind::Moonwalk | BubbleKind::Night | BubbleKind::Onboard => {
                self.particles.spawn_burst(ParticleKind::Star, cx, head, 4);
            }
            BubbleKind::Poke | BubbleKind::Idle => {
                self.particles.spawn_burst(ParticleKind::Star, cx, head, 2);
            }
            BubbleKind::Angry => self.particles.spawn_burst(ParticleKind::Anger, cx, head, 4),
            BubbleKind::Drag | BubbleKind::Fall => {
                self.particles.spawn_burst(ParticleKind::Sweat, cx, head, 3);
            }
            BubbleKind::Sleep => self.particles.spawn_burst(ParticleKind::Zzz, cx, head, 1),
            BubbleKind::Dead => {
                self.particles.spawn_burst(ParticleKind::Dust, cx, feet, 5);
            }
            BubbleKind::Pet => self.particles.spawn_burst(ParticleKind::Heart, cx, head, 6),
            BubbleKind::Play => self.particles.spawn_burst(ParticleKind::Star, cx, head, 3),
            BubbleKind::Act | BubbleKind::Form | BubbleKind::Perch => {
                self.particles.spawn_burst(ParticleKind::Star, cx, head, 3);
            }
            BubbleKind::Prank => self.particles.spawn_burst(ParticleKind::Star, cx, head, 3),
            BubbleKind::EnvCpu => self.particles.spawn_burst(ParticleKind::Anger, cx, head, 3),
            BubbleKind::EnvBattery => {
                self.particles.spawn_burst(ParticleKind::Sweat, cx, head, 2);
            }
            BubbleKind::EnvTired => self.particles.spawn_burst(ParticleKind::Zzz, cx, head, 1),
        }
    }

    fn spawn_particles_for_sound(&mut self, sound: Sound) {
        let (cx, head, feet) = self.particle_anchors();
        match sound {
            Sound::Grab => self.particles.spawn_burst(ParticleKind::Sweat, cx, head, 2),
            Sound::Land => {
                self.particles.spawn_burst(ParticleKind::Dust, cx, feet, 6);
            }
            Sound::Fling => self.particles.spawn_burst(ParticleKind::Sweat, cx, head, 3),
            _ => {}
        }
    }

    fn volume_factor(&self) -> f32 {
        match self.config.volume {
            0 => 0.35,
            2 => 1.0,
            _ => 0.7,
        }
    }

    fn save_state(&mut self) {
        if let Some(pet) = self.pet.as_ref() {
            self.config.last_x = Some(pet.x.round() as i32);
            self.config.last_y = Some(pet.y.round() as i32);
        }
        self.config.quiet = self.quiet;
        self.config.sound = self.sound_enabled;
        self.config.always_on_top = self.always_on_top;
        self.config.save();
    }

    fn show_about_box(&self) {
        show_about_box_text(&about_text());
    }
}

fn compose_frame(
    out: &mut Vec<u8>,
    sprite: &[u8],
    sprite_size: (u32, u32),
    sprite_offset: (i32, i32),
    window_size: (u32, u32),
    bubble: Option<(&BubbleImage, (i32, i32))>,
    particles: Option<&Particles>,
) -> Result<()> {
    let (window_w, window_h) = window_size;
    if window_w == 0 || window_h == 0 {
        bail!("window size is zero");
    }
    let (sprite_w, sprite_h) = sprite_size;
    let (offset_x, offset_y) = sprite_offset;
    if offset_x < 0 || offset_y < 0 {
        bail!("sprite offset is negative");
    }
    if offset_x as u32 + sprite_w > window_w || offset_y as u32 + sprite_h > window_h {
        bail!("sprite does not fit the window");
    }
    let sprite_len = (sprite_w as usize)
        .checked_mul(sprite_h as usize)
        .and_then(|value| value.checked_mul(4))
        .ok_or_else(|| anyhow::anyhow!("sprite size overflow"))?;
    if sprite.len() != sprite_len {
        bail!(
            "sprite buffer size mismatch: got {}, expected {sprite_len}",
            sprite.len()
        );
    }
    let canvas_len = (window_w as usize)
        .checked_mul(window_h as usize)
        .and_then(|value| value.checked_mul(4))
        .ok_or_else(|| anyhow::anyhow!("window buffer size overflow"))?;
    out.clear();
    out.resize(canvas_len, 0);

    let row_len = sprite_w as usize * 4;
    for y in 0..sprite_h {
        let src_start = y as usize * row_len;
        let dst_start =
            ((offset_y as u32 + y) as usize * window_w as usize + offset_x as usize) * 4;
        let dst_end = dst_start + row_len;
        let Some(dst) = out.get_mut(dst_start..dst_end) else {
            bail!("sprite destination is outside the canvas");
        };
        dst.copy_from_slice(&sprite[src_start..src_start + row_len]);
    }

    if let Some((bubble, offset)) = bubble {
        let bubble_len = (bubble.width as usize)
            .checked_mul(bubble.height as usize)
            .and_then(|value| value.checked_mul(4))
            .ok_or_else(|| anyhow::anyhow!("bubble size overflow"))?;
        if bubble.rgba.len() != bubble_len {
            bail!(
                "bubble buffer size mismatch: got {}, expected {bubble_len}",
                bubble.rgba.len()
            );
        }
        blend_bubble(out, window_w, window_h, bubble, offset);
    }

    if let Some(particles) = particles {
        particles.render(out, window_w, window_h);
    }
    Ok(())
}

fn blend_bubble(
    canvas: &mut [u8],
    window_w: u32,
    window_h: u32,
    bubble: &BubbleImage,
    bubble_offset: (i32, i32),
) {
    let (bx, by) = bubble_offset;
    for y in 0..bubble.height {
        for x in 0..bubble.width {
            let i = ((y * bubble.width + x) * 4) as usize;
            let sa = bubble.rgba[i + 3] as u32;
            if sa == 0 {
                continue;
            }

            let dx = bx + x as i32;
            let dy = by + y as i32;
            if dx < 0 || dy < 0 || dx >= window_w as i32 || dy >= window_h as i32 {
                continue;
            }
            let j = ((dy as u32 * window_w + dx as u32) * 4) as usize;
            let inv = 255 - sa;
            canvas[j] = ((bubble.rgba[i + 2] as u32 * sa + canvas[j] as u32 * inv) / 255) as u8;
            canvas[j + 1] =
                ((bubble.rgba[i + 1] as u32 * sa + canvas[j + 1] as u32 * inv) / 255) as u8;
            canvas[j + 2] = ((bubble.rgba[i] as u32 * sa + canvas[j + 2] as u32 * inv) / 255) as u8;
            canvas[j + 3] = (sa + canvas[j + 3] as u32 * inv / 255) as u8;
        }
    }
}

fn bubble_alpha_hit(
    image: &BubbleImage,
    bubble_offset: (i32, i32),
    window_pos: (i32, i32),
    cursor: (i32, i32),
) -> bool {
    let local_x = cursor.0 - window_pos.0 - bubble_offset.0;
    let local_y = cursor.1 - window_pos.1 - bubble_offset.1;
    if local_x < 0 || local_y < 0 || local_x >= image.width as i32 || local_y >= image.height as i32
    {
        return false;
    }

    let index = ((local_y as u32 * image.width + local_x as u32) * 4 + 3) as usize;
    image.rgba.get(index).is_some_and(|alpha| *alpha > 8)
}

#[cfg(windows)]
fn show_fatal_box(message: &str) {
    let text: Vec<u16> = message.encode_utf16().chain(Some(0)).collect();
    let title: Vec<u16> = "DeskPet failed".encode_utf16().chain(Some(0)).collect();
    unsafe {
        MessageBoxW(
            None,
            PCWSTR(text.as_ptr()),
            PCWSTR(title.as_ptr()),
            MB_OK | MB_ICONERROR,
        );
    }
}

#[cfg(windows)]
fn show_about_box_text(message: &str) {
    let text: Vec<u16> = message.encode_utf16().chain(Some(0)).collect();
    let title: Vec<u16> = "关于".encode_utf16().chain(Some(0)).collect();
    unsafe {
        MessageBoxW(
            None,
            PCWSTR(text.as_ptr()),
            PCWSTR(title.as_ptr()),
            MB_OK | MB_ICONINFORMATION,
        );
    }
}

fn about_text() -> String {
    let authors = env!("CARGO_PKG_AUTHORS");
    let authors = if authors.is_empty() {
        "gaozelov"
    } else {
        authors
    };
    format!(
        concat!(
            "DeskPet {}

",
            "一台成精的小电视、一只宝箱怪，或一只倒着走的黑猫。

",
            "作者：{}
",
            "仓库：{}
",
            "许可：{}"
        ),
        env!("CARGO_PKG_VERSION"),
        authors,
        env!("CARGO_PKG_REPOSITORY"),
        env!("CARGO_PKG_LICENSE"),
    )
}

#[cfg(windows)]
fn confirm_exit_without_tray() -> bool {
    let text: Vec<u16> = "托盘菜单不可用。\n\n点击“确定”退出 DeskPet，点击“取消”继续运行。"
        .encode_utf16()
        .chain(Some(0))
        .collect();
    let title: Vec<u16> = "DeskPet".encode_utf16().chain(Some(0)).collect();
    unsafe {
        MessageBoxW(
            None,
            PCWSTR(text.as_ptr()),
            PCWSTR(title.as_ptr()),
            MB_OKCANCEL | MB_ICONWARNING,
        ) == IDOK
    }
}

fn ui_scale(physical_scale: u32) -> f32 {
    (physical_scale as f32 / 4.0).clamp(0.5, 2.5)
}

/// True when the cursor is in the top 45% of the sprite, which is the petting
/// area. `sprite_top_offset` is relative to the window's top edge.
fn is_head_area(cursor_y: i32, window_y: i32, sprite_top_offset: i32, sprite_height: u32) -> bool {
    let sprite_top = window_y + sprite_top_offset;
    let head_bottom = sprite_top + (sprite_height as f32 * 0.45) as i32;
    cursor_y >= sprite_top && cursor_y < head_bottom
}

fn particle_anchors_for(
    window_size: (u32, u32),
    sprite_offset: (i32, i32),
    sprite_size: (u32, u32),
) -> (f32, f32, f32) {
    let cx = window_size.0 as f32 * 0.5;
    let top = sprite_offset.1 as f32;
    let height = sprite_size.1 as f32;
    (cx, top + height * 0.20, top + height * 0.92)
}

fn effective_scale(config_scale: u32, current_dpi: u32, base_dpi: u32) -> u32 {
    if base_dpi == 0 {
        return config_scale.clamp(1, 10);
    }
    ((config_scale as f32 * current_dpi as f32 / base_dpi as f32).round() as u32).clamp(1, 10)
}

fn window_position(x: f32, y: f32, size: (u32, u32)) -> (i32, i32) {
    let wx = (x - size.0 as f32 * 0.5).round() as i32;
    let wy = (y - size.1 as f32).round() as i32;
    (wx, wy)
}

fn left_button_down() -> bool {
    // High-order bit: key is currently down.
    unsafe { GetAsyncKeyState(VK_LBUTTON.0 as i32) as u16 & 0x8000 != 0 }
}

fn prank_tug_step(distance: f32, remaining: f32) -> f32 {
    if distance <= 1.0 || remaining <= 0.0 {
        0.0
    } else {
        distance.min(10.0).min(remaining)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prank_tug_step_respects_the_budget() {
        assert_eq!(prank_tug_step(100.0, 96.0), 10.0);
        assert_eq!(prank_tug_step(100.0, 7.0), 7.0);
        assert_eq!(prank_tug_step(5.0, 96.0), 5.0);
        assert_eq!(prank_tug_step(0.5, 96.0), 0.0);
        assert_eq!(prank_tug_step(100.0, 0.0), 0.0);
    }

    #[test]
    fn bubble_hit_test_uses_current_window_position() {
        let mut rgba = vec![0u8; 10 * 10 * 4];
        let pixel = (4 * 10 + 2) * 4;
        rgba[pixel + 3] = 255;
        let image = BubbleImage {
            width: 10,
            height: 10,
            rgba,
        };

        assert!(bubble_alpha_hit(&image, (5, 3), (100, 200), (107, 207)));
        assert!(!bubble_alpha_hit(&image, (5, 3), (100, 200), (108, 207)));
        assert!(!bubble_alpha_hit(&image, (5, 3), (100, 200), (101, 203)));
    }

    #[test]
    fn compose_frame_rejects_bad_sizes_and_offsets() {
        let mut canvas = Vec::new();
        assert!(compose_frame(&mut canvas, &[0; 4], (2, 2), (0, 0), (2, 2), None, None).is_err());
        assert!(compose_frame(&mut canvas, &[0; 16], (2, 2), (1, 0), (2, 2), None, None).is_err());
        assert!(compose_frame(&mut canvas, &[0; 16], (2, 2), (0, 0), (2, 2), None, None).is_ok());
    }

    #[test]
    fn hidden_pet_ticks_are_low_frequency() {
        let app = App {
            visible: false,
            ..App::default()
        };
        assert_eq!(app.tick_interval(), HIDDEN_TICK);
    }

    #[test]
    fn head_area_covers_the_upper_part_of_the_sprite() {
        let window_y = 100;
        let sprite_top_offset = 50;
        let sprite_height = 200;
        let top = window_y + sprite_top_offset;
        let head_bottom = top + 90;

        assert!(!is_head_area(
            top - 1,
            window_y,
            sprite_top_offset,
            sprite_height
        ));
        assert!(is_head_area(
            top,
            window_y,
            sprite_top_offset,
            sprite_height
        ));
        assert!(is_head_area(
            head_bottom - 1,
            window_y,
            sprite_top_offset,
            sprite_height
        ));
        assert!(!is_head_area(
            head_bottom,
            window_y,
            sprite_top_offset,
            sprite_height
        ));
        assert!(!is_head_area(
            top + sprite_height as i32,
            window_y,
            sprite_top_offset,
            sprite_height
        ));
    }

    #[test]
    fn about_text_contains_project_metadata() {
        let text = about_text();
        assert!(text.starts_with("DeskPet"));
        assert!(text.contains("gaozelov"));
        assert!(text.contains("github.com/gaoyzelov/desk-pet"));
        assert!(text.contains("Apache-2.0"));
        assert!(!text.contains("字体"));
        assert!(!text.contains("音效"));
        assert!(!text.contains("素材"));
        assert!(!text.contains("右键"));
    }

    #[test]
    fn ui_scale_tracks_physical_scale() {
        assert_eq!(ui_scale(4), 1.0);
        assert!(ui_scale(3) < 1.0);
        assert!(ui_scale(5) > 1.0);
        assert_eq!(ui_scale(1), 0.5);
        assert_eq!(ui_scale(20), 2.5);
    }

    #[test]
    fn particle_anchors_follow_sprite_size() {
        let (_, head, feet) = particle_anchors_for((100, 200), (10, 50), (80, 120));
        assert!(head > 50.0);
        assert!(feet < 170.0);
        assert!(head < feet);
    }

    #[test]
    fn effective_scale_respects_dpi_and_limits() {
        assert_eq!(effective_scale(4, 168, 168), 4);
        assert_eq!(effective_scale(4, 192, 96), 8);
        assert_eq!(effective_scale(5, 480, 96), 10);
        assert_eq!(effective_scale(4, 96, 0), 4);
    }
}
