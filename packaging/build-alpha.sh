#!/usr/bin/env bash
# SPDX-License-Identifier: LGPL-3.0-only
# Reproducibly stage and validate the alpha source .hmod without the dev harness.
set -euo pipefail

project=$(cd "$(dirname "$0")/.." && pwd -P)
version=0.2.0-alpha.5
horizon=b7fad5b4222906033b3a3621924169e9256b1eee
manifest="$project/horizon-mod.toml"
output="$project/target/horizon-mod/locator_heads_horizon-$version.hmod"

python3 - "$manifest" "$version" "$horizon" <<'PY'
import pathlib, sys, tomllib
manifest = tomllib.loads(pathlib.Path(sys.argv[1]).read_text())
assert manifest["version"] == sys.argv[2], "unexpected mod version"
assert manifest["native"]["horizon"] == sys.argv[3], "unexpected Horizon pin"
assert manifest["native"]["mixins"] == "4b21053b491513f3991272cca1898e39889de06c", "unexpected Mixins pin"
PY

if [[ -e "$output" ]]; then
    printf 'Refusing to replace existing release archive: %s\n' "$output" >&2
    exit 1
fi

stage=$(mktemp -d "${TMPDIR:-/tmp}/locator-heads-horizon-$version.XXXXXX")
trap 'rm -rf -- "$stage"' EXIT
cp "$project/horizon-mod.toml" "$project/Cargo.toml" "$project/README.md" \
   "$project/LICENSE" "$project/COPYING" "$stage/"
cp -a "$project/src" "$stage/src"
for file in Cargo.lock build.rs; do
    [[ ! -f "$project/$file" ]] || cp "$project/$file" "$stage/$file"
done
for dir in assets data; do
    [[ ! -d "$project/$dir" ]] || cp -a "$project/$dir" "$stage/$dir"
done
[[ ! -f "$project/icon.png" ]] || cp "$project/icon.png" "$stage/icon.png"

# Explicit allowlist review: no tests, benchmarks, reports, Git data or prior packages enter stage.
mapfile -t staged < <(cd "$stage" && find . -type f -printf '%P\n' | sort)
printf 'Release staging files:\n'
printf '  %s\n' "${staged[@]}"
for path in "${staged[@]}"; do
    case "$path" in
        horizon-mod.toml|Cargo.toml|Cargo.lock|build.rs|README*|LICENSE*|LICENCE*|COPYING*|NOTICE*|icon.png|src/*.rs|src/*.toml|src/*/*.rs|src/*/*.toml|src/*/*/*.rs|src/*/*/*.toml|assets/*|data/*) ;;
        *) printf 'Unsupported file in release staging: %s\n' "$path" >&2; exit 1 ;;
    esac
done
if find "$stage" -type f \( -path '*/verification/*' -o -path '*/target/*' -o -path '*/.git/*' \) -print -quit | grep -q .; then
    echo 'Development files leaked into release staging.' >&2
    exit 1
fi

if [[ "${1:-}" == --stage-check ]]; then
    echo 'Release staging check passed; cargo was not run.'
    exit 0
elif [[ $# -gt 0 ]]; then
    echo 'Usage: packaging/build-alpha.sh [--stage-check]' >&2
    exit 2
fi

package="$stage/target/horizon-mod/locator_heads_horizon.hmod"
if [[ -e "$package" || -L "$package" ]]; then
    echo 'Fresh staging directory unexpectedly already contains the package output.' >&2
    exit 1
fi

build_log="$stage/cargo-horizon-mod-build.log"
if (cd "$stage" && cargo horizon-mod build) >"$build_log" 2>&1; then
    build_status=0
else
    build_status=$?
fi
printf 'cargo horizon-mod build exit status: %s\n' "$build_status"
cat "$build_log"

if [[ ! -f "$package" || -L "$package" || ! -s "$package" ]]; then
    echo 'cargo horizon-mod build did not create a fresh nonempty source archive.' >&2
    exit 1
fi

expected_refusal='error: locator_heads_horizon: uses game-modifying native features ([[native.mixin]]) which are not yet supported by direct `cargo horizon-mod build`'
if (( build_status != 0 )); then
    error_lines=$(grep '^error:' "$build_log" || true)
    if [[ "$error_lines" != "$expected_refusal" ]]; then
        echo 'Rejecting build failure: it does not match the known direct native-mixin compilation refusal.' >&2
        exit "$build_status"
    fi
    printf 'Recognized direct native-mixin compilation refusal (status %s); source archive exists. Continuing with package-only validation.\n' "$build_status"
elif grep -q '^error:' "$build_log"; then
    echo 'Build returned success but emitted an error diagnostic; rejecting it.' >&2
    exit 1
fi

(
    cd "$stage"
    cargo horizon-mod check "$package"
    cargo horizon-mod fits "$package" --build "$horizon"
)

python3 - "$package" "$version" "$horizon" <<'PY'
import sys, zipfile
import tomllib
with zipfile.ZipFile(sys.argv[1]) as archive:
    if archive.testzip() is not None:
        raise SystemExit("corrupt source archive")
    names = archive.namelist()
    manifest = tomllib.loads(archive.read("horizon-mod.toml").decode())
assert manifest["id"] == "locator_heads_horizon", "wrong mod ID"
assert manifest["version"] == sys.argv[2], "wrong packaged version"
assert manifest["api"] == "0.2", "wrong Horizon mod API pin"
assert manifest["native"]["game"] == "26.4.1", "wrong packaged game pin"
assert manifest["native"]["horizon"] == sys.argv[3], "wrong packaged Horizon pin"
assert manifest["native"]["mixins"] == "4b21053b491513f3991272cca1898e39889de06c", "wrong packaged Mixins pin"
for name in names:
    first = name.split('/', 1)[0]
    if first in {"verification", "packaging", ".git", "target", ".horizon"}:
        raise SystemExit(f"Development-only path found in the archive: {name}")
PY

if [[ -e "$output" || -L "$output" ]]; then
    echo "Refusing to replace archive created during validation: $output" >&2
    exit 1
fi
mkdir -p "$(dirname "$output")"
cp "$package" "$output"

stat -c '%n %s bytes' "$output"
sha256sum "$output"
echo 'Source package checks passed. Native launcher compilation remains pending.'
