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
    pub mischief: bool,
    pub perch: bool,
    pub env_aware: bool,
    pub autostart: bool,
    pub pet: PetKind,
    pub status: &'static str,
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
    ToggleMischief,
    TogglePerch,
    ToggleEnvAware,
    ToggleAutostart,
    OpenConfigDir,
    About,
    Quit,
}

enum VisibleMenuItem {
    Check(CheckMenuItem),
    Text(MenuItem),
}

impl VisibleMenuItem {
    fn apply(&self, visible: bool) {
        match self {
            Self::Check(item) => item.set_checked(visible),
            Self::Text(item) => item.set_text(if visible {
                "隐藏宠物"
            } else {
                "显示宠物"
            }),
        }
    }
}

struct MenuParts {
    visible: VisibleMenuItem,
    play: CheckMenuItem,
    size_small: CheckMenuItem,
    size_medium: CheckMenuItem,
    size_large: CheckMenuItem,
    pet_gum: CheckMenuItem,
    pet_mimic: CheckMenuItem,
    pet_last_tick: CheckMenuItem,
    pet_mint: CheckMenuItem,
    sound: CheckMenuItem,
    volume_low: CheckMenuItem,
    volume_medium: CheckMenuItem,
    volume_high: CheckMenuItem,
    quiet: CheckMenuItem,
    top: CheckMenuItem,
    fullscreen: CheckMenuItem,
    mischief: CheckMenuItem,
    perch: CheckMenuItem,
    env: CheckMenuItem,
    autostart: CheckMenuItem,
    actions: Vec<(MenuId, TrayAction)>,
}

impl MenuParts {
    fn apply_state(&self, state: TrayState) {
        self.visible.apply(state.visible);
        self.play.set_checked(state.playing);
        self.play.set_text(if state.playing {
            "别逗了"
        } else {
            "逗它玩"
        });
        self.size_small.set_checked(state.scale == 3);
        self.size_medium.set_checked(state.scale == 4);
        self.size_large.set_checked(state.scale == 5);
        self.pet_gum.set_checked(state.pet == PetKind::GumBot);
        self.pet_mimic.set_checked(state.pet == PetKind::Mimic);
        self.pet_last_tick
            .set_checked(state.pet == PetKind::LastTick);
        self.pet_mint.set_checked(state.pet == PetKind::MintDango);
        self.sound.set_checked(state.sound);
        self.volume_low.set_checked(state.volume == 0);
        self.volume_medium.set_checked(state.volume == 1);
        self.volume_high.set_checked(state.volume == 2);
        self.quiet.set_checked(state.quiet);
        self.top.set_checked(state.always_on_top);
        self.fullscreen.set_checked(state.hide_on_fullscreen);
        self.mischief.set_checked(state.mischief);
        self.perch.set_checked(state.perch);
        self.env.set_checked(state.env_aware);
        self.autostart.set_checked(state.autostart);
    }
}

pub struct Tray {
    icon: TrayIcon,
    tray_menu: MenuParts,
    context_menu: MenuParts,
    context: Menu,
    actions: Vec<(MenuId, TrayAction)>,
}

impl Tray {
    pub fn new(icon: Icon, state: TrayState) -> Result<Self> {
        let (tray, tray_menu) = build_menu(state, true)?;
        let (context, context_menu) = build_menu(state, false)?;
        let mut actions = tray_menu.actions.clone();
        actions.extend(context_menu.actions.iter().cloned());

        let icon = TrayIconBuilder::new()
            .with_menu(Box::new(tray))
            .with_icon(icon)
            .with_tooltip(tooltip_text(state.pet, state.status))
            .with_menu_on_left_click(true)
            .with_menu_on_right_click(true)
            .build()
            .context("create tray icon")?;

        Ok(Self {
            icon,
            tray_menu,
            context_menu,
            context,
            actions,
        })
    }

    pub fn action_for(&self, id: &MenuId) -> Option<TrayAction> {
        self.actions
            .iter()
            .find(|(menu_id, _)| menu_id == id)
            .map(|(_, action)| *action)
    }

