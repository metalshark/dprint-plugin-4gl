#!/bin/bash
# Tests scripts/pre-push in a throwaway repository. Run from anywhere: scripts/pre-push.test.sh
# The sample texts are built from pieces so that this file passes the scanner it tests.
set -u
here=$(cd "$(dirname "$0")" && pwd)
scanner="$here/pre-push"
work=$(mktemp -d "${TMPDIR:-/tmp}/pre-push-test.XXXXXX")
trap 'rm -rf "$work"' EXIT
cd "$work" || exit 2
git init -q -b main .
git config user.name test
git config user.email test@example.com
git config commit.gpgsign false
export CHECK_AUTHORS=0 SITE_TERMS="$work/none.txt"
unset SITE_TERMS_TEXT

failures=0
# check <name> <want pass|fail> <needle> <command...>: runs the scanner command and, for a fail case, requires the
# non-zero exit to come with the message of the rule that fired (a scanner that crashes does not pass a fail case).
check() {
  name=$1 want=$2 needle=$3
  shift 3
  if out=$("$@" 2>&1); then got=pass; else got=fail; fi
  if [ "$got" != "$want" ]; then
    echo "FAIL $name: wanted $want, got $got"
    printf '%s\n' "$out" | head -5
    failures=$((failures + 1))
  elif [ "$want" = fail ] && ! printf '%s' "$out" | grep -qF -- "$needle"; then
    echo "FAIL $name: the output does not say '$needle'"
    printf '%s\n' "$out" | head -5
    failures=$((failures + 1))
  else
    echo "ok   $name"
  fi
}

# start_case <name>: an empty orphan branch, so the next commit is a root commit and the range HEAD is that commit alone.
start_case() {
  git checkout -q --orphan "case-$1" 2>/dev/null
  git rm -rq --cached . 2>/dev/null
  rm -f -- *.txt *.src
}

# expect <pass|fail> <name> <rule message the scanner must print> <file content> [env assignment]: commits the content
# alone and scans that commit.
expect() {
  want=$1 name=$2 needle=$3 content=$4 envs=${5:-}
  start_case "$name"
  printf '%s\n' "$content" > sample.txt
  git add sample.txt
  git commit -q -m "test: $name"
  # shellcheck disable=SC2086
  check "$name" "$want" "$needle" env $envs bash "$scanner" --range HEAD
}

expect pass clean_code '' 'let zone = 1; // ordinary text'
expect pass allowed_words '' 'ZONE = func SCRIPT.GET_VALUE - 1 and XOR and XML'
expect pass lower_case_diagnostic '' 'call.src:1:5 parse error'
expect fail citation 'script citation' "see ABC"".src:123 for the rule"
expect fail custom_prefix 'custom-prefix identifier' "set Y""SOH to 1 in a comment"
expect fail custom_prefix_digits 'custom-prefix identifier' "field Z""AB1 of the table"
expect fail extra_term 'listed term' "this mentions acme" "SITE_TERMS_TEXT=acme"
expect fail local_path 'absolute local path' "see /Users/""someone/file"
expect fail secret 'secret-like text' "pass""word = hunter22222"
expect fail email_address 'e-mail address' "write to someone@acme-corp"".co"
expect fail tenant_host 'private address or tenant host' "open http://10.1.2"".3/x"

# A bad word in the commit message only: the file is clean.
start_case message_only
printf 'let zone = 1;\n' > sample.txt
git add sample.txt
git commit -q -m "test: see ABC"".src:7"
check message_only fail ' message: script citation' bash "$scanner" --range HEAD

# The author and committer check: on, the test identity is refused; off, it passes.
start_case author
printf 'let zone = 1;\n' > sample.txt
git add sample.txt
git commit -q -m "test: author"
check author_refused fail 'must be' env CHECK_AUTHORS=1 bash "$scanner" --range HEAD
check author_check_off pass '' env CHECK_AUTHORS=0 bash "$scanner" --range HEAD
check author_noreply_accepted pass '' env CHECK_AUTHORS=1 NOREPLY_EMAIL=test@example.com bash "$scanner" --range HEAD

# A file marked -text is a fixture; its text is still read.
git checkout -q --orphan fixture 2>/dev/null
git rm -rq --cached . 2>/dev/null
rm -f -- *.txt
printf '* -diff\n' > .gitattributes
printf 'x\n' > a.src && git add a.src .gitattributes && git commit -q -m "test: base"
printf 'cite ABC"".src:9\n' | sed 's/""//' > b.src && git add b.src && git commit -q -m "test: fixture"
check fixture_without_diff fail 'script citation' bash "$scanner" --range HEAD~1..HEAD

# The tree scan reads every tracked file.
check tree fail 'script citation' bash "$scanner" --tree --range HEAD..HEAD

[ "$failures" = 0 ]
