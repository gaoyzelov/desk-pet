# DeskPet

[![CI](https://github.com/gaoyzelov/desk-pet/actions/workflows/ci.yml/badge.svg)](https://github.com/gaoyzelov/desk-pet/actions/workflows/ci.yml)
[![License: Apache-2.0](https://img.shields.io/badge/license-Apache--2.0-blue.svg)](LICENSE)
![Platform: Windows 10/11 x64](https://img.shields.io/badge/platform-Windows%2010%2F11%20x64-0078D6.svg)
[![MSRV: Rust 1.92+](https://img.shields.io/badge/rust-1.92%2B-orange.svg)](https://github.com/gaoyzelov/desk-pet/blob/main/Cargo.toml)

## ![栗宝](assets/tray.png) 栗宝 · Windows 桌面小熊猫

栗宝会沿着任务栏散步，困了就枕着尾巴睡觉。按住它的脑袋，它会闭眼蹭你的手。连续轻戳四下，看看它怎么从歪头、挡爪、举爪一路演到装死。

**[下载最新稳定版](https://github.com/gaoyzelov/desk-pet/releases/latest)** · [0.2.1 变更记录](CHANGELOG.md) · [反馈问题](https://github.com/gaoyzelov/desk-pet/issues)

![栗宝往返走动与转身](docs/motion.gif)

![栗宝摸头和连续轻戳](docs/touch.gif)

[查看栗宝的其他姿态](docs/preview.png)

![栗宝的短句、表情和双行提示](docs/bubbles.png)

## 安装与升级

适用于 Windows 10 21H2 及以上版本和 Windows 11 x64。当前源码版本为 **0.2.1**，已发布的安装包以 [Releases](https://github.com/gaoyzelov/desk-pet/releases) 为准。

1. 下载页面中以 `-setup-x64.exe` 结尾的安装包。安装器尚未签名，可用 `Get-FileHash .\安装包文件名.exe -Algorithm SHA256` 与同名 `.sha256` 文件核对。
2. 双击安装，默认路径为 `%LOCALAPPDATA%\Programs\DeskPet`。按需勾选桌面快捷方式和开机自启。
3. 从开始菜单或桌面启动。右键栗宝或点击任务栏通知区的头像打开菜单。桌宠窗口不会单独占一个任务栏按钮。

从 0.1.x 升级时，先退出旧程序，再运行新版安装包。位置、音量和行为偏好会保留。旧的角色和手动尺寸设置会在保存时清理。

## 在程序内升级

从 0.2.0 起，默认每次启动时在后台向 GitHub 查询最新稳定版。发现新版后，栗宝会在空闲时提醒一次。检查失败时仍可照常使用。

右键栗宝或托盘图标，选择 **更多 → 检查更新…**。看到目标版本和大小后确认下载，可在同一菜单查看百分比或取消。校验通过后再确认安装。选择稍后安装，本次运行内可回到「更多」继续。启动检查只读取版本信息；专注、闭嘴和全屏时延后气泡，自动提示每个版本只出现一次。

安装版由当前用户的安装器覆盖升级，保留用户配置和启动项，更新完成后重启。便携版会打开本机安装向导，保留原便携文件。早期没有检查更新功能的版本须先安装包含该功能的版本。需要离线使用时可关闭「更多 → 启动时检查更新」。[检查来源、校验和故障处理](docs/update-plan.md)

## 使用

- **按住头部约 0.7 秒**：栗宝闭眼蹭手。持续按住会继续蹭，一次只叫一声。
- **左键拖动**：抓住宠物，松手按拖动速度甩出去，落到任务栏上方
- **左键单击**：戳一下；连续四次会依次歪头、抬爪防守、举爪示威、装死；点击气泡只关闭气泡，不拖宠物
- **右键**：打开菜单
- **托盘图标**：左键/右键打开同一套菜单
- **再次启动 exe**：召回正在运行的宠物到主屏底部
- **退出**：托盘/右键菜单 → 退出；程序会把位置和配置写回

## 互动陪伴（默认开启）

右键栗宝或托盘头像，选择 **行为 → 互动陪伴**。这个开关统一控制键盘跟拍、主动靠近光标、爬窗口和环境提醒，默认开启。关闭时会停止接收后台设备事件、收住跟拍、取消主动靠近，并让栗宝从窗口边回到桌面。

在其他窗口输入时，栗宝也能跟拍。坐着时交替抬爪，敲得快就缩小动作，专注时更轻，睡觉时只动耳朵。跟拍保持安静，停止输入后自动收动作。隐藏栗宝也会暂停接收后台设备事件。长按时系统产生的重复按下也可能触发跟拍。

开启后，Windows 通过 winit 发送后台设备事件。栗宝只判断是否发生了一次键盘按下，不检查键位、扫描码或文字。动画只在内存中保留当前一拍的起始时间、速度档和左右方向，不保存输入历史，不写入日志或上传。配置中只保存开关。

## 陪伴与专注

- **专注模式**：在右键或托盘菜单勾选「专注模式」，栗宝会走到当前屏幕较近的一侧趴下。气泡、声音、捣蛋、爬窗和环境提示暂停，摸头、拖动和主动发起的陪玩仍可用。
- **自动专注**：在「行为 → 忙时自动专注」开启。使用电脑累计约 20 分钟后自动进入；连续闲置 3 分钟后退出。仅使用系统输入闲置时长和计时器，默认关闭。
- **逗它玩**：菜单开启 20 秒追鼠标模式，宠物会追着光标跑、扑上去并嘴硬
- **主动靠近**：互动陪伴开启时，电脑闲置后栗宝偶尔走到光标旁挥爪。你一动鼠标或敲键盘，它就停下脚步。
- **窗口互动**：互动陪伴开启时，偶尔跳上前台窗口顶边坐着、沿边走动、跟随窗口移动，窗口失效时掉回桌面。
- **环境提醒**：互动陪伴开启时，根据 CPU 高负载、低电量和连续活跃时长偶尔冒气泡，带提醒冷却。
- 宠物、气泡和粒子按当前显示器的工作区和 Windows DPI 自动适配。
- **全屏时隐藏（默认关闭）**：可在「窗口 → 全屏时隐藏」开启；默认保持全局置顶显示，不因全屏应用让位

「声音 → 闭嘴模式」只关闭气泡。需要静音时取消勾选「声音 → 音效」。如果把栗宝藏起来了，可以在通知区勾选「显示宠物」，或再次运行 DeskPet。

## 配置

配置文件：`%APPDATA%\desk-pet\config\config.toml`

> 目录名仍是旧名 `desk-pet`，用于让安装版和旧便携版共享同一份配置；
> 产品显示名和主程序已经是 DeskPet。

| 键 | 默认 | 取值 | 说明 |
|---|---|---|---|
| `quiet` | `false` | bool | 闭嘴模式，只关气泡 |
| `sound` | `true` | bool | 音效开关 |
| `volume` | `1` | `0` / `1` / `2` | 低/中/高，实际增益约 0.35 / 0.7 / 1.0 |
| `always_on_top` | `true` | bool | 窗口置顶 |
| `hide_on_fullscreen` | `false` | bool | 全屏应用时隐藏；默认保持显示 |
| `interactive` | `true` | bool | 统一控制键盘跟拍、主动靠近、爬窗口和环境提醒 |
| `check_updates_on_start` | `true` | bool | 每次主实例启动时检查 GitHub 稳定版，关闭后仍可手动检查 |
| `notified_version` | 无 | 字符串 | 已主动提醒过的版本，避免每次启动重复提示 |
| `onboarded` | `false` | bool | 是否已经看过首次引导 |
| `focus` | `false` | bool | 手动专注开关，重启后保留 |
| `auto_focus` | `false` | bool | 启用忙时自动专注，临时状态不写入配置 |
| `last_x` / `last_y` | 无 | i32 | 宠物脚部位置（物理像素） |

首次读取只有旧版四项开关的配置时，互动陪伴按新默认开启。保存后使用 `interactive` 记录你的选择，清理旧的 `mischief`、`perch`、`env_aware` 和 `keyboard_interaction` 字段。「忙时自动专注」由 `auto_focus` 单独保存。

配置每 10 秒检查位置变化，拖拽结束和退出时保存。写入使用临时文件 + 原子替换；损坏文件会备份为
`config.toml.corrupt-*`。

运行日志：`%APPDATA%\desk-pet\config\desk-pet.log`。超过 1 MB 轮转到
`desk-pet.old.log`。崩溃/启动失败会记录日志并弹出 MessageBox；debug 版另有控制台输出。

### 环境变量

| 变量 | 默认 | 说明 |
|---|---|---|
| `DESK_PET_SLEEP_SECS` | `300` | 系统空闲进入深度睡眠的阈值 |
| `DESK_PET_NAP_SECS` | `180` | 宠物自身闲置午睡的阈值 |

## 卸载

从菜单退出栗宝，再打开 Windows 设置 → 应用 → DeskPet → 卸载。卸载后保留用户配置和日志。

## 从源码构建

系统要求：

- Windows 10 21H2+ 或 Windows 11，x64
- Rust **1.92+**，MSVC 工具链（`rustup default stable-msvc`）
- Visual Studio Build Tools 2022，勾选 **Desktop development with C++**（MSVC + Windows SDK）

```powershell
git clone https://github.com/gaoyzelov/desk-pet.git
cd desk-pet
cargo run --release --locked
```

产物：`target\release\DeskPet.exe`。仓库自带运行所需素材，克隆后无需额外下载。

需要本地出安装器时，再安装 [Inno Setup](https://jrsoftware.org/isdl.php)，然后运行：

```powershell
.\tools\package_installer.ps1
```

产物：`dist\DeskPet-v<版本>-setup-x64.exe`。

## 开发与测试

```powershell
cargo fmt --all -- --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
cargo build --release --locked
```

CI 在 Windows runner 上运行 fmt、clippy、test 和 release build，并额外构建安装器
artifact；另有 Rust 1.92 的 MSRV 检查和 `cargo-deny` 依赖许可证/安全公告检查，
见 [`.github/workflows/ci.yml`](https://github.com/gaoyzelov/desk-pet/blob/main/.github/workflows/ci.yml)。

测试覆盖包含：配置/日志、FSM、气泡、音频、DPI、Surface 几何、窗口跳跃/落地、
动画帧可见性、CPU 占用计算、低电量判定、环境限频等；窗口互动、捣蛋和多显示器
DPI 仍需手动验收。

素材生成脚本：

- `tools/prepare_assets.ps1`：从三张动作原画和头像生成运行时图集、应用图标和 README 预览
- `tools/build_installer_images.ps1`：生成安装向导品牌图
- `tools/package_installer.ps1`：构建并打包 Windows 安装器（需要 Inno Setup）
- `tools/package_release.ps1`：构建本地便携 zip（不随 Release 发布）

## 素材与许可

| 素材 | 作者 | 许可 | 运行时使用 |
|---|---|---|---|
| 栗宝 | AI 生成，项目内整理 | 见 [素材说明](assets/CREDITS.md) | 是 |
| Smiley Sans / 得意黑 | atelierAnchor | SIL OFL 1.1（RFN `<Smiley>` / `<得意黑>`） | 是（嵌入字体） |
| 应用图标 | 栗宝头像原画 | 同角色素材 | 是 |
| 音效 | 项目代码 | 项目原创，运行时合成 | 是 |

完整素材布局与说明见 [`assets/CREDITS.md`](assets/CREDITS.md)。

## 贡献与许可

提交前请阅读 [贡献指南](CONTRIBUTING.md)。安全问题请按 [安全策略](SECURITY.md) 私下报告。

[Apache-2.0](LICENSE) 适用于项目源码。字体与随附素材的许可见 [第三方声明](THIRD_PARTY_NOTICES.md) 和 [素材说明](assets/CREDITS.md)。如有素材权属问题，请通过 [GitHub Issues](https://github.com/gaoyzelov/desk-pet/issues) 联系作者核实处理。
