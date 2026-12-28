#!/usr/bin/env bash
# SPDX-License-Identifier: LGPL-3.0-only
# Reproducibly stage and validate the alpha source .hmod without the dev harness.
set -euo pipefail

project=$(cd "$(dirname "$0")/.." && pwd -P)
version=0.2.0-alpha.1
horizon=050b30414bdb49c022cc73e0bcdee6af25f6ea6a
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

(
    cd "$stage"
    cargo horizon-mod build
    package="$stage/target/horizon-mod/locator_heads_horizon.hmod"
    cargo horizon-mod check "$package"
    cargo horizon-mod fits "$package" --build "$horizon"
    python3 - "$package" <<'PY'
import sys, zipfile
with zipfile.ZipFile(sys.argv[1]) as archive:
    names = archive.namelist()
for name in names:
    first = name.split('/', 1)[0]
    if first in {"verification", "packaging", ".git", "target", ".horizon"}:
        raise SystemExit(f"Development-only path found in the archive: {name}")
PY
    mkdir -p "$(dirname "$output")"
    cp "$package" "$output"
)

stat -c '%n %s bytes' "$output"
sha256sum "$output"
