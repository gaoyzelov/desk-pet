use anyhow::{Context, Result, anyhow};
use muda::ContextMenu as _;
use tray_icon::menu::{CheckMenuItem, Menu, MenuId, MenuItem, PredefinedMenuItem, Submenu};
use tray_icon::{Icon, TrayIcon, TrayIconBuilder};

use crate::assets::PetSheet;
use crate::species::PetKind;

#[derive(Copy, Clone, Debug)]
pub struct TrayState {
    pub visible: bool,
    pub scale: u32,
    pub sound: bool,
    pub volume: u8,
    pub quiet: bool,
    pub always_on_top: bool,
    pub hide_on_fullscreen: bool,
    pub autostart: bool,
    pub pet: PetKind,
    pub status: &'static str,
    pub mood: &'static str,
    pub playing: bool,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum TrayAction {
    ToggleVisible,
    Play,
    SetSize(u32),
    SelectPet(PetKind),
    ToggleSound,
    SetVolume(u8),
    ToggleQuiet,
    ToggleAlwaysOnTop,
    ToggleFullscreenHide,
    ToggleAutostart,
    OpenConfigDir,
    About,
    Quit,
}

struct TrayIds {
    visible_tray: MenuId,
    play_tray: MenuId,
    size_small_tray: MenuId,
    size_medium_tray: MenuId,
    size_large_tray: MenuId,
    pet_gum_tray: MenuId,
    pet_mimic_tray: MenuId,
    pet_last_tick_tray: MenuId,
    sound_tray: MenuId,
    volume_low_tray: MenuId,
    volume_medium_tray: MenuId,
    volume_high_tray: MenuId,
    quiet_tray: MenuId,
    top_tray: MenuId,
    fullscreen_tray: MenuId,
    autostart_tray: MenuId,
    open_config_tray: MenuId,
    about_tray: MenuId,
    quit_tray: MenuId,
    visible_ctx: MenuId,
    play_ctx: MenuId,
    size_small_ctx: MenuId,
    size_medium_ctx: MenuId,
    size_large_ctx: MenuId,
    pet_gum_ctx: MenuId,
    pet_mimic_ctx: MenuId,
    pet_last_tick_ctx: MenuId,
    sound_ctx: MenuId,
    volume_low_ctx: MenuId,
    volume_medium_ctx: MenuId,
    volume_high_ctx: MenuId,
    quiet_ctx: MenuId,
    top_ctx: MenuId,
    fullscreen_ctx: MenuId,
    autostart_ctx: MenuId,
    open_config_ctx: MenuId,
    about_ctx: MenuId,
    quit_ctx: MenuId,
}

pub struct Tray {
    icon: TrayIcon,
    tray_visible: CheckMenuItem,
    tray_play: CheckMenuItem,
    tray_size_small: CheckMenuItem,
    tray_size_medium: CheckMenuItem,
    tray_size_large: CheckMenuItem,
    tray_pet_gum: CheckMenuItem,
    tray_pet_mimic: CheckMenuItem,
    tray_pet_last_tick: CheckMenuItem,
    tray_sound: CheckMenuItem,
    tray_volume_low: CheckMenuItem,
    tray_volume_medium: CheckMenuItem,
    tray_volume_high: CheckMenuItem,
    tray_quiet: CheckMenuItem,
    tray_top: CheckMenuItem,
    tray_fullscreen: CheckMenuItem,
    tray_autostart: CheckMenuItem,
    ctx_visible: MenuItem,
    ctx_play: CheckMenuItem,
    ctx_size_small: CheckMenuItem,
    ctx_size_medium: CheckMenuItem,
    ctx_size_large: CheckMenuItem,
    ctx_pet_gum: CheckMenuItem,
    ctx_pet_mimic: CheckMenuItem,
    ctx_pet_last_tick: CheckMenuItem,
    ctx_sound: CheckMenuItem,
    ctx_volume_low: CheckMenuItem,
    ctx_volume_medium: CheckMenuItem,
    ctx_volume_high: CheckMenuItem,
    ctx_quiet: CheckMenuItem,
    ctx_top: CheckMenuItem,
    ctx_fullscreen: CheckMenuItem,
    ctx_autostart: CheckMenuItem,
    context: Menu,
    ids: TrayIds,
}

impl Tray {
    pub fn new(icon: Icon, state: TrayState) -> Result<Self> {
        let tray_menu = Menu::new();
        let tray_visible = CheckMenuItem::new("显示宠物", true, state.visible, None);
        let tray_play = CheckMenuItem::new("逗它玩", true, state.playing, None);
        let tray_size = Submenu::new("尺寸", true);
        let tray_size_small = CheckMenuItem::new("小 3x", true, state.scale == 3, None);
        let tray_size_medium = CheckMenuItem::new("中 4x", true, state.scale == 4, None);
        let tray_size_large = CheckMenuItem::new("大 5x", true, state.scale == 5, None);
        tray_size
            .append(&tray_size_small)
            .context("tray size small item")?;
        tray_size
            .append(&tray_size_medium)
            .context("tray size medium item")?;
        tray_size
            .append(&tray_size_large)
            .context("tray size large item")?;
        let tray_pet = Submenu::new("角色", true);
        let tray_pet_gum = CheckMenuItem::new("小电视", true, state.pet == PetKind::GumBot, None);
        let tray_pet_mimic = CheckMenuItem::new("宝箱怪", true, state.pet == PetKind::Mimic, None);
        let tray_pet_last_tick =
            CheckMenuItem::new("黑猫", true, state.pet == PetKind::LastTick, None);
        tray_pet
            .append(&tray_pet_gum)
            .context("tray pet gum item")?;
        tray_pet
            .append(&tray_pet_mimic)
            .context("tray pet mimic item")?;
        tray_pet
            .append(&tray_pet_last_tick)
            .context("tray pet last tick item")?;
        let tray_sound = CheckMenuItem::new("音效", true, state.sound, None);
        let tray_volume = Submenu::new("音量", true);
        let tray_volume_low = CheckMenuItem::new("低", true, state.volume == 0, None);
        let tray_volume_medium = CheckMenuItem::new("中", true, state.volume == 1, None);
        let tray_volume_high = CheckMenuItem::new("高", true, state.volume == 2, None);
        tray_volume
            .append(&tray_volume_low)
            .context("tray volume low item")?;
        tray_volume
            .append(&tray_volume_medium)
            .context("tray volume medium item")?;
        tray_volume
            .append(&tray_volume_high)
            .context("tray volume high item")?;
        let tray_quiet = CheckMenuItem::new("闭嘴模式", true, state.quiet, None);
        let tray_top = CheckMenuItem::new("窗口置顶", true, state.always_on_top, None);
        let tray_fullscreen =
            CheckMenuItem::new("全屏时隐藏", true, state.hide_on_fullscreen, None);
        let tray_autostart = CheckMenuItem::new("开机自启", true, state.autostart, None);
        let tray_open_config = MenuItem::new("打开配置目录", true, None);
        let about_tray = MenuItem::new("关于", true, None);
        let quit_tray = MenuItem::new("退出", true, None);
        let separator = PredefinedMenuItem::separator();
        let separator2 = PredefinedMenuItem::separator();
        tray_menu
            .append(&tray_visible)
            .context("tray visible item")?;
        tray_menu.append(&tray_play).context("tray play item")?;
        tray_menu.append(&tray_size).context("tray size item")?;
        tray_menu.append(&tray_pet).context("tray pet item")?;
        tray_menu.append(&tray_sound).context("tray sound item")?;
        tray_menu.append(&tray_volume).context("tray volume item")?;
        tray_menu.append(&tray_quiet).context("tray quiet item")?;
        tray_menu.append(&tray_top).context("tray top item")?;
        tray_menu
            .append(&tray_fullscreen)
            .context("tray fullscreen item")?;
        tray_menu
            .append(&tray_autostart)
            .context("tray autostart item")?;
        tray_menu.append(&separator).context("tray separator")?;
        tray_menu
            .append(&tray_open_config)
            .context("tray open config item")?;
        tray_menu.append(&about_tray).context("tray about item")?;
        tray_menu.append(&separator2).context("tray separator 2")?;
        tray_menu.append(&quit_tray).context("tray quit item")?;

        let context = Menu::new();
        let ctx_visible = MenuItem::new(
            if state.visible {
                "隐藏宠物"
            } else {
                "显示宠物"
            },
            true,
            None,
        );
        let ctx_play = CheckMenuItem::new("逗它玩", true, state.playing, None);
        let ctx_size = Submenu::new("尺寸", true);
        let ctx_size_small = CheckMenuItem::new("小 3x", true, state.scale == 3, None);
        let ctx_size_medium = CheckMenuItem::new("中 4x", true, state.scale == 4, None);
        let ctx_size_large = CheckMenuItem::new("大 5x", true, state.scale == 5, None);
        ctx_size
            .append(&ctx_size_small)
            .context("ctx size small item")?;
        ctx_size
            .append(&ctx_size_medium)
            .context("ctx size medium item")?;
        ctx_size
            .append(&ctx_size_large)
            .context("ctx size large item")?;
        let ctx_pet = Submenu::new("角色", true);
        let ctx_pet_gum = CheckMenuItem::new("小电视", true, state.pet == PetKind::GumBot, None);
        let ctx_pet_mimic = CheckMenuItem::new("宝箱怪", true, state.pet == PetKind::Mimic, None);
        let ctx_pet_last_tick =
            CheckMenuItem::new("黑猫", true, state.pet == PetKind::LastTick, None);
        ctx_pet.append(&ctx_pet_gum).context("ctx pet gum item")?;
        ctx_pet
            .append(&ctx_pet_mimic)
            .context("ctx pet mimic item")?;
        ctx_pet
            .append(&ctx_pet_last_tick)
            .context("ctx pet last tick item")?;
        let ctx_sound = CheckMenuItem::new("音效", true, state.sound, None);
        let ctx_volume = Submenu::new("音量", true);
        let ctx_volume_low = CheckMenuItem::new("低", true, state.volume == 0, None);
        let ctx_volume_medium = CheckMenuItem::new("中", true, state.volume == 1, None);
        let ctx_volume_high = CheckMenuItem::new("高", true, state.volume == 2, None);
        ctx_volume
            .append(&ctx_volume_low)
            .context("ctx volume low item")?;
        ctx_volume
            .append(&ctx_volume_medium)
            .context("ctx volume medium item")?;
        ctx_volume
            .append(&ctx_volume_high)
            .context("ctx volume high item")?;
        let ctx_quiet = CheckMenuItem::new("闭嘴模式", true, state.quiet, None);
        let ctx_top = CheckMenuItem::new("窗口置顶", true, state.always_on_top, None);
        let ctx_fullscreen = CheckMenuItem::new("全屏时隐藏", true, state.hide_on_fullscreen, None);
        let ctx_autostart = CheckMenuItem::new("开机自启", true, state.autostart, None);
        let ctx_open_config = MenuItem::new("打开配置目录", true, None);
        let about_ctx = MenuItem::new("关于", true, None);
        let quit_ctx = MenuItem::new("退出", true, None);
        let ctx_separator = PredefinedMenuItem::separator();
        let ctx_separator2 = PredefinedMenuItem::separator();
        context
            .append(&ctx_visible)
            .context("context visible item")?;
        context.append(&ctx_play).context("context play item")?;
        context.append(&ctx_size).context("context size item")?;
        context.append(&ctx_pet).context("context pet item")?;
        context.append(&ctx_sound).context("context sound item")?;
        context.append(&ctx_volume).context("context volume item")?;
        context.append(&ctx_quiet).context("context quiet item")?;
        context.append(&ctx_top).context("context top item")?;
        context
            .append(&ctx_fullscreen)
            .context("context fullscreen item")?;
        context
            .append(&ctx_autostart)
            .context("context autostart item")?;
        context
            .append(&ctx_separator)
            .context("context separator")?;
        context
            .append(&ctx_open_config)
            .context("context open config item")?;
        context.append(&about_ctx).context("context about item")?;
        context
            .append(&ctx_separator2)
            .context("context separator 2")?;
        context.append(&quit_ctx).context("context quit item")?;

        let ids = TrayIds {
            visible_tray: tray_visible.id().clone(),
            play_tray: tray_play.id().clone(),
            size_small_tray: tray_size_small.id().clone(),
            size_medium_tray: tray_size_medium.id().clone(),
            size_large_tray: tray_size_large.id().clone(),
            pet_gum_tray: tray_pet_gum.id().clone(),
            pet_mimic_tray: tray_pet_mimic.id().clone(),
            pet_last_tick_tray: tray_pet_last_tick.id().clone(),
            sound_tray: tray_sound.id().clone(),
            volume_low_tray: tray_volume_low.id().clone(),
            volume_medium_tray: tray_volume_medium.id().clone(),
            volume_high_tray: tray_volume_high.id().clone(),
            quiet_tray: tray_quiet.id().clone(),
            top_tray: tray_top.id().clone(),
            fullscreen_tray: tray_fullscreen.id().clone(),
            autostart_tray: tray_autostart.id().clone(),
            open_config_tray: tray_open_config.id().clone(),
            about_tray: about_tray.id().clone(),
            quit_tray: quit_tray.id().clone(),
            visible_ctx: ctx_visible.id().clone(),
            play_ctx: ctx_play.id().clone(),
            size_small_ctx: ctx_size_small.id().clone(),
            size_medium_ctx: ctx_size_medium.id().clone(),
            size_large_ctx: ctx_size_large.id().clone(),
            pet_gum_ctx: ctx_pet_gum.id().clone(),
            pet_mimic_ctx: ctx_pet_mimic.id().clone(),
            pet_last_tick_ctx: ctx_pet_last_tick.id().clone(),
            sound_ctx: ctx_sound.id().clone(),
            volume_low_ctx: ctx_volume_low.id().clone(),
            volume_medium_ctx: ctx_volume_medium.id().clone(),
            volume_high_ctx: ctx_volume_high.id().clone(),
            quiet_ctx: ctx_quiet.id().clone(),
            top_ctx: ctx_top.id().clone(),
            fullscreen_ctx: ctx_fullscreen.id().clone(),
            autostart_ctx: ctx_autostart.id().clone(),
            open_config_ctx: ctx_open_config.id().clone(),
            about_ctx: about_ctx.id().clone(),
            quit_ctx: quit_ctx.id().clone(),
        };

        let icon = TrayIconBuilder::new()
            .with_menu(Box::new(tray_menu))
            .with_icon(icon)
            .with_tooltip(tooltip_text(state.pet, state.status, state.mood))
            .with_menu_on_left_click(true)
            .with_menu_on_right_click(true)
            .build()
            .context("create tray icon")?;

        Ok(Self {
            icon,
            tray_visible,
            tray_play,
            tray_size_small,
            tray_size_medium,
            tray_size_large,
            tray_pet_gum,
            tray_pet_mimic,
            tray_pet_last_tick,
            tray_sound,
            tray_volume_low,
            tray_volume_medium,
            tray_volume_high,
            tray_quiet,
            tray_top,
            tray_fullscreen,
            tray_autostart,
            ctx_visible,
            ctx_play,
            ctx_size_small,
            ctx_size_medium,
            ctx_size_large,
            ctx_pet_gum,
            ctx_pet_mimic,
            ctx_pet_last_tick,
            ctx_sound,
            ctx_volume_low,
            ctx_volume_medium,
            ctx_volume_high,
            ctx_quiet,
            ctx_top,
            ctx_fullscreen,
            ctx_autostart,
            context,
            ids,
        })
    }

