#!/usr/bin/env bash
# Runs a built plugin.wasm through the dprint CLI on the formatter spec fixtures.
#
#   scripts/check-dprint-plugin.sh path/to/plugin.wasm
#
# The dprint release binary is downloaded from GitHub, its SHA-256 checked against the pinned value
# below, and unpacked into a temporary folder; nothing is installed. The checks:
#   1. `dprint fmt` over the fixture inputs gives exactly the fixture expectations (snapshot outputs);
#   2. `dprint check` passes on the expectations, so the output is stable (one idempotence assertion).
# The cache is off (`"incremental": false`), so no cached result can hide a failure.
# Run it from the repository root with `cargo` on the PATH.
set -euo pipefail

# The dprint CLI version is written here, once: CI runs this script and nothing else names it. A bump needs a new
# checksum entry below for each platform (the digest of the release zip), and until then this script stops with exit 2.
# Windows is not covered: the script is bash and CI runs it on Linux.
version=0.66.1

case "${version}-$(uname -s)-$(uname -m)" in
  0.66.1-Linux-x86_64)
    target=x86_64-unknown-linux-gnu
    sha256=6cdca80d5a49a2782c08200a74bdb95579140365fef24dd7c48242d31c3d2991
    ;;
  0.66.1-Darwin-arm64)
    target=aarch64-apple-darwin
    sha256=7e63bdaab0aca2e806351301a838e7207b45f7466588aa0568ddd3609c6f4564
    ;;
  0.66.1-Darwin-x86_64)
    target=x86_64-apple-darwin
    sha256=94084918b1b311458cc2b414409bead9969a90aff83926ca664cf88b81bd30db
    ;;
  *)
    echo "no pinned dprint ${version} binary for $(uname -s) $(uname -m)" >&2
    exit 2
    ;;
esac

usage="usage: check-dprint-plugin.sh path/to/plugin.wasm"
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
# Before the 12 MB download: a missing module is an error at once.
if [ ! -f "$1" ]; then
  echo "no such file: $1" >&2
  exit 2
fi
wasm=$1
wasm=$(cd "$(dirname "$wasm")" && pwd)/$(basename "$wasm")
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

curl --fail --silent --show-error --location --output "$work/dprint.zip" \
  "https://github.com/dprint/dprint/releases/download/${version}/dprint-${target}.zip"
if command -v sha256sum >/dev/null; then
  echo "${sha256}  ${work}/dprint.zip" | sha256sum --check --strict -
else
  echo "${sha256}  ${work}/dprint.zip" | shasum -a 256 --check -
fi
unzip -q "$work/dprint.zip" -d "$work/bin"
dprint="$work/bin/dprint"
export DPRINT_CACHE_DIR="$work/cache"
export NO_COLOR=1

"$dprint" --version
cargo xtask write-dprint-fixtures --out "$work/fixtures"
printf '{"incremental":false,"includes":["**/*.src"],"plugins":["%s"]}\n' "$wasm" > "$work/dprint.json"

# 1. The formatted inputs equal the expected snapshots (catches a changed formatter output).
(cd "$work/fixtures/input" && "$dprint" fmt --config "$work/dprint.json")
diff -r "$work/fixtures/input" "$work/fixtures/expected"
echo "dprint fmt output equals the expected snapshots"

# 2. `dprint check` on the expectations confirms they are already formatted: formatting the formatter output
#    changes nothing.
(cd "$work/fixtures/expected" && "$dprint" check --config "$work/dprint.json")
echo "dprint check passes"

# The configuration surface, through the wasm module. Every case writes its own dprint.json with the given
# plugin section (and top-level keys), so the wasm module resolves the configuration itself.
specs=crates/dprint-plugin-4gl/tests/specs
schema=schema.json
case_dir=""
failures=0

fail() {
  echo "FAIL: $*" >&2
  failures=$((failures + 1))
}

# new_case NAME TOP_LEVEL_JSON L4G_SECTION_JSON: an empty case folder with its config file.
new_case() {
  case_dir="$work/cases/$1"
  rm -rf "$case_dir"
  mkdir -p "$case_dir"
  printf '{"incremental":false,"includes":["**/*.src"],"plugins":["%s"]%s,"l4g":{%s}}\n' "$wasm" "$2" "$3" > "$case_dir/dprint.json"
}

