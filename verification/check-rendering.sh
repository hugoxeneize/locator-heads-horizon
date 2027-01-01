#!/usr/bin/env bash
# SPDX-License-Identifier: LGPL-3.0-only
# Run from the patched mod repository with the authenticated Dec 31 prebuilt SDK and source.
set -euo pipefail
[[ $# == 2 ]] || { echo 'Usage: bash check-rendering.sh /path/to/extracted-linux-sdk /path/to/pinned-horizon-source' >&2; exit 2; }
sdk=$(realpath "$1")
source=$(realpath "$2")/crates/horizon-client/src/game/interface/locator_bar.rs
phase_source=$(realpath "$2")/crates/horizon-mod-vocab/src/world/phase.rs
tmp=$(mktemp -d)
trap 'rm -rf -- "$tmp"' EXIT
python3 - "$sdk/horizon-prebuilt.json" "$source" "$tmp/vanilla.rs" "$phase_source" "$tmp/phase-access.rs" <<'PY'
import hashlib, json, pathlib, subprocess, sys
meta = json.loads(pathlib.Path(sys.argv[1]).read_text())
if (meta["commit"], meta["side"], meta["target"]) != ("b7fad5b4222906033b3a3621924169e9256b1eee","client","x86_64-unknown-linux-gnu"):
    raise SystemExit("wrong SDK target")
compiler = subprocess.check_output(["rustc", "-vV"], text=True)
def identity(text):
    return [line for line in text.splitlines() if line.startswith(("commit-hash:", "release:", "host:"))]
if not identity(compiler) or identity(compiler) != identity(meta["rustc"]):
    raise SystemExit("use the exact SDK Rust compiler")
raw = pathlib.Path(sys.argv[2]).read_bytes()
if hashlib.sha256(raw).hexdigest() != "4c1217e2466a6edacef1e8a061e1667f89c3c8c89ccd48dc693ab0d06e0cf2be":
    raise SystemExit("source does not match the reference nightly")
text = raw.decode()
start = text.index("    pub(super) fn locator_bar_draws(")
end = text.index("\n    }\n}",start) + len("\n    }")
fn = text[start:end].replace("pub(super) fn locator_bar_draws", "fn locator_bar_draws",1)
pathlib.Path(sys.argv[3]).write_text("impl Game<'_> {\n" + fn + "\n}\n")
phase_raw = pathlib.Path(sys.argv[4]).read_bytes()
if hashlib.sha256(phase_raw).hexdigest() != "927c3f2e39ccbcf638560761e755868399ab12649c4d9bd73b907a2e6015668b":
    raise SystemExit("phase-gate source does not match the reference nightly")
phase = phase_raw.decode()
start = phase.index("pub fn access_allowed(operation:")
end = phase.index("\n}", start) + len("\n}")
pathlib.Path(sys.argv[5]).write_text(phase[start:end] + "\n")

PY
flags=(--edition=2024 -C debuginfo=0 -L "dependency=$sdk/deps" -L "dependency=$sdk/host")
for name in horizon_client_lib horizon_protocol horizon_client horizon_assets; do
  files=("$sdk/deps/lib$name"-*.rmeta)
  [[ ${#files[@]} == 1 && -f ${files[0]} ]] || { echo "Missing/ambiguous $name in SDK" >&2; exit 1; }
  flags+=(--extern "$name=${files[0]}")
done
flags+=(--extern horizon_mod_host="$sdk/deps/libhorizon_mod_host.so" --extern horizon_core="$sdk/deps/libhorizon_core.so")
export LD_LIBRARY_PATH="$sdk/deps:$(rustc --print target-libdir)${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
mod_flags=(--edition=2024 -L "dependency=$sdk/deps" -L "dependency=$sdk/host" --extern mod_api="$sdk/deps/libmod_api.so")
rustc "${mod_flags[@]}" --cfg test --crate-type=rlib --crate-name mod_locator_heads_horizon src/lib.rs -o "$tmp/libmod_locator_heads_horizon.rlib"
rustc "${mod_flags[@]}" --extern horizon_mod_host="$sdk/deps/libhorizon_mod_host.so" --extern horizon_core="$sdk/deps/libhorizon_core.so" --test src/lib.rs -o "$tmp/settings-tests"
"$tmp/settings-tests" --test-threads=1
PHASE_SOURCE=$tmp/phase-access.rs rustc --edition=2024 --test verification/settings-phase.rs -o "$tmp/phase-tests"
"$tmp/phase-tests" --test-threads=1
flags+=(-L "dependency=$tmp" --extern mod_locator_heads_horizon="$tmp/libmod_locator_heads_horizon.rlib")
VANILLA_SOURCE=$tmp/vanilla.rs rustc "${flags[@]}" --test verification/compare-distance.rs -o "$tmp/tests"
"$tmp/tests" --test-threads=1