    pub fn set_state(&self, state: TrayState) {
        self.tray_menu.apply_state(state);
        self.context_menu.apply_state(state);
        self.set_status(state.pet, state.status);
    }

    pub fn set_status(&self, pet: PetKind, status: &str) {
        if let Err(err) = self.icon.set_tooltip(Some(tooltip_text(pet, status))) {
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

fn build_menu(state: TrayState, tray: bool) -> Result<(Menu, MenuParts)> {
    let mut actions = Vec::new();
    let visible = if tray {
        let item = CheckMenuItem::new("显示宠物", true, state.visible, None);
        actions.push((item.id().clone(), TrayAction::ToggleVisible));
        VisibleMenuItem::Check(item)
    } else {
        let item = MenuItem::new(
            if state.visible {
                "隐藏宠物"
            } else {
                "显示宠物"
            },
            true,
            None,
        );
        actions.push((item.id().clone(), TrayAction::ToggleVisible));
        VisibleMenuItem::Text(item)
    };

    let play = CheckMenuItem::new("逗它玩", true, state.playing, None);
    actions.push((play.id().clone(), TrayAction::Play));

    let size_small = CheckMenuItem::new("小 3x", true, state.scale == 3, None);
    actions.push((size_small.id().clone(), TrayAction::SetSize(3)));
    let size_medium = CheckMenuItem::new("中 4x", true, state.scale == 4, None);
    actions.push((size_medium.id().clone(), TrayAction::SetSize(4)));
    let size_large = CheckMenuItem::new("大 5x", true, state.scale == 5, None);
    actions.push((size_large.id().clone(), TrayAction::SetSize(5)));
    let size = Submenu::new("尺寸", true);
    size.append(&size_small).context("menu size small item")?;
    size.append(&size_medium).context("menu size medium item")?;
    size.append(&size_large).context("menu size large item")?;

    let pet_gum = CheckMenuItem::new("小电视", true, state.pet == PetKind::GumBot, None);
    actions.push((pet_gum.id().clone(), TrayAction::SelectPet(PetKind::GumBot)));
    let pet_mimic = CheckMenuItem::new("宝箱怪", true, state.pet == PetKind::Mimic, None);
    actions.push((
        pet_mimic.id().clone(),
        TrayAction::SelectPet(PetKind::Mimic),
    ));
    let pet_last_tick = CheckMenuItem::new("黑猫", true, state.pet == PetKind::LastTick, None);
    actions.push((
        pet_last_tick.id().clone(),
        TrayAction::SelectPet(PetKind::LastTick),
    ));
    let pet_mint = CheckMenuItem::new("薄荷团子", true, state.pet == PetKind::MintDango, None);
    actions.push((
        pet_mint.id().clone(),
        TrayAction::SelectPet(PetKind::MintDango),
    ));
    let pet = Submenu::new("角色", true);
    pet.append(&pet_mint).context("menu pet mint item")?;
    pet.append(&pet_gum).context("menu pet gum item")?;
    pet.append(&pet_mimic).context("menu pet mimic item")?;
    pet.append(&pet_last_tick)
        .context("menu pet last tick item")?;

    let sound = CheckMenuItem::new("音效", true, state.sound, None);
    actions.push((sound.id().clone(), TrayAction::ToggleSound));
    let volume_low = CheckMenuItem::new("低", true, state.volume == 0, None);
    actions.push((volume_low.id().clone(), TrayAction::SetVolume(0)));
    let volume_medium = CheckMenuItem::new("中", true, state.volume == 1, None);
    actions.push((volume_medium.id().clone(), TrayAction::SetVolume(1)));
    let volume_high = CheckMenuItem::new("高", true, state.volume == 2, None);
    actions.push((volume_high.id().clone(), TrayAction::SetVolume(2)));
    let volume = Submenu::new("音量", true);
    volume.append(&volume_low).context("menu volume low item")?;
    volume
        .append(&volume_medium)
        .context("menu volume medium item")?;
    volume
        .append(&volume_high)
        .context("menu volume high item")?;

    let quiet = CheckMenuItem::new("闭嘴模式", true, state.quiet, None);
    actions.push((quiet.id().clone(), TrayAction::ToggleQuiet));
    let top = CheckMenuItem::new("窗口置顶", true, state.always_on_top, None);
    actions.push((top.id().clone(), TrayAction::ToggleAlwaysOnTop));
    let fullscreen = CheckMenuItem::new("全屏时隐藏", true, state.hide_on_fullscreen, None);
    actions.push((fullscreen.id().clone(), TrayAction::ToggleFullscreenHide));
    let mischief = CheckMenuItem::new("允许捣蛋", true, state.mischief, None);
    actions.push((mischief.id().clone(), TrayAction::ToggleMischief));
    let perch = CheckMenuItem::new("允许爬窗口", true, state.perch, None);
    actions.push((perch.id().clone(), TrayAction::TogglePerch));
    let env = CheckMenuItem::new("环境感知", true, state.env_aware, None);
    actions.push((env.id().clone(), TrayAction::ToggleEnvAware));
    let autostart = CheckMenuItem::new("开机自启", true, state.autostart, None);
    actions.push((autostart.id().clone(), TrayAction::ToggleAutostart));

    let open_config = MenuItem::new("打开配置目录", true, None);
    actions.push((open_config.id().clone(), TrayAction::OpenConfigDir));
    let about = MenuItem::new("关于", true, None);
    actions.push((about.id().clone(), TrayAction::About));
    let quit = MenuItem::new("退出", true, None);
    actions.push((quit.id().clone(), TrayAction::Quit));

    let pet_group = Submenu::new("宠物", true);
    pet_group.append(&pet).context("menu pet role item")?;
    pet_group.append(&size).context("menu pet size item")?;
    let behavior = Submenu::new("行为", true);
    behavior.append(&mischief).context("menu mischief item")?;
    behavior.append(&perch).context("menu perch item")?;
    behavior.append(&env).context("menu env item")?;
    let sound_group = Submenu::new("声音", true);
    sound_group.append(&sound).context("menu sound item")?;
    sound_group.append(&volume).context("menu volume item")?;
    sound_group.append(&quiet).context("menu quiet item")?;
    let window_group = Submenu::new("窗口", true);
    window_group.append(&top).context("menu top item")?;
    window_group
        .append(&fullscreen)
        .context("menu fullscreen item")?;
    let more = Submenu::new("更多", true);
    more.append(&autostart).context("menu autostart item")?;
    more.append(&open_config).context("menu open config item")?;
    more.append(&about).context("menu about item")?;

    let menu = Menu::new();
    match &visible {
        VisibleMenuItem::Check(item) => menu.append(item).context("menu visible item")?,
        VisibleMenuItem::Text(item) => menu.append(item).context("menu visible item")?,
    }
    menu.append(&play).context("menu play item")?;
    let separator = PredefinedMenuItem::separator();
    menu.append(&separator).context("menu separator")?;
    menu.append(&pet_group).context("menu pet group")?;
    menu.append(&behavior).context("menu behavior group")?;
    menu.append(&sound_group).context("menu sound group")?;
    menu.append(&window_group).context("menu window group")?;
    menu.append(&more).context("menu more group")?;
    let separator2 = PredefinedMenuItem::separator();
    menu.append(&separator2).context("menu separator 2")?;
    menu.append(&quit).context("menu quit item")?;

    Ok((
        menu,
        MenuParts {
            visible,
            play,
            size_small,
            size_medium,
            size_large,
            pet_gum,
            pet_mimic,
            pet_last_tick,
            pet_mint,
            sound,
            volume_low,
            volume_medium,
            volume_high,
            quiet,
            top,
            fullscreen,
            mischief,
            perch,
            env,
            autostart,
            actions,
        },
    ))
}

fn tooltip_text(pet: PetKind, status: &str) -> String {
    format!("DeskPet · {} · {status}", pet.label())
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
