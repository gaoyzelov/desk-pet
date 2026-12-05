# desk-pet

一只常驻 Windows 桌面的黑色像素猫。抽象、搞怪、贱兮兮，喜欢倒着走。

## 功能

- 透明、置顶、无任务栏图标的桌面宠物窗口（分层窗口 + `UpdateLayeredWindow`）
- 待机、走路、睡觉、拖拽、甩飞、落地、喵/哈气/挠/打哈欠等行为
- 连续戳到第 4 下（或偶尔自己摆烂）会**碰瓷装死**，过几秒自己爬起来
- 用户长时间不理它（默认 3 分钟）会自己午睡；点击/光标靠近会醒来，醒后有冷却
- **倒着走**是刻意保留的彩蛋（素材行走左右行接反，见 `src/anim.rs` 注释）
- 中文/符号气泡，得意黑 Smiley Sans Oblique，多套贱兮兮台词，按类型/时间轮换，同类不连续重复
- 程序化合成音效（戳、拖、落地、睡觉、喵等），无外部音频文件
- 粒子：爱心、星星、Zzz、怒气、汗滴、落地灰尘
- 托盘菜单 + 右键菜单：显示/隐藏、尺寸 3x/4x/5x、音效、音量、闭嘴模式、置顶、开机自启、召回宠物、重置首次提示、关于、退出
- 托盘 tooltip 会显示当前状态（摸鱼/巡逻/睡觉/被绑架/飞行/装死/已隐藏）
- 配置与位置记忆，单实例互斥，开机自启（HKCU Run，exe 移动后自愈路径）
- 首次启动会弹一次操作提示，之后不再重复
- 深夜 00:00–05:00 会概率换成 emo 台词

## 操作

- **左键拖动**：抓住猫，松手会按拖动速度飞出去并落到任务栏上方
- **左键单击**：戳一下；连续戳会炸毛；点气泡则关闭气泡，不会拖动猫
- **右键**：打开菜单
- **托盘图标**：左键/右键打开同一套菜单

## 运行 / 构建

```bash
cargo run --release                 # 默认 CPU 渲染，不链接 wgpu
cargo run --release --features gpu  # 可选 wgpu 渲染
```

Windows 需要 Rust MSVC 工具链（本机已配置）和 Visual Studio Build Tools。产物在
`target/release/desk-pet.exe`，图标和版本信息已嵌入。默认构建约 6MB；wgpu 会显著增大体积和显存占用。

> **素材准备**：Last Tick 的原始 PNG 不随本仓库分发（素材许可禁止单独再分发文件）。
> 首次构建前请从 https://last-tick.itch.io/animated-pixel-cats-64x64 下载素材，把黑色猫精灵表放到
> `assets/pets/lasttick64/black.png`（14×72 格，64×64）；`white.png` / `ginger.png` 可选。
> 缺失时 `build.rs` 会给出提示。

调试期间可用的环境变量：

```bash
DESK_PET_RENDER=gpu        # 用 wgpu 渲染（需要 --features gpu；否则忽略并记日志）
DESK_PET_SLEEP_SECS=10     # 缩短进入睡眠的系统空闲阈值，方便测试
DESK_PET_NAP_SECS=15       # 缩短宠物自己午睡的闲置阈值，方便测试
```

## 配置

`%APPDATA%\desk-pet\config\config.toml`：

```toml
quiet = false
sound = true
volume = 1
always_on_top = true
onboarded = true
scale = 4
base_dpi = 168
last_x = 1234
last_y = 1716
```

- `quiet`：闭嘴模式，只关气泡
- `sound`：音效开关
- `volume`：0/1/2，对应低/中/高三档音量
- `scale`：3/4/5，对应小/中/大
- `onboarded`：是否已经看过首次启动提示
- `base_dpi`：首次运行时的显示器 DPI，作为视觉大小基准；跨不同 DPI 显示器时按比例换算物理尺寸
- `last_x/last_y`：宠物脚部位置（物理像素）
- 每 10 秒、拖拽结束和退出时自动保存；配置采用临时文件 + 原子替换，损坏文件会备份为 `config.toml.corrupt-*`

运行日志/崩溃记录：`%APPDATA%\desk-pet\config\desk-pet.log`（超过 1MB 自动轮转到 `desk-pet.old.log`；崩溃时 release 版还会弹 MessageBox）。

## 目录

```
src/
  main.rs       程序入口（仅负责调用 desk_pet::run）
  lib.rs        模块树、入口 re-export、App/Renderer/AppEvent 等核心类型
  app.rs        事件循环、帧调度、菜单动作、气泡/粒子/音频编排
  pet.rs        行为 FSM（Idle/Walk/Sleep/Drag/Fall/Land/React）、物理、气泡/音效请求
  anim.rs       动画剪辑与播放器
  assets.rs     嵌入精灵表加载、裁剪
  bubble.rs     得意黑气泡排版、气泡样式、台词池
  particles.rs  粒子系统与绘制
  audio.rs      程序化音效合成（rodio）
  render/       CPU 软件渲染（默认）+ 可选 wgpu 渲染
  platform/     Windows 分层窗口、工作区/光标/空闲时间、开机自启
  tray.rs       托盘/右键菜单
  config.rs     配置读写
build.rs        winresource 嵌入 exe 图标/版本信息
assets/         Last tick 黑猫精灵表、得意黑字体及许可证、ICO
```

## 素材与授权

- 黑猫精灵：Last tick《64x64 FREE Pixel Cats animated NPC》，免费/可商用、不可单独再分发素材文件；详见 `assets/CREDITS.md`
- 字体：Smiley Sans / 得意黑，SIL OFL 1.1；见 `assets/fonts/OFL-SmileySans.txt`
- 音效：全部运行时程序化合成，无外部音频素材

## 许可证

- 代码：`MIT OR Apache-2.0`，可任选其一；见 `LICENSE-MIT` 与 `LICENSE-APACHE`
- 素材：黑猫精灵来自 Last tick，不可单独再分发素材文件；字体采用 SIL OFL 1.1。详见 `assets/CREDITS.md`

## 已知限制

- Windows 专用（分层窗口实现）；macOS/Linux 尚未接入
- 跨 DPI 时宠物本体按比例换算；气泡字体目前固定物理字号，极端跨 DPI 时气泡相对大小会变化
- 未做自动更新/安装包；目前直接运行 exe
