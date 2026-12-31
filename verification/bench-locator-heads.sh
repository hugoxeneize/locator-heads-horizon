#!/usr/bin/env bash
# SPDX-License-Identifier: LGPL-3.0-only
# Compile only the headless microbenchmark against the cached pinned SDK.
set -euo pipefail
cd "$(dirname "$0")/.."
launcher=${HORIZON_LAUNCHER_HOME:-"$HOME/.local/share/horizon-launcher"}
sdk="$launcher/native/prebuilt-package"
rust="$launcher/rust/1.99.1-x86_64-unknown-linux-gnu/bin"
export PATH="$rust:$PATH"
export LD_LIBRARY_PATH="$sdk/deps:$(rustc --print target-libdir)${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
deps="$sdk/deps"
flags=(--edition=2024 -C opt-level=3 -C debuginfo=0 -L "dependency=$deps" -L "dependency=$sdk/host")
for name in horizon_client_lib horizon_protocol horizon_client horizon_assets; do
    files=("$deps/lib$name"-*.rmeta)
    [[ ${#files[@]} == 1 ]]
    flags+=(--extern "$name=${files[0]}")
done
flags+=(--extern horizon_mod_host="$deps/libhorizon_mod_host.so" --extern horizon_core="$deps/libhorizon_core.so")
rustc --edition=2024 --crate-type=rlib --crate-name mod_locator_heads_horizon -C opt-level=3 -L "dependency=$deps" -L "dependency=$sdk/host" --extern mod_api="$deps/libmod_api.so" src/lib.rs -o "$tmp/libmod_locator_heads_horizon.rlib"
flags+=(-L "dependency=$tmp" --extern mod_locator_heads_horizon="$tmp/libmod_locator_heads_horizon.rlib")
rustc "${flags[@]}" --crate-name locator_heads_perf verification/locator-heads-perf.rs -o "$tmp/perf-time"
iterations=${BENCH_ITERATIONS:-10000}
echo "Synthetic timing: $iterations iterations/case"
"$tmp/perf-time" "$iterations"
