#!/usr/bin/env bash
# Tests scripts/release.sh on throwaway manifests, a throwaway git history and a stand-in `gh`. Run from anywhere:
# scripts/release.test.sh
set -u
here=$(cd "$(dirname "$0")" && pwd)
release="$here/release.sh"
work=$(mktemp -d "${TMPDIR:-/tmp}/release-test.XXXXXX")
trap 'rm -rf "$work"' EXIT
mkdir "$work/bin"
export PATH="$work/bin:$PATH" GITHUB_REPOSITORY=owner/plugin CARGO_TOML="$work/Cargo.toml" REPO_DIR="$work/repo"

# The stand-in gh answers from $GH_ANSWER: found, missing, or broken.
cat > "$work/bin/gh" <<'EOF'
#!/bin/sh
case "$1 $2" in
  "run list")
    case "$*" in
      *"--workflow ci.yml --branch main --commit $GITHUB_SHA "*) ;;
      *) exit 1 ;;
    esac
    if [ -f "$CARGO_TOML.wait" ]; then
      rm "$CARGO_TOML.wait"
      echo '[{"status":"in_progress"}]'
    else
      echo "$CI_RUNS"
    fi
    exit ;;
  "api repos/$GITHUB_REPOSITORY/git/ref/heads/main") echo "$MAIN_SHA"; exit ;;
esac
case "$GH_ANSWER" in
  found) echo '{"ref":"refs/tags/1.2.3"}' ;;
  missing) echo 'gh: Not Found (HTTP 404)' >&2; exit 1 ;;
  *) echo 'gh: HTTP 502 Bad Gateway' >&2; exit 1 ;;
esac
EOF
chmod +x "$work/bin/gh"

failures=0
# check <name> <want pass|fail> <needle in the output> <command...>
check() {
  name=$1 want=$2 needle=$3
  shift 3
  if out=$("$@" 2>&1); then got=pass; else got=fail; fi
  if [ "$got" != "$want" ]; then
    echo "FAIL $name: wanted $want, got $got"
    printf '%s\n' "$out" | head -5
    failures=$((failures + 1))
  elif [ -n "$needle" ] && ! grep -qF -- "$needle" <<< "$out"; then
    echo "FAIL $name: the output does not say '$needle'"
    printf '%s\n' "$out" | head -5
    failures=$((failures + 1))
  else
    echo "ok   $name"
  fi
}

manifest() {
  printf '[package]\nversion = "9.9.9"\n\n[workspace.package]\nedition = "2024"\nversion = "%s"\n\n[dependencies]\nversion = "7.7.7"\n' "$1" > "$work/Cargo.toml"
}

manifest 1.2.3
check version_read pass '1.2.3' bash "$release" version
[ "$(bash "$release" version)" = 1.2.3 ] || { echo "FAIL version_only: more than the version was printed"; failures=$((failures + 1)); }
manifest 1.2.3-rc.1
check version_dash fail 'not x.y.z' bash "$release" version
manifest v1.2.3
check version_v fail 'not x.y.z' bash "$release" version
printf '[workspace.package]\nedition = "2024"\n' > "$work/Cargo.toml"
check version_missing fail 'No version in [workspace.package]' bash "$release" version

# A history: a first release, then a tag 1.2.2 and commits of every kind after it.
git init --quiet "$work/repo"
commit() { git -C "$work/repo" -c user.name=t -c user.email=t@example.invalid commit --quiet --allow-empty -m "$1"; }
commit 'feat: first release'
check changes_first pass 'First release.' bash "$release" changes 1.2.3
git -C "$work/repo" tag 1.2.2
commit 'feat(formatter): wrap long calls'
commit 'fix: keep blank lines'
commit 'chore: bump tools'
commit 'docs: explain options'
commit 'refactor!: rename the entry point'
check changes_feat pass '- feat(formatter): wrap long calls' bash "$release" changes 1.2.3
check changes_fix pass '- fix: keep blank lines' bash "$release" changes 1.2.3
check changes_breaking pass '- refactor!: rename the entry point' bash "$release" changes 1.2.3
check changes_compare pass 'compare/1.2.2...1.2.3' bash "$release" changes 1.2.3
if bash "$release" changes 1.2.3 | grep -qE 'chore|docs'; then echo "FAIL changes_only: an internal commit leaked in"; failures=$((failures + 1)); else echo "ok   changes_only"; fi
# The version's own tag (a re-run after tagging) is not the previous release.
git -C "$work/repo" tag 1.2.3
check changes_own_tag pass 'compare/1.2.2...1.2.3' bash "$release" changes 1.2.3
git -C "$work/repo" tag -d 1.2.3 >/dev/null
check changes_bad_version fail 'not x.y.z' bash "$release" changes 1.2
mkdir "$work/empty"
check changes_no_repo fail 'not a git repository' env REPO_DIR="$work/empty" bash "$release" changes 1.2.3

