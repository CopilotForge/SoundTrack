# SoundTrack User Guide

[English](USER_GUIDE.md) · [简体中文](USER_GUIDE.zh-CN.md)

Use SoundTrack to send game audio, music, and voice chat to separate sources in OBS. When an app plays audio, it appears in the SoundTrack mixer. Assign it to **Game**, **Media**, or **Voice**, then add that route as an OBS audio source.

## Before you start

- Use an updated 64-bit Windows 10 version 2004 (build 19041) or later, or 64-bit Windows 11.
- Use OBS Studio 31.1.2 x64 and the SoundTrack plugin built for that version.
- Run SoundTrack and OBS under the same Windows user account.
- Download the Windows x64 ZIP from [GitHub Releases](https://github.com/CopilotForge/SoundTrack/releases), then extract it.

## Start SoundTrack

Open `soundtrack-desktop.exe` from the root of the extracted ZIP. If you are building from source, see [Run and build from source](#run-and-build-from-source).

When you open SoundTrack, it starts finding apps, capturing audio, and mixing the routes. **Audio capture ready** at the top of the mixer means the startup capture check passed. If OBS launches SoundTrack, it starts in the system tray and exits when OBS exits.

Minimize the mixer to keep SoundTrack running in the tray. Click the tray icon or choose **Open SoundTrack** from its menu to reopen the mixer. Close the mixer or choose **Quit SoundTrack** to exit.

### Change the display language

When no language choice is saved, SoundTrack uses your Windows display language at startup. It displays Simplified Chinese for Simplified or Traditional Chinese and English for all other languages. Click **English** or **简体中文** in the upper right of the mixer to switch. The mixer and tray menu update immediately while audio capture continues. SoundTrack saves your choice in `%APPDATA%\SoundTrack\config.json` and restores it the next time you start the app.

## Manage apps and routes

### Assign an app to a route

Apps with active audio sessions appear in the **Game**, **Media**, and **Voice** cards. Newly detected apps go to **Game** by default. Use the route dropdown on an app's row to move it. SoundTrack saves your choice and applies it when the app runs again.

SoundTrack excludes Windows Explorer and system sounds. Apps launched from Explorer, such as a game or TeamSpeak, can each have their own route.

To assign a route before an app starts:

1. Click **Add app** in the upper right.
2. Choose a **Default route**.
3. Click **Choose .exe file** and select the executable.

SoundTrack saves the full path and applies the route when the app runs. Use the search box to filter by app name, window title, or path.

### Exclude or restore an app

Click **Exclude** on a row to remove the app from the mix. The app appears under **Excluded apps**. Click **Resume capture** to include it again. Use **Restore default** on a routed app to return it to **Game**, or **Delete rule** to remove an exclusion rule.

SoundTrack matches rules by executable path by default. Turn on **Filename fallback** to also match programs with the same `.exe` filename in other folders. If several apps use the same filename, leave this setting off to match by path.

### Adjust a route's volume

Each route has a peak meter, a clipping indicator, a gain slider from 0% to 100%, and a **Mute** button. Routes start unmuted at 50% gain. Gain and mute adjust what OBS receives while your Windows playback volume stays the same.

If the app row reports a conflict between parent and child processes, check whether they are assigned to different routes. Put them on the same route to capture them together. If you need to exclude one, check the row for any remaining isolation warning.

## Set up the OBS plugin

### Install the plugin

1. Close OBS.
2. Find `soundtrack_obs_plugin.dll` under `obs-plugins\64bit` in the extracted ZIP, or under `target\release` if you built it from source.
3. Copy the DLL into the OBS installation's `obs-plugins\64bit` folder, for example `C:\Program Files\obs-studio\obs-plugins\64bit`.
4. Start OBS.

### Add an audio source

The plugin follows **Settings → General → Language** in OBS. It displays Simplified Chinese when OBS uses Simplified or Traditional Chinese. It displays English for all other OBS languages. Restart OBS when prompted after you change its language.

1. Click **+** in the OBS **Sources** panel and choose **SoundTrack Route Audio**.
2. Set **SoundTrack Executable** to `soundtrack-desktop.exe`. All SoundTrack sources share this path.
3. Under **Route**, choose **Game**, **Media**, or **Voice**. To adjust all three routes separately in the OBS mixer, add one source per route.
4. Play audio in an app assigned to the route. Check for activity on both the SoundTrack meter and the matching OBS mixer channel.

OBS starts SoundTrack in the background after loading or when you apply the source properties. An instance you opened manually stays running when you exit OBS. Check the source properties for the connection status:

- **Waiting for SoundTrack** means the plugin has yet to connect.
- **Connected to SoundTrack** means the audio connection is ready.
- If the connection closes, the plugin tries to reconnect. If it reports incompatible protocol versions, update both components from the same ZIP.

Set OBS to 48 kHz. Disable overlapping Desktop Audio and application audio capture sources and leave monitoring off for the SoundTrack sources to avoid capturing or hearing the same audio twice.

## Troubleshooting

### SoundTrack reports that audio capture is unavailable

SoundTrack continues to scan for apps. Per-app capture requires an updated Windows 10 version 2004 (build 19041) or later, or Windows 11. On a supported version, a Process Loopback initialization error includes the Windows version and diagnostic details. Install available Windows updates, check that the Windows Audio service is running, then click **Retry**.

From a source checkout, run `cargo run -p soundtrack-audio-capture -- --check` to check Process Loopback initialization. To verify audio delivery, play audio in the target app, check its route meter, and listen to a short OBS recording.

### An app is missing

Start playing audio in the app, then click **Refresh**. For an app that is offline, click **Add app** and select its executable.

### The SoundTrack source is missing from OBS

Check that you are running OBS Studio 31.1.2 x64 and copied the DLL to that installation's `obs-plugins\64bit` folder. Restart OBS. If OBS is in Chinese, look for **SoundTrack 路由音频** in the source list.

### OBS is waiting for SoundTrack or shows no audio level

Check that **SoundTrack Executable** points to the desktop executable and that both programs are running under the same Windows user account. Check the SoundTrack capture status, play audio in the target app, and verify that the app and OBS source are assigned to the same route.

## Run and build from source

From the repository root, start the desktop app in PowerShell:

```powershell
cargo run --locked -p soundtrack-desktop
```

Follow the [build instructions](../README.md#build-from-source) to produce `soundtrack-desktop.exe` and `soundtrack_obs_plugin.dll` in `target\release`.
