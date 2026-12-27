use anyhow::{Context, Result};
use muda::ContextMenu as _;
use tray_icon::menu::{CheckMenuItem, Menu, MenuId, MenuItem, PredefinedMenuItem, Submenu};
use tray_icon::{Icon, TrayIcon, TrayIconBuilder};

#[derive(Copy, Clone, Debug)]
pub struct TrayState {
    pub visible: bool,
    pub focus: bool,
    pub auto_focus: bool,
    pub sound: bool,
    pub volume: u8,
    pub quiet: bool,
    pub always_on_top: bool,
    pub hide_on_fullscreen: bool,
    pub mischief: bool,
    pub perch: bool,
    pub env_aware: bool,
    pub autostart: bool,
    pub check_updates_on_start: bool,
    pub status: &'static str,
    pub playing: bool,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum TrayAction {
    ToggleVisible,
    Play,
    ToggleFocus,
    ToggleAutoFocus,
    ToggleSound,
    SetVolume(u8),
    ToggleQuiet,
    ToggleAlwaysOnTop,
    ToggleFullscreenHide,
    ToggleMischief,
    TogglePerch,
    ToggleEnvAware,
    ToggleAutostart,
    CheckUpdate,
    ToggleStartupCheck,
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
    focus: CheckMenuItem,
    auto_focus: CheckMenuItem,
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
    check_update: MenuItem,
    startup_check: CheckMenuItem,
    more: Submenu,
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
        self.focus.set_checked(state.focus);
        self.auto_focus.set_checked(state.auto_focus);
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
        self.startup_check.set_checked(state.check_updates_on_start);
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
            .with_tooltip(tooltip_text(state.status))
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
        self.set_status(state.status);
    }

    pub fn set_update_label(&self, label: &str, highlight: bool) {
        for menu in [&self.tray_menu, &self.context_menu] {
            menu.check_update.set_text(label);
            menu.more.set_text(if highlight {
                "更多 · 有新版本"
            } else {
                "更多"
            });
        }
    }

    pub fn set_status(&self, status: &str) {
        if let Err(err) = self.icon.set_tooltip(Some(tooltip_text(status))) {
            crate::logging::warn(&format!("failed to update tray tooltip: {err}"));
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

    let focus = CheckMenuItem::new("专注模式", true, state.focus, None);
    actions.push((focus.id().clone(), TrayAction::ToggleFocus));
    let auto_focus = CheckMenuItem::new("忙时自动专注", true, state.auto_focus, None);
    actions.push((auto_focus.id().clone(), TrayAction::ToggleAutoFocus));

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
    let check_update = MenuItem::new("检查更新…", true, None);
    actions.push((check_update.id().clone(), TrayAction::CheckUpdate));
    let startup_check =
        CheckMenuItem::new("启动时检查更新", true, state.check_updates_on_start, None);
    actions.push((startup_check.id().clone(), TrayAction::ToggleStartupCheck));
    let about = MenuItem::new("关于", true, None);
    actions.push((about.id().clone(), TrayAction::About));
    let quit = MenuItem::new("退出", true, None);
    actions.push((quit.id().clone(), TrayAction::Quit));

    let behavior = Submenu::new("行为", true);
    behavior.append(&auto_focus).context("menu auto focus")?;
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
    more.append(&check_update).context("check updates")?;
    more.append(&startup_check).context("startup checks")?;
    let update_separator = PredefinedMenuItem::separator();
    more.append(&update_separator).context("update separator")?;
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
    menu.append(&focus).context("menu focus")?;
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
            focus,
            auto_focus,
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
            check_update,
            startup_check,
            more,
            actions,
        },
    ))
}

fn tooltip_text(status: &str) -> String {
    format!("DeskPet · 栗宝 · {status}")
}

pub fn app_icon() -> Result<Icon> {
    let image = image::load_from_memory(include_bytes!("../assets/tray.png"))
        .context("decode tray icon")?
        .into_rgba8();
    let (width, height) = image.dimensions();
    Icon::from_rgba(image.into_raw(), width, height).context("create tray icon")
}

#[cfg(test)]
mod tests {
    #[test]
    fn tray_matches_the_32_pixel_windows_icon() {
        let ico = include_bytes!("../assets/icon.ico");
        let count = u16::from_le_bytes([ico[4], ico[5]]) as usize;
        let (entries, _) = ico[6..6 + count * 16].as_chunks::<16>();
        let entry = entries.iter().find(|e| e[..2] == [32, 32]).unwrap();
        let length = u32::from_le_bytes(entry[8..12].try_into().unwrap()) as usize;
        let offset = u32::from_le_bytes(entry[12..16].try_into().unwrap()) as usize;
        assert_eq!(
            &ico[offset..offset + length],
            include_bytes!("../assets/tray.png")
        );
    }

    #[test]
    fn embedded_tray_icon_loads_without_the_animation_atlas() {
        super::app_icon().unwrap();
    }
}
