#!/usr/bin/env bash
# Checks the shape of a built plugin.wasm: what it may ask of the host, what it must offer, and how large it is.
#
#   scripts/check-wasm-guest.sh path/to/plugin.wasm
#
# The checks:
#   1. `wasm-tools validate`: the module is well formed for the features it uses;
#   2. the only import is `dprint.host_has_cancelled` (no WASI, no `env`): the host's authority over the module is
#      its import list, so a new import is a reviewed change to this script;
#   3. every export dprint's plugin schema 4 calls is present, and every export of the Biome lint extension the
#      plugin offers (version 1, with the `fix_all`, `debug_tree` and `config_issues` capabilities);
#   4. the module has one memory and no start function;
#   5. the module is at most MAX_BYTES (about 2.9 MiB today, two thirds of it the lint rules and their regex
#      engine; raise the budget on purpose, not by drift).
# wasm-tools is downloaded from its GitHub release at the pinned version, its SHA-256 checked, and unpacked into a
# temporary folder; nothing is installed. A version bump changes the version and every checksum together; until then
# the script stops with exit 2 on a platform without an entry. Run it from the repository root.
set -euo pipefail

version=1.264.0
max_bytes=$((3584 * 1024))

case "$(uname -s)-$(uname -m)" in
  Linux-x86_64)
    platform=x86_64-linux
    sha256=cd8f0476b2cf39b5ea938b1617cfd26b288323049ba623db111b49da718fd4a1
    ;;
  Darwin-arm64)
    platform=aarch64-macos
    sha256=d62e818727b3ee2d7c90835ab8cf6f0c5aea3eb14e02ea883dc8332b8ee6a3f1
    ;;
  Darwin-x86_64)
    platform=x86_64-macos
    sha256=e020bcf6662325d98a3d95ada4650e8195aad2e466458b08d967b75ca02e8192
    ;;
  *)
    echo "no pinned wasm-tools for $(uname -s) $(uname -m)" >&2
    exit 2
    ;;
esac

usage="usage: check-wasm-guest.sh path/to/plugin.wasm"
case "${1:-}" in
  -h | --help)
    echo "$usage"
    exit 0
    ;;
  '')
    echo "$usage" >&2
    exit 2
    ;;
esac
if [ ! -f "$1" ]; then
  echo "no such file: $1" >&2
  exit 2
fi
wasm=$1

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

curl --fail --silent --show-error --location --output "$work/wasm-tools.tar.gz" \
  "https://github.com/bytecodealliance/wasm-tools/releases/download/v${version}/wasm-tools-${version}-${platform}.tar.gz"
if command -v sha256sum >/dev/null; then
  echo "$sha256  $work/wasm-tools.tar.gz" | sha256sum --check --strict -
else
  echo "$sha256  $work/wasm-tools.tar.gz" | shasum -a 256 --check -
fi
tar -xzf "$work/wasm-tools.tar.gz" -C "$work" --strip-components=1 "wasm-tools-${version}-${platform}/wasm-tools"
wasm_tools=$work/wasm-tools

failures=0
fail() {
  echo "FAIL: $*" >&2
  failures=$((failures + 1))
}

# 1. Well formed.
"$wasm_tools" validate "$wasm" || fail "wasm-tools validate rejects the module"

# The module without function bodies: one line per import, export, memory and start.
"$wasm_tools" print --skeleton "$wasm" > "$work/skeleton.wat"

# 2. Imports.
imports=$(sed -nE 's/^ *\(import "([^"]*)" "([^"]*)".*/\1.\2/p' "$work/skeleton.wat")
[ "$imports" = "dprint.host_has_cancelled" ] || fail "the imports are not exactly dprint.host_has_cancelled: $(echo "$imports" | tr '\n' ' ')"

# 3. Exports dprint's schema 4 calls.
exports=$(sed -nE 's/^ *\(export "([^"]*)".*/\1/p' "$work/skeleton.wat")
for name in memory dprint_plugin_version_4 get_shared_bytes_ptr clear_shared_bytes get_plugin_info get_license_text \
  register_config release_config get_config_diagnostics get_resolved_config get_config_file_matching \
  check_config_updates set_file_path set_override_config format format_range get_formatted_text get_error_text; do
  grep -qxF "$name" <<< "$exports" || fail "the export $name is missing"
done
# The Biome lint extension: the version marker, the required exports and the capabilities the plugin lists.
for name in biome_plugin_version_1 get_lint_info set_lint_request lint get_lint_diagnostics get_debug_text \
  fix_all get_fixed_text debug_tree get_config_issues; do
  grep -qxF "$name" <<< "$exports" || fail "the lint extension export $name is missing"
done

# 4. One memory, no start function.
memories=$(grep -cE '^ *\(memory ' "$work/skeleton.wat" || true)
[ "$memories" -eq 1 ] || fail "the module has $memories memories, expected 1"
if grep -qE '^ *\(start ' "$work/skeleton.wat"; then
  fail "the module has a start function"
fi

# 5. Size budget.
bytes=$(wc -c < "$wasm" | tr -d ' ')
[ "$bytes" -le "$max_bytes" ] || fail "the module is $bytes bytes, over the budget of $max_bytes"

if [ "$failures" -ne 0 ]; then
  echo "$failures wasm guest check(s) failed" >&2
  exit 1
fi
echo "wasm guest checks pass ($bytes bytes, imports: $imports, $(sed -nE 's/^ *\(memory \(;0;\) (.*)\)$/memory pages: \1/p' "$work/skeleton.wat"))"
