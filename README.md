<p align="center">
  <img src="packages/desktop/resources/icons/icon.png" alt="Zebar logo" width="96" height="96">
</p>

<h1 align="center">Zebar (fork)</h1>

<p align="center">
  <strong>Customizable desktop taskbars and widgets with native CPU/GPU stats.</strong><br>
  Windows, macOS, and Linux · Native webview widgets · GPL-3.0 · Fork of <a href="https://github.com/glzr-io/zebar">glzr-io/zebar</a>
</p>

<p align="center">
  <a href="https://github.com/zgndia/zebar/releases/latest">
    <img src="https://img.shields.io/github/v/release/zgndia/zebar?label=Install%20Latest&amp;style=for-the-badge&amp;color=5c8dff&amp;logo=windows" alt="Install latest Zebar release">
  </a>
  <a href="#scoop">
    <img src="https://img.shields.io/badge/Scoop-glzr%2Fzebar-2b3446?style=for-the-badge" alt="Install via Scoop">
  </a>
</p>

---

Zebar runs desktop taskbars, status bars, and popups inside native webviews via Tauri instead of bundling Electron. This fork pairs with [zgndia/glazewm](https://github.com/zgndia/glazewm), replaces the default `starter` pack with a translucent floating island bar, and moves Windows CPU and NVIDIA GPU usage polling into the Rust backend so no Python script or shell privilege is needed.

<img src="resources/starter/resources/preview-image-1.png" alt="Zebar floating translucent top bar showing GlazeWM workspaces, date and time, memory, CPU, GPU, and weather">

<details>
<summary><strong>Watch Zebar in action</strong></summary>

<img src="resources/demo.webp" alt="Zebar floating top bar running alongside GlazeWM">

</details>

<p align="center">
  <a href="#changes-from-glzr-iozebar">Changes</a> ·
  <a href="#features">Features</a> ·
  <a href="#platform-support">Platform support</a> ·
  <a href="#install">Install</a> ·
  <a href="#what-to-expect">What to expect</a> ·
  <a href="#files-and-network">Files and network</a> ·
  <a href="#license--attribution">License &amp; attribution</a>
</p>

## Changes from glzr-io/zebar

Modified by `zgndia` (December 2026) relative to upstream `glzr-io/zebar` `main` ([`5f90d34`](https://github.com/glzr-io/zebar/commit/5f90d34), 2026-09-26). Every change below is an original addition by `zgndia`.

### Original additions by zgndia

- **Native Windows CPU and GPU metrics:** `CpuProvider` calculates CPU usage from Win32 `GetSystemTimes` deltas (falling back to `sysinfo` on the first sample and on non-Windows hosts) and reads NVIDIA GPU utilization from `nvml.dll` with a cached, windowless `nvidia-smi` fallback. The reading is exposed as `gpuUsage` on the `cpu` provider output — no Python runtime or `shellCommands` privilege required.
- **Floating island starter bar:** replaces `resources/starter/` (`styles.css`, `with-glazewm.html`, `zpack.json`) with a `48px`-tall translucent rounded bar using `JetBrains Mono` / `Cascadia Code`, light and dark `prefers-color-scheme` themes, `#8dbcff` / `#5c8dff` accents matching `zgndia/glazewm`, animated workspace pills, and live CPU/GPU percentages (highlighted above `85%`).
- **Breathing urgency indicator on unfocused workspaces:** subscribes to GlazeWM's `window_urgency_changed` IPC event (and reconciles `isUrgent` flags across `currentWorkspaces`) so unfocused workspace pills breathe in the accent color (`#8dbcff` / `#5c8dff`) when an app flashes for attention, stopping once that workspace is focused. Respects `prefers-reduced-motion: reduce`.
- **Fork metadata and GlazeWM wiring:** updates the default `settings.json` `$schema` URL and starter pack `repositoryUrl` to `zgndia/zebar`, refreshes `packages/client-api`'s GlazeWM provider on `window_urgency_changed`, and is referenced by `zgndia/glazewm`'s installer script and bundle localization.

## Features

| Feature | What you can do | Origin |
| --- | --- | --- |
| **Floating island default bar** | Launch `starter` / `with-glazewm` with workspace pills, clock, pause and binding-mode indicators, network, memory, CPU, GPU, battery, and weather. | `zgndia` |
| **Workspace urgency breathing** | Highlight unfocused GlazeWM workspaces with a breathing accent animation when a window requests attention, clearing once focused. | `zgndia` |
| **Built-in GPU readout** | Read `cpu.gpuUsage` directly from the `cpu` provider on Windows hosts with an NVIDIA GPU without spawning a helper script. | `zgndia` |
| **Zero shell privileges in `starter`** | Run the default GlazeWM widget with `privileges.shellCommands: []` and `resizable: false`. | `zgndia` |

<details>
<summary><b>Inherited features from glzr-io/zebar</b></summary>

<br>

- **15 reactive providers** via the `zebar` client API: `audio`, `battery`, `cpu`, `date`, `disk`, `glazewm`, `host`, `ip`, `keyboard`, `komorebi`, `media`, `memory`, `network`, `systray`, and `weather`.
- **Widget packs (`zpack.json`)** loaded one directory level deep from `~/.glzr/zebar/`, plus a built-in marketplace browser and pack creation templates.
- **System tray & settings UI** built with Tauri for launching widgets, toggling run-on-startup presets, and managing packs.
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
[^2]: Requires an NVIDIA GPU with `nvml.dll` or `nvidia-smi` available; otherwise returns `null` and the GPU pill stays hidden.
[^3]: Talks over WebSocket to a running GlazeWM IPC server; GlazeWM itself targets Windows (with partial macOS support).

## Install

### Windows installer

Download the latest unsigned Windows MSI (`x64` or `arm64`) from [zgndia/zebar Releases](https://github.com/zgndia/zebar/releases/latest) and verify against the attached `SHA256SUMS.txt`. Because builds are currently unsigned, Windows SmartScreen may show a prompt on first run.

Existing `~/.glzr/zebar/` settings and widget packs work as-is.

### Scoop

```powershell
scoop bucket add glzr https://github.com/zgndia/scoop-glzr
scoop install glzr/zebar
```

To upgrade later, run `scoop update glzr/zebar`.

### Build from source

1. **Install prerequisites:** Rust (`nightly`, pinned in `rust-toolchain.toml`), Node.js 20+, `pnpm` (`9.4.0`), and Microsoft Edge WebView2 on Windows. On Ubuntu, install the GTK and WebKit2GTK packages listed in `.github/workflows/build.yaml` (`libgtk-3-dev libwebkit2gtk-4.1-dev libappindicator3-dev librsvg2-dev patchelf`).
2. **Clone and build the frontend packages:**
   ```bash
   git clone https://github.com/zgndia/zebar.git
   cd zebar
   pnpm i
   pnpm run --filter zebar --filter @zebar/settings-ui build
   ```
3. **Run in dev mode or compile the release binary:**
   ```powershell
   # Development mode (loads widgets from ~/.glzr/zebar/)
   pnpm dev

   # Release binary (PowerShell)
   $env:VERSION_NUMBER = "3.3.2"
   cargo build --release -p zebar
   ```

Useful CLI commands:

```bash
zebar startup --config-dir ~/.glzr/zebar
zebar query monitors
zebar start-widget-preset --pack glzr-io.starter --widget-name with-glazewm --preset default
```

## What to expect

**Existing configs stay intact.** Zebar only creates `~/.glzr/zebar/settings.json` and installs the embedded `glzr-io.starter` pack on first run when `settings.json` does not exist. If you already have an older `starter` pack copied locally, remove or switch to the updated starter pack from the GUI to see the new bar.

**Buildless starter pack needs internet on first load.** `resources/starter/with-glazewm.html` and `styles.css` import React, Babel standalone, `zebar@3.0`, and Nerd Fonts CSS from external CDNs. `zpack.json` sets a 7-day cache (`604800` seconds) so subsequent loads reuse cached assets.

**Windows-only native GPU reads.** On hosts without `nvml.dll` or `nvidia-smi` (AMD/Intel GPUs, macOS, or Linux), `nvidia-smi` is cached as unavailable after the first `NotFound` error so Zebar does not repeatedly spawn a missing executable.

### Limits

- `gpuUsage` currently supports NVIDIA GPUs on Windows only.
- Prebuilt GitHub Release installers currently cover Windows (`x64` and `arm64` MSI, unsigned); macOS and Linux require building from source.
- `vanilla.html` and `with-komorebi.html` still use `40px` preset heights in `zpack.json` while sharing `styles.css` padding (`8px 14px 4px 14px`); `with-glazewm` is sized at `48px`.
- On Windows, startup can fail if the Microsoft Edge WebView2 Evergreen runtime is missing or outdated.

## Files and network

| What | Where |
| --- | --- |
| User settings | `~/.glzr/zebar/settings.json` (`%USERPROFILE%\.glzr\zebar\settings.json`) |
| Error log | `~/.glzr/zebar/errors.log` |
| Marketplace metadata | `~/.glzr/zebar/.marketplace/` |
| WebView cache | `<OS app data>/zebar/webview-cache` |
| Downloaded packs | `<OS app data>/zebar/downloads` |
| Config migration state | `<OS app data>/zebar/.migrations.json` |

Zebar connects to:

- **`api.glzr.io`**: marketplace browsing, pack downloads, and the `publish` CLI (CSP also permits `*.supabase.co`).
- **`ipinfo.io`**: IP and approximate geolocation lookups when the `ip` provider is active.
- **`api.open-meteo.com`**: weather forecasts when the `weather` provider is active.
- **`nerdfonts.com`, `unpkg.com`, `esm.sh`**: icon font, Babel standalone, React, and `zebar@3.0` imports used by the buildless `starter` pack.
- **`127.0.0.1`**: local loopback asset server (`/__zebar/init`) and GlazeWM WebSocket IPC (`ws://127.0.0.1:6123` for `window_urgency_changed` updates).

This fork adds no telemetry or background upload endpoints; network requests come only from enabled providers, marketplace actions, and starter-pack CDN imports.

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md) for architecture notes and how to add providers. Run `pnpm dev` after installing dependencies to iterate on widgets locally.

## License & Attribution

- **Upstream attribution:** Derivative work based on [glzr-io/zebar](https://github.com/glzr-io/zebar) (Glzr Software Pte. Ltd., Lars Berger, and upstream Zebar contributors; base commit [`5f90d34`](https://github.com/glzr-io/zebar/commit/5f90d34), 2026-09-26). This is an unofficial fork maintained at [zgndia/zebar](https://github.com/zgndia/zebar) and is not affiliated with or endorsed by Glzr Software Pte. Ltd.
- **Companion fork:** Built to pair with [zgndia/glazewm](https://github.com/zgndia/glazewm) (fork of [glzr-io/glazewm](https://github.com/glzr-io/glazewm)).
- **GPL-3.0 compliance & modification notice:** Modified by `zgndia` (December 2026); all original additions relative to upstream [`5f90d34`](https://github.com/glzr-io/zebar/commit/5f90d34) are documented in [Changes from glzr-io/zebar](#changes-from-glzr-iozebar) and git history. The unmodified GNU General Public License v3.0 text is preserved in [`LICENSE.md`](LICENSE.md). The entire fork and all modifications remain licensed under the [GNU General Public License v3.0](LICENSE.md); any redistribution of source or compiled binaries must retain [`LICENSE.md`](LICENSE.md) and provide corresponding source code under GPL-3.0.

<div align="center">
<br>

**Zebar (fork)** · *Fork built to pair with [zgndia/glazewm](https://github.com/zgndia/glazewm)*

</div>
