# Changelog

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
