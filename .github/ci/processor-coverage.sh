#!/usr/bin/env bash
# Sums up which processors this run's real-CPU boots ran on, from the records
# processor-report.sh wrote, and says whether both vendors were covered. Given a second
# directory, the records boot-step-durations.sh wrote, it prints beside each processor how long
# that job's boot-matrix step took (TASKS item 53). A record only: it never fails the run,
# because no job can choose its processor (ci.yml), and no duration is held to anything.
#
# A vendor counts as covered only when its job's boot-matrix step concluded `success` (TASKS
# item 362). The processor record is written by the job's first step, before QEMU is built or any
# boot runs, so a record alone says only that the job started. A step that failed, was skipped or
# was cancelled, one with no conclusion, a missing durations file and no durations directory are
# not counted: the table still shows the job, and the line names it as not counted. The count's
# own controls run first, on every run; if they fail, nothing is counted and the line says why.
set -euo pipefail

dir=${1:?usage: processor-coverage.sh <directory of processor records> [<directory of step durations>]}
durations=${2:-}
shopt -s nullglob
records=("$dir"/*)

# The boot-matrix step's conclusion for the job whose processor record is $2, from the
# durations directory $1: "success", the step's own conclusion, "no conclusion", or
# "not recorded" when there is no directory or no file for that job.
step_conclusion() {
  local file="$1/$(basename -- "$2")" seconds="" conclusion=""
  if [ -z "$1" ] || [ ! -f "$file" ]; then
    echo "not recorded"
    return
  fi
  IFS='|' read -r seconds conclusion <"$file" || true
  echo "${conclusion:-no conclusion}"
}

# Whether the job whose processor record is $2 counts: its step, read from $1, succeeded.
counted() {
  [ "$(step_conclusion "$1" "$2")" = success ]
}

# The boot-matrix step's duration for the job whose processor record is $1, as text for the
# table: "96 min 27 s", the step's conclusion when it did not succeed, or "not recorded".
step_time() {
  local file="$durations/$(basename -- "$1")" seconds conclusion text
  if [ -z "$durations" ] || [ ! -f "$file" ]; then
    echo "not recorded"
    return
  fi
  IFS='|' read -r seconds conclusion <"$file" || true
  if [[ "$seconds" =~ ^[0-9]+$ ]]; then
    text="$((seconds / 60)) min $((seconds % 60)) s"
  else
    text="no end"
  fi
  if [ "$conclusion" != success ]; then
    text="$text (${conclusion:-no conclusion})"
  fi
  echo "$text"
}

# How a step that did not succeed is named in the sentence after the line.
step_words() {
  case "$1" in
    failure) echo "failed" ;;
    skipped | cancelled | "not recorded") echo "$1" ;;
    timed_out) echo "timed out" ;;
    "no conclusion") echo "has no conclusion" ;;
    "no such step") echo "is missing" ;;
    *) echo "ended \"$(plain "$1")\"" ;;
  esac
}

# Letters, digits and a few marks only, for a value from a record that goes into a notice.
plain() {
  local text=$1
  echo "${text//[^A-Za-z0-9._ -]/}"
}

# The count's own controls, in a scratch directory: a step that succeeded is counted; one that
# failed, was skipped or was cancelled, has an empty conclusion or one with a trailing space, or
# has no durations file is not. Prints what went wrong and returns 1 when a control does not
# hold; a control that cannot be written fails closed, since the succeeded case then reads
# "not recorded".
self_check() {
  local folder name want got
  folder=$(mktemp -d 2>/dev/null) || { echo "its scratch directory could not be made"; return 1; }
  mkdir -p "$folder/durations" || { rm -rf -- "$folder"; echo "its scratch directory could not be filled"; return 1; }
  printf '600|success\n' >"$folder/durations/succeeded" || true
  printf '600|failure\n' >"$folder/durations/failed" || true
  printf '|skipped\n' >"$folder/durations/skipped" || true
  printf '|cancelled\n' >"$folder/durations/cancelled" || true
  printf '600|\n' >"$folder/durations/empty" || true
  printf '600|success \n' >"$folder/durations/spaced" || true
  for name in succeeded failed skipped cancelled empty spaced missing; do
    want=no
    [ "$name" = succeeded ] && want=yes
    if counted "$folder/durations" "$folder/records/$name"; then got=yes; else got=no; fi
    if [ "$got" != "$want" ]; then
      rm -rf -- "$folder"
      echo "its control \"$name\" was counted $got"
      return 1
    fi
  done
  rm -rf -- "$folder"
}

summary=${GITHUB_STEP_SUMMARY:-/dev/stdout}
{
  echo "### Processors this run's real-CPU boots ran on"
  echo
  if [ ${#records[@]} -eq 0 ]; then
    echo "No record arrived: the real-CPU jobs did not get as far as naming their processors."
  else
    echo "| Vendor | Processor | Family / model / stepping | Logical processors | Runner | Features | Boot-matrix step |"
    echo "|---|---|---|---|---|---|---|"
    for record in ${records[@]+"${records[@]}"}; do
      IFS='|' read -r vendor model family number stepping logical runner features <"$record"
      echo "| $vendor | $model | $family / $number / $stepping | $logical | $runner | $features | $(step_time "$record") |"
    done
    echo
    echo "The boot-matrix step's time is a trend that claims nothing (CLAUDE.md §53): a KVM guest on a shared GitHub runner, and the same boots take from about 48 to 96 minutes depending on the processor the runner got (\`docs/engineering/PERFORMANCE_TRENDS_2026-11-13_ci-boot-step.md\`). Compare a slow run with runs on the same processor before reading it as a regression. Nothing is held to a threshold."
  fi
} >>"$summary"

intel=no
amd=no
left_out=""
if failed=$(self_check); then
  echo "The count's own controls pass: a succeeded boot-matrix step is counted; a failed, skipped, cancelled or unrecorded one is not."
  for record in ${records[@]+"${records[@]}"}; do
    vendor=$(cut -d'|' -f1 "$record")
    if counted "$durations" "$record"; then
      case "$vendor" in
        Intel) intel=yes ;;
        AMD) amd=yes ;;
      esac
    else
      left_out="$left_out${left_out:+; }$(plain "$(basename -- "$record")") ($(plain "$vendor")), its boot-matrix step $(step_words "$(step_conclusion "$durations" "$record")")"
    fi
  done
  checked=yes
else
  checked=no
fi
coverage="Intel: $intel. AMD: $amd."
if [ "$checked" = no ]; then
  verdict="The count's own controls failed ($failed), so no vendor was counted."
elif [ "$intel" = yes ] && [ "$amd" = yes ]; then
  verdict="Both vendors were covered."
elif [ "$intel" = yes ] || [ "$amd" = yes ]; then
  verdict="Only one vendor was covered this time; the weekly processor sweep looks for the rest."
elif [ ${#records[@]} -gt 0 ]; then
  verdict="No real-CPU job's boot-matrix step is on record as a success, so no vendor was covered."
else
  verdict="No real-CPU boot named its processor."
fi
not_counted=""
if [ -n "$left_out" ]; then
  not_counted=" Not counted: $left_out."
fi
caveat=""
if [ ${#records[@]} -gt 0 ]; then
  caveat=" None of these is the declared 2026+ hardware (CLAUDE.md §74)."
fi
{
  echo
  echo "$coverage $verdict$not_counted$caveat"
} >>"$summary"
echo "::notice title=Processor coverage::$coverage $verdict$not_counted"
