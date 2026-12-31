# Locator Heads 0.2.0-alpha.3 – settings and visual candidate

**Development source package, not a launcher-compiled binary.** Keep the alpha.2 archive. Test in a disposable instance of the exact December 31 nightly, not an existing world. Cancel on a trial, mismatched-build or data-loss warning.

## Provenance and changes
- Source base: verified private branch `alpha.2/dec31-sdk` commit `50c9fddf9d12b38bdcaddd7f39e531fc14cfbd47`. All 18 original file blobs were verified before editing. Attribution and licenses unchanged.
- Official exact SDK `b7fad5b4222906033b3a3621924169e9256b1eee` (Minecraft 26.4.1, Rust 1.99.1, content API 0.2 and SDK package format 6; unchanged Mixins `4b21053b491513f3991272cca1898e39889de06c`). SDK signature and digests verified. All nine declared internal fingerprints match the SDK catalog.
- Six registered typed settings: mod enabled, player heads, near head size (3–32 pixels), distance scaling, outline choice (None/White/Waypoint), and player names. Startup and setting-change callbacks snapshot validated values in one atomic integer. The native helper reads a single snapshot with no file or host operations in the draw path. Exact SDK documentation and actual launcher source confirm the same mod crate dylib is linked into the native patch; this is not yet a successful generated-patch launch.
- Defaults preserve alpha.2 rendering at 9/8/6/5 pixels. For the optional outline, four 1px strips preserve original waypoint ARGB (including alpha); white is opaque. Profile names only appear above eligible visible heads with a resident verified skin, measured with the actual game font in production. The headless harness uses a deterministic font-width fixture. Overlapping captions favor nearer markers; no new labels for vanilla fallback markers.
- English labels and tooltips included. Existing vanilla order, projection, tint fallback and arrows retained.

## Measured verification
- **14/14 headless renderer regressions passed**, using prebuilt Horizon libraries, the exact vanilla locator function, the production helper and the real mod settings accessor. Original nine checks remain green; new coverage includes disabled fast path, custom size and scaling, border geometry and alpha, visible names and nearer label priority. The test-only setter is absent from normal production builds; regression runner executes serially.
- **2/2 settings tests passed**: defaults, invalid/out-of-range values, packed snapshot roundtrip.
- Mod crate built against the pinned API; helper follows documented single private safe top-level function requirement. Existing allowlisted staging check and **2 successful / 5 rejection** packaging guard cases passed.
- Native source archive `locator_heads_horizon-0.2.0-alpha.3.hmod`, 30,174 bytes. SHA-256 `3b05e92bfc1c28c3579a9948ec1aa775f2157e3a7aa8c2eb12ee40ac7dc56307` (unsigned mod archive; upstream SDK signed). Pinned official CLI built from verified source and produced the .hmod. Its independent `check` and `fits --build b7fad5b4222906033b3a3621924169e9256b1eee` succeeded (made for b7fad5b). The direct native compiler's known refusal after source packaging was handled by the original strict guard, not silently suppressed. Archive zip integrity, source byte identity, translations and licenses verified.
- Short synthetic benchmark defaults only, 20,000 iterations per case, same cloud computer: 32 eligible players 11.61 µs/call alpha.2 vs 9.07 µs/call alpha.3; both 64 draws/capacity, 32 skin resolves. Mixed 32 entries/one player 6.81 vs 6.13 µs, both 33 draws/capacity 64, one skin resolve. Samples are noisy and not proof of FPS improvements or enabled-options performance; earlier 10,000 iterations had mixed timing differences. Default draw/resolve counts unchanged.
- Still pending: actual launcher-generated native mixin build, gameplay visual test, settings page/persistence/dynamic edits in a disposable game instance. Do not treat API types and headless regression results as live menu proof.

## Reproduce
Apply the accompanying patch to the exact alpha.2 branch base in a separate checkout. Use signed Dec31 Linux client api/engine/runtime archives extracted together and pinned Horizon source unpacked separately, with Rust 1.99.1 and system udev/ALSA linker libraries. From mod root:

    bash verification/check-rendering.sh /path/to/extracted-sdk /path/to/horizon-b7fad5b
    bash packaging/build-alpha.sh --stage-check
    bash packaging/test-build-alpha.sh

Then use the official `cargo-horizon-mod` packaging CLI and `bash packaging/build-alpha.sh` for the exact archive. No full game rebuild was performed in the cloud. No remote Git writes, live installations, release, consent override or world changes.
