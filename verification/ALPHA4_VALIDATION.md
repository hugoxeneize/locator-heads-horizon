# Locator Heads 0.2.0-alpha.4 – persisted settings and held-key names

**Native source package, same exact December 31 SDK.** Do not open an existing world with a missing or mismatched mod. Retain alpha.3 and use a disposable instance for the upgrade test. Alpha.3 was live-tested by its maintainer: game launch, borders and names worked, but settings did not survive restart and changing the size slider appeared ineffective. Alpha.4 live verification is pending.

## Root cause and changes
- Exact source base: `bfce694b055d47e90f13b6844c302b28c965eeca` (alpha.3 development branch; original 21 file blobs checked). Keep the existing ID `locator_heads_horizon` so the game's kept settings directory is unchanged. Existing licenses and attribution preserved.
- Exact target SDK `b7fad5b4222906033b3a3621924169e9256b1eee` (Minecraft 26.4.1, Rust 1.99.1, content API 0.2, package format 6; Mixins `4b21053b491513f3991272cca1898e39889de06c`). Official upstream signature verified plus archive digests; all eleven manifest internal paths/kinds/hashes match SDK catalog.
- Startup bug: SDK's typed `setting_bool`, `setting_f64` and `setting_choice` are WorldOnly. Exact SDK `world/phase.rs` admits the operation named `setting` during Setup/Config/Reloading; typed operations are denied. Alpha.3 attempted the typed reads in `client_setup`, so the atomic snapshot could remain at defaults after restart. Alpha.4 uses supported `host.setting(MOD_ID,key)`, validates through the **same** registered `SettingSpec::read` (including defaults), and refreshes at client setup, level load and setting changed. No independent storage, file format changes, per-frame host calls or I/O. An explicitly saved Off is preserved.
- Size semantics: slider values 3–32 set near head width; distant heads shrink according to the original 9/8/6/5 stage ratios unless scaling is Off. Finite in-range fractional stored values round to the nearest pixel; invalid values use declared default. This removes brittle fractional rejection while retaining bounds. Tests prove actual geometry for all 30 slider values; the exact cause of the maintainer's observed slider behavior is not separately proven.
- Player names only while Horizon's own player-list action is held and screen is Playing (Tab by default, respects remapping). Names default On for held-only visibility; previous saved Off still disables them. Original eligible visible/verified resident-skin restriction, ordering, arrows, label collision priority and border behavior retained.

## Tests
- **16/16 rendering regressions passed** using actual pinned SDK prebuilt libraries, production mixin helper and linked mod settings accessor. Includes all 30 slider values near/far and scaling disabled; actual SDK HeldKeys press/release with playing-screen and setting gate; original border/skin/camera/order/tint checks. The game session/GUI font-width and screen are fixtures, not a real GPU frontend.
- **4/4 settings tests passed** using actual SDK SettingSpec::store/read and packed atomic options, including persisted strings restored after resetting snapshot to simulate restart, all slider values, invalid/default settings. Both lifecycle callbacks call the same read path; real launcher/host disk persistence remains unverified.
- **1/1 source phase regression passed**, using the unchanged digest-verified `access_allowed` function extracted from exact pinned source with controlled phase/type fixtures. A standalone library test cannot create the native dispatch backend, so it does not claim direct real-game phase dispatch.
- Stage allowlist passed; 2 positive and 5 rejection packaging guard tests passed.
- No game source rebuild; no native code trust prompt bypass or live installation. Nothing pushed/published.

## Live confirmation (same disposable instance)
1. Upgrade only the mod package, keeping its ID and instance settings. Verify the build pin; stop on a trial/missing-mod or data-loss warning.
2. Set distance scaling Off, size 32, and confirm a known visible player's head becomes large. Then set size 3. Choose a distinctive size (e.g. 18), outline white and names On.
3. Quit normally, relaunch that same instance, and check size/outline/name setting values and visible drawing. If Mod Config resets but game rendering differs or vice versa, report which.
4. Hold and release the player-list key in gameplay (usually Tab). Names should only show while held. If desired, disable names in Config and try again.

## Package result
Official pinned `cargo-horizon-mod check` accepted the alpha.4 source archive; `fits --build b7fad5b4222906033b3a3621924169e9256b1eee` reported "made for". Direct native mixin compilation was not attempted (official source-only packaging emits the documented refusal after writing the archive, handled by strict guard). Archive: 32,622 bytes, SHA-256 `884fc49edb906bc5b3c1c5c18c0cc9086cd7847e1e3e2c52e688c868835b0334`. Exact 9 source/resource/license files in clean install ZIP match the checked package byte-for-byte (excluding CLI-generated uses.json); clean ZIP SHA-256 `2320e1f1c6dd4a09dc2a24d71cb33f2ab946836590cb8b34fc88caaa884193ae`.
