"""The frames copy's own lists for `tests/verus/check.py` (TASKS item 149), which
`check.py`'s `load_settings` reads: the closed list, the trusted-only list, the functions that must
be verified, and the texts the trust in A rests on, compared as reviewed (`pinned`)."""

import re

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


def pinned(code, c):
    """Why the copy's trust in A is not exactly the reviewed one: nothing, if it is."""
    problems = []
    found = re.findall(r"pub\s+uninterp\s+spec\s+fn\s+owned\s*\(.*?\)\s*->\s*bool\s*;", code, re.S)
    if [c.squeezed(f) for f in found] != [c.squeezed(OWNED_DECL)]:
        problems.append(f"`owned` is not declared once, exactly as reviewed, with no body: {len(found)} found")
    if re.search(r"(?<!spec )\bfn\s+owned\b", code.replace("spec fn owned", "")):
        problems.append("an executable `fn owned`, beside the ghost one")
    starts = [m.start() for m in re.finditer(r"pub\s+closed\s+spec\s+fn\s+a\s*\(", code)]
    spans = [c.body_span(code, s) for s in starts]
    if len(starts) != 1 or spans[0] is None or c.squeezed(code[starts[0] : spans[0][1]]) != c.squeezed(A_DEF):
        problems.append("A's definition, `a`, is not once and exactly as reviewed")
    heads = [m.start() for m in re.finditer(r"\bfn\s+allocatable\s*\(", code)]
    if len(heads) != 1 or c.squeezed(code[heads[0] : code.find("{", heads[0])]) != c.squeezed(ALLOCATABLE_HEAD):
        problems.append("`allocatable`'s trusted promise is not once and exactly `r == self.a(frame as int)`")
    return problems
