<p align="center">
  <img src="packages/desktop/resources/icons/icon.png" alt="ZeFork logo" width="96" height="96">
</p>

<h1 align="center">ZeFork</h1>

<p align="center">
  <strong>Customizable desktop taskbar and widgets with native CPU/GPU stats.</strong><br>
  Windows (primary) · macOS &amp; Linux (inherited) · GPL-3.0 · Fork of <a href="https://github.com/glzr-io/zebar">glzr-io/zebar</a>
</p>

<p align="center">
  <a href="https://github.com/zgndia/zefork/releases/latest">
    <img src="https://img.shields.io/github/v/release/zgndia/zefork?label=Install%20Latest&amp;style=for-the-badge&amp;color=5c8dff&amp;logo=windows" alt="Install latest ZeFork release">
  </a>
  <a href="#scoop">
    <img src="https://img.shields.io/badge/Scoop-glazefork%2Fzefork-0d244f?style=for-the-badge" alt="Install via Scoop">
  </a>
</p>

ZeFork runs desktop taskbars, status bars, and popups inside native webviews via Tauri instead of bundling Electron. Formerly published as `zgndia/zebar`, it pairs with [GlazeFork](https://github.com/zgndia/glazefork), replaces the default `starter` pack with a translucent floating island bar, and moves Windows CPU and NVIDIA GPU usage polling into Rust so widgets need no helper script or shell privilege.

![ZeFork floating translucent top bar showing GlazeFork workspaces, date and time, memory, CPU, GPU, and weather](resources/starter/resources/preview-image-1.png)

<details>
<summary><strong>Watch ZeFork in action</strong></summary>

![ZeFork floating top bar running alongside GlazeFork](resources/demo.webp)

</details>

[Changes](#changes-from-glzr-iozebar) · [Features](#features) · [Platform support](#platform-support) · [Install](#install) · [What to expect](#what-to-expect) · [Files and network](#files-and-network) · [Credits & Legal](#credits--legal)

## Changes from glzr-io/zebar

Rebranded and maintained by `zgndia` relative to upstream `glzr-io/zebar` `main` ([commit `5f90d34`](https://github.com/glzr-io/zebar/commit/5f90d34), 2026-09-26). Every change below is authored in this fork.

- **Rebrand & blue icon set:** renames the desktop binary, installer, Start Menu shortcuts, tray tooltip, and repository to **ZeFork** (`zgndia/zefork`, `zefork.exe`, `PFiles\ZeFork`) with dark/light blue icon assets across desktop and settings UI. Config resolution checks `~/.zefork` first and falls back to existing `~/.glzr/zebar` setups; the `client-api` package name (`zebar`) and `glazewm` provider type stay intact so existing widget packs work as-is.
- **Native Windows CPU and GPU metrics:** `CpuProvider` computes CPU usage from Win32 `GetSystemTimes` deltas (falling back to `sysinfo` on the first sample and non-Windows hosts) and reads NVIDIA GPU utilization via `nvml.dll` with a cached, windowless `nvidia-smi` fallback. The reading is exposed as `gpuUsage` on the `cpu` provider output.
- **Floating island starter bar:** replaces `resources/starter/` (`styles.css`, `with-glazewm.html`, `zpack.json`) with a `48px` translucent rounded bar using `JetBrains Mono` / `Cascadia Code`, light and dark `prefers-color-scheme` themes, blue accents matching [GlazeFork](https://github.com/zgndia/glazefork), animated workspace pills, and live CPU/GPU readouts highlighted above `85%`.
- **Urgency indicator for unfocused workspaces:** subscribes to GlazeFork's `window_urgency_changed` IPC event (and reconciles `isUrgent` flags across `currentWorkspaces`) so unfocused workspace pills breathe in the accent color until focused, respecting `prefers-reduced-motion: reduce`.
- **First-run GlazeFork detection:** `AppSettings` detects both `glazefork` and `glazewm` on `PATH` when initializing `settings.json`, and points `$schema` and starter `repositoryUrl` to `zgndia/zefork`.
- **CI, security & release automation:** adds Windows `cargo test` and `clippy::correctness` checks, weekly Dependabot updates, `cargo-audit` / `pnpm audit` workflows, upstream drift tracking, pinned action SHAs, `SHA256SUMS.txt`, and build provenance attestations.

## Features

| Feature | What you can do |
| --- | --- |
| **Floating island default bar** | Launch `starter` / `with-glazewm` with workspace pills, clock, pause and binding-mode indicators, network, memory, CPU, GPU, battery, and weather. |
| **Workspace urgency breathing** | Highlight unfocused GlazeFork workspaces when an app flashes for attention, clearing automatically when that workspace is focused. |
| **Built-in NVIDIA GPU readout** | Read `cpu.gpuUsage` directly from the `cpu` provider on Windows hosts with an NVIDIA GPU without spawning Python or shell scripts. |
| **Zero shell privileges in `starter`** | Run the default bar with `privileges.shellCommands: []` and `resizable: false`. |

<details>
<summary><b>Inherited features from glzr-io/zebar</b></summary>

- **15 reactive providers** via the `zebar` client API: `audio`, `battery`, `cpu`, `date`, `disk`, `glazewm`, `host`, `ip`, `keyboard`, `komorebi`, `media`, `memory`, `network`, `systray`, and `weather`.
- **Widget packs (`zpack.json`)** loaded one directory level deep from the config directory, plus a marketplace browser and pack templates.
- **System tray and settings UI** built with Tauri for launching widgets, toggling run-on-startup presets, and managing packs.
- **CLI subcommands:** `startup` (`--config-dir`, `-v`/`-q`/`--log-level`), `start-widget`, `start-widget-preset`, `query monitors`, and `publish`.

</details>

## Platform support

| Capability | Windows | macOS | Linux |
| --- | :---: | :---: | :---: |
| Core providers (`battery`, `cpu`, `date`, `disk`, `host`, `ip`, `memory`, `weather`) | ✓ | ✓ | ✓ |
| `network` provider | ✓ | ~[^1] | ~[^1] |
| `gpuUsage` field on `cpu` provider | ~[^2] | ✗ | ✗ |
| `komorebi` provider | ✓ | ✓ | ✗ |
| `audio`, `keyboard`, `media`, `systray` providers | ✓ | ✗ | ✗ |
| `glazewm` provider (WebSocket IPC client) | ✓ | ~[^3] | ✗ |

[^1]: Wi-Fi hotspot detection in `packages/desktop/src/providers/network/wifi_hotspot.rs` is Windows-only.
[^2]: Requires an NVIDIA GPU with `nvml.dll` or `nvidia-smi`; otherwise returns `null` and the GPU pill stays hidden.
[^3]: Talks over WebSocket to a running GlazeFork or GlazeWM IPC server.

## Install

### Windows installer

Download the latest unsigned Windows MSI from [ZeFork Releases](https://github.com/zgndia/zefork/releases/latest):

| Platform | x64 | ARM64 |
| :--- | :---: | :---: |
| Windows MSI | `zefork-v*-x64.msi` | `zefork-v*-arm64.msi` |

Verify downloads against the attached `SHA256SUMS.txt` or GitHub build provenance attestations (`gh attestation verify <file> --repo zgndia/zefork`). Because builds are currently unsigned, Windows SmartScreen may show a prompt on first launch.

### Scoop

```powershell
scoop bucket add glazefork https://github.com/zgndia/scoop-glazefork
scoop install glazefork/zefork
```

To upgrade later, run `scoop update glazefork/zefork`.

### Build from source

<details>
<summary><b>Build instructions (Rust nightly + Node 20 + pnpm)</b></summary>

1. Install nightly Rust (pinned in [`rust-toolchain.toml`](rust-toolchain.toml)), Node.js 20+, `pnpm` (`9.4.0`), and Microsoft Edge WebView2 on Windows. On Ubuntu, install `libgtk-3-dev libwebkit2gtk-4.1-dev libappindicator3-dev librsvg2-dev patchelf`.
2. Clone and build the frontend packages:

   ```sh
   git clone https://github.com/zgndia/zefork.git
   cd zefork
   pnpm i
   pnpm run --filter zebar --filter @zebar/settings-ui build
   ```

3. Run in development mode or build the release binary:

   ```powershell
   pnpm dev

   $env:VERSION_NUMBER = "3.4.0"
   cargo build --release -p zefork
   ```

</details>

> [!NOTE]
> Looking for upstream `glzr-io/zebar` instead? Official installers and `winget` / `extras/zebar` install upstream, not ZeFork.

## What to expect

**Existing configs stay intact.** ZeFork reads `~/.zefork` first; if `~/.zefork` does not exist and `~/.glzr/zebar` does, it reuses `~/.glzr/zebar` automatically. It only writes `settings.json` and installs the embedded starter pack on first run when no config directory exists yet.

**Starter pack loads CDN assets on first launch.** `resources/starter/with-glazewm.html` and `styles.css` load React, Babel standalone, `zebar@3.0`, and Nerd Fonts CSS from external CDNs. `zpack.json` sets a 7-day cache (`604800` seconds) for subsequent launches.

**Cached missing `nvidia-smi`.** On hosts without `nvml.dll` or `nvidia-smi` (AMD/Intel GPUs, macOS, or Linux), `nvidia-smi` is marked unavailable after the first `NotFound` error so ZeFork does not repeatedly spawn a missing executable.

### Limits

- `gpuUsage` currently supports NVIDIA GPUs on Windows only.
- Prebuilt GitHub Release installers cover Windows (`x64` and `arm64` MSI, unsigned); macOS and Linux require building from source.
- `vanilla.html` and `with-komorebi.html` still use `40px` preset heights in `zpack.json` while sharing `styles.css` padding (`8px 14px 4px 14px`); `with-glazewm` is sized at `48px`.
- On Windows, startup fails if the Microsoft Edge WebView2 Evergreen runtime is missing or outdated.

## Files and network

| What | Where |
| --- | --- |
| User settings | `~/.zefork/settings.json` (fallback: `~/.glzr/zebar/settings.json`) |
| Error log | `<config_dir>/errors.log` |
| Marketplace metadata | `<config_dir>/.marketplace/` |
| WebView cache | `<OS app data>/zefork/webview-cache` |
| Downloaded packs | `<OS app data>/zefork/downloads` |
| Config migration state | `<OS app data>/zebar/.migrations.json` |

ZeFork connects to:

- **`ws://127.0.0.1:6123`** (when `glazewm` provider is enabled): local WebSocket IPC to GlazeFork / GlazeWM.
- **`https://api.glzr.io`** / **`*.supabase.co`**: marketplace browsing and pack publishing (configured in `tauri.conf.json`).
- **CDN endpoints** (in the default `starter` pack): React, Babel standalone, `zebar@3.0`, and Nerd Fonts CSS on first load.

No fork-specific telemetry is sent.

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md) for setup, lint commands, and compatibility rules. Report security vulnerabilities privately via [SECURITY.md](SECURITY.md).

## Credits & Legal

ZeFork is an unofficial community fork of [`glzr-io/zebar`](https://github.com/glzr-io/zebar) (GPL-3.0) by Lars Berger and contributors. Not affiliated with or endorsed by Glzr Software Pte. Ltd.

Licensed under the [GNU General Public License v3.0](LICENSE.md).

<div align="center">
<br>

**ZeFork** · *Maintained by zgndia · Companion to [GlazeFork](https://github.com/zgndia/glazefork)*

</div>
