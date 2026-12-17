"""Verus's proofs of a copy of kernel code, and what keeps them honest (CLAUDE.md §73; owner items
366 and 561; TASKS item 149). `.github/ci/verus.sh` runs it in CI; Verus is never installed on the
development Mac (owner item 366).

    python3 -I tests/verus/check.py COPY CONTROLS OUT
    python3 -I tests/verus/check.py survey PROBES OUT

1. **No silent trust.** Verus runs with `--no-cheating`, which refuses any assumption outside code
   marked `#[verus::trusted]`. This scan adds its own refusal, so that nothing is trusted that the
   closed list [`CLOSED`] does not name, with its kind and its reason: it refuses `assume` and
   `admit`; an `external_body`, `uninterp` or `assume_specification` item that is not on the list
   as that kind or lacks the trusted mark; an `external` item off the list; a trusted mark on any
   other item, or one it cannot read; a `verifier` attribute outside [`ALLOWED`]; and a `cfg` or
   `cfg_attr`, a macro of the copy's own, an `include`, an out-of-line module, `unsafe` or `extern`.
2. **Nothing skipped.** Verus must report no error, and its units must be exactly those that the
   units file beside the copy (`units.txt`) lists by name, each with its reason, three ways:
   - Verus's own account (`--output-json --time-expanded`) names each function it verified, and
     those names are the list's named units, each in the list's mode, none failed;
   - the copy's text, by [`units`], holds exactly the list's units, named and unnamed;
   - Verus's verified count is the list's length.
   So a proof function taken away fails the count, though another query may keep the total. A
   function outside the `verus!` block, which Verus does not see, fails it too. Each name of
   [`REQUIRED`] must be one of the copy's functions.
3. **The controls.** Each control in CONTROLS is a list of exact edits, each of whose old text must
   occur exactly once in the copy. The edited copy must fail as the control says: `trust` (refused
   by step 1), `cheat` (refused by step 1, and by Verus under `--no-cheating` too), `count` (step
   2's count fails, against the same units file, with no error), or `verify` (Verus reached its summary and reported at least
   one error). A control that fails in another way, a parse error for one, proves nothing and fails
   this check.

Every Verus run's output is kept under OUT, and a summary goes to $GITHUB_STEP_SUMMARY when set.
"""

import concurrent.futures
import json
from collections import Counter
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

# What Verus does not prove, each with its kind and its reason: the closed list (the coordinating
# session's condition 1, and the Founder session's rulings on D1 and D2 of 2026-12-17, under owner
# items 440 and 561). Each but the `external` ones must carry `#[verus::trusted]`, which
# `--no-cheating` requires of an assumption. The drift test compares each body with the real one.
CLOSED = {
    "allocatable": (
        "external_body",
        "stage 1 takes A(f) as an assumption (TASKS item 149's specification, section 2); "
        "stage 2 proves it",
    ),
    "owned": ("uninterp", "A's unknown part in stage 1: a predicate with no axiom about it"),
    "u64::div_ceil": (
        "assume_specification",
        "the standard library's u64::div_ceil, as its documentation states it (D1); the drift "
        "test's host test checks it against the real function",
    ),
    "kept": ("external", "called only from allocatable's trusted body; stage 2"),
    "reserved_frames": ("external", "called only from allocatable's trusted body; stage 2"),
}
TRUSTED_KINDS = ("external_body", "uninterp", "assume_specification")

