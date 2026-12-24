# ZeFork (`zgndia/zefork`)

- **Branch layout:** Work on `main` (tracks `origin/main` on `zgndia/zefork`; upstream is `glzr-io/zebar`).
- **Build toolchain:** Use `corepack pnpm` (bare `pnpm` may not be on `PATH`), nightly Cargo (`+nightly-2026-12-24`), and `$env:VERSION_NUMBER = '<semver>'`:
  ```powershell
  corepack pnpm run --filter zebar --filter @zebar/settings-ui build
  $env:VERSION_NUMBER = '<semver>'
  cargo +nightly-2026-12-24 build --release --manifest-path packages/desktop/Cargo.toml
  ```
- **Local rebuild & relaunch:** Stop running `zefork.exe` before rebuilding, then launch `target\release\zefork.exe` persistently via `Invoke-CimMethod -ClassName Win32_Process -MethodName Create`.
- **Tauri 2.11+ ACL invariant:** Local widget windows served over `http://127.0.0.1:6124` require `AppManifest` command declarations, `capabilities/widget.json` (`remote.urls` for `http://127.0.0.1:*/*` and `http://localhost:*/*`), `capabilities/settings-ui.json`, and generated command permission files; omitting them causes blank CPU/GPU/RAM/weather widgets.
