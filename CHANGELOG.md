# Changelog

## [0.2.1]

- 栗宝随键盘敲击即时跟拍。坐姿交替抬爪，专注时轻拍，睡觉时动耳朵，快速输入时缩短动作，停手后自然收住。
- 键盘互动只使用按下事件和节奏，动画状态保存在内存中。隐藏宠物或关闭互动陪伴时停止接收后台设备事件。
- 行为菜单精简为「忙时自动专注」和默认开启的「互动陪伴」。互动陪伴统一控制键盘跟拍、主动靠近光标、爬窗口和环境提醒。
- 旧配置首次迁移时按新默认开启互动陪伴，保存后统一用 `interactive` 记录选择，并清理旧的四项行为字段。声音、位置和自动专注偏好继续保留。
- 关闭互动陪伴时立即收住跟拍、取消靠近动作，并从窗口边回到桌面。两处菜单同步显示开关状态。

## [0.2.0]

- 统一桌面快捷方式、通知区和安装向导图标。修复全屏隐藏、跨屏缩放时的爬窗状态，减少静止时的配置写入。
- 打包前校验程序版本，卸载时保留安装目录中用户自行添加的文件。
- 启动后异步检查 GitHub 正式版，可在「更多」关闭。托盘和桌宠右键菜单支持手动检查、下载、取消、校验和确认安装。安装版升级完成后重新启动。
- 桌面宠物统一为小熊猫栗宝，更新动画、气泡、应用图标和安装向导图片。
- 移除角色选择及多角色缓存，升级时继续读取旧配置中的通用偏好。
- 统一启动、缩放和 DPI 变化时的布局计算，验证全部动画帧可见。
- 调整待机呼吸与落地节奏，新增闭眼摸头动作，修复挥爪后可能无法回到待机的问题。
- 区分轻按、摸头、拖动和抛掷，静音气泡时保留摸头爱心。
- 自动捣蛋改为走到光标旁挥爪，移除移动系统光标的逻辑。
- 新增八帧步态、双向转身与减速收步，调整尾巴摆动并按实际移动距离播放步态。
- 新增专注模式与可选的自动专注，主动休息时保留直接互动。
- 移除手动尺寸选项，按当前显示器 DPI 和可用工作区自动调整，修复跨屏拖动时仍受原屏幕边界限制的问题。
- 重新调校九组互动音效，减轻高频噪声，给短音效增加平滑收尾，避免连续触发时动作声和提示音叠加。
- 气泡改用细描边与暖色底，按文字实际轮廓收边，并按姿态贴近耳朵。单个符号缩短到 1.4 秒。
- 摸头时闭眼蹭手，长按只回应一次，抬手后睁眼。保持角色原有朝向。
- 连续轻戳的反应按歪头、抬爪防守、双爪示威、装死递进。调整摸头、轻戳和抬爪的声音、台词与气泡时长。

## [0.1.7] - 2026-12-06

### Added

- Mint Dango (薄荷团子) as the fourth selectable pet, with its own animation
  atlas, synthesized voice, speech lines, random acts and puddle form.
- The artwork is AI-generated concept art provided by the project owner and
  extracted into a compact 6x12 sprite sheet.

### Changed

- Fresh installs now default to Mint Dango. Existing configuration files keep
  their currently selected pet.
- Fresh installs keep the window always-on-top and no longer hide it while a
  fullscreen app is in the foreground; the old behaviour is still available
  from the window submenu.
- The tray/context pet submenu lists all four pets.
- Version bumped to 0.1.7.

## [0.1.6] - 2026-12-06

### Removed

- Removed the entire progression layer: per-pet affection, moods, interaction
  statistics, achievements, achievement bubbles and their configuration/UI.
  Interactions are now purely immediate reactions.

### Added

- Random idle acts and forms using the existing sprite sheets: Gum Bot dance and
  glitch form, Mimic disguise/reveal and bite/tongue, Last Tick begging, grooming,
  stretching and liquid-cat form.
- Mischief mode (default on): the pet can tug or sit on the cursor when the user
  has been idle, cancelling immediately on real input.
- Environment awareness (default on): CPU load, low battery and long active
  streaks trigger rate-limited remarks.
- Full window interaction (default on): the pet can leap onto the foreground
  window's top edge, walk along it, follow window movement and fall when the
  window becomes invalid.
- Seven-group tray/context menus with a new `行为` submenu covering mischief,
  window perching and environment awareness.

### Fixed

- Last Tick's hiss clip requested three frames from a two-frame row, showing one
  fully transparent frame.
- Corrected the stale Mimic cell-size comment.

### Changed

- Version bumped to 0.1.6.

## [0.1.5] - 2026-12-06

### Added

- Windows installer: `DeskPet-v0.1.5-setup-x64.exe` installs per user without
  UAC, adds a Start Menu shortcut, an optional desktop shortcut and an
  uninstaller, and preserves `%APPDATA%\desk-pet` on upgrade and uninstall.
