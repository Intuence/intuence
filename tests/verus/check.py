"""Verus's proofs of a copy of kernel code, and what keeps them honest (CLAUDE.md §73; owner items
366 and 561; TASKS item 149). `.github/ci/verus.sh` runs it in CI; Verus is never installed on the
development Mac (owner item 366).

    python3 -I tests/verus/check.py COPY CONTROLS OUT

1. **No silent trust.** Verus can be told to skip a proof. The copy is refused if it holds any way
   to: `assume`, `admit`, `assume_specification`, a `verifier` attribute outside [`ALLOWED`], an
   `external_body` outside [`CLOSED`] (each entry with its reason), a `cfg` or `cfg_attr`, a macro
   of its own, an `include`, an out-of-line module, `unsafe` or `extern`.
2. **Nothing skipped.** Verus runs on the copy with `--no-cheating`. Its summary must report no
   error, and exactly as many verified functions as the copy holds functions to verify: each `fn`
   but the `spec` ones and those of [`CLOSED`]. A function outside the `verus!` block is one Verus
   does not see, and the count then differs. Each name of [`REQUIRED`] must be one of them.
3. **The controls.** Each control in CONTROLS is a list of exact edits, each of whose old text must
   occur exactly once in the copy. The edited copy must fail as the control says: `trust` (refused
   by step 1), `count` (step 2's count differs, with no error), or `verify` (Verus reached its
   summary and reported at least one error). A control that fails in another way, a parse error
   for one, proves nothing and fails this check.

Every Verus run's output is kept under OUT, and a summary goes to $GITHUB_STEP_SUMMARY when set.
"""

import concurrent.futures
import os
import re
import subprocess
import sys
import time
from pathlib import Path

# `verifier` attributes that make Verus skip nothing: they say how to prove, not whether.
ALLOWED = {
    "type_invariant": "states an invariant that Verus then proves at every construction and change",
    "loop_isolation": "lets a loop's proof see facts from before the loop",
    "opaque": "hides a spec function's body until `reveal`",
    "rlimit": "gives the solver more time for one function",
    "spinoff_prover": "proves one function in a solver process of its own",
}

# Items whose body Verus does not verify, each with its reason (the coordinating session's
# condition 1). The drift test compares each body with the real one.
CLOSED = {
    "allocatable": "stage 1 takes A(f) as an assumption (TASKS item 149's specification, section 2); "
    "its own proof is stage 2",
    "kept": "called only from `allocatable`'s trusted body; stage 2",
    "reserved_frames": "called only from `allocatable`'s trusted body; stage 2",
}

# The functions of stage 1 that must be verified (the specification, section 3).
REQUIRED = [
    "set_free",
    "is_free",
    "free_frames",
    "allocate",
    "frame_is_free",
    "claim",
    "allocate_run",
    "free_run",
    "free",
]

KINDS = ("trust", "count", "verify")
# Verus's flags: a library has no `main`; nothing may be assumed; and the time each step took.
FLAGS = ("--crate-type=lib", "--no-cheating", "--time")
# The ones a run may go without, if this Verus refuses them: never `--no-cheating`.
OPTIONAL_FLAGS = ("--time",)
SUMMARY = re.compile(r"verification results::\s*(\d+)\s+verified,\s*(\d+)\s+errors?")
RUN_TIMEOUT = 900


def code_only(text):
    """`text` with its comments and the contents of its string and char literals blanked out, so
    that what the checks below look for is never found in a comment or a string. Lines are kept."""
    out = []
    i, n = 0, len(text)
    while i < n:
        c = text[i]
        if text.startswith("//", i):
            j = text.find("\n", i)
            j = n if j < 0 else j
            out.append(" " * (j - i))
            i = j
        elif text.startswith("/*", i):
            depth, j = 1, i + 2
            while j < n and depth:
                if text.startswith("/*", j):
                    depth, j = depth + 1, j + 2
                elif text.startswith("*/", j):
                    depth, j = depth - 1, j + 2
                else:
                    j += 1
            out.append("".join(ch if ch == "\n" else " " for ch in text[i:j]))
            i = j
        elif c == '"':
            j = i + 1
            while j < n and text[j] != '"':
                j += 2 if text[j] == "\\" else 1
            out.append('"' + "".join(ch if ch == "\n" else " " for ch in text[i + 1 : j]) + '"')
            i = j + 1
        elif c == "'" and re.match(r"'(\\.|[^\\'])'", text[i : i + 4]):
            m = re.match(r"'(\\.|[^\\'])'", text[i : i + 4])
            out.append("'" + " " * (len(m.group(0)) - 2) + "'")
            i += len(m.group(0))
        else:
            out.append(c)
            i += 1
    return "".join(out)