    pub fn action_for(&self, id: &MenuId) -> Option<TrayAction> {
        if id == &self.ids.visible_tray || id == &self.ids.visible_ctx {
            Some(TrayAction::ToggleVisible)
        } else if id == &self.ids.play_tray || id == &self.ids.play_ctx {
            Some(TrayAction::Play)
        } else if id == &self.ids.size_small_tray || id == &self.ids.size_small_ctx {
            Some(TrayAction::SetSize(3))
        } else if id == &self.ids.size_medium_tray || id == &self.ids.size_medium_ctx {
            Some(TrayAction::SetSize(4))
        } else if id == &self.ids.size_large_tray || id == &self.ids.size_large_ctx {
            Some(TrayAction::SetSize(5))
        } else if id == &self.ids.pet_gum_tray || id == &self.ids.pet_gum_ctx {
            Some(TrayAction::SelectPet(PetKind::GumBot))
        } else if id == &self.ids.pet_mimic_tray || id == &self.ids.pet_mimic_ctx {
            Some(TrayAction::SelectPet(PetKind::Mimic))
        } else if id == &self.ids.pet_last_tick_tray || id == &self.ids.pet_last_tick_ctx {
            Some(TrayAction::SelectPet(PetKind::LastTick))
        } else if id == &self.ids.sound_tray || id == &self.ids.sound_ctx {
            Some(TrayAction::ToggleSound)
        } else if id == &self.ids.volume_low_tray || id == &self.ids.volume_low_ctx {
            Some(TrayAction::SetVolume(0))
        } else if id == &self.ids.volume_medium_tray || id == &self.ids.volume_medium_ctx {
            Some(TrayAction::SetVolume(1))
        } else if id == &self.ids.volume_high_tray || id == &self.ids.volume_high_ctx {
            Some(TrayAction::SetVolume(2))
        } else if id == &self.ids.quiet_tray || id == &self.ids.quiet_ctx {
            Some(TrayAction::ToggleQuiet)
        } else if id == &self.ids.top_tray || id == &self.ids.top_ctx {
            Some(TrayAction::ToggleAlwaysOnTop)
        } else if id == &self.ids.fullscreen_tray || id == &self.ids.fullscreen_ctx {
            Some(TrayAction::ToggleFullscreenHide)
        } else if id == &self.ids.autostart_tray || id == &self.ids.autostart_ctx {
            Some(TrayAction::ToggleAutostart)
        } else if id == &self.ids.open_config_tray || id == &self.ids.open_config_ctx {
            Some(TrayAction::OpenConfigDir)
        } else if id == &self.ids.about_tray || id == &self.ids.about_ctx {
            Some(TrayAction::About)
        } else if id == &self.ids.quit_tray || id == &self.ids.quit_ctx {
            Some(TrayAction::Quit)
        } else {
            None
        }
    }

