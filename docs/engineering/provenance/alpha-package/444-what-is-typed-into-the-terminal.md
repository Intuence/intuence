# TASKS item 444: what somebody types into the terminal while `start.sh` runs is no command afterwards

- **Files:** `src/start.sh`: what throws away the keys that came in, and where it is asked; `src/START-HERE.txt`: a sentence on it;
  `tests/start_script.rs`: five tests, and a wait that takes a question which changes what it asks
- **Authoring agent or contributor:** lane A (Claude Opus 5.6), 2026-12-31. The sentence is the HCI Architect's (an AI session)
- **Applicable specifications:** none. `stty` and `dd` are used as `start.sh` used other programs of the person's system before
- **Architecture decision:** TASKS item 444
- **Source dependencies:** unchanged
- **Toolchain requirements:** unchanged
- **Code review:** the coordinating session's (an AI session), on 2026-12-31. No person has reviewed it
- **Licensing status:** unchanged
- **Test evidence:** (macOS, 2026-12-31) the package's tests on the joined draft, 96, 4 and 85, all green, with the tests of TASKS items
  340, 443 and 475 as they were. Twelve planted faults in this part, each alone, all caught. Eleven were caught as forecast at once. One,
  that what was typed before the full screen's question answers it, was caught by another check of the same test than the forecast had
  named. With a right forecast it ran once more, and was caught as forecast. Four more endings came into the second of these tests
  afterwards, with a planted fault for each. All four were caught as forecast
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

Before Alpha 2 no program in the package asked anybody to type. Now one does. Somebody who clicks beside QEMU's window types into
the terminal instead, and the shell would have taken those words as commands once the start was over.

**So the start file throws them away before it ends,** at every end of a start in a terminal: after a result, after a stop without
one, and after Ctrl+C. It waits until nothing has come for a moment, and no longer than its bound, so that a held key can't keep a
start from ending. It puts the terminal's settings back.

**The question before a full screen is answered only by what comes after it.** What was typed before is thrown away there too.

**What is accepted with it:**

- Each start from a terminal takes about one second more.
- Lines that somebody pastes below `sh start.sh` are lost.
- What is typed after the prompt is the shell's, the second half of a long line among it.
- If the start is killed in that one second by a signal that it can't take (`kill -9`), dash may end as well.

**What no planted fault can show:** the question whether the input is a terminal, by itself. Without a terminal the next step
gives an error, and the function ends there too. One fault takes out all three questions at once.

**zsh asks the terminal to mark pasted text,** with a sequence of its own right behind each prompt. The tests leave out that one
sequence, once, and nothing else. A typed letter behind each shell's prompt is the control.

**Every ending of a start with a window has a typed test:** a result, a window that closes before one, Ctrl+C, a stop of the system before
its checks' last line and after it, a refusal of the loader, and a QEMU that ends with an error. The records are made up.

**On Windows nothing was changed, and `start.cmd`'s own last question does it.** That is its `pause`, "Press any key to continue". A try
on GitHub's Windows typed a whole line three seconds before the result, at a Command Prompt that was open before (run 52989083860, twenty
cases, lane C2's, with forms of the question in a pseudo console):

- With today's `pause` nothing of the line was left. It did not run, it did not stand in the prompt's history, and it did not answer the
  question.
- The controls: the same line ran where the question was left out, and `set /p` in the question's place got the whole of it. So the keys
  had arrived, and `pause` threw them away.
- Two of the twenty cases were red, 9 and 15. Both were forms of the question that were not taken, and in both a key that came where no
  question was waiting was thrown away.

**The limits on Windows, by name:**

- **The first key after the result answers the question,** as with every `pause`. That is accepted.
- **A window of its own,** as after a double click: nothing is claimed. An early line did not answer the question there either, but no
  control shows that early keys reach such a window. When it closes, no prompt is left in which words could run.
- **A start with `--headless` has no question.** A line that is typed at the prompt during such a start runs afterwards. The sentence in
  `START-HERE.txt` stands with the words on a window, and speaks of such starts alone.
- **After Ctrl+C, when Windows' own question is answered with yes,** Windows ends the file before its last question. Nobody has typed a
  line before that in a try.

**What this does not show.** The tests ask for bash, zsh and dash, and take those that a host has. No test types into `start.cmd` itself.
