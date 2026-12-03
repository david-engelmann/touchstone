#!/bin/sh
# Three experiments in a fresh registry, one for each suggested verdict.
#
# Run from the repo root after `cargo build`:
#
#   TOUCHSTONE=target/debug/touchstone sh examples/three-verdicts.sh
#
# TOUCHSTONE defaults to `touchstone` on PATH. The registry is written to
# a temporary directory that is removed on exit, so nothing in the
# checkout changes.
set -u
TOUCHSTONE="${TOUCHSTONE:-touchstone}"
case "$TOUCHSTONE" in
  /*) ;;
  */*) TOUCHSTONE="$PWD/$TOUCHSTONE" ;;
esac
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
cd "$work" || exit 1

step() {
  printf '\n$ touchstone'
  for arg in "$@"; do
    case "$arg" in
      *' '*|*'{'*|*'['*) printf " '%s'" "$arg" ;;
      *) printf ' %s' "$arg" ;;
    esac
  done
  printf '\n'
  "$TOUCHSTONE" "$@" 2>&1
  printf '[exit %s]\n' "$?"
}

judged='[{"name": "cost", "direction": "lower"}, {"name": "rescue", "direction": "higher"}]'

# exp-a: nothing regresses past the default 10 percent margin, so the suggestion is keep.
step open reg.jsonl exp-a --source notes --proposal shorter-prompt --baseline "last week" \
  --measures '{"cost": 100, "rescue": 80}' --judged "$judged" --at 2026-02-02T09:00:00Z
step result reg.jsonl exp-a --measures '{"cost": 95, "rescue": 78}' --at 2026-02-09T09:00:00Z

# exp-b: cost rises 20 percent, one regression, so the suggestion is rerun.
step open reg.jsonl exp-b --source notes --proposal bigger-context --baseline "last week" \
  --measures '{"cost": 100, "rescue": 80}' --judged "$judged" --at 2026-02-02T09:00:00Z
step result reg.jsonl exp-b --measures '{"cost": 120, "rescue": 82}' --at 2026-02-09T09:00:00Z

# exp-c: both measures regress, so the suggestion is kill.
step open reg.jsonl exp-c --source notes --proposal new-tool --baseline "last week" \
  --measures '{"cost": 100, "rescue": 80}' --judged "$judged" --at 2026-02-02T09:00:00Z
step result reg.jsonl exp-c --measures '{"cost": 130, "rescue": 60}' --at 2026-02-09T09:00:00Z

# Closing before a result exists is refused. exp-d is opened with no result.
step open reg.jsonl exp-d --source notes --proposal untried --baseline "last week" \
  --measures '{"cost": 100}' --judged '[{"name": "cost", "direction": "lower"}]' --at 2026-02-02T09:00:00Z
step close reg.jsonl exp-d --verdict keep --rationale "too early" --at 2026-02-09T10:00:00Z

# A keep close naming a successor is refused, since only rerun records one.
step close reg.jsonl exp-b --verdict keep --rationale "worth it" --successor exp-b2 --at 2026-02-09T10:00:00Z

# Closes that agree with the suggestion consult no judge.
step close reg.jsonl exp-a --verdict keep --rationale "cheaper, rescues flat" --at 2026-02-09T10:00:00Z
step close reg.jsonl exp-b --verdict rerun --rationale "cost noise, run again" --successor exp-b2 --at 2026-02-09T10:00:00Z

# A close that disagrees with the suggestion lands with no judge named,
# and records the judgment as not consulted.
step close reg.jsonl exp-c --verdict keep --rationale "the team likes it" --at 2026-02-09T10:00:00Z

step list reg.jsonl
step show reg.jsonl exp-c
step check reg.jsonl

# Hand-editing a recorded suggestion is caught on the next read.
sed 's/"suggested": "kill"/"suggested": "keep"/' reg.jsonl > edited.jsonl
step check edited.jsonl
