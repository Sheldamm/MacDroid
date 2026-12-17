<p align="center"><img src="screenshots/shell-bot.png" width="150" alt="Shell Bot，MacDroid 的小机器人，正在挥手"></p>

# MacDroid

[English](README.md) · **简体中文**

**你的安卓设备，配上 Mac 风格的桌面，还有住在上面的小机器人 Shell Bot。**

一条命令为 Debian 13 XFCE 装好 macOS 风格的桌面：菜单栏、Dock、Spotlight、应用网格和灵动岛（Dynamic Island）。它专为 [小小电脑 Tiny Computer](https://github.com/Cateners/tiny_container)（安卓上 PRoot 运行的 Debian）制作，在普通的 Debian XFCE 上也能用。

![MacDroid 运行在 Debian 13 XFCE：灵动岛收到一条消息，Shell Bot 跳起来用气泡读出消息，被拖起后又落回 Dock 上](screenshots/shell-bot-demo.gif)

## 简介

- `./install.sh` 安装软件包、主题和附加组件，并设置面板、Dock 和快捷键。被替换的文件都会先备份，`./uninstall.sh` 可以还原。
- Mac 快捷键：Alt+Space 打开 Spotlight，Ctrl+Shift+3/4/5 截图，Thunar 里有快速预览（Quick Look），还有强制退出。
- [Shell Bot](#认识-shell-bot)：在屏幕底部走路、会爬上窗口的小机器人，也可以单独在任何 X11 桌面上运行。
- 用 Rust 编写的[灵动岛](#灵动岛)：菜单栏下方的媒体、通知、计时器和剪贴板。
- 修好 PRoot 下安卓常见的问题：rofi 的黑色圆角、浏览器启动就崩溃、无法调节亮度。
- [自己的主题](#自己的外观)，有浅色和深色。`--theme=whitesur` 改用 WhiteSur。
- 在安卓平板上应用网格约半秒打开。MIT 许可证。

[安装（三条命令）](#安装)

## 认识 Shell Bot

<img src="screenshots/shell-bot-closeup.gif" alt="Shell Bot 在 Dock 上：跳跃、用气泡说话、被拖起后落下" width="420" align="right">

Shell Bot 是 MacDroid 的小机器人。它住在灵动岛里，也会在屏幕底部散步。

Shell Bot 也可以单独运行在任何 Linux 桌面上（XFCE、GNOME、KDE Plasma、Cinnamon、MATE）。在 Wayland 下它通过 XWayland 运行，只会爬到 X11 窗口上。下面这条命令把它装进你的主目录，不需要 sudo：

```sh
curl -fsSL https://raw.githubusercontent.com/Sheldamm/MacDroid/main/get-shell-bot.sh | sh
```

右键点击它可以开始专注、查看收藏架、打开设置或退出。`sh get-shell-bot.sh --uninstall` 可以卸载。主页：[sheldamm.github.io/MacDroid](https://sheldamm.github.io/MacDroid/)。

它会做的事：

- 在地面上走路，跳上 Dock 再跳下来。
- 时不时飞到窗口的标题栏上走一走。移动窗口它会跟着走；关闭窗口它就掉下来。
- 用鼠标在它头上来回蹭就是摸头：会冒出小爱心。
- 休息时会看书、画画、喝咖啡、给植物浇水、颠球等等（共 22 种姿势，按时间挑选）。
- 开始专注（Focus）后它会走出屏幕，结束时给收藏架带回一样东西（共 24 种）。
- 会叫你的名字（"Good morning, Mia!"），通知会以气泡的形式从它嘴里说出来。
- 可以拖到任何地方；松手就会掉下来，或者落在下方的窗口上。
- 眼睛跟着鼠标，跟着音乐跳舞，晚上会睡觉，还会提醒你喝水、让眼睛休息和起身活动。你生日那天它会戴上派对帽。
- 在安卓平板上只占约 1% 的单核 CPU；它监听 X 服务器的窗口变化，而不是轮询。

<br clear="right">

| 爬上窗口：飞上去，窗口消失时掉下来 | 摸摸头 |
|---|---|
| ![Shell Bot 转着天线飞到文本编辑器的标题栏上，窗口最小化后 "Whoa!" 一声掉下来](screenshots/shell-bot-climb.gif) | ![鼠标蹭 Shell Bot 的头：爱心飘起，它脸红并说 "I like you too"](screenshots/shell-bot-pet.gif) |

### 灵动岛里的十二种表情

![Shell Bot 在灵动岛里的表情](screenshots/shell-bot-expressions.png)

### 屏幕底部的 Shell Bot

![十二个 Shell Bot 姿势：坐下、看屏幕、擦脸、伸懒腰、打哈欠、被摸头、雨中撑伞、跟音乐跳舞、飞上窗口、带回发现、你的生日、睡觉](screenshots/shell-bot-poses.png)

### 休息时的另外十个动作

它按时间挑选（早上喝咖啡，晚上看星星），不会连续做同一件事：

![另外十个 Shell Bot 姿势：看书、给你画爱心、早晨咖啡、用头颠球、给小植物浇水、吹口哨、打喷嚏、夜里看星星、想到好主意、在地上发现东西](screenshots/shell-bot-poses-2.png)

### 它的收藏架

散步时它偶尔会在地上发现东西并捡起来（大约每半小时到一小时一次；新朋友 15 分钟内就会有第一件）。稀有的东西（流星、玩具飞碟、金蛋）只有完成专注后才会带回。在 **仪表盘 › Health › Its shelf** 查看它带回的东西和你们一起度过的时间：

![Shell Bot 的收藏架：已找到 24 件中的 14 件，以及一起的时间、专注次数、摸头次数、喝水杯数和休息次数](screenshots/shell-bot-shelf.png)

### 它会说中文

系统语言是中文时（`LANG=zh_CN.UTF-8` 等），Shell Bot 就说中文：问候、提醒、右键菜单、收藏架和设置窗口都是中文。也可以在 **设置 › 语言** 里手动选择 English 或中文，不用重启。

![中文的 Shell Bot：灵动岛里的喝水提醒"该喝水了"，气泡里的"早上好，Mia！"，中文右键菜单，以及中文收藏架](screenshots/shell-bot-chinese.png)

可以在 **灵动岛设置 › Shell Bot › 试试表情** 里试试各种表情，或者运行 `dynamic-island --robot happy`（还有 `pet`、`sit`、`read`、`coffee`、`ball`、`climb`、`trip`、`back`、`birthday`、`stand`）。

## 灵动岛

| 通知 | 遇到最大化或贴边的窗口时变成刘海 |
|---|---|
| ![灵动岛里的一条通知：来自 Mia 的消息](screenshots/island-notification.png) | ![窗口贴靠在左侧时，灵动岛变成顶部的刘海](screenshots/island-notch.png) |

![灵动岛仪表盘：时钟和天气、日历、媒体、快捷开关，以及 CPU、内存和磁盘](screenshots/island-dashboard.png)

- 通知、媒体、计时器，以及复制、截图和 Wi-Fi 的横幅。
- 遇到最大化或贴边的窗口时会移到菜单栏里变成刘海，不会挡住标签页；全屏视频和应用时自动隐藏。
- 仪表盘（Ctrl+Alt+I）：时钟和天气、日历、音乐、快捷开关、系统监视器、剪贴板、计算器、笔记、提醒、健康和壁纸。
- 设置窗口，包括 Shell Bot 的选项。
- 屏幕尺寸变化时自动适应，例如旋转平板。

## 自己的外观

MacDroid 的主题由 [theme/](theme/) 里的一个小 Rust 程序绘制。它借用 Mac 的布局，配色、窗口按钮和壁纸都是自己的。

| 浅色 | 深色 |
|---|---|
| ![MacDroid 浅色主题](screenshots/desktop.png) | ![MacDroid 深色主题](screenshots/desktop-dark.png) |

图标和光标来自 WhiteSur。

## 安装

在你的 XFCE 会话里，用普通用户（不是 root）运行：

```sh
git clone https://github.com/Sheldamm/MacDroid.git
cd MacDroid
./install.sh
```

脚本会依次：

1. 用 `apt-get` 安装需要的软件包（会询问 sudo 密码）。
2. 从上游下载固定版本的 WhiteSur 图标和光标。MacDroid 自己的主题已包含在仓库里。
3. 下载适合你设备（arm64 或 x86_64）的灵动岛预编译版本，并校验 sha256；没有合适的版本时才用 cargo 编译。
4. 安装打过补丁的 rofi（同样优先使用预编译的 .deb）。
5. 备份所有将被替换的文件，然后安装配置并重新加载面板和 Dock。

| 选项 | 作用 |
|---|---|
| `--no-island` | 不安装灵动岛，保留 xfce4-notifyd |
| `--no-rofi-patch` | 不安装打补丁的 rofi |
| `--no-deps` | 不安装软件包 |
| `--theme=whitesur` | 使用 WhiteSur 的 GTK 主题和壁纸 |
| `--no-themes` | 不下载 WhiteSur 图标和光标 |
| `--files-only` | 只复制配置文件 |
| `--build` | 在本机编译灵动岛和 rofi，而不是下载预编译版本 |

## 小小电脑（Tiny Computer）说明

### rofi 补丁

小小电脑的 X 服务器（Xtigervnc）会在真正的 ARGB 视觉之后列出没有 alpha 的 32 位视觉，rofi 选了最后一个，所以应用网格和 Spotlight 会出现黑色圆角。[rofi-argb/](rofi-argb/) 里的小补丁会选择真正的 ARGB 视觉。

### PRoot 下的浏览器和 VS Code

安装程序检测到 PRoot 时，会给 Brave、Chromium 和 VS Code 的启动器加上 `--no-sandbox`；Brave 还会加上 `--disable-gpu`。

### Chrome、Chromium、Brave、Edge 每个页面都显示"错误代码：5"，或 libc6 无法升级

小小容器把整行 `uname -a` 作为 PRoot 的 `--kernel-release` 传入，`uname -r` 变成 "Linux localhost 6.17.0-PRoot-Distro #1 SMP …"。Chromium 无法解析（[#615](https://github.com/Cateners/tiny_container/issues/615)），libc6 的安装脚本也无法解析（[#616](https://github.com/Cateners/tiny_container/issues/616)、[#621](https://github.com/Cateners/tiny_container/issues/621)）。一条命令即可在 `/.tiny.yaml` 中改为简短版本（会自动备份，可用 `--undo` 撤销）：

```sh
curl -fsSL https://raw.githubusercontent.com/Sheldamm/MacDroid/main/fix-uname.sh | sh
```

然后在安卓设置中强行停止小小容器，再重新打开。如果之前 libc6 升级失败：`sudo dpkg --configure -a && sudo apt -f install`。

### Wi-Fi 和电池

PRoot 看不到 Wi-Fi 设备和电池，所以 Wi-Fi 图标只显示能否上网，也没有电池图标。

## 卸载

```sh
./uninstall.sh
```

它会从 `~/.local/share/macdroid/` 里最新的备份还原文件。

## 反馈

欢迎在 [Issues](https://github.com/Sheldamm/MacDroid/issues) 和 [Discussions](https://github.com/Sheldamm/MacDroid/discussions) 提交问题、建议和 Pull Request（中文也可以）。

## 许可证

MIT，见 [LICENSE](LICENSE)。本项目与 Apple Inc. 无关，也未获其认可；"macOS" 仅用于描述外观。
