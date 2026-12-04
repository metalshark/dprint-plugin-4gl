#!/usr/bin/env bash
# Lints the workflows and composite actions with actionlint and every shell script under scripts/ with shellcheck.
#
#   scripts/lint.sh
#
# Both tools are downloaded from their GitHub releases at the pinned versions, the SHA-256 of each archive is
# checked against the value below, and they are unpacked into a temporary folder; nothing is installed. actionlint
# finds shellcheck on the PATH and also checks the `run:` blocks with it. Run it from the repository root.
# A version bump is manual: change the version and every checksum together (the digest of the release archive);
# until then the script stops with exit 2 on a platform without an entry.
set -euo pipefail

actionlint_version=1.7.12
shellcheck_version=0.12.0

case "$(uname -s)-$(uname -m)" in
  Linux-x86_64)
    actionlint_os=linux_amd64
    actionlint_sha256=8aca8db96f1b94770f1b0d72b6dddcb1ebb8123cb3712530b08cc387b349a3d8
    shellcheck_os=linux.x86_64
    shellcheck_sha256=28827970d4166f58329182a0593f506ea54b40e34f18414ff43392baff9dc754
    ;;
  Darwin-arm64)
    actionlint_os=darwin_arm64
    actionlint_sha256=aba9ced2dee8d27fecca3dc7feb1a7f9a52caefa1eb46f3271ea66b6e0e6953f
    shellcheck_os=darwin.aarch64
    shellcheck_sha256=4ea9ce683eb2a3350fb87940161b0c2c15e5d98dff3f410860401c9c9664c11a
    ;;
  Darwin-x86_64)
    actionlint_os=darwin_amd64
    actionlint_sha256=5b44c3bc2255115c9b69e30efc0fecdf498fdb63c5d58e17084fd5f16324c644
    shellcheck_os=darwin.x86_64
    shellcheck_sha256=31b90f7479ff233e612e5a30b8120bd16194bc7453e9dfdbec40328ad791850a
    ;;
  *)
    echo "no pinned actionlint and shellcheck for $(uname -s) $(uname -m)" >&2
    exit 2
    ;;
esac

case "${1:-}" in
  '') ;;
  -h | --help)
    sed -n '2,10p' "$0" | sed 's/^# \{0,1\}//'
    exit 0
    ;;
  *)
    echo "usage: scripts/lint.sh" >&2
    exit 2
    ;;
esac

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

# fetch URL SHA256 FILE: downloads and checks the digest.
fetch() {
  curl --fail --silent --show-error --location --output "$3" "$1"
  if command -v sha256sum >/dev/null; then
    echo "$2  $3" | sha256sum --check --strict -
  else
    echo "$2  $3" | shasum -a 256 --check -
  fi
}

fetch "https://github.com/rhysd/actionlint/releases/download/v${actionlint_version}/actionlint_${actionlint_version}_${actionlint_os}.tar.gz" \
  "$actionlint_sha256" "$work/actionlint.tar.gz"
fetch "https://github.com/koalaman/shellcheck/releases/download/v${shellcheck_version}/shellcheck-v${shellcheck_version}.${shellcheck_os}.tar.xz" \
  "$shellcheck_sha256" "$work/shellcheck.tar.xz"
mkdir "$work/bin"
tar -xzf "$work/actionlint.tar.gz" -C "$work/bin" actionlint
tar -xJf "$work/shellcheck.tar.xz" -C "$work/bin" --strip-components=1 "shellcheck-v${shellcheck_version}/shellcheck"
export PATH="$work/bin:$PATH"

actionlint --version | head -1
shellcheck --version | sed -n '2p'

actionlint .github/workflows/*.yml
echo "actionlint passes"

scripts=()
for file in scripts/*; do
  case "$file" in
    *.txt) ;;
    *) scripts+=("$file") ;;
  esac
done
shellcheck "${scripts[@]}"
echo "shellcheck passes on ${#scripts[@]} scripts"
