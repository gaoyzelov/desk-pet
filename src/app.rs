use std::sync::Arc;
use std::time::{Duration, Instant};

use anyhow::{Context, Result, bail};

use crate::{App, AppEvent};

use crate::audio::{Audio, Sound};
use crate::bubble::{BubbleBank, BubbleImage, BubbleKind};
use crate::clips;
use crate::config::{self, Config};
use crate::effect::{SpriteEffect, apply_effect};
use crate::environment::{EnvSignal, Environment};
use crate::particles::{ParticleKind, Particles};
use crate::pet::{self, Pet};
use crate::platform::windows::{
    LayeredWindow, autostart, hwnd_from_window, set_always_on_top, system,
};
use crate::render::CpuRenderer;
use crate::surface::Surface;
use crate::tray::{self, Tray, TrayAction, TrayState};
use crate::{PerchState, assets, logging, single_instance};
use tray_icon::menu::{MenuEvent, MenuId};
use winit::application::ApplicationHandler;
use winit::dpi::PhysicalSize;
use winit::event::{DeviceEvent, DeviceId, ElementState, MouseButton, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, DeviceEvents, EventLoop};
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
    app.updates.attach(proxy);
    event_loop.run_app(&mut app)?;
    // Inno Setup checks the very same single-instance mutex. Drain the
    // event loop, finish saving state and release it before handing off.
    if let Some(package) = app.updates.launch.take() {
        drop(app);
        drop(single_instance);
        if let Err(err) = package.launch() {
            // Inno Setup needs the mutex released first. If CreateProcess
            // itself failed, recover the previous working instance.
            let restored =
                std::env::current_exe().and_then(|exe| std::process::Command::new(exe).spawn());
            if restored.is_ok() {
                show_about_box_text(&format!(
                    "无法启动安装器，已重新打开原版 DeskPet。\n\n{err}"
                ));
            } else {
                return Err(err.context("启动更新安装器失败，请从原快捷方式启动 DeskPet"));
            }
        }
    }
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
            particles: Particles::new(),
            canvas: Vec::new(),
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
            autostart: false,
            current_dpi: 0,
            focus: Default::default(),
            last_dpi_check: Instant::now(),
            last_save: Instant::now(),
            onboarding_pending: false,
            bubble_hold_until: None,
            last_tray_status: None,
            play_until: None,
            play_cooldown_until: Instant::now(),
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
            typing: Default::default(),
            keyboard_listening: false,
            updates: Default::default(),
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
                event_loop.exit();
            }
            WindowEvent::MouseInput { state, button, .. } => {
                match (button, state) {
                    (MouseButton::Right, ElementState::Pressed) => {
                        if !self.show_context_menu() {
                            logging::warn("tray context menu unavailable");
                            if confirm_exit_without_tray() {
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

    fn device_event(&mut self, _: &ActiveEventLoop, _: DeviceId, event: DeviceEvent) {
        // Pass only the edge, never a key, scan code, device ID or text.
        if let DeviceEvent::Key(press) = event {
            self.keyboard_edge(press.state);
        }
    }

    fn user_event(&mut self, event_loop: &ActiveEventLoop, event: AppEvent) {
        match event {
            AppEvent::Menu(event) => self.handle_menu(event_loop, event.id()),
            AppEvent::Update(result) => {
                self.updates.handle(result);
                self.sync_update_menu(event_loop);
            }
            AppEvent::Recall => {
                self.recall_pet();
                self.sync_keyboard(event_loop);
            }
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
            self.sync_keyboard(event_loop);
            event_loop.set_control_flow(ControlFlow::WaitUntil(
                Instant::now() + self.tick_interval(),
            ));
        } else {
            event_loop.set_control_flow(ControlFlow::WaitUntil(next_tick));
        }
    }

    fn exiting(&mut self, event_loop: &ActiveEventLoop) {
        if self.keyboard_listening {
            event_loop.listen_device_events(DeviceEvents::Never);
        }
        if self.pet.is_some() {
            self.save_state();
        }
    }
}

impl App {
    fn keyboard_edge(&mut self, edge: ElementState) {
        if self.keyboard_listening && self.keyboard_active() && edge == ElementState::Pressed {
            self.typing.tap(Instant::now());
            self.pending_tick = true;
        }
    }

    fn keyboard_active(&self) -> bool {
        self.config.interactive && self.visible && !self.auto_hidden && self.pet.is_some()
    }

    fn sync_keyboard(&mut self, event_loop: &ActiveEventLoop) {
        let enabled = self.keyboard_active();
        if self.keyboard_listening == enabled {
            return;
        }
        event_loop.listen_device_events(if enabled {
            DeviceEvents::Always
        } else {
            DeviceEvents::Never
        });
        self.keyboard_listening = enabled;
        self.typing = Default::default();
        self.last_render = None;
        self.pending_tick = true;
    }

    fn start(&mut self, event_loop: &ActiveEventLoop) -> Result<()> {
        // winit defaults to foreground device events. Opt out before the
        // window is shown, including when loading a pre-interaction config.
        event_loop.listen_device_events(DeviceEvents::Never);
        let config = Config::load();
        let sheet = assets::load_pet()?;

        let work = match (config.last_x, config.last_y) {
            (Some(x), Some(y)) => system::work_area_at(x, y.saturating_sub(1)),
            _ => system::primary_work_area(),
        };
        let current_dpi = system::dpi_at(work.center_x() as i32, work.bottom - 2);
        let sprite_height = automatic_height(work, current_dpi);
        let ui_scale = ui_scale(sprite_height);
        let bubble_bank = BubbleBank::render(ui_scale).context("render speech bubbles")?;
        let SpriteLayout {
            sprite_size,
            window_size,
            sprite_offset,
        } = sprite_layout(sheet.crop, sprite_height, &bubble_bank);
        let (window_width, window_height) = window_size;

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

        let tray_icon = match tray::app_icon() {
            Ok(icon) => Some(icon),
            Err(err) => {
                logging::error(&format!("failed to create tray icon: {err:#}"));
                None
            }
        };
        let mut renderer = CpuRenderer::new(sprite_size.0, sprite_size.1, sheet)?;

        match autostart::repair_if_stale() {
            Ok(true) => logging::info("repaired stale autostart path"),
            Ok(false) => {}
            Err(err) => logging::error(&format!("failed to check autostart path: {err:#}")),
        }
        let audio = Audio::new();
        let half_width = window_width as f32 * 0.5;
        let mut pet = Pet::new(work, half_width);
        pet.set_sprite_height(sprite_size.1);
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
        self.bubble_bank = Some(bubble_bank);
        self.active_bubble = None;
        self.bubble_until = None;
        self.audio = Some(audio);
        self.canvas = canvas;
        self.sprite_size = sprite_size;
        self.sprite_offset = sprite_offset;
        self.window_size = window_size;
        self.last_tick = Instant::now();
        self.last_render = Some((row, frame));
        self.last_position = Some(position);
        self.last_active_bubble = None;
        self.focus.set_manual(config.focus);
        self.environment.set_enabled(config.interactive);
        self.config = config;
        self.visible = true;
        self.autostart = autostart::is_enabled();
        self.current_dpi = current_dpi;
        self.last_dpi_check = Instant::now();
        self.last_fullscreen_check = Instant::now()
            .checked_sub(Duration::from_secs(2))
            .unwrap_or_else(Instant::now);
        self.particles.set_scale(ui_scale);
        self.onboarding_pending = !self.config.onboarded;
        self.bubble_hold_until = None;
        self.last_tray_status = Some(self.pet_status());
        self.tray = tray_icon.and_then(|icon| match Tray::new(icon, self.tray_state()) {
            Ok(tray) => Some(tray),
            Err(err) => {
                logging::error(&format!("tray icon unavailable: {err:#}"));
                None
            }
        });

        self.last_save = Instant::now();
        self.maybe_check_fullscreen();
        self.sync_keyboard(event_loop);
        logging::info(&format!(
            "started at height {sprite_height}px, dpi {current_dpi}, position ({:.0}, {:.0})",
            start_position.0, start_position.1
        ));
        if self.config.check_updates_on_start {
            self.updates.request(false);
            self.sync_update_menu(event_loop);
        }
        Ok(())
    }

    fn sync_update_menu(&mut self, event_loop: &ActiveEventLoop) {
        if let Some(tray) = &self.tray {
            tray.set_update_label(self.updates.label(), self.updates.has_release());
        }
        if self.updates.launch.is_some() {
            event_loop.exit();
        }
    }

    fn maybe_announce_update(&mut self, now: Instant) {
        let Some(version) = self.updates.notice.as_deref() else {
            return;
        };
        if self.config.notified_version.as_deref() == Some(version) {
            self.updates.notice = None;
            return;
        }
        if !self.config.check_updates_on_start
            || self.active_bubble.is_some()
            || self.play_active_at(now)
            || self.pet.as_ref().is_none_or(|pet| !pet.is_idle())
            || self.fullscreen_at_pet()
        {
            return;
        }
        if self.show_bubble(BubbleKind::Update, now) {
            self.config.notified_version = self.updates.notice.take();
            self.config.save();
        }
    }

    fn pointer_down(&mut self) {
        self.cancel_prank();
        let Some((cx, cy)) = system::cursor_pos() else {
            return;
        };
        if self.bubble_hit_test(cx, cy) {
            self.active_bubble = None;
            self.bubble_until = None;
            self.bubble_hold_until = None;
            return;
        }

        let Some(pet) = self.pet.as_mut() else {
            return;
        };
        let (wx, wy) = window_position(pet.x, pet.y, self.window_size);
        let x = cx - wx - self.sprite_offset.0;
        let y = cy - wy - self.sprite_offset.1;
        if x < 0 || y < 0 || x >= self.sprite_size.0 as i32 || y >= self.sprite_size.1 as i32 {
            return;
        }
        let head = clips::is_head(
            pet.row(),
            pet.frame(),
            x as f32 / self.sprite_size.0 as f32,
            y as f32 / self.sprite_size.1 as f32,
        );

        // The preceding idle interval must not count towards the new press.
        self.last_tick = Instant::now();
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
            self.last_dpi_check = Instant::now()
                .checked_sub(Duration::from_secs(1))
                .unwrap_or_else(Instant::now);
            self.save_state();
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
        let Some(renderer) = self.renderer.as_ref() else {
            return false;
        };
        let row = self.last_render.map_or_else(|| pet.row(), |(row, _)| row);
        let bubble_offset =
            renderer.bubble_origin(row, self.window_size.0, self.sprite_offset.1, image);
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

        self.maybe_adjust_display();
        self.particles.update(dt);
        let now = Instant::now();
        if self.typing.finish_if_due(now) {
            self.last_render = None;
        }
        let system_idle = system::system_idle();
        if self.focus.observe(
            self.config.auto_focus,
            Duration::from_secs_f32(dt),
            system_idle,
        ) {
            self.focus_changed(now);
        }
        let focused = self.focus.active();
        let quiet = self.config.quiet || focused;
        let playing = self.play_active_at(now);
        self.update_perch(now);
        let mut lost_release = false;
        let (frame, row, position, effect, bubble_request, sound_request) = {
            let Some(pet) = self.pet.as_mut() else {
                return;
            };

            let cursor = system::cursor_pos().map(|(x, y)| (x as f32, y as f32));
            // The old pet position is still clamped to its original monitor.
            // During a drag the captured pointer determines the destination.
            let (x, y) = if pet.is_dragging() {
                cursor.unwrap_or((pet.x, pet.y - 1.0))
            } else {
                (pet.x, pet.y - 1.0)
            };
            let work = system::work_area_at(x.round() as i32, y.round() as i32);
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
            pet.set_focused(focused && !playing, surface);
            if self.typing.active() {
                pet.follow_beat();
            }
            pet.update(
                dt,
                work,
                surface,
                cursor,
                system_idle.as_secs_f32(),
                playing,
            );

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
                requested_bubble,
                requested_sound,
            )
        };
        if self.play_until.is_some_and(|until| until <= now) {
            self.play_until = None;
            if let Some(tray) = self.tray.as_ref() {
                tray.set_state(self.tray_state());
            }
        }
        if !focused && !self.typing.active() {
            if bubble_request.is_none() {
                self.maybe_start_prank(now, system_idle);
            }
            self.maybe_start_perch(now, system_idle);
        }

        let env_ready = self.config.interactive
            && !quiet
            && !self.prank_active()
            && !self.onboarding_pending
            && bubble_request.is_none()
            && self.active_bubble.is_none()
            && self.pet.as_ref().is_some_and(|pet| {
                !pet.is_dragging()
                    && !pet.is_airborne()
                    && !pet.is_dead()
                    && !pet.is_sleeping()
                    && !pet.is_acting()
            });
        let env_signal = if env_ready {
            self.environment.update(now, system_idle)
        } else {
            None
        };
        if lost_release {
            self.save_state();
        }

        if self.onboarding_pending && !focused {
            self.onboarding_pending = false;
            self.config.onboarded = true;
            self.config.save();
            if self.show_bubble(BubbleKind::Onboard, now) {
                self.bubble_hold_until = Some(now + Duration::from_secs(5));
            }
        }

        if let Some(sound) = sound_request {
            if self.config.sound
                && !focused
                && let Some(audio) = self.audio.as_ref()
            {
                audio.play(sound, self.volume_factor());
            }
            if !focused {
                self.spawn_particles_for_sound(sound);
            }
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

        if let Some(kind) = bubble_request {
            let held = self.bubble_hold_until.is_some_and(|until| until > now);
            if !quiet && !env_shown && (!held || kind.direct_touch()) {
                self.show_bubble(self.night_aware_kind(kind), now);
            } else if !focused && kind == BubbleKind::Pet {
                // Keep the pat visible even when text is muted or the welcome bubble is pinned.
                self.spawn_particles_for_bubble(kind);
            }
        }

        if !quiet && !self.onboarding_pending && bubble_request.is_none() {
            self.maybe_announce_update(now);
        }

        let sleeping = self.pet.as_ref().map(Pet::is_sleeping).unwrap_or(false);
        if sleeping && !focused {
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
            || self.typing.active()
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

        self.save_if_due();
        self.refresh_tray_status();
    }

    fn hidden_tick(&mut self) {
        // A real break can end an automatic session even when a fullscreen
        // app has hidden the pet. Hidden time never earns a focus session.
        if self.focus.observe(
            self.config.auto_focus,
            Duration::ZERO,
            system::system_idle(),
        ) {
            self.focus_changed(Instant::now());
        }
        self.maybe_check_fullscreen();
        self.maybe_adjust_display();
        self.save_if_due();
        self.refresh_tray_status();
    }

    fn tick_interval(&self) -> Duration {
        if !self.visible || self.auto_hidden {
            return HIDDEN_TICK;
        }
        if self.typing.active() || self.play_active() {
            return TICK;
        }
        if let Some(pet) = self.pet.as_ref()
            && (pet.is_dragging()
                || pet.is_walking()
                || pet.is_playing()
                || pet.is_airborne()
                || !self.particles.is_empty())
        {
            return TICK;
        }
        if self.perch_active() {
            return Duration::from_millis(50);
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
        let Some(renderer) = self.renderer.as_mut() else {
            return false;
        };
        let bubble = self.active_bubble.and_then(|index| {
            let bank = self.bubble_bank.as_ref()?;
            let image = bank.images.get(index)?;
            let offset = renderer.bubble_origin(row, window_size.0, sprite_offset.1, image);
            Some((image, offset))
        });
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
        let motion = self.typing.motion(row, self.focus.active());
        let mut transformed =
            motion.map(|motion| motion.apply(&sprite, sprite_size, renderer.crop()));
        if !effect.is_identity() {
            let base = transformed.as_deref().unwrap_or(&sprite);
            transformed = Some(apply_effect(base, sprite_size.0, sprite_size.1, effect));
        }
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
            focus: self.focus.active(),
            auto_focus: self.config.auto_focus,
            sound: self.config.sound,
            volume: self.config.volume,
            quiet: self.config.quiet,
            always_on_top: self.config.always_on_top,
            hide_on_fullscreen: self.config.hide_on_fullscreen,
            interactive: self.config.interactive,
            autostart: self.autostart,
            check_updates_on_start: self.config.check_updates_on_start,
            status: self.pet_status(),
            playing: self.play_active(),
        }
    }

    fn focus_changed(&mut self, now: Instant) {
        if self.focus.active() {
            self.pause_interactions(now);
            self.last_render = None;
        } else {
            self.prank_next_at = now + Duration::from_secs(90);
            self.next_perch_at = now + Duration::from_secs(60);
        }
        if let Some(tray) = self.tray.as_ref() {
            tray.set_state(self.tray_state());
        }
        self.pending_tick = true;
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
        if pet.is_drag_moved() {
            "被拎起来了"
        } else if pet.is_dead() {
            "装死中"
        } else if pet.is_airborne() {
            "飞行中"
        } else if self.play_active() {
            "陪玩中"
        } else if self.focus.active() {
            "专注陪伴中"
        } else if self.prank_active() {
            "去打招呼"
        } else if pet.is_flattened() {
            "趴成饼了"
        } else if pet.is_acting() {
            "挥爪中"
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
            tray.set_status(status);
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
                    self.pause_interactions(Instant::now());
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
            }
            TrayAction::ToggleSound => {
                self.config.sound = !self.config.sound;
                self.config.save();
                if self.config.sound
                    && !self.focus.active()
                    && let Some(audio) = self.audio.as_ref()
                {
                    audio.play(Sound::Speak, self.volume_factor());
                }
            }
            TrayAction::SetVolume(volume) => {
                if volume != self.config.volume {
                    self.config.volume = volume;
                    self.config.save();
                    if self.config.sound
                        && !self.focus.active()
                        && let Some(audio) = self.audio.as_ref()
                    {
                        audio.play(Sound::Speak, self.volume_factor());
                    }
                }
            }
            TrayAction::ToggleFocus => {
                self.config.focus = !self.focus.active();
                self.focus.set_manual(self.config.focus);
                self.focus_changed(Instant::now());
                self.config.save();
            }
            TrayAction::ToggleAutoFocus => {
                self.config.auto_focus = !self.config.auto_focus;
                if self
                    .focus
                    .observe(self.config.auto_focus, Duration::ZERO, Duration::ZERO)
                {
                    self.focus_changed(Instant::now());
                }
                self.config.save();
            }
            TrayAction::ToggleQuiet => {
                self.config.quiet = !self.config.quiet;
                if self.config.quiet {
                    self.active_bubble = None;
                    self.bubble_until = None;
                    self.bubble_hold_until = None;
                }
                self.config.save();
            }
            TrayAction::ToggleAlwaysOnTop => {
                let next = !self.config.always_on_top;
                let Some(layered) = self.layered.as_ref() else {
                    logging::error("cannot toggle always-on-top: window unavailable");
                    return;
                };
                match set_always_on_top(layered.hwnd(), next) {
                    Ok(()) => {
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
            TrayAction::ToggleInteractive => {
                self.config.interactive = !self.config.interactive;
                self.environment.set_enabled(self.config.interactive);
                if !self.config.interactive {
                    self.cancel_prank();
                    if self.perch.is_some() {
                        self.detach_perch(Instant::now());
                    }
                }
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
            TrayAction::CheckUpdate => {
                self.updates.request(true);
                self.sync_update_menu(event_loop);
            }
            TrayAction::ToggleStartupCheck => {
                self.config.check_updates_on_start = !self.config.check_updates_on_start;
                if !self.config.check_updates_on_start {
                    self.updates.notice = None;
                }
                self.config.save();
            }
            TrayAction::About => self.show_about_box(),
            TrayAction::Play => self.toggle_play(),
            TrayAction::Quit => {
                event_loop.exit();
                return;
            }
        }

        let state = self.tray_state();
        if let Some(tray) = self.tray.as_ref() {
            tray.set_state(state);
        }
        self.last_tray_status = Some(state.status);
        self.sync_keyboard(event_loop);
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
        self.cancel_prank();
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
        if let Some(tray) = self.tray.as_ref() {
            tray.set_state(self.tray_state());
        }
        let state = self.tray_state();
        self.last_tray_status = Some(state.status);
    }

    fn fullscreen_now(&self) -> bool {
        self.config.hide_on_fullscreen && self.fullscreen_at_pet()
    }

    fn fullscreen_at_pet(&self) -> bool {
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

    fn pause_interactions(&mut self, now: Instant) {
        self.play_until = None;
        self.cancel_prank();
        if self.perch.is_some() {
            self.detach_perch(now);
        }
        self.particles.clear();
        self.active_bubble = None;
        self.bubble_until = None;
        self.bubble_hold_until = None;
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
            self.pause_interactions(Instant::now());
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
        // Do not yank the pet away from the mouse mid-drag.
        if self.pet.as_ref().is_some_and(Pet::is_dragging) {
            return;
        }

        self.set_auto_hidden(self.fullscreen_now());
    }

    fn maybe_adjust_display(&mut self) {
        if self.last_dpi_check.elapsed() < Duration::from_secs(1) {
            return;
        }
        let Some(pet) = self.pet.as_ref() else {
            return;
        };
        if pet.is_dragging() || pet.is_airborne() || pet.is_leaping() {
            return;
        }
        self.last_dpi_check = Instant::now();
        // The pet position is its baseline. Probe just above it, inside this monitor.
        let x = pet.x.round() as i32;
        let y = pet.y.round() as i32 - 1;
        let dpi = system::dpi_at(x, y);
        let work = system::work_area_at(x, y);
        let height = automatic_height(work, dpi);
        if height != self.sprite_size.1 {
            if self.perch.is_some() {
                self.detach_perch(Instant::now());
                return;
            }
            if let Err(err) = self.resize_sprite(height) {
                logging::error(&format!("failed to adapt to display: {err:#}"));
                return;
            }
        }
        self.current_dpi = dpi;
    }

    fn resize_sprite(&mut self, height: u32) -> Result<()> {
        if self.window.is_none() || self.layered.is_none() {
            bail!("pet window is not ready");
        }
        let ui_scale = ui_scale(height);
        let renderer = self.renderer.as_mut().context("missing sprite renderer")?;
        let bank = self
            .bubble_bank
            .as_ref()
            .context("missing speech bubbles")?;
        let replacement = if (bank.font_scale - ui_scale).abs() > 0.001 {
            Some(BubbleBank::render(ui_scale).context("render speech bubbles")?)
        } else {
            None
        };
        let bank = replacement.as_ref().unwrap_or(bank);

        let SpriteLayout {
            sprite_size,
            window_size,
            sprite_offset,
        } = sprite_layout(renderer.crop(), height, bank);
        let (window_width, window_height) = window_size;

        if let Some(layered) = self.layered.as_mut() {
            // LayeredWindow::resize leaves the previous DIB in place on failure.
            layered.resize(window_width, window_height)?;
        }
        if let Some(window) = self.window.as_ref() {
            let _ = window.request_inner_size(PhysicalSize::new(window_width, window_height));
        }

        renderer.resize(sprite_size.0, sprite_size.1);
        if let Some(bank) = replacement {
            self.bubble_bank = Some(bank);
        }
        self.sprite_size = sprite_size;
        self.sprite_offset = sprite_offset;
        self.window_size = window_size;
        self.particles.set_scale(ui_scale);
        self.particles.clear();

        if let Some(pet) = self.pet.as_mut() {
            let half = window_width as f32 * 0.5;
            pet.set_half_width(half);
            pet.set_sprite_height(sprite_size.1);
            let work = system::work_area_at(pet.x.round() as i32, pet.y.round() as i32 - 1);
            let (min_x, max_x) = pet::x_bounds(work, half);
            pet.x = pet.x.clamp(min_x, max_x);
            pet.y = work.bottom as f32;
        }

        self.last_render = None;
        self.last_position = None;
        self.last_active_bubble = None;
        self.last_particles_active = false;

        let (frame, row, position, effect) = {
            let Some(pet) = self.pet.as_ref() else {
                return Ok(());
            };
            (
                pet.frame(),
                pet.row(),
                window_position(pet.x, pet.y, window_size),
                pet.effect(),
            )
        };
        if self.render_pixels(frame, row, position, effect) {
            self.last_effect = effect;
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
                BubbleKind::Walk | BubbleKind::Idle | BubbleKind::Cheeky | BubbleKind::Flirty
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
            self.cancel_prank();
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
        self.pet.as_ref().is_some_and(Pet::is_greeting)
    }

    fn cancel_prank(&mut self) {
        if let Some(pet) = self.pet.as_mut() {
            pet.cancel_greeting();
        }
    }

    fn maybe_start_prank(&mut self, now: Instant, system_idle: Duration) {
        if !self.config.interactive
            || now < self.prank_next_at
            || self.play_active_at(now)
            || self.active_bubble.is_some()
            || self.auto_hidden
            || !self.visible
            || self.perch.is_some()
        {
            return;
        }
        let prank_idle = if std::env::var_os("DESK_PET_FAST").is_some() {
            3
        } else {
            90
        };
        if system_idle < Duration::from_secs(prank_idle) {
            return;
        }
        let Some((cursor_x, cursor_y)) = system::cursor_pos() else {
            return;
        };
        let Some(pet) = self.pet.as_mut() else {
            return;
        };
        if !pet.is_idle() {
            return;
        }
        let work = system::work_area_at(pet.x.round() as i32, pet.y.round() as i32 - 1);
        if cursor_x < work.left
            || cursor_x > work.right
            || cursor_y < work.top
            || cursor_y > work.bottom
        {
            return;
        }
        if (pet.x - cursor_x as f32).abs() > 600.0 {
            return;
        }
        // Leave the cursor where the user parked it, even near a screen edge.
        let gap = self.sprite_size.0 as f32 * 0.5 + 16.0;
        pet.greet_cursor(cursor_x as f32, gap);
        self.prank_next_at = now + Duration::from_secs(240);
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
            let work = system::work_area_at(pet.x.round() as i32, pet.y.round() as i32 - 1);
            pet.detach_to_desktop(work);
        }
        self.clear_perch(now);
        logging::info("pet dropped from window perch");
    }

    fn maybe_start_perch(&mut self, now: Instant, system_idle: Duration) {
        let half_width = self.window_size.0 as f32 * 0.5;
        if !self.config.interactive
            || self.perch.is_some()
            || self.prank_active()
            || self.play_active()
            || now < self.next_perch_at
            || system_idle > Duration::from_secs(60)
        {
            return;
        }
        let Some(pet) = self.pet.as_mut() else {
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
        self.show_bubble(BubbleKind::Perch, now);
        logging::info("pet leaping onto a window perch");
    }

    fn update_perch(&mut self, now: Instant) {
        let Some(perch) = self.perch else {
            return;
        };
        if !self.config.interactive {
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
        if self.focus.active() || self.config.quiet {
            return false;
        }
        let Some(bank) = self.bubble_bank.as_ref() else {
            return false;
        };
        let Some(index) = bank.random_for(kind) else {
            return false;
        };

        if kind.direct_touch() {
            self.bubble_hold_until = None;
        }
        self.active_bubble = Some(index);
        self.bubble_until = Some(now + Duration::from_secs_f32(bank.lifetime(index)));
        self.spawn_particles_for_bubble(kind);
        if self.config.sound
            && matches!(
                kind,
                BubbleKind::Walk | BubbleKind::Night | BubbleKind::Onboard
            )
            && let Some(audio) = self.audio.as_ref()
        {
            audio.play(Sound::Speak, self.volume_factor());
        }
        true
    }

    fn spawn_particles_for_bubble(&mut self, kind: BubbleKind) {
        let (cx, head, feet) = self.particle_anchors();
        match kind {
            BubbleKind::Flirty => self.particles.spawn_burst(ParticleKind::Heart, cx, head, 5),
            BubbleKind::Cheeky | BubbleKind::Walk | BubbleKind::Night | BubbleKind::Onboard => {
                self.particles.spawn_burst(ParticleKind::Star, cx, head, 4);
            }
            BubbleKind::Poke | BubbleKind::Guard | BubbleKind::Idle => {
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
            BubbleKind::Pet => {
                let face = if self
                    .pet
                    .as_ref()
                    .is_some_and(|pet| pet.row() == clips::NUZZLE_RIGHT.row)
                {
                    0.62
                } else {
                    0.38
                };
                let ear = self.sprite_offset.0 as f32 + self.sprite_size.0 as f32 * face;
                self.particles
                    .spawn_burst(ParticleKind::Heart, ear, head, 3);
            }
            BubbleKind::Play => self.particles.spawn_burst(ParticleKind::Star, cx, head, 3),
            BubbleKind::Act | BubbleKind::Flatten | BubbleKind::Perch => {
                self.particles.spawn_burst(ParticleKind::Star, cx, head, 3);
            }
            BubbleKind::Update => {}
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

    fn position_changed(&self) -> bool {
        self.pet.as_ref().is_some_and(|pet| {
            !pet.is_dragging()
                && (self.config.last_x != Some(pet.x.round() as i32)
                    || self.config.last_y != Some(pet.y.round() as i32))
        })
    }

    fn save_if_due(&mut self) {
        if self.last_save.elapsed() < SAVE_INTERVAL {
            return;
        }
        self.last_save = Instant::now();
        if self.position_changed() {
            self.save_state();
        }
    }

    fn save_state(&mut self) {
        self.last_save = Instant::now();
        if let Some(pet) = self.pet.as_ref() {
            self.config.last_x = Some(pet.x.round() as i32);
            self.config.last_y = Some(pet.y.round() as i32);
        }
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
            "DeskPet {}\n\n",
            "栗宝，一只爱趴在窗口上晒太阳的小熊猫。\n\n",
            "作者：{}\n",
            "仓库：{}\n",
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

struct SpriteLayout {
    sprite_size: (u32, u32),
    window_size: (u32, u32),
    sprite_offset: (i32, i32),
}

fn sprite_layout(crop: assets::Rect, height_px: u32, bank: &BubbleBank) -> SpriteLayout {
    let ratio = height_px as f32 / crop.height as f32;
    let sprite_size = (
        (crop.width as f32 * ratio).round().max(1.0) as u32,
        height_px,
    );
    let width = sprite_size.0.max(bank.max_width);
    let height = sprite_size.1 + bank.max_height + (height_px / 28).max(2);
    SpriteLayout {
        sprite_size,
        window_size: (width, height),
        sprite_offset: (
            ((width - sprite_size.0) / 2) as i32,
            (height - sprite_size.1) as i32,
        ),
    }
}

/// Use the native 144px cell at normal desktop density. Grow gently on tall
/// displays and cap the footprint on small work areas, even under high DPI.
fn automatic_height(work: system::WorkArea, dpi: u32) -> u32 {
    let height = (work.bottom - work.top).max(1) as f32;
    let width = (work.right - work.left).max(1) as f32;
    let density = dpi.clamp(96, 384) as f32 / 96.0;
    let logical = height / density;
    let size = clips::CELL as f32 * density * (logical / 1040.0).sqrt().clamp(0.8, 1.35);
    size.min(height * 0.18).min(width * 0.25).round().max(1.0) as u32
}

fn ui_scale(height_px: u32) -> f32 {
    (height_px as f32 / clips::CELL as f32).clamp(0.85, 2.5)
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

fn window_position(x: f32, y: f32, size: (u32, u32)) -> (i32, i32) {
    let wx = (x - size.0 as f32 * 0.5).round() as i32;
    let wy = (y - size.1 as f32).round() as i32;
    (wx, wy)
}

fn left_button_down() -> bool {
    // High-order bit: key is currently down.
    unsafe { GetAsyncKeyState(VK_LBUTTON.0 as i32) as u16 & 0x8000 != 0 }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rhythm_follows_companion_setting_and_visibility_and_ignores_release() {
        let work = system::WorkArea {
            left: 0,
            top: 0,
            right: 1920,
            bottom: 1040,
        };
        let mut app = App {
            pet: Some(Pet::new(work, 80.0)),
            visible: true,
            ..App::default()
        };
        assert!(app.keyboard_active());
        app.config.interactive = false;
        assert!(!app.keyboard_active());
        app.keyboard_edge(ElementState::Pressed);
        assert!(!app.typing.active());
        app.config.interactive = true;
        assert!(app.keyboard_active());
        app.keyboard_listening = true;
        app.keyboard_edge(ElementState::Released);
        assert!(!app.typing.active());
        app.visible = false;
        app.keyboard_edge(ElementState::Pressed);
        assert!(!app.typing.active());
        app.visible = true;
        app.auto_hidden = true;
        app.keyboard_edge(ElementState::Pressed);
        assert!(!app.typing.active());
        app.auto_hidden = false;
        app.keyboard_edge(ElementState::Pressed);
        assert!(app.typing.active() && app.pending_tick);
        assert_eq!(app.tick_interval(), TICK);
    }

    #[test]
    fn captions_fit_the_canvas_and_stay_above_every_pose() {
        let bank = BubbleBank::render(1.0).unwrap();
        let sheet = assets::load_pet().unwrap();
        let layout = sprite_layout(sheet.crop, clips::CELL, &bank);
        let (w, h) = layout.sprite_size;
        let renderer = CpuRenderer::new(w, h, sheet).unwrap();
        let top = layout.sprite_offset.1;
        let widest = layout.window_size.0;
        let image = &bank.images[0];
        let anchor = |row| {
            let (x, y) = renderer.bubble_origin(row, widest, top, image);
            assert!(x >= 0 && y >= 0);
            assert!(x + image.width as i32 <= widest as i32);
            y + image.height as i32
        };
        assert!(anchor(clips::SLEEP_RIGHT.row) > anchor(clips::IDLE.row));
        for clip in clips::ALL {
            let y = anchor(clip.row);
            assert!(y < top + h as i32);
            for bubble in &bank.images {
                let (ox, oy) = renderer.bubble_origin(clip.row, widest, top, bubble);
                assert!(ox >= 0 && oy >= 0);
                assert_eq!(oy + bubble.height as i32, y);
                assert!(ox + bubble.width as i32 <= widest as i32);
            }
        }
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
    fn hiding_ends_play_and_clears_pending_speech() {
        let mut app = App {
            play_until: Some(Instant::now() + PLAY_DURATION),
            active_bubble: Some(0),
            bubble_until: Some(Instant::now()),
            bubble_hold_until: Some(Instant::now()),
            ..App::default()
        };
        app.pause_interactions(Instant::now());
        assert!(app.play_until.is_none());
        assert!(app.active_bubble.is_none());
        assert!(app.bubble_until.is_none());
        assert!(app.bubble_hold_until.is_none());
    }

    #[test]
    fn periodic_save_only_tracks_changes_in_physical_pixels() {
        let mut app = App {
            pet: Some(Pet::new(
                system::WorkArea {
                    left: -1920,
                    top: 0,
                    right: 0,
                    bottom: 1040,
                },
                90.0,
            )),
            ..App::default()
        };
        let pet = app.pet.as_mut().unwrap();
        pet.x = -300.2;
        pet.y = 1040.0;
        assert!(app.position_changed());
        app.config.last_x = Some(-300);
        app.config.last_y = Some(1040);
        assert!(!app.position_changed());
        app.pet.as_mut().unwrap().x -= 1.0;
        assert!(app.position_changed());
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
    fn particle_anchors_follow_sprite_size() {
        let (_, head, feet) = particle_anchors_for((100, 200), (10, 50), (80, 120));
        assert!(head > 50.0);
        assert!(feet < 170.0);
        assert!(head < feet);
    }

    #[test]
    fn automatic_sizing_uses_the_current_screen_only() {
        let work = |width: i32, height: i32| system::WorkArea {
            left: -width,
            top: 0,
            right: 0,
            bottom: height,
        };
        let native = automatic_height(work(1920, 1040), 96);
        assert_eq!(native, clips::CELL);
        assert_eq!(automatic_height(work(3840, 2080), 192), native * 2);
        assert_eq!(automatic_height(work(1920, 1040), 0), native);
        assert!(automatic_height(work(2560, 1400), 96) > native);
        assert!(automatic_height(work(1280, 720), 192) <= 130);
        assert!(automatic_height(work(480, 900), 192) <= 120);
        assert_eq!(ui_scale(native), 1.0);
    }
}
