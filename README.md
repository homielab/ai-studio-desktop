# Google AI Studio & Gemini - Unofficial Desktop Client

A powerful, lightweight desktop wrapper for **Google AI Studio** and **Google Gemini**.

This project allows you to access Google's most powerful AI models in a dedicated window, separate from your browser clutter. It features a **Dual Mode** system, allowing you to switch between the developer-focused _AI Studio_ and the chat-focused _Gemini_ interface instantly.

![License](https://img.shields.io/badge/license-MIT-blue.svg)

![App Screenshot](./screenshot.png)

## 📥 Download

**[Download the latest version for Windows and Mac here.](https://github.com/homielab/ai-studio-desktop/releases/latest)**

### ⚠️ Note for Windows Users (Microsoft Edge)

If you download the file and Edge deletes it or says "This file is not commonly downloaded":

1. Hover over the file in the downloads list.
2. Click the **Three Dots (...)** icon or the trash can icon.
3. Select **Keep**.
4. In the popup, click **Show more** ⌵.
5. Click **Keep anyway**.

This warning appears because the app is open-source and not digitally signed with a paid certificate.

---

## 🚀 Features

- **Dual Mode Support:** Switch between **AI Studio** (for prompting/devs) and **Gemini** (for general chat) via the View menu.
- **Dedicated Workspace:** Runs as a standalone app with its own icon, keeping your AI workflow separate from Chrome tabs.
- **Global Hotkey (Toggle):** Press `Ctrl+Shift+A` on macOS or Windows to instantly show/hide the window from anywhere. You can change it in **Settings**.
- **Quick New Chat:** Press `Ctrl+Shift+N` on macOS or Windows from anywhere (or `Cmd/Ctrl+N` in the app) to jump straight to a new conversation in your current mode. This global key can be changed in **Settings** too.
- **Find in Page:** Search the current page with `Cmd/Ctrl+F` (`Enter` for next, `Shift+Enter` for previous, `Esc` to close).
- **Keyboard Shortcuts:** View all available shortcuts anytime from the **Help** menu.
- **Settings:** Open with `Cmd+,` (app menu on macOS) or `Ctrl+,` (File menu on Windows) to change the global shortcuts, turn on **Launch at login** (the app starts quietly in the tray), or restore the default keys.
- **Remembers Its Place:** The window reopens at the size and position you left it, maximized if it was. If that screen is no longer connected, it opens in the middle of your main screen.
- **Reset App Data:** Sign out, reset settings, and restart the app from the **Help** menu.
- **System Tray Support:** Closing the window keeps the app running in the system tray (the menu bar on macOS), so your session stays alive. Click the tray icon to show or hide the window; choose **Quit** in its menu to exit.
- **Single Window:** Opening the app again brings the running window to the front.
- **Safe Links:** Links to websites other than AI Studio, Gemini and Google sign-in open in your default browser.
- **Auto-Updates:** The app automatically checks for new versions on startup.
- **Always on Top:** Toggle pin-mode via `Cmd/Ctrl+T` to keep the AI floating over your code editor.

## ⚠️ Important: Installation & Security Warnings

**Please Read:** This application is open-source and free. It is **not code-signed** with a paid certificate (which costs ~$100/year from Apple/Microsoft). Because of this, your operating system will flag it as "Unknown" or "Unsafe."

This is a false alarm common with open-source software. Here is how to install it:

**Windows Users:**

1. When you run the installer, you may see a blue "Windows protected your PC" window.
2. Click **"More Info"**.
3. Click the **"Run Anyway"** button.

**macOS Users:**

1. If you see _"The app is damaged"_ or _"Unidentified Developer"_:
2. **Right-click** the app icon in your Applications folder.
3. Select **Open** from the menu.
4. Click **Open** in the pop-up dialog.
   _(If that doesn't work, open Terminal and run: `xattr -cr /Applications/"Google AI Studio (Unofficial).app"`)_

## ⌨️ Shortcuts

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

## 📦 Build from Source

The app is built with [Tauri 2](https://tauri.app). If you prefer to build it yourself rather than downloading the installer:

1.  Install [Bun](https://bun.sh) and [Rust](https://rustup.rs) (stable). On Windows you also need the [Microsoft C++ Build Tools](https://tauri.app/start/prerequisites/#windows).
2.  Clone this repository:
    ```bash
    git clone https://github.com/homielab/ai-studio-desktop.git
    cd ai-studio-desktop
    ```
3.  Install dependencies:
    ```bash
    bun install
    ```
4.  Run the app:
    ```bash
    bun run dev
    ```
5.  Build the app and its installer (output goes to `src-tauri/target/release/bundle/`):
    ```bash
    bun run build
    ```

Linux is not an officially supported platform and no Linux builds are published.

## 🛠 Technical & Troubleshooting

**"An internal error has occurred" / Login Issues**
Google is very strict about browser fingerprints. This app identifies itself as the browser engine built into your system (Safari on macOS, Microsoft Edge on Windows).
If you encounter login issues:

1.  **Clear Cache:** Quit the app and delete its data folders:
    - **Windows:** `%LOCALAPPDATA%\com.homielab.aistudio`
    - **Mac:** `~/Library/WebKit/com.homielab.aistudio`, `~/Library/Caches/com.homielab.aistudio` and `~/Library/HTTPStorages/com.homielab.aistudio.binarycookies`
2.  Restart the app.

**First Run**
On the first launch, you will be asked to choose your preferred interface (AI Studio or Gemini). You can change this later in the **View** menu. Your choice is kept in the app's data folder (`~/Library/Application Support/com.homielab.aistudio` on macOS, `%APPDATA%\com.homielab.aistudio` on Windows).

## ⚠️ Disclaimer

This is an **unofficial** project and is not affiliated with, endorsed by, or connected to Google. "Google AI Studio" and "Gemini" are trademarks of Google LLC. Use this application at your own discretion.

## 📄 License

This project is licensed under the [MIT License](LICENSE).
