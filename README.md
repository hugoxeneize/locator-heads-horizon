# Locator Heads for Horizon

Experimental client-only native port of [Locator Heads 2.4.2 by Haage](https://github.com/Haage001/locator-heads), original concept by MCRcortex. The only feature is a face and hat in place of the primary locator dot for a verified player with a resolved skin. The head occupies the original 9×9 GUI rectangle. All other dots keep their original appearance.

**Target** is Horizon nightly-2026-12-27-050b304 for game 26.4.1. See horizon-mod.toml for the exact game and Mixins commits. Do not reuse this build on a different nightly.

**Validation status** is an offline proof of concept. The launcher must expand the mixin and compile the native source package before it can run in game. Direct cargo horizon-mod build writes the source archive but rejects the mixin compilation stage. No live multiplayer test has been run.

The Rust entry point uses the shared mod API. The launcher compiles src/mixins/locator_heads.rs separately. Its camera setup adapts Horizon's crates/horizon-client/src/game/interface/locator_bar.rs lines 169–213. Its fallback colors adapt crates/horizon-client/src/locator_bar.rs lines 296–305 and 500–511. Both are from [Horizon 050b304](https://github.com/horizon-rust/horizon/tree/050b30414bdb49c022cc73e0bcdee6af25f6ea6a), LGPL-3.0-or-later. Changes made on 2026-12-28 add player verification, temporary marker IDs and in-order face blits. No game textures are bundled.

This port is distributed under LGPL version 3. LICENSE preserves the original mod's license text. COPYING contains GPL version 3, incorporated by the LGPL. Port authorship is separate from the original mod and Horizon.