- Optional install-time autostart task (unchecked by default).
- The uninstaller now refuses to run while DeskPet is still running and asks
  the user to exit it first.
- The tray/context menu includes an "open config directory" entry.
- The release publishes a `.sha256` checksum next to the setup executable, and
  CI builds the installer as a workflow artifact on every push and pull
  request.
- CI verifies the declared Rust 1.92 MSRV and runs `cargo-deny` for dependency
  licenses and security advisories.
- The installer now uses DeskPet-branded wizard artwork and a welcome page.
- The installer repoints an existing portable autostart entry at the installed
  executable.

### Changed

- The product is now called DeskPet and the executable is `DeskPet.exe`. The
  config directory, log file, mutex and autostart value keep the `desk-pet`
  name so existing installs keep their configuration.
- GitHub Releases now publish the installer only; the portable zip remains a
  local build artifact produced by `tools/package_release.ps1`.
- The declared minimum Rust version is now 1.92, matching the current
  `tray-icon` and `muda` requirements.
- Version bumped to 0.1.5.

## [0.1.4] - 2026-12-05

### Added

- Play mode: the tray/context menu can start a 20-second session where the pet
  chases the mouse cursor and pounces on it.
- Head pats: hold the upper part of a pet for 0.7 seconds to pet it instead of
  poking; pats raise affection and spawn hearts.
- Per-pet affection with four moods (嫌弃 / 还行 / 亲昵 / 黏人). Mood changes the
  pet's speech weighting, how often it approaches the cursor, and the tray
  tooltip.
- Stats and achievements: pokes, pats, throws, best throw distance, fake
  deaths, play sessions and eight achievements; unlocked achievements
  announce themselves with a bubble.
- Many more lines for all three pets, including petting, play and achievement
  barks.
- Fullscreen app detection: the pet hides itself while a fullscreen app is in
  the foreground on its monitor, and comes back afterwards. The behaviour has a
  menu toggle and is independent of the user's own show/hide state.

### Changed

- Idle animations now schedule the next wakeup from the animation frame rate,
  instead of polling at a fixed 20 Hz.
- The log file records the version, Windows build, architecture and config
  directory at startup.
- The executable carries company, internal name and comment metadata.
- Pushing a `v*` tag now builds, tests, packages and uploads the Windows zip
  through GitHub Actions.
- The tray menu and context menu gained a 逗它玩 / 别逗了 toggle and a
  全屏时隐藏 toggle.
- The tray tooltip now shows the current mood.
- Version bumped to 0.1.4.

## [0.1.3] - 2026-12-05

### Fixed

- Audio now re-opens the default output device when Windows switches devices
  (headphones, monitors, USB audio) and retries later if no device was available at startup.
- Launching a second copy now shows an explanatory dialog when the running instance
  cannot be recalled (for example, the first copy is elevated).

### Changed

- Audio device checks are rate-limited to avoid enumerating output devices on every sound.
- The audio backend no longer writes its own drop warnings to stderr in the GUI build.
- Version bumped to 0.1.3.

## [0.1.2] - 2026-12-05

### Removed

- Optional wgpu/GPU renderer and the `gpu` Cargo feature; desk-pet is CPU-only from 0.1.2.

### Changed

- Mimic sheet is cropped to the 96x64 character viewport (decoded memory ~15.9 MiB -> ~4.6 MiB).
- Last Tick sheet keeps only the 13 used rows (decoded memory ~15.8 MiB -> ~2.8 MiB).
- Decoded sheets and bubble banks are cached per pet; switching back reuses them.
- Version bumped to 0.1.2.

## [0.1.1] - 2026-12-05

### Added

- High-DPI scaling for speech bubbles, particle sizes/physics, and particle anchors.
- Full release packaging helper (`tools/package_release.ps1`).

### Changed

- Bubbles and particles are re-rendered/re-scaled when the pet size or DPI changes.
- Version bumped to 0.1.1.

## [0.1.0] - 2026-12-05

### Added

- Gum Bot, Mimic, and Last Tick selectable pets with per-pet speech and synthesized voices.
- Single-instance recall when the exe is launched again.
- Tray pet submenu, size/volume submenus, pet-aware tooltip, and redesigned app icon.
- Windows CI for format, lint, test, and release builds.
- Project notices, contribution/security docs, and README preview.

### Changed

- Code license changed to Apache-2.0 only.
- About dialog simplified to version, author, repository, and license.
- Last Tick is archived in the public repository per the owner's request, with an
  explicit takedown notice; it is not relicensed as CC0.

### Fixed

- Startup failures now show a dialog instead of silently exiting.
- Animation/sheet bounds, frame composition, CPU cache memory, Win32 handle
  lifetimes, autostart deletion errors, and several smaller robustness issues.
