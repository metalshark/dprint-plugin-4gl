#!/usr/bin/env bash
# The release workflow's version check and release notes, kept in one tested script (scripts/release.test.sh).
#
#   scripts/release.sh candidate            emit version=x.y.z only for an unreleased main commit with green CI
#   scripts/release.sh version              print the workspace version of Cargo.toml (x.y.z, nothing else)
#   scripts/release.sh released VERSION     print "yes" when the tag VERSION exists in $GITHUB_REPOSITORY, else "no"
#   scripts/release.sh changes VERSION      print the user-facing commits since the previous release, as a list
#   scripts/release.sh notes VERSION SHA256 print the release notes: the changes, then the install instructions
#
# Git history is the changelog: `changes` lists the subjects of the `feat`, `fix`, `perf` and `revert` commits and of
# every breaking (`!`) commit between the previous `x.y.z` tag and HEAD, then links the full comparison. The first
# release says so instead. It needs the full history and the tags (`fetch-depth: 0`).
# `released` asks the GitHub API through `gh` (it needs GH_TOKEN) and fails on any answer other than found or
# "404 Not Found", so a failed request never reads as an unreleased version.
# Environment: CARGO_TOML names the manifest (default Cargo.toml), REPO_DIR the git repository (default the working
# directory); GITHUB_REPOSITORY is owner/name.
set -euo pipefail

cargo_toml=${CARGO_TOML:-Cargo.toml}
repo_dir=${REPO_DIR:-.}

die() {
  echo "::error::$*" >&2
  exit 1
}

# valid_version VERSION: x.y.z, with no leading `v` and no dash (the plugin registry refuses a tag with a dash).
valid_version() {
  [[ "$1" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]] || die "Version '$1' is not x.y.z; the plugin registry needs a tag with no 'v' and no dash"
}

version() {
  local found
  found=$(awk -F'"' '/^\[/ { in_package = ($0 == "[workspace.package]") } in_package && /^version[ ]*=/ { print $2; exit }' "$cargo_toml")
  [ -n "$found" ] || die "No version in [workspace.package] of $cargo_toml"
  valid_version "$found"
  echo "$found"
}

released() {
  local version=$1 out
  valid_version "$version"
  if out=$(gh api "repos/${GITHUB_REPOSITORY:?GITHUB_REPOSITORY is not set}/git/ref/tags/${version}" 2>&1); then
    echo yes
  elif grep -qF "Not Found" <<< "$out"; then
    echo no
  else
    die "Could not tell whether ${version} is released: $out"
  fi
}

# Only a successful candidate writes to the job output. A newer push can cancel
# this commit's CI even when the push does not trigger another release.
candidate() {
  local tag exists head state missing=0
  tag=$(version)
  if [ "$tag" = 0.0.0 ]; then
    echo "Skipping development version 0.0.0" >&2
    return
  fi
  exists=$(released "$tag")
  if [ "$exists" = yes ]; then
    echo "Skipping existing tag $tag" >&2
    return
  fi
  while true; do
    state=$(gh run list --repo "$GITHUB_REPOSITORY" --workflow ci.yml --branch main --commit "${GITHUB_SHA:?}" \
      --json status,conclusion | jq -er '
        if . == [] then "missing"
        elif any(.[]; .status != "completed") then "waiting"
        elif .[0].conclusion == "success" then "passed"
        else "failed" end')
    head=$(gh api "repos/$GITHUB_REPOSITORY/git/ref/heads/main" --jq .object.sha)
    [[ "$head" =~ ^[0-9a-f]{40}$ ]] || die "Could not identify the head of main"
    if [ "$head" != "$GITHUB_SHA" ]; then
      echo "Skipping superseded commit $GITHUB_SHA" >&2
      return
    fi
    case "$state" in
      missing)
        [ "$missing" -lt 10 ] || die "No CI run found for $GITHUB_SHA within five minutes"
        missing=$((missing + 1))
        ;;
      waiting) ;;
      passed) echo "version=$tag"; return ;;
      *) die "CI did not pass on $GITHUB_SHA" ;;
    esac
    sleep 30
  done
}

changes() {
  local version=$1 repo=${GITHUB_REPOSITORY:?GITHUB_REPOSITORY is not set} previous subjects
  valid_version "$version"
  git -C "$repo_dir" rev-parse --verify --quiet HEAD >/dev/null || die "$repo_dir is not a git repository with commits"
  # The newest release tag before HEAD, other than this version's own.
  previous=$(git -C "$repo_dir" tag --merged HEAD --sort=-version:refname --list '[0-9]*.[0-9]*.[0-9]*' |
    grep -vxF "$version" | grep -xE '[0-9]+\.[0-9]+\.[0-9]+' | head -1 || true)
  if [ -z "$previous" ]; then
    echo "First release."
    return
  fi
  subjects=$(git -C "$repo_dir" log --no-merges --format='%s' "${previous}..HEAD" |
    grep -E '^(feat|fix|perf|revert)(\([^)]*\))?!?: |^[a-z]+(\([^)]*\))?!: ' || true)
  if [ -n "$subjects" ]; then
    while IFS= read -r subject; do
      printf -- '- %s\n' "$subject"
    done <<< "$subjects"
  else
    echo "No user-facing changes."
  fi
  printf '\nFull history: https://github.com/%s/compare/%s...%s\n' "$repo" "$previous" "$version"
}

notes() {
  local version=$1 sum=$2 repo=${GITHUB_REPOSITORY:?GITHUB_REPOSITORY is not set} body
  [[ "$sum" =~ ^[0-9a-f]{64}$ ]] || die "'$sum' is not a SHA-256 digest"
  body=$(changes "$version")
  printf '## Changes\n\n%s\n' "$body"
  cat <<EOF

## Install

[Install](https://dprint.dev/install/) and [setup](https://dprint.dev/setup/) dprint.

Then in your project's directory with a dprint.json file, run:

\`\`\`shellsession
dprint config add https://plugins.dprint.dev/${repo}-${version}.wasm
\`\`\`

Add an \`"l4g"\` configuration property if desired:

\`\`\`jsonc
{
  // ...etc...
  "l4g": {
    // 4GL config goes here
  }
}
\`\`\`

To pin the exact module, use the GitHub release asset with its checksum instead:

\`\`\`json
{
  "plugins": [
    "https://github.com/${repo}/releases/download/${version}/plugin.wasm@${sum}"
  ]
}
\`\`\`

SHA-256 of \`plugin.wasm\`: \`${sum}\`. \`SHA256SUMS\` lists both assets. Provenance: \`gh attestation verify plugin.wasm --repo ${repo}\`.
EOF
}

usage="usage: release.sh candidate | version | released VERSION | changes VERSION | notes VERSION SHA256"
case "${1:-}" in
  candidate) [ $# -eq 1 ] || die "$usage"; candidate ;;
  version) [ $# -eq 1 ] || die "$usage"; version ;;
  released) [ $# -eq 2 ] || die "$usage"; released "$2" ;;
  changes) [ $# -eq 2 ] || die "$usage"; changes "$2" ;;
  notes) [ $# -eq 3 ] || die "$usage"; notes "$2" "$3" ;;
  -h | --help) echo "$usage" ;;
  *) echo "$usage" >&2; exit 2 ;;
esac