# Items marked trusted only because a trusted item names them: Verus requires trusted code to be
# closed ("trusted code may not reference an untrusted item in the same crate", the first proof run,
# 49979735537). Each assumes nothing: the scan refuses any of them that carries an attribute or a
# mode that skips a proof, and the drift test compares the copied ones with the real code.
TRUSTED_ONLY = {
    "MemoryRegion": ("struct", "the stub type `owned`'s parameters name; data only"),
    "RegionKind": ("enum", "the stub type `allocatable`'s trusted body names; data only"),
    "FRAME": ("const", "the constant `allocatable`'s trusted body names"),
    "a": ("spec fn", "A, which `allocatable`'s trusted promise names; checked word for word"),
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

KINDS = ("trust", "cheat", "miss", "count", "verify")
# Verus's flags: a library has no `main`; nothing may be assumed; and the time each step took.
FLAGS = ("--crate-type=lib", "--no-cheating", "--time")
# The ones a run may go without, if this Verus refuses them: never `--no-cheating`.
OPTIONAL_FLAGS = ("--time",)
SUMMARY = re.compile(r"verification results::\s*(\d+)\s+verified,\s*(\d+)\s+errors?")
NO_CHEATING = re.compile(r"not allowed with `--no-cheating`")
RUN_TIMEOUT = 900

# One item of the copy, with the attributes before it: a function of any mode, or an
# `assume_specification`, whose name is then its path in brackets.
ITEM = re.compile(
    r"(?P<attrs>(?:#\s*\[[^\]]*\]\s*)*)"
    r"(?:pub(?:\s*\([^)]*\))?\s+)?"
    r"(?P<quals>(?:(?:open|closed|uninterp|broadcast|const)\s+)*)"
    r"(?P<kind>spec\s+fn|proof\s+fn|fn|assume_specification|struct|enum|const(?=\s+\w+\s*:))\b\s*"
    r"(?:<[^\[(]*>\s*)?"
    r"(?P<name>\[[^\]]*\]|\w+)"
)
TRUSTED = re.compile(r"#\s*\[\s*verus\s*::\s*trusted\s*\]")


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


def items(code):
    """Each item of `code` (already `code_only`): (name, kind of trust or None, trusted, mode,
    match). The kind of trust is the closed list's: `external_body`, `external`, `uninterp`,
    `assume_specification`, or None for an item Verus proves."""
    out = []
    for m in ITEM.finditer(code):
        attrs = m.group("attrs")
        name = re.sub(r"\s+", "", m.group("name")).strip("[]")
        mode = re.sub(r"\s+", " ", m.group("kind"))
        if re.search(r"#\s*\[\s*verifier\s*(?:::|\()\s*external_body\b", attrs):
            trust = "external_body"
        elif re.search(r"#\s*\[\s*verifier\s*(?:::|\()\s*external\b(?!_)", attrs):
            trust = "external"
        elif "uninterp" in m.group("quals"):
            trust = "uninterp"
        elif mode == "assume_specification":
            trust = "assume_specification"
        else:
            trust = None
        out.append((name, trust, TRUSTED.search(attrs) is not None, mode, m))
    return out


def body_span(code, at):
    """The span of the body of the function whose name ends at `at`: from its first `{` after the
    parameters to the matching `}`. A clause holds no `{` (the drift test's rule), so the first one
    is the body's."""
    open_ = code.find("{", at)
    if open_ < 0:
        return None
    depth = 0
    for i in range(open_, len(code)):
        if code[i] == "{":
            depth += 1
        elif code[i] == "}":
            depth -= 1
            if depth == 0:
                return (open_, i + 1)
    return None


# The three texts the trust in A rests on (the specification's section 2; the Founder session's
# conditions on `owned`, 2026-12-17), each compared with its whitespace taken out:
# - `owned`: A's unknown part, a ghost function with no body, so no fact about it but these;
OWNED_DECL = (
    "pub uninterp spec fn owned(regions: Seq<MemoryRegion>, reclaimed: u32, "
    "reserved: Seq<(u64, u64)>, kept: Seq<(u64, u64)>, kept_count: usize, frame: int,) -> bool;"
)
# - A itself: false at frame 0 by its first conjunct, fact (a); a function of the fields `owned`
#   reads, which every stage-1 method is proved to leave as it found them (`fixed_as`), fact (b);
A_DEF = (
    "pub closed spec fn a(&self, f: int) -> bool { f != 0 && owned(self.regions@, self.reclaimed, "
    "self.reserved@, self.kept@, self.kept_count, f) }"
)
# - and `allocatable`'s trusted promise, which relates its answer to A and says nothing more.
ALLOCATABLE_HEAD = "fn allocatable(&self, frame: u64) -> (r: bool) ensures r == self.a(frame as int),"


def squeezed(s):
    return re.sub(r"\s+", "", s)


def a_problems(code):
    """Why the copy's trust in A is not exactly the reviewed one: nothing, if it is."""
    problems = []
    found = re.findall(r"pub\s+uninterp\s+spec\s+fn\s+owned\s*\(.*?\)\s*->\s*bool\s*;", code, re.S)
    if [squeezed(f) for f in found] != [squeezed(OWNED_DECL)]:
        problems.append(f"`owned` is not declared once, exactly as reviewed, with no body: {len(found)} found")
    if re.search(r"(?<!spec )\bfn\s+owned\b", code.replace("spec fn owned", "")):
        problems.append("an executable `fn owned`, beside the ghost one")
    starts = [m.start() for m in re.finditer(r"pub\s+closed\s+spec\s+fn\s+a\s*\(", code)]
    spans = [body_span(code, s) for s in starts]
    if len(starts) != 1 or spans[0] is None or squeezed(code[starts[0] : spans[0][1]]) != squeezed(A_DEF):
        problems.append("A's definition, `a`, is not once and exactly as reviewed")
    heads = [m.start() for m in re.finditer(r"\bfn\s+allocatable\s*\(", code)]
    if len(heads) != 1 or squeezed(code[heads[0] : code.find("{", heads[0])]) != squeezed(ALLOCATABLE_HEAD):
        problems.append("`allocatable`'s trusted promise is not once and exactly `r == self.a(frame as int)`")
    return problems


def trust_problems(text):
    """Why the copy would make Verus skip a proof that the closed list does not name: nothing, if
    it would not."""
    code = code_only(text)
    problems = a_problems(code)

    def found(what, m):
        problems.append(f"line {line_of(code, m.start())}: {what}")

    for m in re.finditer(r"\b(assume|admit|assume_new)\b", code):
        found(f"`{m.group(1)}` takes a fact without proof", m)
    for m in re.finditer(r"#\s*!\s*\[\s*(?:verus|verifier)\b", code):
        found("a `verus` or `verifier` attribute for a whole module or file", m)
    for m in re.finditer(r"#\s*\[\s*verus\s*::\s*(\w+)", code):
        if m.group(1) != "trusted":
            found(f"the attribute `verus::{m.group(1)}`", m)
    for m in re.finditer(r"#\s*\[\s*verifier\s*(?:::|\()\s*(\w+)", code):
        name = m.group(1)
        if name not in ALLOWED and name not in ("external_body", "external"):
            found(f"the attribute `verifier::{name}` is not one that skips nothing", m)
    marked = 0
    seen = set()
    for name, trust, trusted, mode, m in items(code):
        marked += trusted
        if trust is None:
            only = TRUSTED_ONLY.get(name)
            if trusted and (only is None or only[0] != mode):
                found(f"`{name}` is marked trusted, and is on neither list as a {mode}", m)
            continue
        entry = CLOSED.get(name)
        if entry is None or entry[0] != trust:
            found(f"`{name}` is {trust}, which the closed list does not hold", m)
            continue
        if trust in TRUSTED_KINDS and not trusted:
            found(f"`{name}` is {trust} without `#[verus::trusted]`", m)
        seen.add(name)
    marks = len(TRUSTED.findall(code))
    if marks != marked:
        problems.append(f"{marks} `#[verus::trusted]` marks, {marked} of them on items the scan reads")
    # An `external` item is unverified code: only a trusted body may call it (the Founder session's
    # addition of 2026-12-17), so that none quietly joins a proved path.
    trusted_bodies = [
        body
        for name, trust, _, _, m in items(code)
        if trust == "external_body" and (body := body_span(code, m.end())) is not None
    ]
    for name, (kind, _) in CLOSED.items():
        if kind != "external":
            continue
        for m in re.finditer(r"(?<![\w])" + re.escape(name) + r"\s*\(", code):
            before = code[max(0, m.start() - 8) : m.start()]
            if re.search(r"\bfn\s+$", before):
                continue
            if not any(lo <= m.start() < hi for lo, hi in trusted_bodies):
                found(f"a call of the external `{name}` outside a trusted body", m)
    for name in CLOSED:
        if name not in seen:
            problems.append(f"the closed list's `{name}` is not in the copy as its kind")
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


# What Verus 0.2026.12.13 counts as verified (control run 49989518699, at 550435d7): 45 units,
# of which its account names 34, each function it checks:
# - an exec or proof function not on the closed list;
# - a const, whose value it checks against its type;
# - a spec function with a `decreases`, whose termination it proves;
# and 11 it does not name, each a query of its own inside a function's body: an `assert … by
# (nonlinear_arith)` (or another prover's `by`). A loop is a unit of its own in a function without
# `loop_isolation(false)` (survey runs 49973166177 and 49976055482); the copy's loops are each in
# a function with it, and none is.
UNIT_KINDS = ("exec", "proof", "const", "spec", "query", "loop")
NAMED = {"exec": "exec", "proof": "proof", "const": "spec", "spec": "spec"}
QUERY = re.compile(r"\bby\s*\(\s*(?:nonlinear_arith|bit_vector|integer_ring|compute|compute_only)\s*\)")
LOOP = re.compile(r"\bwhile\b|\bfor\s+[\w(),\s&]+?\s+in\b|\bloop\s*\{")
NO_LOOP_ISOLATION = re.compile(r"#\s*\[\s*verifier\s*::\s*loop_isolation\s*\(\s*false\s*\)\s*\]")


def units(text):
    """The units the copy's text says Verus verifies, as [`UNIT_KINDS`] says: (kind, name) each,
    a query or a loop named by its function and its place there, counted from 1."""
    code = code_only(text)
    out = []
    for name, trust, _, mode, m in items(code):
        if mode == "const":
            out.append(("const", name))
            continue
        if mode not in ("fn", "proof fn", "spec fn") or trust is not None:
            continue
        span = body_span(code, m.end())
        head = code[m.end() : span[0]] if span else ""
        if mode == "spec fn":
            if re.search(r"\bdecreases\b", head):
                out.append(("spec", name))
            continue
        out.append(("exec" if mode == "fn" else "proof", name))
        if span:
            body = code[span[0] : span[1]]
            out += [("query", f"{name} {k}") for k in range(1, len(QUERY.findall(body)) + 1)]
            if not NO_LOOP_ISOLATION.search(m.group("attrs")):
                out += [("loop", f"{name} {k}") for k in range(1, len(LOOP.findall(body)) + 1)]
    return out


def read_units(path):
    """The units file: one `kind name` a line, after `#` comments and blank lines."""
    out = []
    for n, line in enumerate(path.read_text().splitlines(), 1):
        line = line.split("#", 1)[0].strip()
        if not line:
            continue
        kind, _, name = line.partition(" ")
        if kind not in UNIT_KINDS or not name.strip():
            raise SystemExit(f"check.py: {path}:{n}: not `kind name`: {line!r}")
        out.append((kind, name.strip()))
    return out


def verus_account(path, log):
    """Verus's JSON account of `path` (`--output-json --time-expanded`), or None if it printed
    none it could parse. Its standard output alone holds the JSON; both go to `log`."""
    proc = subprocess.run(
        [os.environ["VERUS"], "--crate-type=lib", "--no-cheating", "--output-json", "--time-expanded", str(path)],
        cwd=os.environ.get("RUNNER_TEMP", "/tmp"),
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
        text=True,
        timeout=RUN_TIMEOUT,
    )
    log.write_text(proc.stdout + "\n---- stderr\n" + proc.stderr)
    try:
        account = json.loads(proc.stdout)
    except ValueError:
        return None
    return account if isinstance(account, dict) else None


def verus_units(account):
    """From Verus's account: (verified, errors, {name: (mode, success, ms)}), each name without
    its crate's."""
    results = account.get("verification-results") or {}
    named = {}
    for module in ((account.get("times-ms") or {}).get("smt") or {}).get("smt-run-module-times") or []:
        for f in module.get("function-breakdown") or []:
            named[f["function"].split("::", 1)[-1]] = (f.get("mode:", f.get("mode")), f.get("success"), f.get("time"))
    return results.get("verified"), results.get("errors"), named


def count_problems(listed, scanned, account):
    """Step 2's three ways, each problem in words; none if the count holds."""
    if account is None:
        return ["Verus printed no JSON account"]
    verified, _, named = verus_units(account)
    problems = []
    want = {n: k for k, n in listed if k in NAMED}
    for n in sorted(set(want) - set(named)):
        problems.append(f"listed, but Verus verified no `{n}`")
    for n in sorted(set(named) - set(want)):
        problems.append(f"Verus verified `{n}`, which the list does not hold")
    for n in sorted(set(want) & set(named)):
        mode, ok, _ = named[n]
        if NAMED[want[n]] != mode:
            problems.append(f"`{n}`: listed {want[n]}, but Verus's mode is {mode}")
        if ok is not True:
            problems.append(f"`{n}`: Verus's account says it failed")

    def key(u):
        return (u[0], u[1].split("::")[-1]) if u[0] in NAMED else u

    have, hold = Counter(map(key, listed)), Counter(map(key, scanned))
    for kind, n in sorted((have - hold).elements()):
        problems.append(f"listed, but the copy holds no {kind} `{n}`")
    for kind, n in sorted((hold - have).elements()):
        problems.append(f"the copy holds the {kind} `{n}`, which the list does not")
    if verified != len(listed):
        problems.append(f"Verus verified {verified}, but the list holds {len(listed)}")
    return problems


def run_verus(path, log, cheating_allowed=False, extra=()):
    """Verus on `path`: (verified, errors, seconds, exit, output), with (None, None, …) if it
    printed no summary. Its whole output goes to `log`. `cheating_allowed` drops `--no-cheating`:
    for a probe of the survey that asks for it, never for the copy or a control."""
    verus = os.environ.get("VERUS")
    if not verus:
        raise SystemExit("check.py: VERUS is not set (install-verus.sh writes it)")
    started = time.monotonic()
    flags = [f for f in FLAGS if not (cheating_allowed and f == "--no-cheating")] + list(extra)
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
        return None, None, seconds, proc.returncode, proc.stdout
    verified, errors = (int(x) for x in found[0])
    return verified, errors, seconds, proc.returncode, proc.stdout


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
            current = {"name": parts[0], "kind": parts[1], "why": "", "expect": None, "edits": []}
            controls.append(current)
        elif line.startswith("why: ") and current is not None:
            current["why"] = line[5:]
        elif line.startswith("expect: ") and current is not None:
            current["expect"] = line[8:]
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
        if c["kind"] in ("cheat", "miss") and not c["expect"]:
            raise SystemExit(f"{path}: control {c['name']} names no `expect:`, the error its plant must draw")
        c["edits"] = [("\n".join(old), "\n".join(new or [])) for old, new in c["edits"]]
    names = [c["name"] for c in controls]
    if len(set(names)) != len(names):
        raise SystemExit(f"{path}: two controls of one name")
    return controls


def edited(text, edits, name):
    """`text` with each edit made, and the lines (first, last) that the last edit's new text holds
    in the result: where the plant is."""
    lines = (0, 0)
    for old, new in edits:
        count = text.count(old)
        if count != 1:
            raise SystemExit(f"control {name}: its old text occurs {count} times in the copy, not once:\n{old}")
        at = text.index(old)
        text = text.replace(old, new)
        lines = (line_of(text, at), line_of(text, at + max(len(new) - 1, 0)))
    return text, lines


def points_at(output, name, lines, expect):
    """Whether one of Verus's errors in `output` says `expect` (a regular expression) and points
    into `lines` of the control file `name`: the plant's own refusal, and no other."""
    first, last = lines
    pointer = re.compile(r"-->\s+\S*" + re.escape(name) + r"\.rs:(\d+):\d+")
    message = None
    for line in output.splitlines():
        if line.startswith("error"):
            message = line
        elif message is not None and (m := pointer.search(line)):
            if re.search(expect, message) and first <= int(m.group(1)) <= last:
                return True
            message = None
    return False


def first_errors(output, n=3):
    return [l.strip() for l in output.splitlines() if l.startswith("error")][:n]


def survey(probes, out):
    """What Verus makes of each probe in `probes` (one construct or one form each): its summary,
    or what it refused. It decides nothing."""
    out.mkdir(parents=True, exist_ok=True)
    rows = []
    for probe in sorted(probes.glob("*.rs")):
        log = out / f"probe-{probe.stem}.txt"
        first = probe.read_text().splitlines()[0].lstrip("/! ").strip()
        v, e, s, code, _ = run_verus(probe, log, cheating_allowed=first.startswith("[cheating allowed]"))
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
    scanned = units(text)
    missing = [r for r in REQUIRED if ("exec", r) not in scanned]
    if missing:
        print(f"The copy does not verify these functions of stage 1: {missing}")
        sys.exit(1)
    listed = read_units(copy.parent / "units.txt")
    expected = len(listed)
    print(f"Trust: clean. Closed list: {', '.join(f'{n} ({k})' for n, (k, _) in CLOSED.items())}.")
    kinds = Counter(k for k, _ in listed)
    print(f"To verify: {expected} units, as units.txt lists them: " + ", ".join(f"{kinds[k]} {k}" for k in UNIT_KINDS))

    verified, errors, seconds, code, _ = run_verus(copy, out / "copy.txt", extra=("--expand-errors",))
    print((out / "copy.txt").read_text())
    line = f"The copy: {verified} verified, {errors} errors, {seconds:.0f} s (exit {code}); expected {expected} verified"
    print(line)
    report.append(f"| the copy | {verified} verified | {errors} errors | {seconds:.0f} s | {expected} expected |")
    # Two checks of the copy, each failing the job on its own: Verus verifies it with no error, the
    # base every control is judged against; and nothing is skipped, the count.
    copy_ok = not (verified is None or errors != 0 or code != 0)
    if not copy_ok:
        failed.append("the copy")
    account = verus_account(copy, out / "copy-json.txt")
    count = count_problems(listed, scanned, account)
    count_ok = not count
    if count_ok:
        print(f"The count: Verus's units are the {expected} that units.txt lists, by name.")
    else:
        failed.append("the count")
        print("The count does NOT hold:\n  " + "\n  ".join(count))
    report.append(f"| the count | {'holds' if count_ok else 'does NOT hold'} | {'; '.join(count)} | | {expected} listed |")
    if account is not None:
        print("Verus's account, each function it verified, its mode and its time in ms:")
        for n, (mode, ok, ms) in sorted(verus_units(account)[2].items()):
            print(f"    {n}  {mode}  {ms}{'' if ok is True else '  FAILED'}")

    controls = read_controls(controls_path)
    jobs = []
    for c in controls:
        changed, lines = edited(text, c["edits"], c["name"])
        path = out / f"{c['name']}.rs"
        path.write_text(changed)
        jobs.append((c, changed, lines, path))

    # A control that runs Verus judges a change of a copy that Verus passed: on a copy that fails,
    # every change fails too, whatever it plants (the coordinating session's finding on run
    # 49986312234). So none is caught unless the clean copy passed in this run.
    def judge(job):
        c, changed, lines, path = job
        refused = trust_problems(changed)
        if c["kind"] == "trust":
            return c, bool(refused), ("refused: " + "; ".join(refused)) if refused else "not refused", 0.0
        if c["kind"] in ("cheat", "miss"):
            v, e, s, _, said = run_verus(path, out / f"{c['name']}.txt")
            own = points_at(said, c["name"], lines, c["expect"])
            caught = bool(refused) and copy_ok and own
            what = "; ".join(
                [
                    "scan refused" if refused else "scan did NOT refuse",
                    "the clean copy passed" if copy_ok else "the clean copy did NOT pass",
                    f"Verus's `{c['expect']}` points at the plant (lines {lines[0]}-{lines[1]})" if own else f"no Verus `{c['expect']}` points at the plant (lines {lines[0]}-{lines[1]})",
                ]
                + first_errors(said)
            )
            # A `miss` control is the judge's own: a plant the judge must not count as caught.
            return c, caught if c["kind"] == "cheat" else not caught, what, s
        if refused:
            return c, False, "refused by the trust check, not by " + c["kind"] + ": " + "; ".join(refused), 0.0
        v, e, s, _, said = run_verus(path, out / f"{c['name']}.txt")
        if not copy_ok:
            return c, False, "the clean copy did NOT pass, so this change proves nothing", s
        if v is None:
            return c, False, "Verus printed no summary (a parse or type error proves nothing): " + "; ".join(first_errors(said)), s
        if c["kind"] == "count":
            # A count control proves something only if the clean copy's count held, and fails the
            # count against the same units file, with no error of Verus's.
            if not count_ok:
                return c, False, "the clean copy's count did NOT hold, so this change proves nothing", s
            found = count_problems(listed, units(changed), verus_account(path, out / f"{c['name']}-json.txt"))
            what = f"{v} verified, {e} errors; the count: " + ("; ".join(found) if found else "holds")
            return c, e == 0 and bool(found), what, s
        return c, e >= 1, f"{v} verified, {e} errors: " + "; ".join(first_errors(said)), s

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