def line_of(text, at):
    return text.count("\n", 0, at) + 1


def trust_problems(text):
    """Why the copy would make Verus skip a proof: nothing, if it would not."""
    code = code_only(text)
    problems = []

    def found(what, m):
        problems.append(f"line {line_of(code, m.start())}: {what}")

    for m in re.finditer(r"\b(assume|admit|assume_specification|assume_new)\b", code):
        found(f"`{m.group(1)}` takes a fact without proof", m)
    for m in re.finditer(r"#!?\s*\[\s*verifier\s*(?:::|\()\s*(\w+)", code):
        name = m.group(1)
        if name in ("external_body", "external"):
            after = re.match(
                r"[^\]]*\]\s*(?:#\s*\[[^\]]*\]\s*)*(?:pub(?:\([^)]*\))?\s+)?(?:const\s+)?fn\s+(\w+)",
                code[m.end() :],
            )
            item = after.group(1) if after else None
            if code[m.start() : m.start() + 2] == "#!":
                found(f"`{name}` for a whole module or crate", m)
            elif item not in CLOSED:
                found(f"`{name}` on `{item}`, which is not on the closed list", m)
        elif name not in ALLOWED:
            found(f"the attribute `verifier::{name}` is not one that skips nothing", m)
    for pattern, what in [
        (r"#!?\s*\[\s*cfg(?:_attr)?\b", "a `cfg` attribute could hide code from Verus"),
        (r"\bmacro_rules\s*!", "a macro of the copy's own"),
        (r"\binclude(?:_str|_bytes)?\s*!", "an `include`"),
        (r"#!?\s*\[\s*path\b", "a `path` attribute"),
        (r"\bmod\s+\w+\s*;", "an out-of-line module"),
        (r"\bunsafe\b", "`unsafe`"),
        (r"\bextern\b", "`extern`"),
    ]:
        for m in re.finditer(pattern, code):
            found(what, m)
    blocks = len(re.findall(r"\bverus\s*!\s*\{", code))
    if blocks != 1:
        problems.append(f"{blocks} `verus!` blocks, not 1")
    return problems


def functions(text):
    """Each `fn` of the copy, in order: (name, is_spec, line)."""
    code = code_only(text)
    out = []
    for m in re.finditer(r"\bfn\s+(\w+)", code):
        head = code[max(0, m.start() - 80) : m.start()]
        # The qualifiers just before `fn`: `spec`, `open spec`, `closed spec`, `uninterp spec`.
        is_spec = re.search(r"\bspec\s*$", head) is not None
        out.append((m.group(1), is_spec, line_of(code, m.start())))
    return out


def to_verify(text):
    """The names of the functions Verus must report as verified."""
    return [name for name, is_spec, _ in functions(text) if not is_spec and name not in CLOSED]


