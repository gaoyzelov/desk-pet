//! User-approved updates. The event loop owns the state; only a worker
//! touches the network, computes the checksum or writes a download.
mod network;
mod release;

use std::fs::{self, File, OpenOptions};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};

use crate::{AppEvent, logging};
use anyhow::{Context, Result};
use release::{RUNNING, Release};
use winit::event_loop::EventLoopProxy;

pub(crate) enum Event {
    Checked(Result<Option<Release>>),
    Progress(u8),
    Downloaded(Result<Installer>),
}

#[derive(Default)]
enum Phase {
    #[default]
    Idle,
    Checking {
        manual: bool,
    },
    Downloading(Arc<AtomicBool>),
    Ready(Installer),
}

#[derive(Default)]
pub struct Updates {
    proxy: Option<EventLoopProxy<AppEvent>>,
    phase: Phase,
    label: String,
    available: bool,
    pub notice: Option<String>,
    pub launch: Option<Installer>,
}

impl Drop for Updates {
    fn drop(&mut self) {
        if let Phase::Downloading(cancel) = &self.phase {
            cancel.store(true, Ordering::Relaxed);
        }
    }
}

impl Updates {
    pub fn attach(&mut self, proxy: EventLoopProxy<AppEvent>) {
        self.proxy = Some(proxy);
    }

    pub fn has_release(&self) -> bool {
        self.available || matches!(self.phase, Phase::Ready(_))
    }

    pub fn label(&self) -> &str {
        if self.label.is_empty() {
            "检查更新…"
        } else {
            &self.label
        }
    }

    /// Manual requests join a pending startup check and opt into its result.
    pub fn request(&mut self, manual: bool) {
        match &mut self.phase {
            Phase::Checking {
                manual: interactive,
            } => {
                *interactive |= manual;
                return;
            }
            Phase::Downloading(stop) if manual => {
                stop.store(true, Ordering::Relaxed);
                self.label = "正在取消下载…".into();
                return;
            }
            Phase::Ready(package) if manual => {
                if confirm_install(package) {
                    self.accept_install();
                }
                return;
            }
            Phase::Idle => (),
            _ => return,
        }
        self.notice = None;
        self.available = false;
        self.phase = Phase::Checking { manual };
        self.label = "检查更新中…".into();
        self.spawn(move |_| Event::Checked(network::check(manual)));
    }

    fn spawn(&mut self, task: impl FnOnce(&EventLoopProxy<AppEvent>) -> Event + Send + 'static) {
        let Some(proxy) = self.proxy.clone() else {
            self.phase = Phase::Idle;
            return;
        };
        let result = std::thread::Builder::new()
            .name("deskpet-update".into())
            .spawn(move || {
                let result = task(&proxy);
                let _ = proxy.send_event(AppEvent::Update(result));
            });
        if let Err(err) = result {
            let manual = !matches!(self.phase, Phase::Checking { manual: false });
            self.phase = Phase::Idle;
            self.fail(&err.into(), manual);
        }
    }

    fn fail(&mut self, err: &anyhow::Error, manual: bool) {
        logging::warn(&format!("update failed: {err}"));
        self.available = false;
        self.label = "检查更新…（上次失败）".into();
        if manual {
            message(
                &format!("更新未完成。\n\n{err}\n\n当前版本仍可使用，请稍后在「更多」中重试。"),
                false,
            );
        }
    }

