#!/usr/bin/env bash
# SPDX-License-Identifier: LGPL-3.0-only
# Exercise build-alpha.sh's status gating and publish-after-validation behavior offline.
set -euo pipefail
root=$(cd "$(dirname "$0")/.." && pwd -P)
tmp=$(mktemp -d "${TMPDIR:-/tmp}/locator-heads-packaging-test.XXXXXX")
trap 'rm -rf -- "$tmp"' EXIT

mkdir -p "$tmp/fake-bin"
cat > "$tmp/fake-bin/cargo" <<'MOCK'
#!/usr/bin/env bash
set -euo pipefail
[[ ${1:-} == horizon-mod ]] || exit 90
shift
command=${1:-}
shift || true
case "$command" in
    build)
        if [[ ${MOCK_BUILD_MODE:-} != missing ]]; then
            python3 - "$PWD" <<'PY'
import pathlib, sys, zipfile
root = pathlib.Path(sys.argv[1])
out = root / "target/horizon-mod/locator_heads_horizon.hmod"
out.parent.mkdir(parents=True, exist_ok=True)
with zipfile.ZipFile(out, "w", compression=zipfile.ZIP_DEFLATED) as archive:
    for name in ["horizon-mod.toml", "Cargo.toml", "README.md", "LICENSE", "COPYING"]:
        if name == "horizon-mod.toml" and __import__("os").environ.get("MOCK_BAD_MANIFEST") == "1":
            text = (root / name).read_text().replace('version = "0.2.0-alpha.5"', 'version = "0.2.0-alpha.bad"', 1)
            archive.writestr(name, text)
        else:
            archive.write(root / name, name)
    for path in sorted((root / "src").rglob("*")):
        if path.is_file(): archive.write(path, path.relative_to(root).as_posix())
PY
        fi
        case ${MOCK_BUILD_MODE:-expected} in
            expected)
                echo 'Built ./target/horizon-mod/locator_heads_horizon.hmod'
                echo 'Nightly compatibility: exact-build-only ([[native.mixin]]). Pinned to Nightly build b7fad5b4222906033b3a3621924169e9256b1eee. Rebuild for each Nightly.'
                echo 'error: locator_heads_horizon: uses game-modifying native features ([[native.mixin]]) which are not yet supported by direct `cargo horizon-mod build`' >&2
                exit 1
                ;;
            success) echo 'Built ./target/horizon-mod/locator_heads_horizon.hmod'; exit 0 ;;
            unexpected) echo 'error: unrelated cargo failure' >&2; exit 7 ;;
            missing) echo 'error: locator_heads_horizon: uses game-modifying native features ([[native.mixin]]) which are not yet supported by direct `cargo horizon-mod build`' >&2; exit 1 ;;
            *) exit 91 ;;
        esac
        ;;
    check) exit "${MOCK_CHECK_STATUS:-0}" ;;
    fits) exit "${MOCK_FITS_STATUS:-0}" ;;
    *) exit 92 ;;
esac
MOCK
chmod +x "$tmp/fake-bin/cargo"

fixture() {
    local name=$1 dir="$tmp/$1"
    mkdir -p "$dir/packaging"
    cp "$root/packaging/build-alpha.sh" "$dir/packaging/"
    cp "$root/horizon-mod.toml" "$root/Cargo.toml" "$root/README.md" "$root/LICENSE" "$root/COPYING" "$dir/"
    cp -a "$root/src" "$dir/src"
    printf '%s\n' "$dir"
}

run_expect_success() {
    local name=$1 mode=$2 check_status=${3:-0} fits_status=${4:-0}
    local dir log out
    dir=$(fixture "$name")
    log="$tmp/$name.log"
    out="$dir/target/horizon-mod/locator_heads_horizon-0.2.0-alpha.5.hmod"
    if PATH="$tmp/fake-bin:$PATH" MOCK_BUILD_MODE="$mode" MOCK_CHECK_STATUS="$check_status" MOCK_FITS_STATUS="$fits_status" \
        "$dir/packaging/build-alpha.sh" >"$log" 2>&1; then
        [[ -f "$out" ]] || { echo "$name: success without output archive" >&2; return 1; }
    else
        echo "$name: expected successful packaging, got failure" >&2
        cat "$log" >&2
        return 1
    fi
}

run_expect_failure() {
    local name=$1 mode=$2 check_status=${3:-0} fits_status=${4:-0} bad_manifest=${5:-0}
    local dir log out
    dir=$(fixture "$name")
    log="$tmp/$name.log"
    out="$dir/target/horizon-mod/locator_heads_horizon-0.2.0-alpha.5.hmod"
    if PATH="$tmp/fake-bin:$PATH" MOCK_BUILD_MODE="$mode" MOCK_CHECK_STATUS="$check_status" MOCK_FITS_STATUS="$fits_status" MOCK_BAD_MANIFEST="$bad_manifest" \
        "$dir/packaging/build-alpha.sh" >"$log" 2>&1; then
        echo "$name: unexpected success" >&2
        return 1
    fi
    [[ ! -e "$out" ]] || { echo "$name: published despite failure" >&2; return 1; }
}

run_expect_success expected-refusal expected
run_expect_success clean-build success
run_expect_failure unrelated-error unexpected
run_expect_failure missing-output missing
run_expect_failure package-check-failure expected 8
run_expect_failure fits-failure expected 0 9
run_expect_failure wrong-packaged-version success 0 0 1

grep -Fq 'cargo horizon-mod build exit status: 1' "$tmp/expected-refusal.log"
grep -Fq 'which are not yet supported by direct `cargo horizon-mod build`' "$tmp/expected-refusal.log"
echo 'Packaging script tests passed (2 success paths, 5 rejection paths).'
