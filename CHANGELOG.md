# Changelog

## 0.2.0-alpha.5 (development candidate)

- Known visible PlayerInfo UUID waypoints no longer require an already-resident custom skin. Horizon's existing player-list face resolver supplies the current custom or UUID-specific default texture, including for offline-mode profiles.
- Preserve strict exact-UUID PlayerInfo and vanilla visibility gates; no separate downloader, unsigned skin override, name lookup or external UUID fallback.
- Retain alpha.4 startup settings, slider and held-key names fixes. Alpha.5 live offline-player confirmation remains pending.

## 0.2.0-alpha.4 (development candidate)

- Fix startup settings snapshot: read persisted values via the Setup/Config/Reloading-safe raw SDK setting operation, using the same registered SettingSpecs; refresh at world load and after changes.
- Make the configured near head size respond across all 30 slider values, retaining the stage ratios. Finite in-range fractional stored values round to the nearest pixel.
- Only draw player names while the actual player-list control is held and the game is playing. Names default to enabled for this held-key mode; explicitly saved Off still wins.
- Alpha.3 live launch, colored borders and names confirmed by maintainer; alpha.4 restart and game UI proof remain pending.

## 0.2.0-alpha.3 (development candidate)

- Added six official client settings using startup and setting-change hooks with one atomic rendering snapshot.
- Added adjustable head size and distance scaling, optional 1px white or waypoint-color outlines, and optional profile names. Overlapping names favor nearer markers; original vanilla order and fallback stay intact.
- Default settings retain the alpha.2 behavior. All internal fingerprints match the same December 31 SDK; the real launcher build, UI and world rendering remain unverified.

## 0.2.0-alpha.2 (release candidate)

- Retargeted the native source package to the December 31, 2026 Horizon nightly (`b7fad5b4222906033b3a3621924169e9256b1eee`). The six declared internal fingerprints and the Mixins revision are unchanged.
- No changes to the Rust rendering code or original attribution. Alpha.1 remains the previous package; its trial run does not validate this candidate.

## 0.2.0-alpha.1

- Reduced owned skin texture key copies when constructing the face and hat draw entries, retaining Horizon's signature verification and skin-residency checks.
- Added vanilla-compatible discrete distance sizing from Horizon's selected waypoint sprite stage: 9×9, 8×8, 6×6 and 5×5.
- Preserved vanilla sorting, projection, visibility, fallback markers, tint behavior and pitch arrows. No additional skin cache or downloader was added.

Based on Locator Heads v2.4.2 by Haage; original concept by MCRcortex. The port remains LGPL-3.0-only.
