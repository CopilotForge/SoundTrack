# SoundTrack

[English](README.md) · [简体中文](README.zh-CN.md)

Route Windows application audio into **Game**, **Media**, and **Voice**, then bring each mix into OBS as a separate audio source. Adjust what your audience hears while keeping your own playback volume unchanged.

SoundTrack combines a Rust audio engine, a GPUI desktop mixer, and a companion OBS plugin. It captures application process trees through WASAPI Process Loopback and sends 48 kHz stereo Float32 audio to OBS over a local named pipe. No virtual audio device is required. The desktop mixer and OBS plugin support English and Simplified Chinese.

![SoundTrack desktop mixer showing the Game, Media, and Voice routes](docs/screenshots/soundtrack-en.jpg)

## Features

- Discover applications with audio sessions; unconfigured apps go to Game automatically.
- Save route assignments and exclusions, or add rules for applications that are not running yet.
- Adjust each route's gain and mute state with live peak meters. The default gain is 50%.
- Match applications by executable path, with optional filename fallback.
- Keep capture running in the system tray when the window is minimized.
- Let OBS start SoundTrack in the background and stop the instance it launched when OBS exits.

Explorer and system sound sessions are excluded. Voice is for application audio, such as voice chat; microphone capture and routing individual browser tabs are outside the current feature set.

## Requirements

- **Windows x64:** updated Windows 10 2004 (build 19041) or later, including Windows 10 22H2 and Windows 11. The app also probes Process Loopback initialization at runtime.
- **OBS Studio 31.1.2 x64:** the plugin targets this version's headers and ABI.
- Run SoundTrack and OBS under the same Windows user account.

## Get started

Download both Windows x64 ZIP files from [GitHub Releases](https://github.com/CopilotForge/SoundTrack/releases). Extract the desktop ZIP into a folder where you want to keep `soundtrack-desktop.exe`. If you prefer to compile both binaries, see [Build from source](#build-from-source).

1. Close OBS and extract the plugin ZIP. Copy `obs-plugins\64bit\soundtrack_obs_plugin.dll` from the archive into the matching folder in your OBS installation, then start OBS.
2. Add a **SoundTrack Route Audio** source. Set **SoundTrack Executable** to `soundtrack-desktop.exe` and select Game, Media, or Voice. The executable path is shared by all SoundTrack sources. The plugin follows the language in OBS under **Settings → General → Language**.
3. Open SoundTrack from its tray icon and click **English** in the upper right to switch from the default Simplified Chinese. Play audio in your apps and assign them to the desired routes. Use **Add app** to create a rule for an app that is offline.
4. Add one OBS source for each route you need. Check that the SoundTrack meters and corresponding OBS sources receive audio.
5. To avoid recording the same audio twice, disable overlapping OBS Desktop Audio/application audio captures and leave audio monitoring off for these sources. Use 48 kHz in OBS.

OBS launches SoundTrack in the background after loading the configured source or when you apply its executable path. An instance you opened manually remains running when OBS exits. Minimize the desktop window to keep it in the tray. Close the window or choose **Quit SoundTrack** to exit.

SoundTrack automatically saves your settings, including the interface language, to `%APPDATA%\SoundTrack\config.json`. Gain and mute adjust the mix sent to OBS while the app's playback volume stays the same.

For recording separate tracks, use OBS Advanced Audio Properties to put all three sources on track 1, then Game on track 2, Media on track 3, and Voice on track 4. Enable those tracks in the recording output settings.

For setup and troubleshooting, see the [User Guide](docs/USER_GUIDE.md).

## Build from source

Use PowerShell 7 on Windows with:

- Rustup, Visual Studio Build Tools with C++ support, and the Windows SDK. Rustup selects Rust 1.100.1 from `rust-toolchain.toml`.
- For the OBS plugin: LLVM `libclang` and matching OBS Studio 31.1.2 source/build headers.

### Desktop app

```powershell
git clone https://github.com/CopilotForge/SoundTrack.git
cd SoundTrack
cargo run --locked -p soundtrack-desktop
```

Run these commands from the repository root:

```powershell
# Run the workspace tests
cargo test --workspace --locked

# Build the desktop executable
cargo build --release --locked --target-dir target -p soundtrack-desktop
```

Run the standalone desktop executable at `target/release/soundtrack-desktop.exe`.

### OBS plugin

The plugin is a separate Cargo project, outside the root workspace. From the repository root, set the header paths to your own OBS source/build directories:

```powershell
$env:OBS_INCLUDE_DIRS = 'C:\src\obs-studio-31.1.2\libobs;C:\src\obs-build-31.1.2\config;C:\src\obs-build-31.1.2\libobs'
$env:LIBCLANG_PATH = 'C:\Program Files\LLVM\bin'
cargo build --locked --release --target x86_64-pc-windows-msvc --target-dir target --manifest-path crates/obs-plugin/Cargo.toml
New-Item -ItemType Directory -Force -Path target/release | Out-Null
Copy-Item target/x86_64-pc-windows-msvc/release/soundtrack_obs_plugin.dll target/release/
```

The OBS installation alone does not supply the source/build headers. `OBS_INCLUDE_DIRS` is a semicolon-separated list of header directories, including generated headers. The plugin is ready to copy into OBS from `target/release/soundtrack_obs_plugin.dll`.

See [OBS plugin documentation](crates/obs-plugin/README.md) for build and IPC details.

### Capture diagnostic

From the repository root, probe the capture API, then record a playing application's PID:

```powershell
cargo run -p soundtrack-audio-capture -- --check
cargo run -p soundtrack-audio-capture -- 1234 10 capture.wav
```

Replace `1234` with the target PID. The capture includes its child processes. Duration and output path are optional, defaulting to 10 seconds and `capture.wav`. `--check` tests initialization; listen to the recording to verify audio delivery.

## Project layout

| Path | Purpose |
| --- | --- |
| `desktop/` | GPUI mixer and Windows tray |
| `crates/audio-capture/` | Windows Process Loopback capture and diagnostic CLI |
| `crates/audio-protocol/` | Shared audio IPC protocol |
| `crates/obs-plugin/` | OBS audio source plugin, built separately |
| `docs/` | User documentation |

## License

[MIT](LICENSE).
