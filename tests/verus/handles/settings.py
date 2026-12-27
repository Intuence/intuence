"""The handle table copy's own lists for `tests/verus/check.py` (TASKS item 382), which
`check.py`'s `load_settings` reads: the closed list, the trusted-only list, the functions that must
be verified, and the texts the trust rests on, compared as reviewed (`pinned`)."""

import re

# What Verus does not prove, each with its kind and its reason: the closed list (TASKS item 382's
# specification, section 2, accepted by the coordinating session on 2026-12-17 under owner items 440
# and 571).
CLOSED = {
    "index": (
        "external_body",
        "intuence_frame::nospec::index, another crate's function whose Fence form is assembly on the "
        "target: its specification is Some(i) exactly when i < len (assumption 2(b)), and a host "
        "test checks the real function in both of its forms against it",
    ),
}

# No item is marked trusted only because a trusted item names it: `index`'s promise names nothing
# of the copy's.
TRUSTED_ONLY = {}

# The functions that must be verified (the specification, section 3).
REQUIRED = [
    "split",
    "join",
    "new",
    "len",
    "is_empty",
    "free_slots",
    "reserve",
    "ensure_free_room",
    "insert",
    "get",
    "remove",
    "check_all",
    "take_all",
    "duplicate",
    # TASKS item 246: handles set aside for a start, and rights taken away.
    "empty",
    "kept",
    "put_back",
    "remove_aside",
    "named",
    "take_rights",
    "keep",
    "set_aside",
]

# The two texts the trust rests on, each compared with its whitespace taken out:
# - `nospec::index`'s trusted promise, which says nothing but its answer on the right path;
INDEX_HEAD = (
    "pub fn index(i: usize, len: usize) -> (r: Option<usize>) ensures i < len ==> r == Some(i), "
    "i >= len ==> r is None,"
)
# - and the `Typed` trait, whose promise is the assumption 2(a): `object_type` answers `spec_type`,
#   a function of the object alone. A check over every kernel implementation guards it.
TYPED = (
    "pub trait Typed { spec fn spec_type(&self) -> u32; fn object_type(&self) -> (r: u32) "
    "ensures r == self.spec_type(), ; }"
)


def pinned(code, c):
    """Why the texts the trust rests on are not exactly the reviewed ones: nothing, if they are."""
    problems = []
    heads = [m.start() for m in re.finditer(r"\bpub\s+fn\s+index\s*\(", code)]
    if len(heads) != 1 or c.squeezed(code[heads[0] : code.find("{", heads[0])]) != c.squeezed(INDEX_HEAD):
        at = ", ".join(f"line {c.line_of(code, h)}" for h in heads) or "nowhere"
        problems.append(f"`nospec::index`'s trusted promise is not once and exactly as reviewed ({at})")
    starts = [m.start() for m in re.finditer(r"\bpub\s+trait\s+Typed\s*\{", code)]
    spans = [c.body_span(code, s) for s in starts]
    if len(starts) != 1 or spans[0] is None or c.squeezed(code[starts[0] : spans[0][1]]) != c.squeezed(TYPED):
        at = ", ".join(f"line {c.line_of(code, s)}" for s in starts) or "nowhere"
        problems.append(f"the `Typed` trait, assumption 2(a), is not once and exactly as reviewed ({at})")
    if re.search(r"\btrait\s+(?!Typed\b)\w+", code):
        problems.append("a trait other than `Typed`, whose promises would be assumptions too")
    return problems
