# TASKS item 313: after a lost byte, Control, Alt and Delete still end the loan

- **Files:** `framekernel/src/ps2.rs`: `is_next_of_pause`, new, and `Decoder::feed`; `framekernel/src/keyboard.rs`: the
  chord's filter's own record, `filter_delete` and `escape`, both new, `write_key` and `chord_held`;
  `framekernel/src/keystroke.rs`: its text; and the host tests of the three
- **Authoring agent or contributor:** lane B (Claude Opus 5.6), 2026-12-25, from ADR-0022's Amendment 2
- **Applicable specifications:** unchanged. Pause's six bytes are those that the decoder already had
- **Architecture decision:** ADR-0022's Amendment 2: the filter's own record, the chord, the Delete that was pressed first, and
  Pause (I4, I5, KB5, KB11 and KB13)
- **Source dependencies:** unchanged
- **Toolchain requirements:** unchanged
- **Code review:** the coordinating session, an AI session, read the whole draft, the planted faults and the turn's script before
  the run, 2026-12-25. No person has reviewed it
- **Licensing status:** unchanged
- **Test evidence:** the crate's host tests, eight of them new, and twelve planted faults that they refuse. The narrative names them
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

**The filter's own record** holds the Control and Alt keys that are down. A press enters a key, and only its release takes it
out. The record of all keys, which the rule for repeats uses, is still cleared after a loss.

**`filter_delete`** decides about a Delete by three rules in order, which its comment gives. `escape` is the end of the loan as
`write_key` had it. It moved into a function of its own, and nothing in it changed.

**`is_next_of_pause`** says whether a byte is the next one of Pause. If it isn't, the decoder counts the sequence and reads the
byte as the first of the next key.

**The tests** go through every key and every byte of it that can be lost, then through each way to press and release Control, Alt
and Delete. Another one goes through every sequence of up to seven presses, releases, losses, and loans begun and ended. Three
tests of the core and of the interrupt's step held the old behaviour, and so did two of the decoder. They now hold the new one.

**The planted faults:** the core and the decoder as they were; a repeat that isn't a press; no end at a release; a loss that
clears the filter; a line for each repeat; the note asked first; the note left after an end at a release; a loss that forgets
nothing; a byte that breaks Pause off and is then dropped; one of Control and Alt that is enough; and a release that leaves its
key in the filter.
