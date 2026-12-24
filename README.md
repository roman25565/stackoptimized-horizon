# StackOptimized

A native mod for [Horizon](https://playhorizon.dev) (Minecraft: Java Edition 26.4.1 in Rust), built against Horizon `fe2aeab` using only the mod API, so it fits later builds (checked on Nightly 2026-12-24, `ee172b7`), mod API 0.2. Mod id: `stackoptimized`, version 2.2.1.

Sets the maximum stack size of any item or group of items, as a server owner chooses (`config/stackoptimized.toml`, `/stackgui`, `/setmaxstacksize`). A Horizon port of the idea of the Spigot plugin StackOptimized; new code, nothing of the plugin is copied.

- Changes the items' **default** `max_stack_size` component, so the game treats the new size as the normal one.
- Item-safety rules keep tools, armour and other items with durability or unique data at a stack of 1.
- Changes apply at the next start.

**Install on the server and on every client** that joins it, with the same config: a client with other stack sizes shows wrong counts.

## What it does and doesn't do
- **Files:** reads and writes only `config/stackoptimized.toml`.
- **Network:** no connections of its own.
- No telemetry, no downloads, nothing started.

MIT licensed.

## Layout

- `mod/`: the package's source. `cargo horizon-mod build` in `mod/` makes `target/horizon-mod/stackoptimized.hmod`, byte for byte the file in the release.

## Install

From the release page: put `stackoptimized-2.2.1.hmod` in your instance's `horizon-native-mods` folder, enable it in `horizon-mods.txt` (`mod.stackoptimized:true`) and build with the Horizon Launcher:

```sh
horizon-launcher native-build --instance <instance> --version nightly-2026-12-24-ee172b7 --trust-native-code
```

Native mods run unsandboxed, with your account's permissions: read the source first.

## Build

```sh
cd mod
horizon-launcher native-lock .   # only if Cargo.lock is missing
cargo horizon-mod build
```

## Licence

MIT, see `LICENSE`.