    pub fn set_state(&self, state: TrayState) {
        self.tray_visible.set_checked(state.visible);
        self.tray_play.set_checked(state.playing);
        self.ctx_play.set_checked(state.playing);
        self.tray_play.set_text(if state.playing {
            "别逗了"
        } else {
            "逗它玩"
        });
        self.ctx_play.set_text(if state.playing {
            "别逗了"
        } else {
            "逗它玩"
        });
        self.ctx_visible.set_text(if state.visible {
            "隐藏宠物"
        } else {
            "显示宠物"
        });
        self.tray_size_small.set_checked(state.scale == 3);
        self.tray_size_medium.set_checked(state.scale == 4);
        self.tray_size_large.set_checked(state.scale == 5);
        self.ctx_size_small.set_checked(state.scale == 3);
        self.ctx_size_medium.set_checked(state.scale == 4);
        self.ctx_size_large.set_checked(state.scale == 5);
        self.tray_pet_gum.set_checked(state.pet == PetKind::GumBot);
        self.tray_pet_mimic.set_checked(state.pet == PetKind::Mimic);
        self.tray_pet_last_tick
            .set_checked(state.pet == PetKind::LastTick);
        self.ctx_pet_gum.set_checked(state.pet == PetKind::GumBot);
        self.ctx_pet_mimic.set_checked(state.pet == PetKind::Mimic);
        self.ctx_pet_last_tick
            .set_checked(state.pet == PetKind::LastTick);
        self.tray_sound.set_checked(state.sound);
        self.ctx_sound.set_checked(state.sound);
        self.tray_volume_low.set_checked(state.volume == 0);
        self.tray_volume_medium.set_checked(state.volume == 1);
        self.tray_volume_high.set_checked(state.volume == 2);
        self.ctx_volume_low.set_checked(state.volume == 0);
        self.ctx_volume_medium.set_checked(state.volume == 1);
        self.ctx_volume_high.set_checked(state.volume == 2);
        self.tray_quiet.set_checked(state.quiet);
        self.ctx_quiet.set_checked(state.quiet);
        self.tray_top.set_checked(state.always_on_top);
        self.ctx_top.set_checked(state.always_on_top);
        self.tray_fullscreen.set_checked(state.hide_on_fullscreen);
        self.ctx_fullscreen.set_checked(state.hide_on_fullscreen);
        self.tray_autostart.set_checked(state.autostart);
        self.ctx_autostart.set_checked(state.autostart);
        self.set_status(state.pet, state.status, state.mood);
    }

