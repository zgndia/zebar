# Contributing guide

PRs are always a huge help. This is a **Windows-first** community fork of [`glzr-io/zebar`](https://github.com/glzr-io/zebar) rebranded as **ZeFork** ([`zgndia/zefork`](https://github.com/zgndia/zefork)), paired with [`zgndia/glazefork`](https://github.com/zgndia/glazefork). Check out issues marked as [`good first issue`](https://github.com/zgndia/zefork/issues?q=is%3Aissue+is%3Aopen+label%3A%22good+first+issue%22) or [`help wanted`](https://github.com/zgndia/zefork/issues?q=is%3Aissue+is%3Aopen+label%3A%22help+wanted%22) to get started, or join [GitHub Discussions](https://github.com/zgndia/zefork/discussions) for roadmap voting and upstream PR triage.

## Compatibility & attribution contract

- **Drop-in config compatibility:** Existing `~/.zefork/` and legacy `~/.glzr/zebar/` settings and widget packs must keep working without breaking changes.
- **Windows-first release scope:** Automated fork releases default to Windows (`x64` and `arm64`) unless a co-maintainer adopts macOS/Linux builds.
- **GPL-3.0 attribution:** When porting an upstream PR (from `glzr-io/zebar`) or adapting third-party code, preserve original author credit and note changes under GPL-3.0.

## Setup

First fork, then clone the repo:

```shell
git clone https://github.com/your-username/zefork.git
cd zefork
```

Install **nightly Rust** (pinned in [`rust-toolchain.toml`](rust-toolchain.toml)) via [rustup](https://rustup.rs/), [Node.js v20+](https://nodejs.org/en/download), and `pnpm` (`9.4.0`), then run:

```shell
# Install pnpm (if not already installed).
npm i -g pnpm

# Install dependencies.
pnpm i

# Start in development mode. (config: ~/.glzr/zebar/)
pnpm dev
```

Before submitting a PR, run the lint check and (if touching JS/TS) frontend build:

```shell
pnpm run lint
pnpm run --filter zebar --filter @zebar/settings-ui build
```

After making your changes, push to your fork and [submit a pull request](https://github.com/zgndia/zefork/pulls) against `main`. Please try to address only a single feature or fix in each PR so that it's easy to review.

## Architecture

Zebar is split into 2 main packages:

- `desktop` — Tauri desktop application which acts as the backend for spawning and communicating with widget windows.
- `client-api` — JS/TS package for communicating with the Tauri backend (published upstream as `zebar`).

### Fork-specific areas

- **Native Windows CPU/GPU metrics:** `CpuProvider` uses Win32 `GetSystemTimes` deltas (falling back to `sysinfo` on the first sample and non-Windows hosts) and reads NVIDIA GPU utilization from `nvml.dll` with a cached `nvidia-smi` fallback, exposed as `cpu.gpuUsage`.
- **Floating island starter pack (`resources/starter/`):** Translucent `48px` rounded bar with light/dark `prefers-color-scheme` support, GlazeWM workspace pills, and live CPU/GPU stats without requiring shell privileges.
- **Urgency event subscription (`packages/client-api` + `resources/starter/`):** Subscribes to `zgndia/glazefork`'s `window_urgency_changed` IPC event and animates unfocused urgent workspace pills.

### How to create a new provider?

1. **Add the client-side logic for the provider.** Most providers simply subscribe to outputs sent from the Tauri backend (e.g. [`create-ip-provider.ts`](https://github.com/zgndia/zebar/tree/main/packages/client-api/src/providers/ip/create-ip-provider.ts)).

   1. Add a new provider under [`client-api/src/providers/<YOUR_PROVIDER>`](https://github.com/zgndia/zebar/tree/main/packages/client-api/src/providers).
   2. Modify [`create-provider.ts`](https://github.com/zgndia/zebar/blob/main/packages/client-api/src/providers/create-provider.ts) to add the new provider to the `ProviderConfigMap` and `ProviderMap` types, and to create the provider in the switch statement within `createProvider`.
   3. Export the provider's types from [`client-api/src/providers/index.ts`](https://github.com/zgndia/zebar/blob/main/packages/client-api/src/providers/index.ts).

2. **Add the backend logic for the provider.**

   1. Add the logic for the provider under [`desktop/src/providers/<YOUR_PROVIDER>`](https://github.com/zgndia/zebar/tree/main/packages/desktop/src/providers).
   2. Add the provider's config to the [`ProviderConfig`](https://github.com/zgndia/zebar/blob/main/packages/desktop/src/providers/provider_config.rs) enum.
   3. Add the provider's outputs to the [`ProviderOutput`](https://github.com/zgndia/zebar/blob/main/packages/desktop/src/providers/provider_output.rs) enum.
   4. Add the provider to the switch statement in [`create_provider(...)`](https://github.com/zgndia/zebar/blob/main/packages/desktop/src/providers/provider_ref.rs).
   5. Add the provider's exports to [`desktop/src/providers/mod.rs`](https://github.com/zgndia/zebar/blob/main/packages/desktop/src/providers/mod.rs).

### Using local `zebar` NPM package

Just like in production, when running `pnpm dev`, Zebar uses the widgets found within your config directory (`~/.glzr/zebar/*`). When developing locally, you may want to link your local `zebar` package:

```shell
cd path/to/your/widget

# If using pnpm:
pnpm add --link ../../path/to/zebar/packages/client-api

# If using npm:
npm install ../../path/to/zebar/packages/client-api
```

This creates a symlink to the local `zebar` package and results in a `package.json` similar to this:

```json
{
  "dependencies": {
    "zebar": "link:../../repos/zebar/packages/client-api"
  }
}
```

### Troubleshooting

#### macOS: Settings UI using outdated dependencies

On macOS, the settings UI may use cached versions of dependencies. To resolve this:

1. Delete the `packages/settings-ui/.vite` directory
2. Run `pnpm dev` again
