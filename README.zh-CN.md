<p align="center"><img src="screenshots/shell-bot.png" width="150" alt="Shell Bot，MacDroid 的小机器人，正在挥手"></p>

# MacDroid

[English](README.md) · **简体中文**

**把你的安卓设备变成 Mac 风格的桌面，还有一个住在桌面上的小机器人 Shell Bot。**

一条命令即可为 Debian 13 XFCE 装好一套完整的 macOS 风格桌面：菜单栏、Dock、Spotlight、应用网格和灵动岛（Dynamic Island）。它专为 [小小电脑 Tiny Computer](https://github.com/Cateners/tiny_container)（安卓上 PRoot 运行的 Debian）制作，在普通的 Debian XFCE 上也能用。

![MacDroid 运行在 Debian 13 XFCE：灵动岛收到一条消息，Shell Bot 跳起来用气泡读出消息，被拖起后又落回 Dock 上](screenshots/shell-bot-demo.gif)

## 为什么选 MacDroid

大多数 "macOS 主题" 只换了颜色和图标。MacDroid 还带来了 Mac 的使用方式：

- **一条命令，全部装好。** `./install.sh` 安装软件包、下载主题、装好附加组件，并设置面板、Dock 和快捷键。
- **放心尝试。** 被替换的文件都会先备份，`./uninstall.sh` 可以全部还原。
- **熟悉的快捷键。** Alt+Space 打开 Spotlight，Ctrl+Shift+3/4/5 截图，文件管理器里有快速预览（Quick Look），还有强制退出。
- **Shell Bot，桌面小伙伴。** 一个会在屏幕上散步、爬上你的窗口、喜欢被摸头、在你专注时出去探险并带回纪念品的小机器人。
- **Linux 上的灵动岛。** 用 Rust 原生编写，把媒体控制、通知、计时器和剪贴板放进菜单栏下方的胶囊里。
- **手机上也流畅。** 应用网格有缓存，大约半秒就能打开；桌面依然是轻量的 XFCE。
- **为 PRoot 而做。** 修好安卓上常见的问题：rofi 的黑色圆角、浏览器无法启动、PRoot 无法调节屏幕亮度。
- **自己的外观。** MacDroid 自己绘制主题：像 Shell Bot 眼睛一样的圆角方形窗口按钮、青绿色强调色、磨砂 Dock 和两张壁纸，有浅色和深色。喜欢 WhiteSur？用 `--theme=whitesur`。
- **开源**，MIT 许可证。

**[三条命令安装 →](#安装)**

## 认识 Shell Bot

<img src="screenshots/shell-bot-closeup.gif" alt="Shell Bot 在 Dock 上：跳跃、用气泡说话、被拖起后落下" width="420" align="right">

Shell Bot 是 MacDroid 的小机器人。它住在灵动岛里，也会在屏幕底部散步。

**只想要 Shell Bot？** 它也可以单独运行在任何 Linux 桌面上（XFCE、GNOME、KDE Plasma、Cinnamon、MATE）。在 Wayland 下它通过 XWayland 运行，只会爬到 X11 窗口上。一条命令，不需要 sudo，所有文件都在你的主目录里：

```sh
curl -fsSL https://raw.githubusercontent.com/Sheldamm/MacDroid/main/get-shell-bot.sh | sh
```

右键点击它可以开始专注、查看收藏架、打开设置或退出。`sh get-shell-bot.sh --uninstall` 可以卸载。主页：**[sheldamm.github.io/MacDroid](https://sheldamm.github.io/MacDroid/)**。

- **走路和跳跃。** 在地面上溜达，跳上 Dock 再跳下来。
- **爬上你的窗口。** 时不时飞到窗口的标题栏上走一走，有时还在上面睡着。移动窗口它会跟着走；关闭窗口它就掉下来。
- **喜欢被摸头。** 用鼠标在它头上来回蹭：会冒出小爱心，它会开心地脸红。
- **休息时也不闲着。** 坐下、看看手里的小屏幕、擦擦脸、伸懒腰、打哈欠。
- **专注时出去探险。** 开始专注（Focus）后它会走出屏幕，结束时带回一样东西：螺丝、贝壳、橡皮鸭……共 24 种可以收集。
- **知道你的名字。** 给它起名字，它也会叫你的名字："Good morning, Mia!"
- **会说话。** 通知和提醒会以气泡的形式从它嘴里说出来。
- **可以拎起来。** 把它拖到任何地方，松手就会掉下来；放到窗口上方，它就落在窗口顶上。
- **会反应。** 看着你的鼠标，靠近时挥手，跟着音乐跳舞，CPU 很热时冒汗，晚上会睡觉。
- **照顾你。** 喝水、护眼、起身活动的提醒，以及 25 分钟专注模式。你生日那天它会戴上派对帽。
- **很轻。** 在手机上只占约 1% 的 CPU，用 Rust 编写。

<br clear="right">

| 爬上窗口：飞上去，窗口消失时掉下来 | 摸摸头 |
|---|---|
| ![Shell Bot 转着天线飞到文本编辑器的标题栏上，窗口最小化后 "Whoa!" 一声掉下来](screenshots/shell-bot-climb.gif) | ![鼠标蹭 Shell Bot 的头：爱心飘起，它脸红并说 "I like you too"](screenshots/shell-bot-pet.gif) |

**灵动岛里的十二种表情**

![Shell Bot 在灵动岛里的表情](screenshots/shell-bot-expressions.png)

**屏幕底部的 Shell Bot**

![十二个 Shell Bot 姿势：坐下、看屏幕、擦脸、伸懒腰、打哈欠、被摸头、雨中撑伞、跟音乐跳舞、飞上窗口、带回发现、你的生日、睡觉](screenshots/shell-bot-poses.png)

**休息时还有十个新动作。** 按时间挑选（早上喝咖啡，晚上看星星），不会连续做同一件事：

![另外十个 Shell Bot 姿势：看书、给你画爱心、早晨咖啡、用头颠球、给小植物浇水、吹口哨、打喷嚏、夜里看星星、想到好主意、在地上发现东西](screenshots/shell-bot-poses-2.png)

**它的收藏架。** 散步时它偶尔会在地上发现东西并捡起来（大约每半小时到一小时一次；新朋友 15 分钟内就会有第一件）。稀有的东西（流星、玩具飞碟、金蛋）只有完成专注后才会带回。在 **仪表盘 › Health › Its shelf** 查看它带回的东西和你们一起度过的时间：

![Shell Bot 的收藏架：已找到 24 件中的 14 件，以及一起的时间、专注次数、摸头次数、喝水杯数和休息次数](screenshots/shell-bot-shelf.png)

可以在 **Dynamic Island 设置 › Shell Bot › Try an expression** 里试试各种表情，或者运行 `dynamic-island --robot happy`（还有 `pet`、`sit`、`climb`、`trip`、`back`、`birthday`、`stand`）。

## 灵动岛

| 通知 | 遇到最大化或贴边的窗口时变成刘海 |
|---|---|
| ![灵动岛里的一条通知：来自 Mia 的消息](screenshots/island-notification.png) | ![窗口贴靠在左侧时，灵动岛变成顶部的刘海](screenshots/island-notch.png) |

![灵动岛仪表盘：时钟和天气、日历、媒体、快捷开关，以及 CPU、内存和磁盘](screenshots/island-dashboard.png)

- **通知、媒体、计时器**，以及复制、截图和 Wi-Fi 的横幅。
- **刘海模式。** 遇到最大化或贴边的窗口时会移到菜单栏里，不会挡住你的标签页。
- **全屏时自动让开**，不打扰视频和全屏应用。
- **仪表盘**（Ctrl+Alt+I）：时钟和天气、日历、音乐、快捷开关、系统监视器、剪贴板、计算器、笔记、提醒、健康和壁纸。
- **设置窗口**，包括 Shell Bot 的所有选项。
- 屏幕尺寸变化时自动适应，例如旋转平板。

## 自己的外观

MacDroid 的主题由 [theme/](theme/) 里的一个小 Rust 程序绘制。它像 Mac，但不是 macOS 的复制品。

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

- **rofi 补丁。** 小小电脑的 X 服务器（Xtigervnc）会在真正的 ARGB 视觉之后列出没有 alpha 的 32 位视觉，rofi 选了最后一个，所以应用网格和 Spotlight 会出现黑色圆角。[rofi-argb/](rofi-argb/) 里的小补丁会选择真正的 ARGB 视觉。
- **PRoot 下的浏览器和 VS Code。** 安装程序检测到 PRoot 时，会给 Brave、Chromium 和 VS Code 的启动器加上 `--no-sandbox`；Brave 还会加上 `--disable-gpu`。
- **Chrome、Chromium、Brave、Edge 每个页面都显示"错误代码：5"，或 libc6 无法升级。** 小小容器把整行 `uname -a` 作为 PRoot 的 `--kernel-release` 传入，`uname -r` 变成 "Linux localhost 6.17.0-PRoot-Distro #1 SMP …"。Chromium 无法解析（[#615](https://github.com/Cateners/tiny_container/issues/615)），libc6 的安装脚本也无法解析（[#616](https://github.com/Cateners/tiny_container/issues/616)、[#621](https://github.com/Cateners/tiny_container/issues/621)）。一条命令即可在 `/.tiny.yaml` 中改为简短版本（会自动备份，可用 `--undo` 撤销）：

  ```sh
  curl -fsSL https://raw.githubusercontent.com/Sheldamm/MacDroid/main/fix-uname.sh | sh
  ```

  然后在安卓设置中强行停止小小容器，再重新打开。如果之前 libc6 升级失败：`sudo dpkg --configure -a && sudo apt -f install`。
- **Wi-Fi 和电池。** PRoot 看不到 Wi-Fi 设备和电池，所以 Wi-Fi 图标只显示能否上网，也没有电池图标。

## 卸载

```sh
./uninstall.sh
```

它会从 `~/.local/share/macdroid/` 里最新的备份还原文件。

## 喜欢吗？

如果 MacDroid 让你的设备有了 Mac 的感觉，请给仓库点个 Star ⭐。欢迎提交 Issue 和 Pull Request（中文也可以）。

## 许可证

MIT，见 [LICENSE](LICENSE)。本项目与 Apple Inc. 无关，也未获其认可；"macOS" 仅用于描述外观。