    pub fn set_status(&self, pet: PetKind, status: &str, mood: &str) {
        if let Err(err) = self.icon.set_tooltip(Some(tooltip_text(pet, status, mood))) {
            crate::logging::warn(&format!("failed to update tray tooltip: {err}"));
        }
    }

    pub fn set_icon(&self, icon: Icon) {
        if let Err(err) = self.icon.set_icon(Some(icon)) {
            crate::logging::warn(&format!("failed to update tray icon: {err}"));
        }
    }

    pub fn show_context_menu(&self, hwnd: isize) {
        unsafe {
            let _ = self.context.show_context_menu_for_hwnd(hwnd, None);
        }
    }
}

fn tooltip_text(pet: PetKind, status: &str, mood: &str) -> String {
    format!("DeskPet · {} · {status} · 心情：{mood}", pet.label())
}

pub fn icon_from_sheet(sheet: &PetSheet, row: u32, kind: PetKind) -> Result<Icon> {
    let rgba = tray_icon_rgba(sheet, row, kind)?;
    Icon::from_rgba(rgba, 64, 64).map_err(|err| anyhow!("invalid tray icon: {err:?}"))
}

fn tray_icon_rgba(sheet: &PetSheet, row: u32, kind: PetKind) -> Result<Vec<u8>> {
    const SIZE: u32 = 64;
    const MAX_PET: f32 = 46.0;
    const OUTER: f32 = 30.0;
    const INNER: f32 = 25.0;

    // Mimic's global crop includes the long attack tongue; use a compact
    // per-frame crop so the chest is readable at 16-32px in the tray.
    let crop = if kind == PetKind::Mimic {
        crate::assets::Rect {
            x: 28,
            y: 14,
            width: 48,
            height: 40,
        }
    } else {
        sheet.crop
    };
    if row >= sheet.rows
        || crop.width == 0
        || crop.height == 0
        || crop.x + crop.width > sheet.cell_width
        || crop.y + crop.height > sheet.cell_height
    {
        anyhow::bail!("tray icon crop is outside the pet sheet");
    }
    let sx = crop.x;
    let sy = crop.y + row * sheet.cell_height;
    let frame = image::imageops::crop_imm(&sheet.rgba, sx, sy, crop.width, crop.height).to_image();
    let scale = (MAX_PET / frame.width() as f32).min(MAX_PET / frame.height() as f32);
    let pet_w = ((frame.width() as f32 * scale).round() as u32).max(1);
    let pet_h = ((frame.height() as f32 * scale).round() as u32).max(1);
    let pet = image::imageops::resize(&frame, pet_w, pet_h, image::imageops::FilterType::Nearest);

    let mut rgba = vec![0u8; (SIZE * SIZE * 4) as usize];
    let center = SIZE as f32 * 0.5;
    for y in 0..SIZE {
        for x in 0..SIZE {
            let dx = x as f32 + 0.5 - center;
            let dy = y as f32 + 0.5 - center;
            let distance = (dx * dx + dy * dy).sqrt();
            if distance > OUTER {
                continue;
            }
            let color = if distance >= INNER {
                [28, 28, 30, 255]
            } else {
                [255, 232, 140, 255]
            };
            let i = ((y * SIZE + x) * 4) as usize;
            rgba[i..i + 4].copy_from_slice(&color);
        }
    }

    let offset_x = (SIZE - pet_w) / 2;
    let offset_y = (SIZE - pet_h) / 2;
    for y in 0..pet_h {
        for x in 0..pet_w {
            let src = pet.get_pixel(x, y);
            let alpha = src[3] as u32;
            if alpha == 0 {
                continue;
            }
            let dst_x = offset_x + x;
            let dst_y = offset_y + y;
            let i = ((dst_y * SIZE + dst_x) * 4) as usize;
            let inv = 255 - alpha;
            for channel in 0..3 {
                rgba[i + channel] =
                    ((src[channel] as u32 * alpha + rgba[i + channel] as u32 * inv) / 255) as u8;
            }
            rgba[i + 3] = (alpha + rgba[i + 3] as u32 * inv / 255) as u8;
        }
    }

    Ok(rgba)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_out_of_bounds_tray_row() {
        let sheet = crate::assets::load_pet(PetKind::GumBot).unwrap();
        assert!(tray_icon_rgba(&sheet, sheet.rows, PetKind::GumBot).is_err());
    }
}
