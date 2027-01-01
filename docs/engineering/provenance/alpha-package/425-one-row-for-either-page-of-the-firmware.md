# TASKS items 425 and 444: one row that is right for either page of the firmware

- **Files:** `src/START-HERE.txt`, `src/start.sh` and `src/start.cmd`: the row on what an early key brings; `src/launcher.rs`: the row's
  test, and `no_text_tells_of_one_esc_at_a_page_of_the_firmware_s`, new; `tests/start_script.rs`: three tests that ask for the row
- **Authoring agent or contributor:** the coordinating session (Claude Opus 5.6), 2027-01-01. The words are the HCI Architect's (an AI
  session)
- **Applicable specifications:** none
- **Architecture decision:** the Founder session's, 2027-01-01 (owner items 440 and 615)
- **Source dependencies:** unchanged
- **Toolchain requirements:** unchanged
- **Code review:** No person has reviewed this change
- **Licensing status:** unchanged
- **Test evidence:** on the development Mac, 2027-01-01, 19:08Z to 19:12Z. The formatter and Clippy named nothing, and all 187 tests of the
  package passed. Four planted faults were each caught by exactly the tests named beforehand: the old row in `start.sh` in a window, the
  same before a full screen, the old row in `start.cmd`, and one Esc told of in `START-HERE.txt` beside the right advice. Only the new test
  saw the last one
- **Known external firmware/data dependencies:** unchanged
- **Open-source references consulted (§3):** none

## Narrative

**What was wrong.** A key that comes too early can open a page of the firmware's, which stays. The row in both start files said: "If a blue
list of boot devices comes, press Esc once, and the start goes on." That is right for the list of QEMU 11.2.0's own firmware and of
Ubuntu's. On 2027-01-01 a run with Debian 13's QEMU 10.0.13 and its firmware showed another page, which that firmware calls "UiApp" (run
53178215868, on a branch that is never merged). One more Esc, or Enter, didn't lead on there, and the system hadn't come after 60 seconds.
The same day a tool tried QEMU 11.1.3 with its own firmware on one Mac. An early Esc brought the firmware's setup page there, by the same
name, and neither key led on. So a tester would have stood before it with advice that doesn't help, on a Mac too.

**What the row says now:** "If settings or a list to choose from appear, close that window and start again." That helps on both pages, so
nobody has to tell them apart. Nothing is lost by it, since nobody has typed anything at that moment. Before a Mac's full screen it says
"leave as above", because the window has no button there. `START-HERE.txt` adds that a key came too early.

**What was left out on purpose.** No colour, since the list is blue and the setup page that was seen is light grey. And not "the firmware's
own page", since a tester can't tell whose page it is.

**The tests.** Each older test asks for the whole new row where it asked for the whole old one. `START-HERE.txt` has the advice in a
sentence of its own, and the test holds that whole sentence. The new test holds that none of the three files tells of one Esc, of a blue
list or of boot devices any more.

**What this does not show.** Nobody kept a picture of Debian's page, so it isn't known to look like the setup page that was seen with QEMU
11.1.3, though both firmwares give it one name. Nobody has looked at QEMU 11.1.0 on Windows. A firmware with a third kind of page would
need other words. And nobody has tried these words on a person. `ALPHA_SCREENS.md` lists which QEMU has which page.
