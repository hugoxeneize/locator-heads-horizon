# Locator Heads for Horizon

**v0.2.0-alpha.2** is a client-side native Rust port of [Locator Heads 2.4.2 by Haage](https://github.com/Haage001/locator-heads), based on the original concept by MCRcortex. The port is distributed under **LGPL-3.0-only**; see `LICENSE` and `COPYING`.

## Features

- Replaces a verified player waypoint's primary locator dot with the player's resolved skin face and hat.
- Sizes the head from the waypoint sprite stage Horizon already selected: 9×9, 8×8, 6×6 or 5×5.
- Keeps the vanilla waypoint order, projection, visibility, tint/fallback behavior and pitch arrows. Nonplayer markers are unchanged.
- Reuses Horizon's skin verification and residency checks. It adds no downloader or separate skin cache.

## Compatibility and limitations

This package targets **Minecraft 26.4.1 / Horizon `b7fad5b4222906033b3a3621924169e9256b1eee`** only. The pinned Mixins tool is `4b21053b491513f3991272cca1898e39889de06c`; the native manifest uses SDK content API 0.2. This is the [December 31, 2026 nightly SDK](https://github.com/horizon-rust/horizon/releases/tag/sdk-b7fad5b4222906033b3a3621924169e9256b1eee). All six declared internal paths, kinds and fingerprints match that SDK. This is not proof of launcher compilation or correct rendering. This alpha has no configuration UI, names, borders, distance smoothing or other locator/HUD changes.

The previous v0.2.0-alpha.1 package was manually smoke-tested in My Horizon 2 on the December 28 Nightly, Horizon commit `a397caeaceaf33013856fcc42e439022effa5edb`. Distant player heads visibly became smaller. The launcher records that native build as a trial because that package was pinned to `050b304`; this observation does not establish official compatibility with `a397cae`. Full in-game validation of all four distance stages and their boundaries remains pending.

The head replacement requires a UUID waypoint that Horizon recognizes as a player and whose verified skin is resolved and resident. If the style stage is absent or ambiguous, size falls back to 9×9. Horizon stores blit positions as integer pixels, so 8×8 and 6×6 centers can differ from the 9×9 center by at most 0.5 pixel per axis.

The `.hmod` is a **native source package**, not a compiled game patch. Horizon's launcher compiles native mods for the selected instance. The source package can be built and checked with `cargo horizon-mod`; those checks do not prove that the launcher-generated native mixin compiles. For alpha.2, a successful launcher compile and a fresh in-game rendering test are still required.

## Install manually

Test in a separate disposable instance of the matching nightly; do not open existing worlds to test this candidate. If the launcher offers a trial, reports a mismatch, or warns of data loss, cancel. In the test instance’s game folder (the folder containing `options.txt`), with the game closed:

1. Copy `locator_heads_horizon-0.2.0-alpha.2.hmod` into that folder's `horizon-native-mods/` directory.
2. In the same game folder, add `mod.locator_heads_horizon:true` to `horizon-mods.txt`. Keep its other lines intact. If the line already exists, change its value to `true`.
3. Start the instance from Horizon Launcher and accept the launcher prompt to compile the listed native mods. This compilation is per instance and requires the pinned Horizon build.
4. Check the Mods screen for Locator Heads and any load error. Use a disposable world or test server with a verified player waypoint to see the replacement.

To roll back, close the game, remove only the `locator_heads_horizon-0.2.0-alpha.2.hmod` file from `horizon-native-mods/`, and remove or set to `false` only the `mod.locator_heads_horizon` line in `horizon-mods.txt`. Leave all other mod files and activation lines intact, then launch the instance again. If replacing an earlier Locator Heads package, preserve it first and restore its original filename and activation state instead of deleting it.

## Build and source-package checks

The pinned `cargo-horizon-mod` source has no project-file exclusion setting. Its package reader ignores `.git`, `target` and `.horizon`, but errors when it finds an unexpected Rust or TOML file elsewhere in the project. The use scanner also sees computed includes from development harnesses. Do not build from the repository root.

Use the allowlisted staging script instead. It copies only `horizon-mod.toml`, `Cargo.toml` (plus `Cargo.lock` or `build.rs` if present), `README.md`, `LICENSE`, `COPYING`, `src/`, and optional `assets/`, `data/`, and `icon.png` into a fresh temporary directory. Verification, benchmarks, reports and Git data stay in the repository and are not copied.

For a manifest with `[[native.mixin]]`, the pinned `cargo horizon-mod build` first writes the source `.hmod`, then exits nonzero when its separate direct native compiler refuses game-modifying native features. The script captures and prints the full output and original exit status. It continues only for that exact refusal and only if a new nonempty archive exists; every other build failure stops. It then runs official `cargo horizon-mod check` and exact-build `fits`, verifies the packaged manifest and archive paths, and only then writes the separately named package without overwriting an existing one. This does not build or validate the launcher's native mixin compilation.

```sh
packaging/build-alpha.sh --stage-check
packaging/build-alpha.sh
```

The package is `target/horizon-mod/locator_heads_horizon-0.2.0-alpha.2.hmod`. Record its size and SHA-256 from the script output. This is a source-package build and validation only. Horizon Launcher still has to compile the native mixin for an instance before use.

## Attribution

Port author: hugoxeneize. Original mod: Locator Heads v2.4.2, © Haage, LGPL-3.0. Original concept: MCRcortex. Horizon SDK-adapted portions remain under LGPL-3.0-or-later. No Minecraft skin textures are bundled.

AI-assisted development acknowledgment: ChatGPT (Ada) and Codex assisted with engineering research, code review, verification tooling and documentation. Project authorship and release decisions remain with the human maintainer.