    pub fn handle(&mut self, event: Event) {
        if let Event::Progress(percent) = event {
            if let Phase::Downloading(stop) = &self.phase
                && !stop.load(Ordering::Relaxed)
            {
                self.label = if percent == 100 {
                    "正在校验…（点击取消）".into()
                } else {
                    format!("下载中 {percent}%（点击取消）")
                };
            }
            return;
        }
        let phase = std::mem::take(&mut self.phase);
        self.label.clear();
        match (phase, event) {
            (Phase::Checking { manual }, Event::Checked(checked)) => match checked {
                Err(err) => self.fail(&err, manual),
                Ok(None) if manual => {
                    message(&format!("当前版本 v{RUNNING} 已是最新稳定版。"), false);
                }
                Ok(None) => (),
                Ok(Some(release)) => {
                    self.available = true;
                    self.label = format!("检查更新…（新版 v{}）", release.version);
                    if !manual {
                        self.notice = Some(release.version.to_string());
                        return;
                    }
                    let prompt = format!(
                        "发现新版本 v{}，当前为 v{RUNNING}。\n\n是否在 DeskPet 内下载？安装包约 {:.1} MB，来自项目的 GitHub Releases。下载期间可以继续使用，安装前会再次询问。",
                        release.version,
                        release.size as f64 / 1_048_576.0
                    );
                    if !message(&prompt, true) {
                        return;
                    }
                    self.available = false;
                    let stop = Arc::new(AtomicBool::new(false));
                    self.phase = Phase::Downloading(Arc::clone(&stop));
                    self.label = "下载中 0%（点击取消）".into();
                    self.spawn(move |proxy| {
                        Event::Downloaded(network::download(&release, &stop, |p| {
                            if proxy
                                .send_event(AppEvent::Update(Event::Progress(p)))
                                .is_err()
                            {
                                stop.store(true, Ordering::Relaxed);
                            }
                        }))
                    });
                }
            },
            (Phase::Downloading(stop), Event::Downloaded(result)) => {
                self.available = false;
                if stop.load(Ordering::Relaxed) {
                    return;
                }
                match result {
                    Ok(package) => {
                        self.label = format!("安装新版 v{}…（已校验）", package.version);
                        self.phase = Phase::Ready(package);
                        self.request(true);
                    }
                    Err(err) => self.fail(&err, true),
                }
            }
            (previous, _) => self.phase = previous,
        }
    }

    fn accept_install(&mut self) {
        if let Phase::Ready(package) = std::mem::take(&mut self.phase) {
            self.launch = Some(package);
        }
    }
}

fn confirm_install(package: &Installer) -> bool {
    let how = if package.managed {
        "确定后栗宝会退出并启动安装器，完成后重新启动。"
    } else {
        "当前为便携版或开发版。确定后栗宝会退出并启动安装向导，原便携文件仍保留。"
    };
    message(
        &format!(
            "DeskPet v{} 已下载，SHA-256 校验通过。\n\n{how}\n\n现在安装吗？选择“取消”可在本次运行的「更多」菜单里稍后安装。",
            package.version
        ),
        true,
    )
}

fn message(content: &str, question: bool) -> bool {
    use windows::Win32::UI::WindowsAndMessaging::{
        IDOK, MB_DEFBUTTON2, MB_ICONINFORMATION, MB_OK, MB_OKCANCEL, MessageBoxW,
    };
    use windows::core::{PCWSTR, w};
    let body: Vec<u16> = content.encode_utf16().chain(Some(0)).collect();
    let buttons = if question {
        MB_OKCANCEL | MB_DEFBUTTON2
    } else {
        MB_OK
    };
    // SAFETY: the UTF-16 text lives through this synchronous native dialog.
    unsafe {
        MessageBoxW(
            None,
            PCWSTR(body.as_ptr()),
            w!("DeskPet · 检查更新"),
            buttons | MB_ICONINFORMATION,
        ) == IDOK
    }
}

#[derive(Debug)]
pub struct Installer {
    path: PathBuf,
    version: semver::Version,
    managed: bool,
    guard: Option<File>,
    launched: bool,
}

/// Silent upgrades are reserved for this user's registered installation.
/// A portable binary can be located next to another app's unins000.exe.
fn installed_here() -> bool {
    use winreg::{RegKey, enums::HKEY_CURRENT_USER};
    let Ok(exe) = std::env::current_exe() else {
        return false;
    };
    let uninstall_key = r"Software\Microsoft\Windows\CurrentVersion\Uninstall\{E8D5B610-882C-41AA-BA91-5CCB1390F139}_is1";
    let Ok(key) = RegKey::predef(HKEY_CURRENT_USER).open_subkey(uninstall_key) else {
        return false;
    };
    let Ok(dir) = key.get_value::<String, _>("InstallLocation") else {
        return false;
    };
    let Ok(exe) = exe.canonicalize() else {
        return false;
    };
    let dir = Path::new(&dir);
    dir.is_absolute()
        && dir
            .join("DeskPet.exe")
            .canonicalize()
            .is_ok_and(|path| path == exe)
}

impl Installer {
    fn create(cache: &Path, release: &Release) -> Result<Self> {
        let path = cache.join(format!("package-{:032x}", fastrand::u128(..)));
        fs::create_dir_all(cache).context("无法创建本地更新缓存")?;
        fs::create_dir(&path).context("无法准备下载目录")?;
        Ok(Self {
            path: path.join(release.filename()),
            version: release.version.clone(),
            managed: installed_here(),
            guard: None,
            launched: false,
        })
    }

