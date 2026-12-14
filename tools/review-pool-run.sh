#!/usr/bin/env bash
# Replay review probes on a warm worker pool and print one classified outcome per probe.
#
# usage: tools/review-pool-run.sh LIST [WORKERS] [LABEL]
#   LIST     file of probe paths relative to the probe root: standalone .trn files or package dirs
#   WORKERS  parallel workers (default 4)
#   LABEL    pool name; keep one per compiler binary (default head)
# env:
#   TERRANE          compiler binary (default: this repo's target/release/terrane)
#   REVIEW_PROBES    probe root (default: this repo's target/review-probes)
#
# Each worker keeps one retained directory, <root>/pool/<LABEL>/w<k>, and copies every standalone
# probe over its probe.trn, so the .trn/ build cache stays warm across probes and rounds. Packages
# run in place: their .trn/ holds package-local state (native fixture registries) that a copy
# loses (S2028). Never point the pool at fresh directories; each pays a cold Rust build.
#
# Output (stdout, list order): "path<TAB>classification", where classification is
# "<code>[/<rustc code>] <line:col>" for diagnostics, raw rustc failures (S9003/E....) and panics,
# or "exit<status>: <first output lines joined by |>" for programs that ran.
# Save a round's output and diff the next round against it instead of building old compilers.
set -u
repo=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
LIST=${1:?usage: tools/review-pool-run.sh LIST [WORKERS] [LABEL]}
N=${2:-4}
LABEL=${3:-head}
BIN=${TERRANE:-$repo/target/release/terrane}
root=${REVIEW_PROBES:-$repo/target/review-probes}
pool=$root/pool/$LABEL
mkdir -p "$pool"
rm -f "$pool"/out-w*.txt

classify() {
  local out=$1 ec=$2 code rc loc body
  code=$(printf '%s\n' "$out" | grep -m1 -oE 'error\[[A-Z][0-9]+\]|panicked' | sed 's/error\[\(.*\)\]/\1/')
  rc=$(printf '%s\n' "$out" | grep -m1 -oE 'error\[E[0-9]+\]' | sed 's/error\[\(.*\)\]/\1/')
  if [ -n "$code" ]; then
    loc=$(printf '%s\n' "$out" | grep -m1 -oE '\.trn:[0-9]+:[0-9]+')
    printf '%s %s' "$code${rc:+/$rc}" "${loc#.trn:}"
  else
    # Drop freshness notes, warnings, source snippets and backtrace sites; keep program output.
    body=$(printf '%s\n' "$out" | grep -vE '^  (binary|help):|^warning|warning\[|^ *[|=]|^ *-->|^$|^ *[0-9]+ \||^at /' | head -4 | paste -sd'|' | cut -c1-90)
    printf 'exit%s: %s' "$ec" "$body"
  fi
}

worker() {
  local k=$1; shift
  local w=$pool/w$k p out ec
  mkdir -p "$w"
  for p in "$@"; do
    if [ -d "$root/$p" ]; then
      out=$(cd "$root/$p" && timeout 900 "$BIN" run package.toml 2>&1); ec=$?
    else
      cp "$root/$p" "$w/probe.trn"
      out=$(cd "$w" && timeout 900 "$BIN" run probe.trn 2>&1); ec=$?
    fi
    printf '%s\t%s\n' "$p" "$(classify "$out" "$ec")"
  done > "$pool/out-w$k.txt"
}

mapfile -t all < "$LIST"
for ((k = 0; k < N; k++)); do
  part=()
  for ((i = k; i < ${#all[@]}; i += N)); do part+=("${all[i]}"); done
  [ ${#part[@]} -gt 0 ] && worker "$k" "${part[@]}" &
done
wait
for p in "${all[@]}"; do grep -hP "^\Q$p\E\t" "$pool"/out-w*.txt | head -1; done
