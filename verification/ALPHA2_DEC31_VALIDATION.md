# Locator Heads alpha.2 – December 31 nightly candidate

**Use only in a separate instance of the specified nightly.** Do not open one of your existing worlds to test this. Do not accept a trial build, missing-mod warning, or data-loss dialog. Keep the old alpha.1 archive for its original instance. Nothing has been installed or published.

- Source base: private `hugoxeneize/locator-heads-horizon` commit `2962ff2cdde5ddb6c7dbfe4db77f846974d74fb4`. Staged from its 16 original files, each checked against its Git blob ID.
- Old target: `050b30414bdb49c022cc73e0bcdee6af25f6ea6a`. New target: official Horizon Dec 31, 2026 nightly `b7fad5b4222906033b3a3621924169e9256b1eee`, game 26.4.1, content API 0.2, Linux x86_64 SDK format 6, Rust 1.99.1. [Permanent SDK release](https://github.com/horizon-rust/horizon/releases/tag/sdk-b7fad5b4222906033b3a3621924169e9256b1eee).
- Same Mixins pin `4b21053b491513f3991272cca1898e39889de06c`. All six internal paths, kinds and fingerprints match the Linux SDK. The entry hook and Rust rendering code are byte-identical to alpha.1. Attribution and licenses are untouched.
- The SDK checksum list’s signature was verified with Horizon’s published release key. The downloaded SDK index, SDK API, engine, runtime and game source were checked against the signed digests.
- `git apply --check --whitespace=error` passed on the unchanged mod base. The project’s staging allowlist passed. Offline packaging guard tests passed: two success cases, five rejection cases.
- The public API hook entry point (`src/lib.rs`) type-checked under the exact SDK compiler against `libmod_api.so` without running the entry point.
- **9/9 headless rendering tests passed.** They use the real candidate helper, Dec 31 vanilla locator drawing function and prebuilt renderer/protocol/asset libraries. Coverage includes all four sizes and exact thresholds, center/layer alignment, overlapping markers, camera and pitch, unresolved skins, missing styles and nonplayers. The game session, residency and camera input are fixtures. These are not screenshots or a live multiplayer run.
- **Not tested:** generating/compiling the launcher native mixin for an isolated instance, or visually confirming it in the actual game. No native-code trust prompt was accepted. No existing instances or worlds were used; no GitHub commits, release or workflow were created.

## Package validation
- Linux native source .hmod: `locator_heads_horizon-0.2.0-alpha.2.hmod`, 24,077 bytes, SHA-256 `a4737c497531a52cf58ad1a801b04ac02dfffff3d2aa0ac1a286e8fa8aa8fd5d`. This mod archive is unsigned; the upstream SDK release records, not this mod, are signed.
- The pinned official `cargo-horizon-mod` CLI was built from its verified source, without rebuilding Horizon. `build` produced the source package and then returned only the documented direct native-mixin compiler refusal. The packaging guard recognized exactly that refusal. Official `check` accepted the new source archive; `fits --build b7fad5b4222906033b3a3621924169e9256b1eee` reported `b7fad5b  made for`. The manifest, archive integrity, original licenses and Rust source bytes were also checked.
- The CLI's network TLS transport could not connect directly in the cloud. Its normal signature checks remained enabled: it read the official signed release list and a local mirror of the digest-verified SDK assets. No trust override, unsigned SDK mode or substitute nightly was used.

## Reproduce the focused tests (optional)
Apply the patch to the specified source base in a separate checkout (`git apply --check locator-heads-alpha.2-dec31.patch`, then `git apply …`). Use Rust 1.99.1 on Linux x86_64, with the usual udev and ALSA development linker libraries. Extract the signed SDK’s Linux client api, engine and runtime slices into one directory and its pinned source archive into another. From the patched mod root run:

    bash /path/to/check-rendering.sh /path/to/extracted-sdk /path/to/horizon-b7fad5b

The script refuses different compiler, target, pinned SDK or vanilla source. It does not rebuild Horizon, install the mod, change the game, or require a world.