def run_verus(path, log, cheating_allowed=False):
    """Verus on `path`: (verified, errors, seconds, exit), with (None, None, …) if it printed no
    summary. Its whole output goes to `log`. `cheating_allowed` drops `--no-cheating`: for a probe
    of the survey that asks for it, never for the copy or a control."""
    verus = os.environ.get("VERUS")
    if not verus:
        raise SystemExit("check.py: VERUS is not set (install-verus.sh writes it)")
    started = time.monotonic()
    flags = [f for f in FLAGS if not (cheating_allowed and f == "--no-cheating")]
    tried = []
    while True:
        # Outside the checkout, so that its rust-toolchain.toml chooses nothing for Verus.
        proc = subprocess.run(
            [verus, *flags, str(path)],
            cwd=os.environ.get("RUNNER_TEMP", "/tmp"),
            stdout=subprocess.PIPE,
            stderr=subprocess.STDOUT,
            text=True,
            timeout=RUN_TIMEOUT,
        )
        tried.append(f"$ verus {' '.join(flags)} {path}\nexit {proc.returncode}\n\n{proc.stdout}")
        # A flag this Verus does not take, named in its own error, and never `--no-cheating`:
        # the run is repeated without it, and the log says so.
        refused = [
            f
            for f in flags
            if f in OPTIONAL_FLAGS
            and any(f.split("=")[0] in line for line in proc.stdout.splitlines() if "error" in line.lower())
        ]
        if SUMMARY.search(proc.stdout) or not refused:
            break
        flags = [f for f in flags if f not in refused]
    seconds = time.monotonic() - started
    log.write_text("\n\n---- again, without a flag this Verus refused\n\n".join(tried))
    found = SUMMARY.findall(proc.stdout)
    if len(found) != 1:
        return None, None, seconds, proc.returncode
    verified, errors = (int(x) for x in found[0])
    return verified, errors, seconds, proc.returncode


def read_controls(path):
    """The controls: (name, kind, why, [(old, new), …])."""
    controls = []
    current = None
    block = None
    lines = Path(path).read_text().split("\n")
    for number, line in enumerate(lines, 1):
        if block is not None and line not in ("--- new", "--- end"):
            block.append(line)
            continue
        if line.startswith("=== "):
            parts = line[4:].split()
            if len(parts) != 2 or parts[1] not in KINDS:
                raise SystemExit(f"{path}:{number}: `=== NAME KIND`, KIND one of {KINDS}")
            current = {"name": parts[0], "kind": parts[1], "why": "", "edits": []}
            controls.append(current)
        elif line.startswith("why: ") and current is not None:
            current["why"] = line[5:]
        elif line == "--- old" and current is not None:
            current["edits"].append([[], None])
            block = current["edits"][-1][0]
        elif line == "--- new" and block is not None:
            current["edits"][-1][1] = []
            block = current["edits"][-1][1]
        elif line == "--- end" and block is not None:
            block = None
        elif line.strip() == "" or line.startswith("#"):
            continue
        else:
            raise SystemExit(f"{path}:{number}: cannot read `{line}`")
    if block is not None:
        raise SystemExit(f"{path}: an edit is not closed with `--- end`")
    for c in controls:
        if not c["edits"] or not c["why"]:
            raise SystemExit(f"{path}: control {c['name']} has no edit or no reason")
        c["edits"] = [("\n".join(old), "\n".join(new or [])) for old, new in c["edits"]]
    names = [c["name"] for c in controls]
    if len(set(names)) != len(names):
        raise SystemExit(f"{path}: two controls of one name")
    return controls


def edited(text, edits, name):
    for old, new in edits:
        count = text.count(old)
        if count != 1:
            raise SystemExit(f"control {name}: its old text occurs {count} times in the copy, not once:\n{old}")
        text = text.replace(old, new)
    return text


def survey(probes, out):
    """What Verus makes of each probe in `probes` (one construct or one form each): its summary,
    or the first lines of what it refused. It decides nothing: the job passes or fails on `main`'s
    checks alone."""
    out.mkdir(parents=True, exist_ok=True)
    rows = []
    for probe in sorted(probes.glob("*.rs")):
        log = out / f"probe-{probe.stem}.txt"
        first = probe.read_text().splitlines()[0].lstrip("/! ").strip()
        v, e, s, code = run_verus(probe, log, cheating_allowed=first.startswith("[cheating allowed]"))
        text = log.read_text()
        # A failed probe's whole message, up to Verus's own report of its build and times, so that
        # the job's log shows what was refused and why; a passing one's messages and pointers.
        lines = text.splitlines()
        if code != 0 or e or v is None:
            stop = next((i for i, l in enumerate(lines) if l.startswith("verus-build-info")), len(lines))
            said = [l.rstrip() for l in lines[:stop] if l.strip()][1:60]
        else:
            said = [
                l.strip()
                for l in lines
                if l.startswith("error") or l.startswith("warning") or l.lstrip().startswith("-->")
            ][:12]
        result = f"{v} verified, {e} errors" if v is not None else "no summary"
        brief = " / ".join(l.strip() for l in said if l.lstrip().startswith(("error", "warning")))
        brief = brief.replace("|", "\\|")
        rows.append(f"| {probe.stem} | {result} | exit {code} | {brief} | {first} |")
        print(f"probe {probe.stem}: {result}, exit {code}, {s:.0f} s; {first}")
        for line in said:
            print(f"    {line}")
    summary = os.environ.get("GITHUB_STEP_SUMMARY")
    if summary:
        with open(summary, "a") as f:
            f.write("## Verus's survey of the constructs (TASKS item 149)\n\n| probe | result | exit | first messages | what it tries |\n|---|---|---|---|---|\n")
            f.write("\n".join(rows) + "\n\n")


