# Phase 4.1: configuration infrastructure feasibility

> Historical report for the old 050b304 pin. Alpha.3 on Dec 31 b7fad5b implements the now-documented helper-to-mod-crate bridge; see README and the alpha.3 validation report. Live launcher verification remains pending.

## Finding

Horizon 050b304 has a complete user-facing settings API for native mods, but the pinned API has no supported way to make those settings available to this mod's native mixin helper. The settings callbacks and the rendering replacement are compiled into separate Rust crates/libraries. No implementation was committed; the Phase 3.2 renderer is unchanged.

## Verified SDK support

- **Persistence:** the official settings store keeps per-instance mod values under `horizon-mods/.horizon-mod-data/<mod id>/`, one file per key (`docs/modding/src/how-to/mod-settings.md`, “Settings”). The official alternative is registered config files in `config/` with client/common/server kinds and reload hooks.
- **Registration and UI:** `Registrar::register_setting(SettingSpec)` registers toggle, choice, color, text, or bounded range settings from `Hooks::register`. Settings appear in **Options > Mods** on the mod's page. The built-in API validates key structure, duplicates, range bounds and values. See `docs/modding/src/how-to/mod-settings.md`, `docs/modding/src/tutorials/10-settings.md`, and `crates/horizon-mod-api/src/parts/settings.rs` (registration validation tests).
- **Reads and runtime updates:** `ClientHost::setting_bool` and `setting_f64` return typed settings; invalid/out-of-range kept values resolve to the declared default, and typed reads are cached. `Hooks::setting_changed` runs after an in-game edit and can refresh a mod-owned snapshot. The API declarations are in `crates/horizon-mod-vocab/src/host/config.rs` and `crates/horizon-mod-vocab/src/hooks/setting_changed.rs`; the generated pinned API surface confirms the signatures in `.horizon/cache/050b304.../surface.json`.
- **Defaults and validation:** `SettingSpec::toggle(..., default)` and `SettingSpec::range(..., min, max, step, default)` provide UI-level validation and safe default values. A client callback can read values once on client level load and on each setting edit, then store a compact validated snapshot for later reads.
- **Examples:** the official modding book's `docs/modding/src/tutorials/10-settings.md` and `docs/modding/src/how-to/mod-settings.md` are the supported examples. The API's `parts/settings.rs` tests cover duplicate, malformed, bounded-range and category cases. The small `tools/fixtures/paper-trace-mod` fixture does not register settings. Installed third-party mod source is not included in the preserved local SDK checkout, so no third-party implementation pattern could be verified.

## Boundary that blocks this mod

`horizon-mod.toml` sends `src/mixins/locator_heads.rs` through the native mixin pipeline. The file is a function body helper inserted as a local function in Horizon's patched `Game::locator_bar_draws`; it compiles in the patched Horizon crate. By contrast, `src/lib.rs` implements `mod_api::Hooks` and is compiled as the separate native mod API dylib (`verification/check.sh` compiles this as `--crate-type=dylib`). A `static` or `AtomicU32` in that mod crate is not the same object as a static in the patched Horizon crate, and the injected function cannot name `crate::config` from the mod crate.

The official `ClientHost` settings reads are only available while a mod API callback has a host. The locator replacement receives `Game`, GUI width and GUI height; it receives no `ClientHost`, settings view, or mod-local shared-state handle. The pinned native mixin manifest/binding surface has no setting binding. `setting_changed` can update state in the API dylib, but there is no supported read path from the injected function. A project-local config module therefore cannot drive the existing replacement even though persistence, UI and callbacks exist.

Relevant pinned source locations:

- `crates/horizon-mod-vocab/src/host/config.rs`: typed client setting reads.
- `crates/horizon-mod-vocab/src/hooks/setting_changed.rs`: runtime settings notification.
- `crates/horizon-client/src/game/native_hooks/base.rs:1054`: dispatch to `native_setting_changed`; `:5300-5323` reads and writes persisted mod settings.
- `crates/horizon-client/src/game/locator_bar.rs`: original locator draw function that the mixin replaces.
- `locator-heads-horizon/horizon-mod.toml`: helper and its three current `Game`/dimension bindings.
- `locator-heads-horizon/src/lib.rs` and `verification/check.sh`: separate API hook dylib and patch-helper compile paths.

## Smallest safe route

Add an upstream, read-only settings snapshot bridge for native mixin helpers. The platform should own the per-mod snapshot, load registered values before the first locator draw, and atomically update it after `native_setting_changed`. The mixin binding/API generator should expose that snapshot to this helper using stable typed accessors (`bool`, bounded numeric), without file I/O or allocations in the draw path. The relevant extension points are the native settings path in `crates/horizon-client/src/game/native_hooks/base.rs` and native helper bindings generated from `horizon-mod.toml`/the Mixins API. Horizon would need to define whether snapshots are per instance or per active user/profile; the current settings storage is per instance.

Once that bridge exists, this mod can register:

- `enabled`: toggle, default `true`.
- `render_player_heads`: toggle, default `true`; this is a distinct master feature switch for marker replacement while `enabled` controls the mod as a whole.
- `head_size`: integer-step range 3–32 GUI pixels, default `9`.

Both toggles off would `Continue` directly to vanilla. Size would default to the current 9×9 and be validated again when packing the snapshot. Neither persistent reads nor parsing would occur in the locator draw path.

The available alternatives do not meet this phase's constraints: a config file still needs a bridge and adds parsing/reload work; a custom process-global FFI/static registry would depend on library load order and a non-stable ABI; an API-only HUD draw callback would add a separate render path and cannot replace the already sorted vanilla locator markers. No such workaround was added.

## Branch and safety status

Branch `phase4/config-infrastructure` was created from `phase3/targeted-optimizations` at `3f3a5ad`. `v0.1.0-baseline` remains at `8d78cdc`; the Phase 3.2 optimization and benchmark harness are preserved. Temporary compile probes were removed. No source implementation, Horizon engine source, main instance, world, or QA process was changed or launched for this phase.

The existing `./verification/check.sh` still passes (1 isolated registration test and 5 rendering-equivalence tests). The unchanged synthetic harness also ran at 100,000 iterations per case: for 32 all-player waypoints it measured 15,404 ns/call, with output length/capacity 64/64. These are baseline synthetic numbers, not configuration tests or in-game performance. Configuration-specific rendering regression tests and runtime update tests remain blocked on the upstream bridge; no claims of a completed settings feature are made.