# 3. Every plugin spec (tests/specs) through the wasm module: the plugin section is the spec's header, the output
#    must equal the expectation, and formatting that output again must change nothing.
spec_cases="$work/spec-cases"
for spec in "$specs"/*.txt; do
  awk -v out="$spec_cases/$(basename "$spec" .txt)" '
    function emit() {
      if (count == 0) { return }
      dir = out "-" count
      system("mkdir -p \"" dir "\"")
      printf "%s", input > (dir "/input.src"); close(dir "/input.src")
      printf "%s", want > (dir "/expected.src"); close(dir "/expected.src")
      printf "%s", config > (dir "/config.json"); close(dir "/config.json")
    }
    BEGIN { RS = "\001" }
    {
      text = $0
      gsub(/\r\n/, "\n", text)
      lines = split(text, line, "\n")
      first = 1
      if (line[1] ~ /^~~/) {
        header = line[1]
        sub(/^~~ */, "", header)
        sub(/ *~~$/, "", header)
        items = split(header, item, /, */)
        for (i = 1; i <= items; i++) {
          key = item[i]; sub(/:.*/, "", key)
          value = item[i]; sub(/^[^:]*: */, "", value)
          json = (value ~ /^(true|false|-?[0-9]+)$/) ? value : "\"" value "\""
          config = config (config == "" ? "" : ",") "\"" key "\":" json
        }
        first = 2
      }
      for (i = first; i <= lines; i++) {
        if (line[i] ~ /^== .* ==$/) { emit(); count++; section = "input"; input = ""; want = ""; seen_input = 0; seen_want = 0; continue }
        if (line[i] == "[expect]") { section = "want"; continue }
        if (section == "input") { input = input (seen_input++ ? "\n" : "") line[i] }
        else if (section == "want") { want = want (seen_want++ ? "\n" : "") line[i] }
      }
      emit()
    }' "$spec"