sum=$(printf 'x' | shasum -a 256 | cut -d ' ' -f 1)
check notes_text pass "dprint config add https://plugins.dprint.dev/owner/plugin-1.2.3.wasm" bash "$release" notes 1.2.3 "$sum"
check notes_pin pass "releases/download/1.2.3/plugin.wasm@${sum}" bash "$release" notes 1.2.3 "$sum"
check notes_changes pass '- fix: keep blank lines' bash "$release" notes 1.2.3 "$sum"
check notes_bad_sum fail 'not a SHA-256 digest' bash "$release" notes 1.2.3 abc
# The notes begin with the changes heading, and print nothing when the changes fail.
[ "$(bash "$release" notes 1.2.3 "$sum" | head -1)" = '## Changes' ] || { echo "FAIL notes_first_line"; failures=$((failures + 1)); }
if [ -n "$(env REPO_DIR="$work/empty" bash "$release" notes 1.2.3 "$sum" 2>/dev/null)" ]; then echo "FAIL notes_nothing_on_failure"; failures=$((failures + 1)); else echo "ok   notes_nothing_on_failure"; fi

check released_yes pass 'yes' env GH_ANSWER=found bash "$release" released 1.2.3
check released_no pass 'no' env GH_ANSWER=missing bash "$release" released 1.2.3
check released_error fail 'Could not tell' env GH_ANSWER=broken bash "$release" released 1.2.3
check released_bad_version fail 'not x.y.z' env GH_ANSWER=found bash "$release" released 1.2.3-rc

# Simulate polling without waiting. A skipped run must never set a build output.
printf '#!/bin/sh\nexit 0\n' > "$work/bin/sleep"
chmod +x "$work/bin/sleep"
export GITHUB_SHA=1111111111111111111111111111111111111111
export MAIN_SHA=$GITHUB_SHA GH_ANSWER=missing
export CI_RUNS='[{"status":"completed","conclusion":"success"}]'
manifest 0.0.0
check development pass 'Skipping development' env GH_ANSWER=broken bash "$release" candidate
manifest 1.2.3
check existing pass 'Skipping existing' env GH_ANSWER=found bash "$release" candidate
check tag_error fail 'Could not tell' env GH_ANSWER=broken bash "$release" candidate
check green pass 'version=1.2.3' bash "$release" candidate
touch "$CARGO_TOML.wait"
check pending_then_green pass 'version=1.2.3' bash "$release" candidate
check missing_ci fail 'No CI run found' env CI_RUNS='[]' bash "$release" candidate
check invalid_head fail 'Could not identify' env MAIN_SHA='' bash "$release" candidate
check invalid_response fail '' env CI_RUNS='invalid' bash "$release" candidate
check failed_ci fail 'CI did not pass' env CI_RUNS='[{"status":"completed","conclusion":"failure"}]' bash "$release" candidate
export CI_RUNS='[{"status":"completed","conclusion":"cancelled"}]'
check older_success fail 'CI did not pass' env CI_RUNS='[{"status":"completed","conclusion":"failure"},{"status":"completed","conclusion":"success"}]' bash "$release" candidate
check cancelled_ci fail 'CI did not pass' bash "$release" candidate
export MAIN_SHA=2222222222222222222222222222222222222222
check superseded pass 'Skipping superseded' bash "$release" candidate
if [ -n "$(bash "$release" candidate 2>/dev/null)" ]; then
  echo "FAIL superseded commit enabled the build"
  failures=$((failures + 1))
fi

check usage fail 'usage:' bash "$release" nonsense
check usage_arguments fail 'usage:' bash "$release" notes 1.2.3

[ "$failures" = 0 ]
