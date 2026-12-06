# DeskPet

[![CI](https://github.com/gaoyzelov/desk-pet/actions/workflows/ci.yml/badge.svg)](https://github.com/gaoyzelov/desk-pet/actions/workflows/ci.yml)
[![License: Apache-2.0](https://img.shields.io/badge/license-Apache--2.0-blue.svg)](LICENSE)
[![Platform: Windows 10/11 x64](https://img.shields.io/badge/platform-Windows%2010%2F11%20x64-0078D6.svg)]()
[![MSRV: Rust 1.92+](https://img.shields.io/badge/rust-1.92%2B-orange.svg)](Cargo.toml)

一台常驻 Windows 桌面的小电视、一只宝箱怪、一只倒着走的黑猫，或一颗薄荷团子。抽象、搞怪、贱兮兮。

> A quirky, transparent Windows desktop pet built with Rust, `winit` and a CPU
> software renderer. Four selectable characters, synthesized voices and a lot of
> attitude. Windows 10/11 x64 only.

![DeskPet preview](docs/preview.png)

## 项目简介

DeskPet 是一个常驻桌面的像素宠物。它没有任务栏图标，透明背景、置顶显示，会自己走动、
睡觉、被拖拽、被甩飞、碰瓷装死，并用得意黑气泡说一些不太礼貌的话。

仓库名仍为 `desk-pet`，安装后的产品名是 **DeskPet**。

目前提供四只可切换角色（全新安装默认**薄荷团子**）：

| 角色 | 风格 | 说明 |
|---|---|---|
| **薄荷团子 Mint Dango** | 默认角色、软糯、凉凉的嘴毒 | 合成薄荷铃音、软糯气声 |
| **Gum Bot 小电视** | 电子、故障、meta | 电子蜂鸣、静电、断电声 |
| **Mimic 宝箱怪** | 贪吃、贱、会咬人 | 木质吱呀、咬合、闷响 |
| **Last Tick 黑猫** | 初版角色、倒着走 | 合成喵叫、哈气、抓挠 |

## 功能特性

- 透明、置顶、无任务栏图标的桌面宠物窗口（分层窗口 + `UpdateLayeredWindow`）
- 纯 CPU 软件渲染，无额外显存占用
- 四只可切换宠物，每只有独立动画、中文/符号台词和程序化音色；全新安装默认薄荷团子
- 待机、走路、睡觉、拖拽、甩飞、落地、反应等行为
- **逗它玩**：菜单开启 20 秒追鼠标模式，宠物会追着光标跑、扑上去并嘴硬
- **摸头**：按住宠物上半身 0.7 秒算摸头，会冒爱心；普通位置仍是戳
- **随机整活/形态**：偶尔自动跳舞、花屏、伪装、咬人、讨食、液体化等，配专属骚话
- **捣蛋模式**（默认开）：长时间没人理时偷拽光标或趴光标，真实输入立刻中止
- **桌面环境感知**（默认开）：CPU 高负载、低电量、连续活跃过久时会吐槽，带限频
- **窗口互动**（默认开）：偶尔跳上前台窗口顶边坐着、沿边走动、跟随窗口移动，窗口失效时掉回桌面
- 不再有养成/等级/好感度/成就；摸头和互动只提供即时反应
- 连续戳第 4 下（或随机摆烂）触发**碰瓷装死**，过几秒自己爬起来
- 长时间不理它会自己午睡；点击/光标靠近会醒来，醒后有冷却
- 宠物、气泡和粒子随当前显示器 DPI 与尺寸档位同步缩放
- 紧凑图集 + 图集/气泡库缓存，降低内存并减少角色切换延迟
- Last Tick 保留“倒着走”的行走彩蛋
- 默认音频设备切换（耳机/显示器/USB 声卡）后自动重连输出
- **全屏时隐藏（默认关闭）**：可在「窗口 → 全屏时隐藏」开启；默认保持全局置顶显示，不因全屏应用让位
- 空闲时按动画帧率调度，减少不必要的唤醒和 CPU 占用
- 中文/符号气泡，得意黑 Smiley Sans Oblique，同类台词不连续重复
- 粒子：爱心、星星、Zzz、怒气、汗滴、落地灰尘
- 托盘/右键菜单 7 组：显示宠物、逗它玩、宠物（角色/尺寸）、行为（捣蛋/爬窗口/环境感知）、声音（音效/音量/闭嘴）、窗口（置顶/全屏隐藏）、更多（自启/配置目录/关于）、退出
- 托盘 tooltip 显示角色、状态（摸鱼/巡逻/睡觉/被绑架/飞行/装死/陪玩/整活/变身/爬窗/全屏让位/已隐藏）
- 配置与位置记忆、原子保存、损坏配置备份、日志轮转、单实例
- 再次启动 exe 会召回正在运行的宠物，而不是重复开一只；召回失败会提示原因
- 开机自启（HKCU Run，exe 移动后自愈路径）
- 按用户安装的 Windows 安装器：开始菜单快捷方式、卸载项，升级保留配置
- 深夜 00:00–04:59 有概率切换 emo 台词

## 快速开始

### 方式一：安装版（推荐）

从 [Releases](https://github.com/gaoyzelov/desk-pet/releases) 下载最新的
`DeskPet-v0.1.7-setup-x64.exe`。

1. 双击安装，无需管理员权限；默认安装到 `%LOCALAPPDATA%\Programs\DeskPet`；
2. 安装时可勾选开机自启（默认不勾）和桌面快捷方式（默认不勾）；
3. 从开始菜单或桌面快捷方式启动；
4. 卸载：Windows 设置 → 应用 → DeskPet；用户配置默认保留。

> 当前版本没有代码签名，Windows SmartScreen 可能提示“未知发布者”。
> 程序不联网、不请求管理员权限。

下载后可以校验安装包：

```powershell
Get-FileHash .\DeskPet-v0.1.7-setup-x64.exe -Algorithm SHA256
```

与 Release 附带的 `.sha256` 文件对比即可。

### 方式二：从源码构建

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

## 使用

- **左键拖动**：抓住宠物，松手按拖动速度甩出去，落到任务栏上方
- **左键单击**：戳一下；连续戳会炸毛；点击气泡只关闭气泡，不拖宠物
- **右键**：打开菜单
- **托盘图标**：左键/右键打开同一套菜单
- **再次启动 exe**：召回正在运行的宠物到主屏底部
- **退出**：托盘/右键菜单 → 退出；程序会把位置和配置写回

首次启动引导只显示一次。若需要再次查看，退出程序后把配置里的 `onboarded` 改为 `false`
（菜单中已不提供“重置首次提示”）。

## 配置

配置文件：`%APPDATA%\desk-pet\config\config.toml`

> 目录名仍是旧名 `desk-pet`，用于让安装版和旧便携版共享同一份配置；
> 产品显示名和主程序已经是 DeskPet。

以下为示例（`base_dpi` 第一次运行后会写入实际值）：

```toml
pet = "mint_dango"
quiet = false
sound = true
volume = 1
always_on_top = true
hide_on_fullscreen = false
mischief = true
perch = true
env_aware = true
onboarded = true
scale = 4
base_dpi = 168
last_x = 1234
last_y = 1716
```

| 键 | 默认 | 取值 | 说明 |
|---|---|---|---|
| `pet` | `mint_dango` | `mint_dango` / `gum_bot` / `mimic` / `last_tick` | 当前宠物；全新安装默认 `mint_dango` |
| `quiet` | `false` | bool | 闭嘴模式，只关气泡 |
| `sound` | `true` | bool | 音效开关 |
| `volume` | `1` | `0` / `1` / `2` | 低/中/高，实际增益约 0.35 / 0.7 / 1.0 |
| `always_on_top` | `true` | bool | 窗口置顶 |
| `hide_on_fullscreen` | `false` | bool | 全屏应用时隐藏；默认保持显示 |
| `mischief` | `true` | bool | 允许捣蛋（偷拽/趴光标） |
| `perch` | `true` | bool | 允许跳到前台窗口顶边 |
| `env_aware` | `true` | bool | 允许 CPU/电池/长时间活跃吐槽 |
| `onboarded` | `false` | bool | 是否已经看过首次引导 |
| `scale` | `4` | `3` / `4` / `5` | 小/中/大 |
| `base_dpi` | `0` | 0 或 ≥96 | 0 表示首次运行时记录当前 DPI |
| `last_x` / `last_y` | 无 | i32 | 宠物脚部位置（物理像素） |

配置每 10 秒、拖拽结束和退出时保存。写入使用临时文件 + 原子替换；损坏文件会备份为
`config.toml.corrupt-*`。

运行日志：`%APPDATA%\desk-pet\config\desk-pet.log`。超过 1 MB 轮转到
`desk-pet.old.log`。崩溃/启动失败会记录日志并弹出 MessageBox；debug 版另有控制台输出。

### 环境变量

| 变量 | 默认 | 说明 |
|---|---|---|
| `DESK_PET_SLEEP_SECS` | `300` | 系统空闲进入深度睡眠的阈值 |
| `DESK_PET_NAP_SECS` | `180` | 宠物自身闲置午睡的阈值 |

## 架构

```text
main.rs → desk_pet::run() → app.rs 事件循环
                              ├─ pet.rs 行为 FSM / 物理
                              ├─ species.rs 角色与动画剪辑映射
                              ├─ anim.rs 动画播放器
                              ├─ assets.rs 嵌入精灵表加载/裁剪
                              ├─ bubble.rs / bubble_lines.rs 气泡排版与台词
                              ├─ particles.rs 粒子
                              ├─ audio.rs 程序化音效
                              ├─ render/ CPU 软件渲染
                              ├─ tray.rs 托盘/右键菜单与图标
                              ├─ config.rs / logging.rs
                              ├─ single_instance.rs 单实例与二次启动召回
                              └─ platform/windows/ 分层窗口、DPI、自启
```

| 模块 | 职责 |
|---|---|
| `src/main.rs` | 程序入口，只调用 `desk_pet::run()` |
| `src/lib.rs` | 模块树、核心类型与入口 re-export |
| `src/app.rs` | 事件循环、帧调度、菜单动作、捣蛋/爬窗/环境编排、气泡/粒子/音频 |
| `src/pet.rs` | Idle/Walk/Sleep/Drag/Fall/Land/React/Chase/Act/Form/Leap/Dead 状态机与物理 |
| `src/acts.rs` | 随机整活/形态的剪辑、时长与效果表 |
| `src/effect.rs` | 渲染后的 tint/squash/glitch 后处理 |
| `src/environment.rs` | CPU/电池/连续活跃采样、阈值与限频 |
| `src/surface.rs` | 桌面/窗口顶边的行走范围与落地高度 |
| `src/species.rs` | 四只宠物及各自动画剪辑 |
| `src/assets.rs` | 精灵表解码、裁剪、行/列校验 |
| `src/bubble.rs` / `src/bubble_lines.rs` | 气泡渲染与按角色分组的台词池 |
| `src/render/cpu.rs` | CPU 软件渲染 |
| `src/platform/windows/` | 分层窗口、工作区/光标/DPI、前台窗口、开机自启 |
| `src/tray.rs` | 托盘/右键菜单（7 组）、动态图标 |
| `src/config.rs` / `src/logging.rs` | 配置原子读写、日志/崩溃记录 |
| `src/single_instance.rs` | 命名互斥量 + 召回事件 |

## 开发与测试

```powershell
cargo fmt --all -- --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
cargo build --release --locked
```

CI 在 Windows runner 上运行 fmt、clippy、test 和 release build，并额外构建安装器
artifact；另有 Rust 1.92 的 MSRV 检查和 `cargo-deny` 依赖许可证/安全公告检查，
见 [`.github/workflows/ci.yml`](.github/workflows/ci.yml)。

测试覆盖包含：配置/日志、FSM、气泡、音频、DPI、Surface 几何、窗口跳跃/落地、
整活剪辑边界、CPU 占用计算、低电量判定、环境限频等；窗口互动、捣蛋和多显示器
DPI 仍需手动验收。

素材生成脚本：

- `tools/prepare_assets.ps1`：生成 Gum Bot / Mimic 透明图集，以及由 Last Tick 原图裁剪的紧凑图集
- `tools/build_exe_icon.ps1`：生成多分辨率 exe 图标
- `tools/build_readme_preview.ps1`：生成 README 预览图
- `tools/build_installer_images.ps1`：生成安装向导品牌图
- `tools/package_installer.ps1`：构建并打包 Windows 安装器（需要 Inno Setup）
- `tools/package_release.ps1`：构建本地便携 zip（不随 Release 发布）
- `examples/build_mint_atlas.rs`：从薄荷团子概念图重新生成运行时图集（`cargo run --example build_mint_atlas`）

测试覆盖配置往返/原子保存/损坏备份、日志轮转、行为状态机、窄工作区、气泡选择/命中、
音效有限性、动画剪辑边界、单实例路径等；GUI 集成、多显示器 DPI 和长时间浸泡仍需手动验收。

## 素材与许可

| 素材 | 作者 | 许可 | 运行时使用 |
|---|---|---|---|
| Mint Dango 薄荷团子 | gaozelov（AI 生成） | 项目自有素材；无额外第三方限制 | 是（默认） |
| Gum Bot | GrafxKid | CC0 1.0 | 是 |
| Mimic | LuizMelo | CC0 1.0 | 是 |
| Last Tick 黑猫 | Last tick | 作者条款：禁止以文件形式再分发 | 是（`sprites.png`，由 black.png 裁剪；ginger/white 仅存档） |
| Smiley Sans / 得意黑 | atelierAnchor | SIL OFL 1.1（RFN `<Smiley>` / `<得意黑>`） | 是（嵌入字体） |
| Pumpkin | shuaa | CC0 1.0 | 否（未使用候选） |
| 应用图标 | gaozelov | 项目原创 | 是 |
| 音效 | 项目代码 | 项目原创，运行时合成 | 是 |

完整素材布局与说明见 [`assets/CREDITS.md`](assets/CREDITS.md)。

## 版权与下架声明

本项目是个人开源项目。源代码采用 **Apache-2.0**，见 [`LICENSE`](LICENSE)；
Apache-2.0 **仅覆盖本仓库作者编写的源码**，不覆盖随附第三方素材。

如果你认为本仓库中的任何素材侵犯了你的权益，请通过
[GitHub Issues](https://github.com/gaoyzelov/desk-pet/issues) 联系，我们会在确认后立即删除相关内容。
该声明仅提供下架联系渠道，不代表获得作者授权，也不替代素材本身的许可条款。

Last Tick 黑猫素材按仓库所有者要求保留并接入角色选择；若原作者或权利人提出异议，
将优先删除该目录及相关代码。第三方声明汇总见
[`THIRD_PARTY_NOTICES.md`](THIRD_PARTY_NOTICES.md)。

## 已知限制

- 仅支持 Windows 10/11 x64；非 Windows 目标当前不能编译
- 极端 DPI/多显示器切换仍有少量边缘情况，建议反馈具体配置
- 安装器按当前用户安装；未提供代码签名和自动更新
- 窗口互动只对完整位于宠物所在显示器的普通前台窗口生效；跨屏窗口、全屏/最大化窗口不参与
- GUI 集成、多显示器 DPI、窗口互动、长时间浸泡没有自动化测试
- 托盘图标、气泡/粒子锚点在 DPI 切换后的视觉微调仍可继续优化

## FAQ / 卸载

- **SmartScreen 提示未知发布者**：当前安装器和 exe 都未签名；确认来源后选择“更多信息 → 仍要运行”。
- **没有声音**：检查托盘“音效”开关、系统默认输出设备；切换设备后程序会自动重连，仍无声时查看日志中的音频错误。
- **托盘图标不见了**：Windows 可能把它收进了溢出区；程序本身仍在运行，可再次启动 exe 召回。
- **默认宠物**：全新安装默认是薄荷团子；已有配置会保留你当前选择的角色，可在「宠物 → 角色」切换。
- **怎么摸头/逗它玩**：在宠物的上半身按住约 0.7 秒是摸头；右键菜单或托盘菜单里的「逗它玩」会开启 20 秒追鼠标模式，再点一次「别逗了」可提前结束。
- **捣蛋模式**：默认开启。长时间没有鼠标/键盘输入时，宠物可能偷拽光标或趴在光标上；任何真实输入都会立刻中止。可在「行为 → 允许捣蛋」关闭。
- **环境感知**：默认开启。CPU 高负载、低电量、连续活跃过久会触发吐槽，带冷却；可在「行为 → 环境感知」关闭。只读取聚合状态，不读取进程名或内容。
- **爬窗口**：默认开启。宠物偶尔跳上前台窗口顶边坐着/走动，窗口最小化、关闭或切到其他窗口时会掉回桌面；可在「行为 → 允许爬窗口」关闭。只读取前台窗口的矩形、类名和进程 id，不读取标题或窗口内容。
- **全屏时宠物不见了**：检查「窗口 → 全屏时隐藏」是否被开启；v0.1.7 起全新配置默认关闭，宠物会保持显示。
- **多显示器/DPI**：宠物会按当前显示器 DPI 换算大小；跨屏可能有一次短暂重建。
- **卸载**：先从托盘菜单退出 DeskPet，再打开 Windows 设置 → 应用 → DeskPet，
  或运行安装目录里的 `unins000.exe`。卸载器检测到 DeskPet 仍在运行时会提示先退出。
  卸载会清理程序、快捷方式和开机自启项，但保留 `%APPDATA%\desk-pet` 里的配置；
  如需彻底清除，手动删除该目录。

## 贡献

欢迎 Issue 和 PR。提交前请：

1. 运行上面的 fmt / clippy / test；
2. 说明行为变化和手动验证步骤；
3. 不要提交来源不明的素材；
4. 保持“倒着走、贱兮兮”的人设，但不要引入隐私采集、联网或遥测。

详见 [`CONTRIBUTING.md`](CONTRIBUTING.md)。安全问题请按 [`SECURITY.md`](SECURITY.md) 私下报告。

## 作者

**gaozelov** — [GitHub](https://github.com/gaoyzelov)

问题与建议：[GitHub Issues](https://github.com/gaoyzelov/desk-pet/issues)

## 致谢

- Gum Bot：GrafxKid
- Mimic：LuizMelo
- Last Tick 黑猫：Last tick
- 字体：atelierAnchor / Smiley Sans
- Rust 生态：`winit`、`cosmic-text`、`rodio`、`tray-icon`、`muda`

## 许可证

代码：[Apache-2.0](LICENSE)。第三方素材许可见
[`THIRD_PARTY_NOTICES.md`](THIRD_PARTY_NOTICES.md) 和 [`assets/CREDITS.md`](assets/CREDITS.md)。

## Roadmap

- 代码签名
- 全局热键
- 更多互动与可选皮肤

变更记录见 [`CHANGELOG.md`](CHANGELOG.md)。
