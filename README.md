# Locator Heads for Horizon

**v0.2.0-alpha.6** is a client-side native Rust port of [Locator Heads 2.4.2 by Haage](https://github.com/Haage001/locator-heads), based on the original concept by MCRcortex. The port is distributed under **LGPL-3.0-only**; see `LICENSE` and `COPYING`.

## Features

- Replaces an existing connection PlayerInfo's visible UUID waypoint dot with that player's Horizon-resolved skin face and hat, including the canonical default skin for offline or pending profiles.
- Sizes the head from the waypoint sprite stage Horizon already selected: 9×9, 8×8, 6×6 or 5×5.
- Keeps the vanilla waypoint order, projection, visibility, tint/fallback behavior and pitch arrows. Nonplayer markers are unchanged.
- Reuses Horizon's existing player-list skin resolver, including its verification, residency and default-skin rules. It adds no downloader or separate skin cache and never resolves a UUID missing from the connection's PlayerInfo table.
- Configure through the mod's **Config** page in **Options > Mods** (alpha.3 menu/outline/names tested live by the maintainer; alpha.6 fixes pending live confirmation). The renderer reads one atomic options snapshot; it does not read files or call the host each frame.
- Optional one-pixel white or waypoint-color outline, and optional profile names above valid visible player heads only when holding the player-list key (Tab by default). Nearer labels win if they overlap. Unrelated UUIDs, named nonplayer targets and hidden waypoints do not receive labels or borders. A known player without a resolved custom skin uses Horizon’s default.

### Settings
| Option | Default | Effect |
|---|---|---|
| Enabled | On | Off returns entirely to vanilla markers. |
| Player heads | On | Off leaves vanilla dots unchanged. |
| Head size | 9 | Near width (3–32 GUI pixels). Large sizes can overlap other HUD elements. |
| Distance scaling | On | Uses the same stage ratios (9/8/6/5 at default size). |
| Head outline | None | White or original waypoint tint (server/team color when provided, otherwise vanilla hash color). |
| Player names | On, while held | Displays eligible visible players' normal profile names only while holding the player-list action, when they fit. A previously saved Off is respected. |

The head and outline defaults preserve alpha.2. The original native code trust prompt remains required. Alpha.3 launched and its outlines/names worked in the maintainer's live test, but settings did not survive a restart and the head-size slider appeared ineffective. Alpha.4 reads held setting values through the SDK's raw `Host::setting(mod_id, key)` operation, which is permitted during client setup; the former typed operations were WorldOnly on this pinned SDK. Registration and reads share the same `SettingSpec` declarations, and startup, level load and edit callbacks refresh the atomic snapshot. No file I/O in the frame loop. Live restart and slider fixes still need confirmation.

## Compatibility and limitations

This package targets **Minecraft 26.4.1 / Horizon `0632bb989214233e82dcd837950a521c15d97d02`** only. The pinned Mixins tool is `4b21053b491513f3991272cca1898e39889de06c`; the native manifest uses SDK content API 0.2. This is the [January 1, 2027 nightly SDK](https://github.com/horizon-rust/horizon/releases/tag/sdk-0632bb989214233e82dcd837950a521c15d97d02). All ten declared internal paths, kinds and fingerprints match that SDK. This is not proof of launcher compilation or correct rendering. This candidate retargets alpha.5's settings, held-key names and known offline/default player face improvements to the official January 1 nightly. All ten declared fingerprints and Mixins pin remain unchanged; native mixins nevertheless require an exact target build. The mod API and renderer regression tests compile against the signed SDK. Alpha.4 launcher-generated mixin compilation and live GUI behavior remain to be verified.

The previous v0.2.0-alpha.1 package was manually smoke-tested in My Horizon 2 on the December 28 Nightly, Horizon commit `a397caeaceaf33013856fcc42e439022effa5edb`. Distant player heads visibly became smaller. The launcher records that native build as a trial because that package was pinned to `050b304`; this observation does not establish official compatibility with `a397cae`. Full in-game validation of all four distance stages and their boundaries remains pending.

The head replacement requires a visible UUID waypoint whose exact UUID Horizon already knows in the connection's PlayerInfo table. It uses the same face texture as Horizon's player-list renderer (custom skin once resident, UUID-specific vanilla default otherwise). Offline/nonpremium players can therefore show their default face even without an authenticated custom texture. Server-plugin textures refused by Horizon's own skin verification cannot be restored by this mod; no unsigned-texture override or username lookup is attempted. If the style stage is absent or ambiguous, the configured near size is used (9×9 by default). Horizon stores blit positions as integer pixels, so 8×8 and 6×6 centers can differ from the 9×9 center by at most 0.5 pixel per axis.

The `.hmod` is a **native source package**, not a compiled game patch. Horizon's launcher compiles native mods for the selected instance. The source package can be built and checked with `cargo horizon-mod`; those checks do not prove that the launcher-generated native mixin compiles. For alpha.6, a successful launcher compile and a fresh in-game rendering test are still required.

## Install manually

Test in a separate disposable instance of the matching nightly; do not open existing worlds to test this candidate. If the launcher offers a trial, reports a mismatch, or warns of data loss, cancel. In the test instance’s game folder (the folder containing `options.txt`), with the game closed:

1. Copy `locator_heads_horizon-0.2.0-alpha.6.hmod` into that folder's `horizon-native-mods/` directory.
2. In the same game folder, add `mod.locator_heads_horizon:true` to `horizon-mods.txt`. Keep its other lines intact. If the line already exists, change its value to `true`.
3. Start the instance from Horizon Launcher and accept the launcher prompt to compile the listed native mods. This compilation is per instance and requires the pinned Horizon build.
4. Check the Mods screen for Locator Heads and any load error. Use a disposable world or test server with a verified player waypoint to see the replacement.

To roll back, close the game, remove only the `locator_heads_horizon-0.2.0-alpha.6.hmod` file from `horizon-native-mods/`, and remove or set to `false` only the `mod.locator_heads_horizon` line in `horizon-mods.txt`. Leave all other mod files and activation lines intact, then launch the instance again. If replacing an earlier Locator Heads package, preserve it first and restore its original filename and activation state instead of deleting it.

## Confirm the fixes in the same disposable test instance

1. With alpha.6 installed, open the mod Config page. Turn distance scaling off and set head size to 32. A visible verified player's head should become clearly larger. Set it to 3 and confirm it shrinks.
2. Keep a distinctive setting (e.g. size 18, white outline, names On). Quit normally and relaunch the same instance without removing the mod's data folder. Verify the setting values and rendering are restored.
3. If an offline-mode player previously appeared only as a colored dot, check the locator now shows the same face as Horizon's own player list. If the game itself uses a default or rejects a plugin-provided unsigned skin, the mod will do the same.
4. In gameplay, hold the player-list key (Tab by default); release it and confirm the names disappear. If you have disabled the names option, no labels should appear even while held.
5. Turn distance scaling back on if desired: far heads shrink to the stage ratio, while the slider sets the near size. Do not open an existing world if the launcher reports a mismatch or missing mod.

## Build and source-package checks

The pinned `cargo-horizon-mod` source has no project-file exclusion setting. Its package reader ignores `.git`, `target` and `.horizon`, but errors when it finds an unexpected Rust or TOML file elsewhere in the project. The use scanner also sees computed includes from development harnesses. Do not build from the repository root.

Use the allowlisted staging script instead. It copies only `horizon-mod.toml`, `Cargo.toml` (plus `Cargo.lock` or `build.rs` if present), `README.md`, `LICENSE`, `COPYING`, `src/`, and optional `assets/`, `data/`, and `icon.png` into a fresh temporary directory. Verification, benchmarks, reports and Git data stay in the repository and are not copied.

For a manifest with `[[native.mixin]]`, the pinned `cargo horizon-mod build` first writes the source `.hmod`, then exits nonzero when its separate direct native compiler refuses game-modifying native features. The script captures and prints the full output and original exit status. It continues only for that exact refusal and only if a new nonempty archive exists; every other build failure stops. It then runs official `cargo horizon-mod check` and exact-build `fits`, verifies the packaged manifest and archive paths, and only then writes the separately named package without overwriting an existing one. This does not build or validate the launcher's native mixin compilation.

```sh
packaging/build-alpha.sh --stage-check
packaging/build-alpha.sh
```

The package is `target/horizon-mod/locator_heads_horizon-0.2.0-alpha.6.hmod`. Record its size and SHA-256 from the script output. This is a source-package build and validation only. Horizon Launcher still has to compile the native mixin for an instance before use.

## Attribution

Port author: hugoxeneize. Original mod: Locator Heads v2.4.2, © Haage, LGPL-3.0. Original concept: MCRcortex. Horizon SDK-adapted portions remain under LGPL-3.0-or-later. No Minecraft skin textures are bundled.

AI-assisted development acknowledgment: ChatGPT (Ada) and Codex assisted with engineering research, code review, verification tooling and documentation. Project authorship and release decisions remain with the human maintainer.
