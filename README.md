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

### Verifying the download

Starting with **v1.1**, release executables are not built on a personal machine. Each one is built by [GitHub Actions](https://github.com/rillis/taketaketake-rust/actions/workflows/release.yml) straight from the source code of the tagged commit, and published together with its SHA-256 checksum and a [build provenance attestation](https://docs.github.com/en/actions/how-tos/secure-your-work/use-artifact-attestations).

**Checksum:** every release from v1.1 onward lists the SHA-256 of `taketaketake.exe` in its notes and in the attached `taketaketake.exe.sha256` file. Compute the hash of the file you downloaded and compare:

```powershell
Get-FileHash .\taketaketake.exe
```

**Attestation:** with the [GitHub CLI](https://cli.github.com/), confirm that the file was built by this repository's workflow:

```powershell
gh attestation verify .\taketaketake.exe --repo rillis/taketaketake-rust
```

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

## Releasing a new version

1. Update `version` in `Cargo.toml` and `tauri.conf.json`, commit and push.
2. Create and push a tag starting with `v`:

   ```powershell
   git tag v1.2
   git push origin v1.2
   ```

The [release workflow](.github/workflows/release.yml) then builds the executable, generates the checksum and the attestation, and publishes a new GitHub release with `taketaketake.exe` and `taketaketake.exe.sha256` attached. Regular pushes without a tag do not trigger it.

## Project layout

| File | Purpose |
|---|---|
| `src/main.rs` | Creates the window, keeps it on the domain and sends external links to the browser |
| `tauri.conf.json` | App name, identifier (sets the data folder) and icons |
| `icons/` | Icons generated with `cargo tauri icon <image.png>` |
| `.github/workflows/release.yml` | Builds and publishes a release when a `v*` tag is pushed |

## Changing the icon

```powershell
cargo tauri icon path\to\image.png
```

Use a square PNG, ideally 512×512 or larger.
