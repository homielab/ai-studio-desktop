# Google AI Studio & Gemini — Unofficial Desktop App

An unofficial, open-source desktop app for macOS (Apple Silicon) and Windows that opens Google AI Studio and Gemini in their own window instead of a browser tab. The app has no server, no account of its own, and no analytics; you sign in directly to Google, and the project is not affiliated with Google.

![License](https://img.shields.io/badge/license-MIT-blue.svg)

![Google AI Studio (Unofficial) on macOS](./screenshot.png)

## Download

**[Get the latest release](https://github.com/homielab/ai-studio-desktop/releases/latest)**

| Platform | File | Notes |
| :--- | :--- | :--- |
| macOS (Apple Silicon) | `ai-studio-desktop-X.Y.Z-mac-arm64.dmg` | signed and notarized by Apple, opens without warnings |
| Windows 10/11 | `ai-studio-desktop-setup-X.Y.Z.exe` | not code-signed, see below |

**macOS (Apple Silicon):** open the `.dmg` and drag the app to your Applications folder.

**Windows:** the installer is not code-signed (a certificate is a yearly cost for a free open-source app), so Windows flags it as unknown. This is a false alarm common with open-source software:

1. When you run the installer, you may see a blue "Windows protected your PC" window.
2. Click **More info**.
3. Click the **Run anyway** button.

### Note for Windows Users (Microsoft Edge)

If you download the file and Edge deletes it or says "This file is not commonly downloaded":

1. Hover over the file in the downloads list.
2. Click the **Three Dots (...)** icon or the trash can icon.
3. Select **Keep**.
4. In the popup, click **Show more** ⌵.
5. Click **Keep anyway**.

**Updating from 1.5 or older:** the old app offers the update by itself. Afterwards, sign in to Google once more; on a Mac, open the app again after it closes.

## Features

- **Dual Mode Support:** Switch between **AI Studio** (for prompting/devs) and **Gemini** (for general chat) via the View menu.
- **Dedicated Workspace:** Runs as a standalone app with its own icon, keeping your AI workflow separate from Chrome tabs.
- **Global Hotkey (Toggle):** Press `Ctrl+Shift+A` on macOS or Windows to instantly show/hide the window from anywhere. You can change it in **Settings**.
- **Quick New Chat:** Press `Ctrl+Shift+N` on macOS or Windows from anywhere (or `Cmd/Ctrl+N` in the app) to jump straight to a new conversation in your current mode. This global key can be changed in **Settings** too.
- **Find in Page:** Search the current page with `Cmd/Ctrl+F` (`Enter` for next, `Shift+Enter` for previous, `Esc` to close).
- **Keyboard Shortcuts:** View all available shortcuts anytime from the **Help** menu.
- **Settings:** Open with `Cmd+,` (app menu on macOS) or `Ctrl+,` (File menu on Windows) to change the global shortcuts, turn on **Launch at login** (the app starts quietly in the tray), or restore the default keys.
- **Proxy:** Enter a SOCKS5 or HTTP proxy in **Settings** (for example `socks5://127.0.0.1:1080`) to use it for this app only, including its update checks. The app restarts to apply it. Proxies with a user name and password are not supported; on a Mac this needs macOS 14 or later.
- **Remembers Its Place:** The window reopens at the size and position you left it, maximized if it was. If that screen is no longer connected, it opens in the middle of your main screen.
- **Reset App Data:** Sign out, reset settings, and restart the app from the **Help** menu.
- **System Tray Support:** Closing the window keeps the app running in the system tray (the menu bar on macOS), so your session stays alive. Click the tray icon to show or hide the window; choose **Quit** in its menu to exit.
- **Single Window:** Opening the app again brings the running window to the front.
- **Safe Links:** Links to websites other than AI Studio, Gemini and Google sign-in open in your default browser.
- **Auto-Updates:** The app checks for new versions on startup, downloads them in the background and asks you to restart. You can also check anytime with **Help → Check for Updates…**.
- **Always on Top:** Toggle pin-mode via `Cmd/Ctrl+T` to keep the AI floating over your code editor.

## Shortcuts

| Feature                           | macOS              | Windows            |
| :-------------------------------- | :----------------- | :----------------- |
| **Show / Hide Window (anywhere)** | `Ctrl + Shift + A` | `Ctrl + Shift + A` |
| **New Chat (anywhere)**           | `Ctrl + Shift + N` | `Ctrl + Shift + N` |
| **New Chat**                      | `Cmd + N`          | `Ctrl + N`         |
| **Always on Top**                 | `Cmd + T`          | `Ctrl + T`         |
| **Find in Page**                  | `Cmd + F`          | `Ctrl + F`         |
| **Reload**                        | `Cmd + R`          | `Ctrl + R`         |
| **Zoom In / Out / Reset**         | `Cmd + = / - / 0`  | `Ctrl + = / - / 0` |
| **Settings**                      | `Cmd + ,`          | `Ctrl + ,`         |
| **Switch Mode**                   | View menu          | View menu          |
| **Quit**                          | `Cmd + Q`          | `Ctrl + Q`         |

The two "anywhere" shortcuts are the defaults; change them in **Settings**.

## 2.0 vs 1.5

Version 2.0 is rebuilt with Tauri and uses the web view built into your system instead of shipping its own browser.

| | 1.5.2 (Electron) | 2.0.0 (Tauri) |
|---|---|---|
| Download (.dmg) | 118.7 MB | 3.4 MB |
| Installed app | 278 MB | 6.9 MB |
| Time until the window appears | about 0.6 s | about 0.3 s |
| Memory, Gemini open (signed out) | about 470 MB | about 560 MB |
| Memory, AI Studio welcome page (signed out) | 260–690 MB | 510–560 MB |

Windows: not measured yet.

<details>
<summary>How these were measured</summary>

- Measured on 2026-11-24 on a Mac mini (M4 Pro, 24 GB, macOS 27.2). 1.5.2 is the published `.dmg`; 2.0.0 is a release build made locally, before signing.
- Sizes: the `.dmg` file, and the `.app` copied out of it (`du`), in decimal MB.
- Window time: launched the way Finder does (NSWorkspace), time until the app's first window is on screen; median of 10 warm launches each (2.0.0: 275–373 ms, 1.5.2: 427–635 ms). The page itself loads after that, from the network.
- Memory: 30 s after launch, sum of the memory footprint (the number Activity Monitor shows as "Memory") of the app and every helper process it is responsible for (web content, GPU, network); median of 5 launches each on the Gemini page (2.0.0: 559–570 MB, 1.5.2: 452–551 MB); on the AI Studio welcome page the numbers swing with its animated demo, so the range is given. Both signed out, same page. Signed-in use not measured.
</details>

Download and disk are about 35–40× smaller, and the window appears about twice as fast. Memory is not lower: almost all of it is the web page itself, and the app's own process is 34 MB (1.5.2: 52 MB plus Chromium helpers).

## FAQ

### How do I sign in?
Sign in with your Google account inside the app the first time, just like in a browser. Your session is kept until you sign out or use **Help → Reset App Data**. If Google shows an error, see [Troubleshooting](#troubleshooting).

### I updated from 1.x and I'm signed out
Version 2.0 stores its data in a new place, so you will need to sign in once more. On a Mac, open the app again after the update closes it.

### Does my data leave my computer?
The app has no server, no account of its own, and no analytics. It loads Google's pages directly, exactly as your browser does (or through the proxy you set in **Settings**), and contacts GitHub only to check for updates. What you type goes to Google under your Google account's terms.

### Is there a Linux version?
No builds are published and Linux is not officially supported. You can [build from source](#build-from-source).

### Is there an Intel Mac build?
Not at the moment. Builds are currently provided for Apple Silicon only.

### Is this an official Google app?
No. This is an unofficial project and is not affiliated with, endorsed by, or connected to Google. "Google AI Studio" and "Gemini" are trademarks of Google LLC.

## Build from Source

The app is built with [Tauri 2](https://tauri.app). If you prefer to build it yourself rather than downloading the installer:

1. Install [Bun](https://bun.sh) and [Rust](https://rustup.rs) (stable). On Windows you also need the [Microsoft C++ Build Tools](https://tauri.app/start/prerequisites/#windows).
2. Clone this repository:
   ```bash
   git clone https://github.com/homielab/ai-studio-desktop.git
   cd ai-studio-desktop
   ```
3. Install dependencies:
   ```bash
   bun install
   ```
4. Run the app:
   ```bash
   bun run dev
   ```
5. Build the app and its installer (output goes to `src-tauri/target/release/bundle/`):
   ```bash
   bun run build
   ```

Linux is not an officially supported platform and no Linux builds are published.

## Troubleshooting

**"An internal error has occurred" / Login Issues**
Google is very strict about browser fingerprints. This app identifies itself as the browser engine built into your system (Safari on macOS, Microsoft Edge on Windows).
If you encounter login issues:

1. **Clear Cache:** Quit the app and delete its data folders:
   - **Windows:** `%LOCALAPPDATA%\com.homielab.aistudio`
   - **Mac:** `~/Library/WebKit/com.homielab.aistudio`, `~/Library/Caches/com.homielab.aistudio` and `~/Library/HTTPStorages/com.homielab.aistudio.binarycookies`
2. Restart the app.

**First Run**
On the first launch, you will be asked to choose your preferred interface (AI Studio or Gemini). You can change this later in the **View** menu. Your choice is kept in the app's data folder (`~/Library/Application Support/com.homielab.aistudio` on macOS, `%APPDATA%\com.homielab.aistudio` on Windows).

## Disclaimer

This is an **unofficial** project and is not affiliated with, endorsed by, or connected to Google. "Google AI Studio" and "Gemini" are trademarks of Google LLC. Use this application at your own discretion.

## License

This project is licensed under the [MIT License](LICENSE).
