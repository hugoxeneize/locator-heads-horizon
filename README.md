# Locator Heads for Horizon

**v0.2.0-alpha.1** is a client-side native Rust port of [Locator Heads 2.4.2 by Haage](https://github.com/Haage001/locator-heads), based on the original concept by MCRcortex. The port is distributed under **LGPL-3.0-only**; see `LICENSE` and `COPYING`.

## Features

- Replaces a verified player waypoint's primary locator dot with the player's resolved skin face and hat.
- Sizes the head from the waypoint sprite stage Horizon already selected: 9×9, 8×8, 6×6 or 5×5.
- Keeps the vanilla waypoint order, projection, visibility, tint/fallback behavior and pitch arrows. Nonplayer markers are unchanged.
- Reuses Horizon's skin verification and residency checks. It adds no downloader or separate skin cache.

## Compatibility and limitations

This package targets **Minecraft 26.4.1 / Horizon `050b30414bdb49c022cc73e0bcdee6af25f6ea6a`** only. The pinned Mixins tool is `4b21053b491513f3991272cca1898e39889de06c`; the native manifest uses SDK content API 0.2. Use a matching Horizon build. This alpha has no configuration UI, names, borders, distance smoothing or other locator/HUD changes.

The head replacement requires a UUID waypoint that Horizon recognizes as a player and whose verified skin is resolved and resident. If the style stage is absent or ambiguous, size falls back to 9×9. Horizon stores blit positions as integer pixels, so 8×8 and 6×6 centers can differ from the 9×9 center by at most 0.5 pixel per axis.

The `.hmod` is a **native source package**, not a compiled game patch. Horizon's launcher compiles native mods for the selected instance. The source package can be built and checked with `cargo horizon-mod`; those checks do not prove that the launcher-generated native mixin compiles. The full-tree Mixins discovery path issue and its validated workaround are recorded in `../MIXINS_PATH_INVESTIGATION.md`.

## Install manually

Use only the matching Horizon build above. In the launcher, open the chosen instance's game folder (the folder containing `options.txt`), close the game, and:

1. Copy `locator_heads_horizon-0.2.0-alpha.1.hmod` into that folder's `horizon-native-mods/` directory.
2. In the same game folder, add `mod.locator_heads_horizon:true` to `horizon-mods.txt`. Keep its other lines intact. If the line already exists, change its value to `true`.
3. Start the instance from Horizon Launcher and accept the launcher prompt to compile the listed native mods. This compilation is per instance and requires the pinned Horizon build. The game itself is not rebuilt.
4. Check the Mods screen for Locator Heads and any load error. Join a world with a verified player waypoint to see the replacement.

To roll back, close the game, remove only the `locator_heads_horizon-0.2.0-alpha.1.hmod` file from `horizon-native-mods/`, and remove or set to `false` only the `mod.locator_heads_horizon` line in `horizon-mods.txt`. Leave all other mod files and activation lines intact, then launch the instance again. If replacing an earlier Locator Heads package, preserve it first and restore its original filename and activation state instead of deleting it.

## Build and source-package checks

With the pinned Rust toolchain and `cargo horizon-mod` available:

```sh
cargo horizon-mod build
cargo horizon-mod check target/horizon-mod/locator_heads_horizon.hmod
cargo horizon-mod fits target/horizon-mod/locator_heads_horizon.hmod --build 050b30414bdb49c022cc73e0bcdee6af25f6ea6a
```

The launcher native-mixin compilation is a separate step. For this checkout, `./verification/check.sh` runs offline hook-registration and rendering regression checks against the cached pinned SDK; it is not a full launcher install test.

## Attribution

Original mod: Locator Heads v2.4.2, © Haage, LGPL-3.0. Original concept: MCRcortex. Horizon SDK-adapted portions remain under LGPL-3.0-or-later. No Minecraft skin textures are bundled.