def main():
    if len(sys.argv) == 4 and sys.argv[1] == "survey":
        survey(Path(sys.argv[2]), Path(sys.argv[3]))
        return
    if len(sys.argv) != 4:
        raise SystemExit(__doc__)
    copy, controls_path, out = Path(sys.argv[1]), Path(sys.argv[2]), Path(sys.argv[3])
    out.mkdir(parents=True, exist_ok=True)
    text = copy.read_text()
    report = []
    failed = []

    problems = trust_problems(text)
    if problems:
        print("The copy is refused (no silent trust):\n  " + "\n  ".join(problems))
        sys.exit(1)
    names = to_verify(text)
    missing = [r for r in REQUIRED if r not in names]
    if missing:
        print(f"The copy does not verify these functions of stage 1: {missing}")
        sys.exit(1)
    print(f"Trust: clean. Closed list: {sorted(CLOSED)}. To verify: {len(names)} functions: {names}")

    verified, errors, seconds, code = run_verus(copy, out / "copy.txt")
    print((out / "copy.txt").read_text())
    line = f"The copy: {verified} verified, {errors} errors, {seconds:.0f} s (exit {code}); expected {len(names)} verified"
    print(line)
    report.append(f"| the copy | {verified} | {errors} | {seconds:.0f} s | {len(names)} expected |")
    if verified is None or errors != 0 or verified != len(names) or code != 0:
        failed.append("the copy")

    controls = read_controls(controls_path)
    jobs = []
    for c in controls:
        changed = edited(text, c["edits"], c["name"])
        path = out / f"{c['name']}.rs"
        path.write_text(changed)
        jobs.append((c, changed, path))

    def judge(job):
        c, changed, path = job
        refused = trust_problems(changed)
        if c["kind"] == "trust":
            return c, bool(refused), "refused: " + "; ".join(refused) if refused else "not refused", 0.0
        if refused:
            return c, False, "refused by the trust check, not by " + c["kind"] + ": " + "; ".join(refused), 0.0
        expected = len(to_verify(changed))
        v, e, s, _ = run_verus(path, out / f"{c['name']}.txt")
        if v is None:
            return c, False, "Verus printed no summary (a parse or type error proves nothing)", s
        if c["kind"] == "count":
            ok = e == 0 and v != expected
            return c, ok, f"{v} verified of {expected} expected, {e} errors", s
        return c, e >= 1, f"{v} verified, {e} errors", s

    workers = int(os.environ.get("VERUS_CONTROL_WORKERS", "2"))
    with concurrent.futures.ThreadPoolExecutor(max_workers=workers) as pool:
        for c, ok, what, s in pool.map(judge, jobs):
            mark = "caught" if ok else "NOT CAUGHT"
            print(f"control {c['name']} ({c['kind']}): {mark}: {what} [{s:.0f} s] — {c['why']}")
            report.append(f"| {c['name']} ({c['kind']}) | {mark} | {what} | {s:.0f} s | {c['why']} |")
            if not ok:
                failed.append(c["name"])

    summary = os.environ.get("GITHUB_STEP_SUMMARY")
    if summary:
        with open(summary, "a") as f:
            f.write("## Verus (TASKS item 149)\n\n| run | result | detail | time | note |\n|---|---|---|---|---|\n")
            f.write("\n".join(report) + "\n")
    if failed:
        print(f"Failed: {failed}")
        sys.exit(1)
    print(f"Passed: the copy, and {len(controls)} controls caught.")


if __name__ == "__main__":
    main()
