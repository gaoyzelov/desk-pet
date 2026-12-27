# DeskPet 素材说明

## 栗宝

`poses.png` 是使用 OpenAI ImageGen 为本项目生成的透明小熊猫姿态图。四列三行，共 12 个基础姿态。角色的识别特征是橘棕色环纹尾巴、白色脸颊和青绿色领巾。

在 Windows 上运行 `powershell -NoProfile -File tools/prepare_assets.ps1`，由三张动作原画和头像生成以下文件。

- `assets/sprites.png` 供运行时嵌入。每格 144 × 144 像素，8 列 29 行，行号和播放速度见 `src/clips.rs`。
- `assets/portrait.png` 是使用 OpenAI ImageGen 参照栗宝正脸生成的透明头像。脚本导出九档 Windows 图标 `assets/icon.ico`（16–256 像素）和同源的 `assets/tray.png`（32 像素）。
- `docs/motion.gif` 展示从运行时图集导出的完整往返步态与转身。
- `docs/preview.png` 展示待机、行走、睡眠、跳跃、挥爪和摸头。

安装向导图片由 `tools/build_installer_images.ps1` 从图标生成。图集使用镜像、缩放、位移和姿态切换制作动画。

### 移动图集

`locomotion.png` 是在原姿态图基础上使用 OpenAI ImageGen 生成的透明动作原画。上两行依次是八个行走姿势，第三行是四个转身姿势。构建脚本统一落脚线，按单帧镜像左右步态，反向播放转身动作，并生成停步过渡和尾尖摆动。静态动作使用前六列，行走使用八列，转身和收步使用前四列。

### 摸头与轻戳

`reactions.png` 使用 OpenAI ImageGen 参照 `poses.png` 生成。第一行是闭眼、侧靠与抬头，第二行是缩脸与歪头，第三行是防守和举爪。构建脚本统一落脚线、镜像生成相反朝向并导出 `docs/touch.gif`。第 14、20–23 行与第 24–28 行分别对应两种朝向。

## 字体

得意黑 Smiley Sans 由 atelierAnchor 提供，按 SIL Open Font License 1.1 分发，许可全文见 [字体许可](fonts/OFL-SmileySans.txt)。
