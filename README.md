# desk-pet

一台常驻 Windows 桌面的小电视，或一只宝箱怪。抽象、搞怪、贱兮兮，走路还带点反骨。

## 功能

- 透明、置顶、无任务栏图标的桌面宠物窗口（分层窗口 + `UpdateLayeredWindow`）
- 三种可切换的宠物：小电视 Gum Bot、宝箱怪 Mimic、黑猫 Last Tick；每个角色有独立台词和音色
- 待机、走路、睡觉、拖拽、甩飞、落地、反应等行为
- 连续戳到第 4 下（或偶尔自己摆烂）会**碰瓷装死**，过几秒自己爬起来
- 用户长时间不理它（默认 3 分钟）会自己午睡；点击/光标靠近会醒来，醒后有冷却
- **倒着走/倒着爬**是刻意保留的彩蛋；两个角色的行走映射都保留了反向趣味
- 中文/符号气泡，得意黑 Smiley Sans Oblique，多套贱兮兮台词，按类型/时间轮换，同类不连续重复
- 程序化合成音效：小电视用电子蜂鸣/静电/断电声，宝箱怪用木质吱呀/咬合/闷响；无外部音频文件
- 粒子：爱心、星星、Zzz、怒气、汗滴、落地灰尘
- 托盘菜单 + 右键菜单：显示/隐藏、角色切换、尺寸 3x/4x/5x、音效、音量、闭嘴模式、置顶、开机自启、召回宠物、重置首次提示、关于、退出
- 托盘 tooltip 会显示当前状态（摸鱼/巡逻/睡觉/被绑架/飞行/装死/已隐藏）
- 配置与位置记忆，单实例互斥，开机自启（HKCU Run，exe 移动后自愈路径）
- 首次启动会弹一次操作提示，之后不再重复
- 深夜 00:00–05:00 会概率换成 emo 台词

## 操作

- **左键拖动**：抓住猫，松手会按拖动速度飞出去并落到任务栏上方
- **左键单击**：戳一下；连续戳会炸毛；点气泡则关闭气泡，不会拖动猫
- **右键**：打开菜单
- **托盘图标**：左键/右键打开同一套菜单
- **再次启动 exe**：不会重复开一只，而是把正在运行的宠物召回到主屏底部

## 运行 / 构建

```bash
cargo run --release                 # 默认 CPU 渲染，不链接 wgpu
cargo run --release --features gpu  # 可选 wgpu 渲染
```

Windows 需要 Rust MSVC 工具链（本机已配置）和 Visual Studio Build Tools。产物在
`target/release/desk-pet.exe`，图标和版本信息已嵌入。默认构建约 6MB；wgpu 会显著增大体积和显存占用。

> 仓库自带两套 CC0 宠物素材（小电视 Gum Bot、宝箱怪 Mimic），克隆后可直接构建，不需要额外下载。
> 素材生成脚本见 `tools/prepare_assets.ps1`；原始素材与许可证说明分别在
> `assets/pets/gumbot/` 和 `assets/pets/mimic/`。

调试期间可用的环境变量：

```bash
DESK_PET_RENDER=gpu        # 用 wgpu 渲染（需要 --features gpu；否则忽略并记日志）
DESK_PET_SLEEP_SECS=10     # 缩短进入睡眠的系统空闲阈值，方便测试
DESK_PET_NAP_SECS=15       # 缩短宠物自己午睡的闲置阈值，方便测试
```

## 配置

`%APPDATA%\desk-pet\config\config.toml`：

```toml
pet = "gum_bot"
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

- `pet`：`gum_bot`、`mimic` 或 `last_tick`，当前宠物角色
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
  species.rs    宠物种类、每种宠物的动画剪辑映射
  bubble_lines.rs 每个宠物独立的中文/符号台词池
  pet.rs        行为 FSM（Idle/Walk/Sleep/Drag/Fall/Land/React）、物理、气泡/音效请求
  anim.rs       动画剪辑与播放器
  assets.rs     嵌入精灵表加载、裁剪
  bubble.rs     得意黑气泡排版、气泡样式、台词池
  particles.rs  粒子系统与绘制
  audio.rs      程序化音效合成（rodio）
  render/       CPU 软件渲染（默认）+ 可选 wgpu 渲染
  platform/     Windows 分层窗口、工作区/光标/空闲时间、开机自启
  tray.rs       托盘/右键菜单、动态托盘图标
  config.rs     配置读写
build.rs        winresource 嵌入 exe 图标/版本信息
tools/          素材图集与图标生成脚本
assets/         Gum Bot / Mimic 素材、Last tick 历史素材、得意黑字体及许可证、ICO
```

## 素材与授权

- 小电视 Gum Bot：GrafxKid，CC0 1.0；见 `assets/pets/gumbot/LICENSE.txt`
- 宝箱怪 Mimic：LuizMelo《Monsters Creatures Fantasy 2》，CC0 1.0；见 `assets/pets/mimic/LICENSE.txt`
- 字体：Smiley Sans / 得意黑，SIL OFL 1.1；见 `assets/fonts/OFL-SmileySans.txt`
- 音效：全部运行时程序化合成，无外部音频素材
- Last Tick 黑猫：初版角色，已恢复为第三只可选宠物；原始 PNG 位于 `assets/pets/lasttick64/`，作者条款不允许单独再分发素材文件

## 版权与下架声明

本项目是个人开源项目。所有素材版权归原作者所有，代码使用 MIT OR Apache-2.0。

如果你认为本仓库中的任何素材侵犯了你的权益，请通过
[GitHub Issues](https://github.com/gaoyzelov/desk-pet/issues) 联系，我们会在确认后立即删除相关内容。
该声明仅提供下架联系渠道，不代表获得作者授权，也不替代素材本身的许可条款。

Last Tick 黑猫素材按仓库所有者要求保留并接入角色选择；若原作者或权利人提出异议，将优先删除该目录及相关代码。

## 许可证

- 代码：`MIT OR Apache-2.0`，可任选其一；见 `LICENSE-MIT` 与 `LICENSE-APACHE`
- 素材：Gum Bot / Mimic 为 CC0；Last Tick 黑猫按其作者条款不可单独再分发；字体采用 SIL OFL 1.1。详见 `assets/CREDITS.md`

## 已知限制

- Windows 专用（分层窗口实现）；macOS/Linux 尚未接入
- 跨 DPI 时宠物本体按比例换算；气泡字体目前固定物理字号，极端跨 DPI 时气泡相对大小会变化
- 未做自动更新/安装包；目前直接运行 exe
