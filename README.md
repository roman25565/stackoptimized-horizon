# StackOptimized

A native mod for [Horizon](https://playhorizon.dev) (Minecraft: Java Edition 26.4.1 in Rust), built against Horizon `fe2aeab` using only the mod API, so it fits later builds (checked on Nightly 2026-12-24, `ee172b7`), mod API 0.2. Mod id: `stackoptimized`, version 2.3.0.

Sets the maximum stack size of any item or group of items, as a server owner chooses (`config/stackoptimized.toml`, `/stackgui`, `/setmaxstacksize`). A Horizon port of the idea of the Spigot plugin StackOptimized; new code, nothing of the plugin is copied.

- Changes the items' **default** `max_stack_size` component, so the game treats the new size as the normal one.
- From 2.3.0 every other item stacks to 64 by default (`all_items`), including potions, filled buckets, bundles and enchanted books; the sizes are built in, so a client without a config matches a server with the defaults.
- A stack of items vanilla never stacks is kept honest: the one item that is used (a bucket emptied, a potion drunk, a bundle filled, a book used in the anvil) is split off first, so nothing is doubled or lost.
- Tools, weapons and armour stay at 1 by default (`durability_items = false`): the game refuses to upgrade or create damageable items that stack. Create packages with contents stay at 1.
- Changes apply at the next start.

**Install on the server and on every client** that joins it, with the same config: a client with other stack sizes shows wrong counts.

## What it does and doesn't do
- **Files:** reads and writes only `config/stackoptimized.toml` and `config/stackoptimized-applied.json` (the sizes already applied, so they never shrink under existing stacks).
- **Network:** no connections of its own.
- No telemetry, no downloads, nothing started.

MIT licensed.

## Layout

- `mod/`: the package's source. `cargo horizon-mod build` in `mod/` makes `target/horizon-mod/stackoptimized.hmod`, byte for byte the file in the release.

## Install

From the release page: put `stackoptimized-2.3.0.hmod` in your instance's `horizon-native-mods` folder, enable it in `horizon-mods.txt` (`mod.stackoptimized:true`) and build with the Horizon Launcher:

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