    fn verify(&mut self, release: &Release) -> Result<()> {
        use std::os::windows::fs::OpenOptionsExt;
        // FILE_SHARE_READ: pin the exact verified file against writes and
        // replacement until the user declines or CreateProcess has opened it.
        let mut locked = OpenOptions::new()
            .read(true)
            .share_mode(1)
            .open(&self.path)
            .context("无法锁定安装包")?;
        network::verify_bytes(&mut locked, release)?;
        self.guard = Some(locked);
        Ok(())
    }

    pub fn launch(mut self) -> Result<()> {
        anyhow::ensure!(self.guard.is_some(), "安装包尚未校验");
        let mut command = Command::new(&self.path);
        if let Some(parent) = self.path.parent() {
            command.current_dir(parent);
        }
        if self.managed {
            // A changed registration must not cause a silent install elsewhere.
            if !installed_here() {
                anyhow::bail!("安装目录已变更，请重新启动后再试");
            }
            command.args(["/SP-", "/SILENT", "/NORESTART", "/DESKPETUPDATE=1"]);
        }
        command.spawn().context("无法启动新版安装器")?;
        self.launched = true;
        Ok(())
    }
}

impl Drop for Installer {
    fn drop(&mut self) {
        self.guard.take();
        if !self.launched {
            let _ = fs::remove_file(&self.path);
            if let Some(dir) = self.path.parent() {
                let _ = fs::remove_dir(dir);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn running(phase: Phase) -> Updates {
        let mut updates = Updates::default();
        updates.phase = phase;
        updates
    }

    #[test]
    fn invalid_file_cannot_be_handed_to_the_installer_and_is_removed() -> Result<()> {
        let cache =
            std::env::temp_dir().join(format!("deskpet-corrupt-{:032x}", fastrand::u128(..)));
        let release = Release {
            version: semver::Version::new(1, 2, 3),
            size: 6,
            digest: [0; 32],
        };
        let mut package = Installer::create(&cache, &release)?;
        let path = package.path.clone();
        fs::write(&path, b"broken")?;
        assert!(package.verify(&release).is_err());
        // Use an assertion on the guard rather than invoking any executable.
        assert!(package.guard.is_none());
        drop(package);
        assert!(!path.exists());
        fs::remove_dir(cache)?;
        Ok(())
    }

    #[test]
    fn manual_request_joins_startup_instead_of_launching_a_parallel_job() {
        let mut updates = running(Phase::Checking { manual: false });
        updates.request(true);
        updates.request(true);
        assert!(matches!(updates.phase, Phase::Checking { manual: true }));
    }

    #[test]
    fn startup_never_downloads_until_the_user_asks() {
        let mut updates = running(Phase::Checking { manual: false });
        let latest = Release {
            version: semver::Version::new(10, 2, 1),
            size: 124,
            digest: [0; 32],
        };
        updates.handle(Event::Checked(Ok(Some(latest))));
        assert!(updates.has_release());
        assert_eq!(updates.notice.as_deref(), Some("10.2.1"));
        assert!(matches!(updates.phase, Phase::Idle));
        assert!(updates.launch.is_none());
    }

    #[test]
    fn cancel_does_not_trigger_installation_even_when_a_result_arrives_late() {
        let cancel = Arc::new(AtomicBool::new(false));
        let mut updates = running(Phase::Downloading(Arc::clone(&cancel)));
        updates.handle(Event::Progress(32));
        assert!(updates.label().contains("32%"));
        updates.request(true);
        let label = updates.label().to_owned();
        updates.handle(Event::Progress(94));
        assert_eq!(updates.label(), label);
        assert!(cancel.load(Ordering::Relaxed));
        updates.handle(Event::Downloaded(Err(anyhow::anyhow!("cancelled"))));
        assert!(updates.launch.is_none());
        assert!(matches!(updates.phase, Phase::Idle));
    }

    #[test]
    fn failure_on_startup_is_quiet_and_can_be_retried() {
        let mut updates = running(Phase::Checking { manual: false });
        updates.handle(Event::Checked(Err(anyhow::anyhow!("offline"))));
        assert!(matches!(updates.phase, Phase::Idle));
        assert!(!updates.has_release());
        assert!(updates.notice.is_none());
    }
}
