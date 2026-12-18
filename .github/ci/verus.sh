#!/usr/bin/env bash
# Verus's proofs of the copy of the frame allocator's bitmap operations, and their controls
# (CLAUDE.md §73; owner items 366 and 561, TASKS item 149). Runs after install-verus.sh, which sets
# VERUS. tests/verus/check.py refuses a copy that could make Verus skip a proof, checks that Verus
# verified every function it holds, and runs each control, which must fail as it says. Each run's
# output is kept under target/verus, which the job keeps as an artifact.
#
# The copy is checked against the real code by the drift test in `intuence-frame`
# (framekernel/frame/src/verus_drift.rs), which `cargo xtask check` runs on every change.
set -euo pipefail

: "${VERUS:?install-verus.sh sets VERUS}"
root=$(git rev-parse --show-toplevel)
out=$root/target/verus
rm -rf "$out"
mkdir -p "$out"
# The survey: what Verus makes of each construct and form the copy needs (tests/verus/probes).
# Set only on the control branch that never lands; it decides nothing.
if [[ ${VERUS_SURVEY:-} == 1 ]]; then
  python3 -I "$root/tests/verus/check.py" survey "$root/tests/verus/probes" "$out/survey"
fi
python3 -I "$root/tests/verus/check.py" \
  "$root/tests/verus/frames/frames.rs" \
  "$root/tests/verus/frames/controls.txt" \
  "$out"