done
spec_count=0
for dir in "$spec_cases"/*/; do
  name=$(basename "$dir")
  new_case "spec-$name" "" "$(cat "$dir/config.json")"
  cp "$dir/input.src" "$case_dir/file.src"
  (cd "$case_dir" && "$dprint" fmt --config dprint.json >/dev/null)
  if ! cmp -s "$case_dir/file.src" "$dir/expected.src"; then
    fail "spec $name: the output differs from the expectation"
    diff "$case_dir/file.src" "$dir/expected.src" >&2 || true
  fi
  (cd "$case_dir" && "$dprint" check --config dprint.json >/dev/null) || fail "spec $name: formatting the output again changed it"
  spec_count=$((spec_count + 1))
done
echo "$spec_count plugin spec cases pass through the wasm module"

# Every key of schema.json is set by a spec header or by one of the cases below.
# `linter` holds Biome's lint settings, which dprint ignores: it has its own cases in step 5.
schema_keys=$(grep -E '^    "[A-Za-z]+": \{' "$schema" | sed -E 's/^    "([A-Za-z]+)".*/\1/' | grep -vxE 'locked|associations|linter')
for key in $schema_keys; do
  if ! grep -qE "^~~.*[ ~]$key:" "$specs"/*.txt && [ "$key" != newLineKind ]; then
    fail "no spec sets the schema key $key"
  fi
done

# 4. The line ending, the global keys, and a plugin key over a global one.
printf 'a=1\r\nb=2\r\n' > "$work/crlf.src"
for kind in lf crlf auto; do
  new_case "newline-$kind" "" "\"newLineKind\":\"$kind\""
  cp "$work/crlf.src" "$case_dir/file.src"
  (cd "$case_dir" && "$dprint" fmt --config dprint.json >/dev/null)
  case $kind in
    lf) want=$(printf 'a = 1\nb = 2\n') ;;
    *) want=$(printf 'a = 1\r\nb = 2\r\n') ;;
  esac
  [ "$(cat "$case_dir/file.src")" = "$want" ] || fail "newLineKind $kind"
done
# `auto` follows the last line ending of the file, as dprint's own plugins do.
new_case newline-auto-mixed "" '"newLineKind":"auto"'
printf 'a=1\nb=2\r\n' > "$case_dir/file.src"
(cd "$case_dir" && "$dprint" fmt --config dprint.json >/dev/null)
[ "$(cat "$case_dir/file.src")" = "$(printf 'a = 1\r\nb = 2\r\n')" ] || fail "newLineKind auto takes the last line ending"
long='Call FUNC_NAME(first_argument, second_argument, third_argument, fourth_argument) From SOME_LIB'
new_case global-line-width ',"lineWidth":40,"indentWidth":4,"useTabs":false,"newLineKind":"lf"' ''
printf '%s\n' "$long" > "$case_dir/file.src"
(cd "$case_dir" && "$dprint" fmt --config dprint.json >/dev/null)
[ "$(sed -n '2p' "$case_dir/file.src")" = '&   second_argument, third_argument,' ] || fail "the global lineWidth did not apply"
new_case plugin-over-global ',"lineWidth":40' '"lineWidth":120'
printf '%s\n' "$long" > "$case_dir/file.src"
(cd "$case_dir" && "$dprint" check --config dprint.json >/dev/null) || fail "the plugin lineWidth did not win over the global one"
echo "line ending and global key cases pass"

# expect_error DESCRIPTION EXPECTED_TEXT: `dprint check` in the current case folder fails and says EXPECTED_TEXT.
expect_error() {
  if output=$(cd "$case_dir" && "$dprint" check --config dprint.json 2>&1); then
    fail "$1: dprint accepted it"
  elif ! grep -qF -- "$2" <<< "$output"; then
    fail "$1: the message does not say '$2': $output"
  fi
}

# 5. Configuration errors: a wrong type for every schema key, a value outside every list and range, the
#    ignore words, and an unknown key. Each names the key.
for key in $schema_keys; do
  new_case "type-$key" "" "\"$key\":[1]"
  printf 'a = 1\n' > "$case_dir/file.src"
  expect_error "$key given a list" "($key)"
done
enum_keys=$(awk '/^    "[A-Za-z]+": \{/ { key = $1; gsub(/[":]/, "", key) } /"oneOf"/ { print key }' "$schema")
for key in $enum_keys; do
  new_case "choice-$key" "" "\"$key\":\"not-a-choice\""
  printf 'a = 1\n' > "$case_dir/file.src"
  expect_error "$key given a value outside its choices" "($key)"
done
n=0
for entry in 'lineWidth:0' 'lineWidth:321' 'indentWidth:25' 'maxBlankLines:-1' 'maxBlankLines:101' 'newLineKind:"cr"'; do
  key=${entry%%:*}
  new_case "range-$key-$((++n))" "" "\"$key\":${entry#*:}"
  printf 'a = 1\n' > "$case_dir/file.src"
  expect_error "$entry" "($key)"
done
for word in '""' '"two words"' '"dprint:ignore"'; do
  new_case "word-$((++n))" "" "\"ignoreEndCommentText\":$word"
  printf 'a = 1\n' > "$case_dir/file.src"
  expect_error "ignoreEndCommentText $word" "(ignoreEndCommentText)"
done
# A word the user set that equals another key's default, and two words the user set equal.
new_case word-equals-default "" '"ignoreNodeCommentText":"dprint-ignore-end"'
printf 'a = 1\n' > "$case_dir/file.src"
expect_error "a node word equal to the default end word" "(ignoreNodeCommentText)"
new_case words-equal "" '"ignoreNodeCommentText":"same","ignoreStartCommentText":"same"'
printf 'a = 1\n' > "$case_dir/file.src"
expect_error "two equal words" "(ignoreStartCommentText)"
new_case unknown-key "" '"keywordcase":"upper"'
printf 'a = 1\n' > "$case_dir/file.src"
expect_error "an unknown key" "(keywordcase)"
# The lint settings: dprint formats as before whatever the rules say (a wrong rule is Biome's to report), and only a
# `linter` that is not an object is an error.
new_case linter-object "" '"linter":{"rules":{"recommended":false,"style":"off","security":{"noSqlExec":"warn","noSuchRule":"on"}}}'
printf 'a=1\n' > "$case_dir/file.src"
(cd "$case_dir" && "$dprint" fmt --config dprint.json >/dev/null) || fail "a linter object stopped dprint"
[ "$(cat "$case_dir/file.src")" = "a = 1" ] || fail "a linter object changed the formatting"
new_case linter-type "" '"linter":[1]'
printf 'a = 1\n' > "$case_dir/file.src"
expect_error "linter given a list" "(linter)"
echo "configuration error cases pass"

# 6. File errors: parse errors (with the dropped count), bytes that are not UTF-8, and a file over the size limit.
new_case file-errors "" ''
printf 'If 1\nA = 1\n' > "$case_dir/file.src"
expect_error "a file with a parse error" "parse error"
awk 'BEGIN { for (i = 0; i < 40; i++) print ")" }' > "$case_dir/file.src"
expect_error "a file with many parse errors" "more not shown"
printf 'A = '"'"'caf\351'"'"'\n' > "$case_dir/file.src"
expect_error "a file that is not UTF-8" "not valid UTF-8 (first invalid byte at 1:9)"
head -c 4194305 /dev/zero | tr '\0' 'a' > "$case_dir/file.src"
expect_error "a file over the size limit" "(4 MiB)"
echo "file error cases pass"

if [ "$failures" -ne 0 ]; then
  echo "$failures configuration check(s) failed" >&2
  exit 1
fi
