# Phase 4: vanilla-compatible distance sizing

## Implementation

Branch `phase4/distance-based-sizing` is based on the successful Phase 3.2 branch `phase3/targeted-optimizations`; `v0.1.0-baseline` remains at `8d78cdc`. The Phase 4.1 SDK feasibility report is retained unchanged.

`src/mixins/locator_heads.rs` reads the `GuiDraw::Sprite.sprite` already selected by `ClientWaypoints::draw`, gets that waypoint's existing `WaypointStyle`, and finds the selected sprite's unique index in the style's four-entry sprite list. It maps indices 0–3 to 9, 8, 6, and 5 pixels. There is no distance calculation, projection, sorting, collection pass, cache, or new Horizon API. Both face and hat blits use the same resized rectangle. The existing Phase 3.2 skin-key move plus one clone remains in place.

The pinned SDK source is `.locator-prep.iObAECW1/launcher/native/source/050b30414bdb49c022cc73e0bcdee6af25f6ea6a/crates/horizon-client/src/locator_bar.rs`: `WaypointStyle::sprite` (67–85) chooses the sprite; `ClientWaypoints::draw` (479–535) calculates distance once, selects the sprite and emits the 9×9 marker and optional 7×5 arrow. For the default style (`near_distance=128`, `far_distance=332`, four sprites), the selected stages are:

| Distance | Selected slot | Head size |
|---|---:|---:|
| `<128` | 0 | 9×9 |
| `128..<230` | 1 | 8×8 |
| `230..<332` | 2 | 6×6 |
| `>=332` | 3 | 5×5 |

The interior boundary follows Horizon's `1 + floor(t * (n - 2))`, where `t=(distance-near)/(far-near)` and `n=4`. Stage selection therefore follows Horizon's already-rendered sprite even at the exact boundaries.

If the style has other than four sprites, the selected sprite is absent, or its ID appears more than once, the replacement keeps the 9×9 size. This includes ambiguous custom styles. A four-entry custom style with unique selected IDs can be mapped by its own selected slot. Nonplayer markers and all pitch arrows retain their original draw commands and order.

`GuiDraw::Blit.x/y` are integer pixels. A 9×9 rectangle has a half-integer geometric center, so an even 8×8 or 6×6 rectangle cannot share that center exactly at integer positions. The implementation rounds to the nearest available placement: center error is at most 0.5 pixel per axis. The 9×9 and 5×5 positions share the center exactly. Face and hat remain pixel-aligned.

The original Locator Heads v2.4.2 implementation is in `../locator-heads-original/src/main/java/haage/mixin/LocatorBarRendererMixin.java` (distance scaling around lines 99–115) and `../locator-heads-original/src/main/java/haage/config/LocatorHeadsConfig.java` (default multiplier around lines 18–44). It interpolates from `width*100` to 500 across configured near/far distances, then applies a multiplier; its default slider value 5 gives 1.0×, i.e. the vanilla 9-pixel marker size. This change instead follows Horizon's discrete selected-sprite stages, as requested, without duplicating that distance formula.

## Correctness and performance

`verification/compare-distance.rs` is a committed harness that includes the production replacement and real pinned `WaypointStyles`/`ClientWaypoints` behavior. The existing `./verification/check.sh` passed: 1 generated-hook registration test and 9 rendering tests. Coverage includes all four slots, exact 128/230/332 transitions, odd/even sizes and centering, aligned layers, ambiguous and missing styles, nonplayer fallback, pitch arrows, vanilla ordering, and existing skin/visibility cases.

Five matched benchmark runs used the existing standalone harness, 50,000 measured iterations per case after 2,000 warmups. The revised harness loads a real four-sprite default style and cycles the stages. Values below are median synthetic hook nanoseconds per call, compared with Phase 3.2's five-run baseline using the same revised fixture. These are not in-game frame-time measurements.

| Synthetic case | Waypoints | Phase 3.2 | Distance sizing | Change |
|---|---:|---:|---:|---:|
| All players | 1 | 880.6 | 999.4 | +13.5% |
| All players | 8 | 4737.9 | 5877.2 | +24.0% |
| All players | 16 | 9019.8 | 11274.9 | +25.0% |
| All players | 32 | 18151.5 | 22521.2 | +24.1% |
| One player | 8 | 3956.7 | 4049.0 | +2.3% |
| One player | 16 | 7287.0 | 7433.5 | +2.0% |
| One player | 32 | 14288.5 | 14414.1 | +0.9% |
| No skin matches | 1 | 30.3 | 28.1 | -7.3% |
| No skin matches | 8 | 196.1 | 192.6 | -1.8% |
| No skin matches | 16 | 396.8 | 390.5 | -1.6% |
| No skin matches | 32 | 772.9 | 770.5 | -0.3% |

Synthetic all-player cost rises because each replaced marker now performs a style lookup and scans up to four sprite IDs. The no-match short circuit remains effectively unchanged; mixed one-player cases show small movement. Output lengths and capacities did not change: all-player cases remain 2/2, 16/16, 32/32, and 64/64 draw slots; mixed cases remain 9/16, 17/32, and 33/64. No capacity or cache change was introduced. This is a measurable CPU cost in an intentionally dense all-player workload; validating whether it matters during gameplay requires the controlled in-game Phase 3 benchmark, which was not run here.

## Commands and scope

From `~/horizon-modding`, regression tests:

```sh
./verification/check.sh
```

Five benchmark samples (run serially):

```sh
for i in 1 2 3 4 5; do
  BENCH_ITERATIONS=50000 ./locator-heads-horizon/verification/bench-locator-heads.sh
 done
```

No Horizon artifact was rebuilt or installed. My Horizon 2, game instances and worlds were not modified, and no game was launched.
