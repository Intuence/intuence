#!/usr/bin/env bash
# Verus's proofs of the copies of kernel code under tests/verus/, and their controls (CLAUDE.md §73;
# owner items 366, 561 and 571; TASKS items 149 and 382): the frame allocator's bitmap operations
# (tests/verus/frames) and the per-process handle table (tests/verus/handles). Runs after
# install-verus.sh, which sets VERUS. For each copy, tests/verus/check.py refuses a copy that could
# make Verus skip a proof, checks that Verus verified every unit its units list names, and runs each
# control, which must fail as it says. Each run's output is kept under target/verus, which the job
# keeps as an artifact. Every copy is checked, and the script fails if any one does.
#
# Each copy is checked against the real code by its drift test, which `cargo xtask check` runs on
# every change.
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
failed=()
for copy in frames handles; do
  echo "== the $copy copy"
  python3 -I "$root/tests/verus/check.py" \
    "$root/tests/verus/$copy/$copy.rs" \
    "$root/tests/verus/$copy/controls.txt" \
    "$out/$copy" || failed+=("$copy")
done
if ((${#failed[@]})); then
  echo "verus.sh: failed: ${failed[*]}"
  exit 1
fi
