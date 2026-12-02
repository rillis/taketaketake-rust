# TakeTakeTake (desktop client)

A Windows desktop app that opens [taketaketake.com](https://taketaketake.com/) in its own window, with no address bar or tabs. Built in Rust with [Tauri 2](https://tauri.app/), using the WebView2 runtime that ships with Windows.

- Stays on the `taketaketake.com` domain (and its subdomains). Links to other sites open in your default browser.
- Your login (cookies) is saved in `%LOCALAPPDATA%\dev.rillis.taketaketake\`, so you stay signed in between launches.
- Builds a single portable `.exe`, no installer needed.

> **Disclaimer:** this is an unofficial, personal project. I am not affiliated with the TakeTakeTake team in any way. The website, name, brand, icon and all content belong to their respective owners, and all rights are theirs. This app is only a browser that opens the official [taketaketake.com](https://taketaketake.com/) website, without copying, modifying or redistributing any of its content.

## Download

Download the latest version here: **[taketaketake.exe](https://github.com/rillis/taketaketake-rust/releases/latest/download/taketaketake.exe)**

You can also find every version on the [Releases page](https://github.com/rillis/taketaketake-rust/releases/latest): open the latest release and, under **Assets**, click `taketaketake.exe`.

There is nothing to install: put the file anywhere (Desktop, Documents, a USB drive) and double-click it to open. It needs Windows 10 or 11 with WebView2, which already comes with Windows 11.

## Building from source

### Requirements

- Windows 10/11 with WebView2 (already included in Windows 11).
- Visual Studio Build Tools with the "Desktop development with C++" workload:

  ```powershell
  winget install Microsoft.VisualStudio.2022.BuildTools --override "--quiet --wait --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended"
  ```

- Rust:

  ```powershell
  winget install Rustlang.Rustup
  ```

- Tauri CLI:

  ```powershell
  cargo install tauri-cli --version "^2" --locked
  ```

### Run in development

```powershell
cargo tauri dev
```

### Build the executable

```powershell
cargo tauri build
```

The executable is written to `target\release\taketaketake.exe`. Copy that file anywhere and run it.

## Project layout

| File | Purpose |
|---|---|
| `src/main.rs` | Creates the window, keeps it on the domain and sends external links to the browser |
| `tauri.conf.json` | App name, identifier (sets the data folder) and icons |
| `icons/` | Icons generated with `cargo tauri icon <image.png>` |

## Changing the icon

```powershell
cargo tauri icon path\to\image.png
```

Use a square PNG, ideally 512×512 or larger.
