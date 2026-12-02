# SoundTrack 使用指南

[English](USER_GUIDE.md) · [简体中文](USER_GUIDE.zh-CN.md)

SoundTrack 由桌面端和 OBS 插件组成：桌面端发现正在播放声音的应用，将应用音频分配到 Game、Media、Voice 三路；OBS 插件把选定路由作为 OBS 音频源。

## 使用前准备

- Windows x64：更新后的 Windows 10 2004（build 19041）及以上版本，或 Windows 11。
- OBS Studio 31.1.2 x64，以及匹配的 SoundTrack OBS 插件。
- SoundTrack 和 OBS 在同一 Windows 用户账户下运行。
- 从 [GitHub Releases](https://github.com/CopilotForge/SoundTrack/releases) 下载 Windows x64 ZIP 包并解压。

## 启动 SoundTrack 桌面端

运行解压目录根部的 `soundtrack-desktop.exe`。如果需要从源码构建，请参阅[从源码启动和构建](#从源码启动和构建)。

手动启动 SoundTrack 时，应用发现、音频捕获、路由混音和本地 OBS 音频连接会自动启动。主窗口顶部显示捕获状态；“音频捕获已就绪”表示当前捕获探测通过。OBS 插件启动的实例不会显示主窗口，会留在系统托盘；正常退出 OBS 时，该实例也会退出。

最小化主窗口会将 SoundTrack 收到系统托盘，后台服务仍会运行。左键单击托盘图标或右键菜单中的“打开 SoundTrack”可重新显示窗口；关闭主窗口或在托盘菜单中选择“退出 SoundTrack”会退出应用。

未保存语言偏好时，SoundTrack 启动时读取当前用户的 Windows 显示语言。系统使用简体或繁体中文时，SoundTrack 显示简体中文，其他语言则显示英文。点击主窗口右上角的 **English** 或 **简体中文** 即可切换，主窗口和托盘菜单即时更新，音频继续捕获。所选语言会保存到 `%APPDATA%\SoundTrack\config.json`，下次启动时自动恢复。

## 管理应用和路由

### 查看和分配应用

有活动音频会话的应用会出现在 Game、Media、Voice 三张路由卡片中。新应用默认进入 Game。用应用行中的下拉框切换路由；手动选择会保存为该应用的规则，后续启动时继续生效。

Explorer（Windows 桌面外壳）和系统声音会话不参与应用捕获。通过 Explorer 启动的 TeamSpeak、游戏等应用仍可独立分配路由；已有的 Explorer 规则不再生效。

需要为尚未运行的程序预先设置路由时：

1. 选择右上角“添加应用”。
2. 选择默认路由。
3. 点击“选择 .exe 文件”并选中程序。

SoundTrack 会保存该程序的完整路径，并在它运行后应用路由。搜索框可按应用名、窗口标题或路径筛选列表。

### 排除或恢复应用

点击应用行的排除按钮可将它从所有路由移除。被排除的应用会显示在页面下方“已排除应用”区域；点击“恢复捕获”可重新加入。删除手动规则会让应用恢复默认 Game 路由。

默认情况下，规则按程序路径匹配。打开“文件名回退匹配”后，SoundTrack 也会按 `.exe` 文件名匹配其他目录中的同名程序。如果电脑上有多个同名程序，可保持此选项关闭，让规则继续按路径匹配。

### 调整路由音量

每张路由卡片显示峰值电平和过载状态，并提供 0–100% 增益滑块和静音按钮。默认增益为 50%，默认未静音。增益和静音只影响 SoundTrack 混音及送往 OBS 的音频，不会改变原应用或 Windows 的播放音量。

如果应用行提示父子进程路由冲突，检查相关应用是否被分配到不同路由。将它们放到同一路由可恢复整棵进程树的捕获。需要排除其中一个应用时，查看应用行是否仍提示隔离问题。

## 在 OBS 中安装和使用插件

### 安装插件

1. 退出 OBS。
2. 在解压目录中找到 `obs-plugins\64bit\soundtrack_obs_plugin.dll`。从源码构建时，DLL 位于 `target\release`。
3. 将 DLL 复制到 OBS 安装目录的 `obs-plugins\64bit` 文件夹，例如 `C:\Program Files\obs-studio\obs-plugins\64bit`。
4. 启动 OBS。

### 添加路由音频源

插件使用 OBS 在 **设置 → 常规 → 语言** 中选定的语言。选择简体中文或繁体中文时，插件显示简体中文。其他语言下显示英文，音源名为 **SoundTrack Route Audio**。在 OBS 中更改语言后，按它的提示重启。

1. 在 OBS 的“来源”面板点击“＋”。
2. 选择“SoundTrack 路由音频”。
3. 在源属性的“SoundTrack 程序位置”中选择桌面端可执行文件，在“路由”下拉框中选择 Game、Media 或 Voice。所有 SoundTrack 路由源共用该程序位置，只需在一个源中配置。
4. 若要在 OBS 混音器中分别控制三路，请创建三个来源，并分别选择 Game、Media 和 Voice。

配置程序位置后，SoundTrack 插件会在 OBS 完成加载时静默启动桌面端；如果 OBS 已经运行，修改源属性并应用后也会启动。插件会自动连接桌面端；源属性中的状态文字可用于查看连接情况：

- “等待 SoundTrack 连接”：尚未连上桌面端。
- “已连接 SoundTrack”：插件已连上桌面端。
- 音频连接关闭后，插件会自动重连。如果提示协议版本不兼容，请用同一个 ZIP 包更新桌面端和插件。

如果 SoundTrack 在 OBS 启动前已经由用户手动打开，插件不会抢到前台；OBS 退出时也不会关闭这个手动启动的实例。确认桌面端的对应路由有电平后，OBS 中同一路由的音频源才会收到音频。之后可像其他 OBS 音频源一样将它用于录制或直播。

在 OBS 中使用 48 kHz 采样率。为避免重复录制或重复听到同一段声音，关闭重叠的桌面音频、应用音频捕获以及 SoundTrack 音源的监听。

## 常见问题

### 桌面端提示音频捕获未就绪

应用列表仍会扫描。程序根据系统版本判断是否可以尝试按应用捕获，并实际初始化 Process Loopback 接口：

- 低于 Windows 10 2004（build 19041）：显示当前系统版本和升级要求，不启动音频捕获，也不会改为录制整个播放设备的混音。
- Windows 10 2004 及以上和 Windows 11：使用相同的 Process Loopback 按进程树捕获。若初始化失败，提示会包含系统版本和具体错误；安装可用的 Windows 更新、检查 Windows Audio 服务后，点击“重试”。

SoundTrack 使用与 [OBS 31.1.2](https://github.com/obsproject/obs-studio/blob/31.1.2/plugins/win-wasapi/plugin-main.cpp#L35-L50) 相同的版本门槛，并通过启动时的接口探测判断当前系统是否可用。

开发环境可运行 `cargo run -p soundtrack-audio-capture -- --check` 查看系统版本并检查接口初始化。检查通过后，还需要让目标应用播放声音，确认对应路由有电平并在 OBS 中录制验证；初始化成功不代表已经验证真实音频和应用隔离。

### 应用没有出现在列表中

先让应用播放声音，再点击刷新。若要提前设置尚未运行的应用，请用“添加应用”选择它的 `.exe` 文件。

### OBS 找不到“SoundTrack 路由音频”

确认 DLL 位于当前 OBS 安装目录的 `obs-plugins\64bit`，且 OBS 为 x64；然后重启 OBS。此插件构建目标为 OBS 31.1.2 x64。

### OBS 源显示等待连接或没有电平

检查 OBS 源属性中的 SoundTrack 程序位置是否指向有效的桌面端可执行文件，并确认 OBS 与 SoundTrack 使用同一 Windows 用户账户。再检查桌面端捕获状态、目标应用是否有声音、应用所在路由是否正确，以及 OBS 源选中的路由是否与桌面端一致。

## 从源码启动和构建

开发环境可从仓库根目录运行：

```powershell
cargo run --locked -p soundtrack-desktop
```

按[构建说明](../README.zh-CN.md#从源码构建)生成 `soundtrack-desktop.exe` 和 `soundtrack_obs_plugin.dll`，产物位于 `target\release`。
