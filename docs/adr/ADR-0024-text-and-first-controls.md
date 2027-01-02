# ADR-0024: Text and the first controls

| | |
|---|---|
| Status | **Accepted**, in two parts. **On 2026-12-22, decided by the Founder session under items 440 and 615** and recorded as item 616: T1 to T13. That is the answers to questions 1 to 6, as recommended, the choice of Noto Sans as the font (T2 (h)), and T9's rules. **On 2026-12-23, decided by the owner:** Unicode's licence for 25 files (T4) and the font's licence for 3 files (T2 (h)), both as item 625; and that the font's reader for Alpha 2 is written now from the published papers on the format (T2 (i)), as item 628. The owner knew that no lawyer has looked at any of it. **The nine questions for an attorney stay open** and are due before the first full release ("Open" 5). The yes covers these files, under these licences. Another file, another version of Unicode or other terms are a new question to the owner. A newer version of one of the three fonts, under the same licence and from the same place, goes to the Founder session before it is fetched. That rule on versions is the Founder session's. The owner can change any of these decisions. **What the acceptance does not do:** it confirms no fact. Each (A) stays until people have tried it, and each (C) until it is confirmed or corrected. T9's six figures and T2 (g)'s budget stay hypotheses until they are measured. The building lane may change one of T9's figures with a measurement and a line in this record. Nothing here is built. One rule in T7, the words and seven points in T12, and the tests X12 (a) to (c) came on 2026-12-23, decided by the Founder session under the same items. Written by one AI session, the HCI Architect. No person has reviewed it |
| Decides | Where the text engine runs; which font; the path from a text to pixels; what a text, a place in it and a control are, for a program; the first label, button and text field; the thin layer between a control and the screen; keyboard layouts; what Alpha 2's program does |
| Leaves | Which style of Arabic, until M8; colours, spacing and looks, which a design page gives; windows, focus between programs and pointers (M8); who may read another program's controls, and typing methods (item 588); the clipboard; undo |
| Requires | `CLAUDE.md` 7.13 §1 (roles 20, 61, 65 and 66), §3 to §5, §7, §10, §13, §18, §48 to §53, §58, §61, §72; ADR-0011 N3, N7, N8, Amendment 2 L4 and Amendment 4 T3 and T5; ADR-0021 G1 to G5, **and its Amendment 2**; ADR-0022 I1 to I7; items 457, 492, 583, 588, 597, 598, 599 and 604 |
| Performance cost | Unmeasured, owed: see "Cost". Ledger row CL85, and budget row B28 *(2027-01-01: first figures stand in both rows, from one Mac)* |
| Code | None changed. None lands before this record is on `main`. Letters and line breaks are TASKS item 441, the font's reader and its drawing TASKS item 442, the keyboard layouts and the first controls TASKS item 445, and the program TASKS item 444 |
| Evidence | Read at `main` `7a62af4f`, some of them in part: `ui/rendering/src/lib.rs`, `runtime/keys/src/lib.rs`, `runtime/rt/src/lib.rs`, `framekernel/src/text.rs`, `framekernel/src/editbuffer.rs`, `framekernel/src/display.rs`, `sdk/interfaces/system.kernel.iface`, `docs/spec/VIDL.md`, `docs/engineering/THREAT_MODEL_SYSTEM.md`, and the ADRs above. Items 574 to 613 were read in a draft of the decision sheet, and items 615 and 616 in the Founder session's own note of 2026-12-22; the sheet on `main` has them all since 2026-12-23 |

**Two marks.** **(A)** is an assumption that nobody has tried with people; no usability test has been run. **(C)** is a fact about a published standard that I state from general knowledge and nobody has checked for this draft. Four are left (three in "Open", one in T12). The Chief Researcher has the list of the first four. Each stays until it is confirmed or corrected: the acceptance confirms no fact. What they have read has lost its mark. It rests on their ledger, `docs/research/2026-12-22-fonts-and-unicode-data.md`, at commits `b35807de`, `30da8d3c`, `ac848d6a` and `b5451d70`, which lands with this record. I read its sections 2 to 7, their own summaries of section 1 and of the third commit, and what the fourth changed, and none of the sources myself. They opened no font and no data file.

## In short

- **The text engine is a library inside each program,** not a service. A bad font can then harm only the program that opened it.
- **The system's own words are always drawn in the system's own fonts.** A font can lie: it can draw "Cancel" for the letters of "Delete".
- **The font is Noto Sans,** unchanged, one file for Alpha 2. Its family covers Hindi, Telugu and Arabic too.
- **Alpha 2 builds English only.** But a control never counts characters, never adds up letter widths, and never says "left" where it means "start". So Hindi, Telugu and Arabic add rules, data and fonts later, and change no control.
- **Every control has a role, a name and a state from its first line of code,** and one without a name cannot be made.
- **A control sees one thin layer:** something to draw on, and a stream of events. Today that is the lent screen. At M8 it is a window.
- **Alpha 2's program** has the screen to itself, keeps nothing, holds no right but the screen's and the keyboard's, and ends with Esc.

## Context

**What exists.** The kernel hands keys to one program (ADR-0022) and lends it the screen (ADR-0021). A renderer fills and blends rectangles in a program's memory (`ui/rendering`). A library turns a key into at most one character on the US layout, and remembers nothing (`runtime/keys`). Two pieces of a text engine sit in the kernel's source, tested on the development computer only: a UTF-8 decoder that says where bad bytes are, and an editing buffer that counts Unicode characters (`text.rs`, `editbuffer.rs`; rows S51-01 and S51-15).

**What does not.** No program can show a letter. There is no font, no Unicode data beyond the compiler's own, no control and no allocator for a program (`runtime/rt`: "No allocator").

**Why one record.** Item 492 asks for one. Text and controls also share their most expensive mistakes: a text field that counts characters is wrong in Hindi, and one that thinks in left and right is wrong in Arabic. Both faults are invisible in English.

## Decisions

### T1. The text engine is a library inside each program (question 1)

It is a plain library in ADR-0011 N8's first row: a function call, in the program's own process, with the program's own rights. It holds no `unsafe` code, no global state and no allocator: the program gives it working memory, so what it can use up is fixed by its caller.

**What goes wrong in each place,** since a font and a text are both untrusted input:

| | A library in each program | One service for everybody | A helper process for each program |
|---|---|---|---|
| **A fault stops it** | That program ends | Every window loses its text until the service is back | That program loses its text for a moment |
| **A bad font takes it over** | It gets what that one program may do | It gets the text of every program, and so what people type | It gets the text of that one program |
| **Endless work** (T9 bounds it in every case) | That program stops answering | Everybody waits | That program waits |
| **What each text costs** | A function call | A round trip through the kernel. Budget row B12's model counts 6 system calls and 2 switches between processes for one | The same, and one more process for each program |

- **What "a bad font takes it over" means here.** The engine is Rust without `unsafe`, so a bad font should give a refusal or, at worst, end the program. The row says what is lost if that is ever wrong.
- **The compositor, the login and the prompt for a password use the same library.** So they never open a font that a program or a document brought (T2), and they treat every text from outside as T3 (d) says.
- **Many programs, one font.** Later, all programs can map one read-only copy of a font's bytes (ADR-0005's memory objects). That saves memory and changes no interface here.

### T2. Fonts: the system's own, and what may be drawn in them (question 2)

- **(a) A system font comes with the release and is covered by its signature.** In Alpha 2 the font's bytes are read-only data inside the program's own signed file. An interface that lists the system's fonts comes later.
- **(b) The system's own words are drawn only in system fonts:** a control's name, a menu, a file's name, a prompt. No document can change that. The rule binds the system's own programs. A library cannot stop another program from drawing what it likes in its own window.
- **(c) There are two kinds of font, and a control takes only the first.** A **system font** comes from the release's own list, by name. An **opened font** is made from any bytes. In this version only the engine's own tests open one. A control that is given an opened font does not compile, or refuses it. When documents bring fonts of their own, such a font is used inside that document's text and nowhere else. How a program opens it safely, for example in a helper process with no rights, is decided then.
- **(d) The small programs inside a font are not run.** Many fonts carry instructions for fitting letters to a pixel grid ("hinting"). Running them needs an interpreter that reads untrusted code, for a gain that grows smaller as screens get finer (A). OpenType's own chapter on these fonts says that they may be used without the instructions, with good results where the pixels are fine enough. Only outlines and tables are read, and the file chosen in (h) has no such instructions.
- **(e) What a system font must have:** a licence that lets us ship it; outlines in one simple form, one file for each weight; Latin now, and a family that also covers Devanagari, Telugu and Arabic, or matched fonts that do (item 492); kerning and marks in its own tables; and l, I and 1, and O and 0, that a reader can tell apart. That last one is a **must** wherever a file's name or a password is shown, and a **should** everywhere else (A). No font may be taken from Unicode's own documents, its code charts included: its terms forbid that.
- **(f) A letter that no font has is drawn as an empty box,** one for each letter the reader would see. It is never left out silently.
- **(g) The font's size has a budget: 1 MiB for Alpha 2,** a hypothesis. The font travels inside the program's signed file. The boot loader reads, checks and hashes every byte of such a file before it runs, and each program has its own copy of the font on the disk and in memory. What that could add to the program's start:

| Font | Under QEMU's software processor, on the development Mac | In a virtual machine on two of GitHub's server processors |
|---|---|---|
| 256 KiB | 14 ms | 3 ms |
| 1 MiB | 55 ms | 10 to 12 ms |
| 4 MiB | 220 ms | 40 to 46 ms |
| 16 MiB | 870 to 880 ms | 160 to 185 ms |

- **These are worked out, not measured.** They take the boot loader's figures for reading, checking and hashing its first program (ledger rows CL3 and CL68) for each byte, and assume the same work for this one. Alpha 2's program will be started by another part, the Loader Service, which does not exist yet. The figures claim nothing about a real computer.
- **Then each 4 KiB of the font that is used costs once more,** at its first use: 76 µs under the software processor, and 35 to 40 µs in the virtual machines (measured on another file, row CL66). The parts of a font that nobody looks at cost nothing here.
- **The lane that builds the font's reader measures it,** with its first font and without one, and writes it into row CL85.
- **The chosen file is well inside the budget.** At 431.4 kB it would add about 22 ms under the software processor, and 4 to 5 ms in the virtual machines, by the same sums. So Alpha 2 needs no cut-down font. The four files that cover Latin, Devanagari, Telugu and Arabic come to 923 kB together, which is still inside it.

**(h) The font is Noto Sans (question 8).** The Founder session chose it, as the Chief Researcher and I recommended. The owner accepted its licence on 2026-12-23 (item 625), for three files: English, Hindi and Telugu. The first is fetched when the work on the font's reader starts, by the rules in T4, and the other two with their languages, in the version of that day.

| Family | Latin | Devanagari | Telugu | Arabic | May a changed file keep its name? |
|---|---|---|---|---|---|
| **Noto** | Yes | Yes | Yes | Yes | Yes |
| IBM Plex | Yes | Yes | **No** | Yes | No |
| Anek | Yes | Yes | Yes | **No** | Yes |
| SIL's Annapurna and Scheherazade | Not read | Yes | **No** | Yes | No |

- **All four are under the SIL Open Font License 1.1,** which lets a system carry a font, if its copyright notice and the licence go with every copy. A font stays under that licence, changed or not. It never comes under the project's own, and it may not be sold alone.
- **For Alpha 2, one file:** `NotoSans-Regular.ttf`, version 2.015, the build without instructions ("unhinted"), 431.4 kB as listed. It has one kind of outline and one weight, so the reader stays small. A heading is drawn larger, not bolder.
- **Unchanged.** Then the project makes no new version of the font, and the question whether a changed one may be called Noto (the ledger's A-7) does not arise.
- **Later, with their languages:** Noto Sans Devanagari and Noto Sans Telugu. Those files hold no Latin letters, so an English word in a Hindi line comes from Noto Sans. T4's list of fonts is made for that.
- **Arabic's style,** plain (Noto Sans Arabic) or in the manner of books (Noto Naskh Arabic), is chosen at M8 with people who read Arabic. Nothing before that depends on it.
- **The "should" of (e) may not be met:** I believe that its capital I and its small l look nearly alike (C). Alpha 2 shows no file name and no password, so the "must" does not apply to it. When the file is opened, the first thing to look for is a second capital I, with bars. A public report of 2016 speaks of bars on the capital I in some version of this font. Whether version 2.015 has them, nobody has seen. If it has none, the places that show file names and passwords need a second font before they are built. Noto Sans Mono, from the same family, is the first to look at (395.3 kB). Nobody has seen yet whether its letters differ more, and a search of the issue titles of Noto's Latin fonts found nothing about it.
- **The licence's text** goes into the package's notices, and the file's origin, version and SHA-256 into the provenance record. On the day of the download the version is checked again.
- **What nobody has seen yet:** the inside of the file. Whether it carries kerning and the places for accents is read first, when the work on the font's reader starts. If it has none, Alpha 2 shows English without kerning, and this record says so.

**(i) What the font formats' own papers ask, and what the owner decided.** OpenType 1.9.1, of May 2024, is the newest text that could be read. The repository quotes none of these papers. **On 2026-12-23 the owner decided that the font's reader for Alpha 2 is written from these published descriptions now, and that a lawyer is asked before the first full release** (item 628). The owner was told this first:

- Microsoft's pages are offered for personal and non-commercial use. It is not clear whether that limits software written with their help (A-5).
- Apple's older manual on the same outlines keeps all rights in what it describes. No page that was searched named a patent, and nobody knows whether one still applies (A-6).
- If a lawyer says no later, that part has to be written again, and the copies that are already published still hold it.

**The Founder session set two conditions for the reader, on the same day:**

1. **It is a crate of its own behind a small interface,** so that it can be replaced without touching the rest.
2. **Its provenance entry lists each page that was read,** with its address, the date and its terms. Nothing is copied: no text, no table as it stands, no sample code. Apple's manual is read only where Microsoft's pages leave a gap, and the entry names the gap.

**The same format is also an ISO standard,** ISO/IEC 14496-22, the Open Font Format. Microsoft's page says that ISO gives its current editions away free of charge. Nobody could confirm that: ISO's own site refuses automated reading, so its terms are not known either. A person can read them in a browser, at the list that Microsoft's page points to (`standards.iso.org/ittf/PubliclyAvailableStandards/`). If they are clearer, the reader can be written from that text, and A-5 may fall away.

### T3. What a text is (question 4)

Every text that a program gives to a control, a name included, is one record:

| Part | What it says |
|---|---|
| **The words** | UTF-8. Bytes that are not UTF-8 are shown as U+FFFD, the replacement sign, by the rule `text.rs` has already. What was read is not changed (c) |
| **The language of each part** | One or more parts, in order, that cover the text: where each begins, and its language as a standard tag such as `en`, `hi` or `te`, or "not known" |
| **Where each part comes from** | "From outside", unless the program says "my own words" (d) |
| **The direction** | "Left to right", "right to left", or "from the words themselves", which takes it from the first letter that has a direction, and is "left to right" if there is none (UAX #9, rules P2 and P3) |

- **(a) "Not known" is an honest answer,** for example for a file's name. It is drawn by its script's ordinary rules, and a screen reader reads it in the person's own language. A program may not guess.
- **(b) A sentence with a word in another language** is one text with three parts, never three texts glued together (`INTERACTION.md` principle 7).
- **(c) A text is never changed behind a person's back.** What was typed or read is kept byte for byte. Normalization is used to compare and to find, and never to rewrite.
- **(d) Every part counts as coming from outside, unless the program says that it is its own words.** Outside means a file's name, another program's name, a line from a network, or what somebody typed.
  - **What happens to a part from outside:** its hidden and direction-changing characters are shown as signs, and it cannot reorder the words around it. It cannot start a new line in a label. A text field never cuts its value. Otherwise a file called `photo`, a hidden mark and `gpj.program` could look like a picture.
  - **Forgetting is harmless.** A program that says nothing gets the careful treatment for its own words too. In plain English they look the same, so nobody may notice, and nothing is lost.
  - **"My own words" can be made only from a constant,** fixed when the program was compiled: from words written in its source, and later from a message's number in the program's own signed translations. It is never made from a text. In Rust the type `&'static str` is not enough, because a text that was read at run time can have that type too. So the library takes a literal, for example through a macro.
  - **The mark ends at the program's edge.** Whoever receives a text from another program treats all of it as from outside, whatever the text says about itself. That holds for the compositor, a screen reader and every service.
  - **Nothing joins across the edge between own and outside words:** no letter, no accent, no ligature and no order. Otherwise a name that begins with a loose accent would change the last letter of the question before it: UAX #29's rule GB9 joins the two. An accent with no letter before it in its own part is shown with a sign.
  - **It goes by part, not by text.** In "Delete *name*?" the question is the program's own and the name is not.
  - **One exception for spelling:** Hindi and Telugu use two invisible joining characters inside words. Where their rules allow one, no sign is shown. Anywhere else it is.
  - **"Hidden" is a list, by Unicode's own names:** the categories Cc (control), Zl and Zp (line and paragraph ends), Cf (format, with the direction and joining characters) and Zs (spaces) without the ordinary space; and what has the property Default_Ignorable_Code_Point or Variation_Selector, or is in the block Tags.
    - **Not a character at all:** unassigned and private characters are shown as a box, as any letter that the font lacks. **The exception, since 2026-12-24 (TASKS item 441): the places that Unicode keeps free for hidden characters are shown as a sign.** They have the property Default_Ignorable_Code_Point already, so a later version of Unicode that puts a hidden character there changes nothing here. Half of a pair (Cs) cannot stand in UTF-8, so it becomes U+FFFD.
    - **Checked on 2026-12-24 (TASKS item 441): Default_Ignorable_Code_Point covers the variation selectors.** The head of `DerivedCoreProperties.txt`, in version 18.0.0, names Variation_Selector among the parts of that property. All 260 characters that are called a variation selector in `UnicodeData.txt` have it. So they need no file beyond the 25 (T4), and nobody fetches `PropList.txt`.
    - **Settled on 2026-12-24, with no further file (TASKS item 441; decided by the Founder session, owner items 440 and 615, after the Chief Security Architect, an AI session, had read the plan).** Two kinds of characters were left to be told apart.
      - **13 format characters are visible and get no sign:** U+0600 to U+0605, U+06DD, U+070F, U+0890, U+0891, U+08E2, U+110BD and U+110CD. They stand with numbers or words in Arabic, Syriac and Kaithi. The head of `DerivedCoreProperties.txt` (version 18.0.0) leaves out such format characters because they "should be visible". The tool that writes the list names them by number, and stops unless two of Unicode's files give the same 13. So no later version takes a sign away without a decision.
      - **Characters that look blank and are in no group of the list** need no line in it. By T9 an empty drawing is a box, except for a space and for what the engine itself leaves undrawn. So the empty Braille pattern U+2800 is a box wherever the font draws it empty.
    - **What a sign is, and which characters keep their power. Note of 2026-12-24 (TASKS item 441; decided by the Founder session, owner items 440 and 615, after the Chief Security Architect, an AI session, had read the plan).**
      - **One sign stands for one hidden character.** For the rules on letters and lines it stands there as U+FFFD does. By itself it is one letter: the cursor goes over it, and Backspace removes that character alone. Two things make a longer letter of it, as of any other: an accent or another mark after it stands on it, and a character that reaches over the next one, such as the 13 above, takes it into its own letter (UAX #29, rule GB9b). The sign is still drawn, and Backspace then removes the whole letter. No other letter before it joins with it. The text keeps its bytes (c). (Since 2026-12-24 there are two exceptions, both in T9's notes of that day: a letter that is too long or too wide, and a letter with a sign that can't be drawn whole.)
      - **Only a line feed can end a line, and only in a field of many lines.** Everywhere else it is a sign. Every other control character always is one, a tab and a carriage return too. So are U+2028 and U+2029. A name cannot steer its line breaks with a character that nobody sees.
      - **A text of which nothing more is said comes from outside, and no character in it ends a line.** It still wraps where it is too long. Only a field of many lines asks for the other kind, by its name. The calls that show no signs can't be reached from outside the engine.
      - **A program's own words** hold no control character: `own!` does not build with one. The engine has no kind of its own for them until the first other language, so they get the same careful treatment.
      - **There is no typed tab.** The Tab key types nothing (T7). What a tab becomes in a text that comes from a file or from the clipboard is decided with the step that brings one in, together with the line ends of files from Windows. In a name or a label it stays a sign for good.
      - **The joiners of Hindi and Telugu:** the exception above comes in the same change as the first font for either language, and never later. Until then every joiner from outside is a sign.
      - **Special spaces** are ordinary writing in some languages. They are decided with each language that writes with them. Until then each is a sign.
  - **Decided with the first screen that shows a name from outside,** which Alpha 2 is not: how a person sees where the outside words begin and end, and how a long name is shortened. A file's name is never cut at its end, since that would hide its `.program`. In a question that deletes something or gives a right, the name is shown whole.
    - **Note of 2026-12-23 to T3 (TASKS item 442; decided by the Founder session, owner items 440 and 615).** One more thing in the list "Decided with the first screen that shows a name from outside": how the drawing of a part from outside is kept off the program's own words. In "Delete *name*?" both share one box, and a name with many accents, each on the one before, could climb over the question.
    - **Note of 2026-12-24 to T3 (TASKS item 441; decided by the Founder session, owner items 440 and 615, after the Chief Security Architect, an AI session, had read the plan).** Three more things in the same list:
      - ordinary spaces that push a name's end out of sight, as in `photo.jpg`, 200 spaces and `.program`;
      - two names that differ in one space at the end alone;
      - a name whose last character reaches over its right-hand edge. An Arabic number sign there would take the program's own "?" behind it into its letter (UAX #29, rule GB9b). "Nothing joins across the edge" covers it, and the test needs both edges.
    - **Note of 2026-12-24 to T3 (TASKS item 445; decided by the Founder session, owner items 440 and 615, in the words of the Chief Security Architect, an AI session).** Two more things in the same list:
      - a name in which a sign stands for a whole letter, or in which letters are boxes, because of a limit or because the font has no drawing for them (T9). Such a name isn't shown whole, so a question that deletes something or gives a right needs another way to say which one it means. An Arabic number sign takes the next character into its letter (UAX #29, rule GB9b), so a letter that everybody could read may be inside that sign.
      - a name can hold a character that looks like the sign or like the box, such as U+25A0 or U+25A1, where a font draws them. The release's Noto Sans Regular has neither.
  - **What the mark does not do:** it protects an honest program from a hostile text. It does not protect a person from a program that lies in its own window.

### T4. The path from a text to pixels

One engine, one order. The right-hand column is what must hold from the first line, so that a later script changes nothing outside the engine.

| | Step | Alpha 2 builds, for English | What keeps the other scripts open |
|---|---|---|---|
| 1 | **Normalization** (UAX #15, revision 58) | Nothing: later, see below | Used to compare and find only (T3 (c)) |
| 2 | **Letters as a reader sees them** (UAX #29, revision 49) | All of it, for every script: the rules and data are the same work | It is the one unit for the cursor, for deleting and for selecting. क्षि is one letter, and so is క్ష: rule GB9c holds the joined consonants of Hindi and Telugu together. The invisible character that keeps two consonants apart (U+200C) makes them two letters |
| 3 | **Words** (UAX #29, revision 49) | Nothing: Alpha 3 | "By a word" has its place in the call that moves a position (T5). Until it is built, that answers "not supported" |
| 4 | **Direction** (UAX #9, revision 52) | One run, from left to right | A line is always a list of runs, each with a direction, in the order the eye meets them |
| 5 | **Scripts** (UAX #24, revision 41) | Nothing: each run says "Latin" or "not known" | A run has one script, one language, one direction and one font |
| 6 | **Choosing a font** | One font. A letter it lacks is a box | The caller gives a list of fonts. A whole letter comes from one font, never its mark from another |
| 7 | **Shaping:** from letters to the font's drawings | The font's plain drawings, kerning, and marks over Latin letters | One letter can give several drawings, several letters one drawing, and each has a place sideways and up. Every drawing says which letter it belongs to |
| 8 | **Breaking lines** (UAX #14, revision 57) | All of it, for every script whose rules are in Unicode's data | Widths are measured on shaped text only. A line never breaks inside a letter. Thai, Lao, Khmer and similar scripts need rules of their own language, often a word list. They are not planned, and break at spaces only |
| 9 | **Drawing** | Outlines filled in shades of grey, in whole-number arithmetic | Nothing here knows a script |

**When each of the first steps is built, and line breaks with them.** The sizes are estimates, not promises, in the batches of `AFTER_THE_ALPHA.md`, which gives normalization, letters, words and line breaks 2 to 3 batches together. How I split them is my own guess.

| Step | Can it come later without changing an interface? | When it is built | Size |
|---|---|---|---|
| Letters | Yes, strictly: the calls stay the same, and for the ASCII that Alpha 2 types every sign is a letter | **Alpha 2.** Backspace, the places in a text and the line breaks all ask it, so without it each would be tested against a stand-in | ½ to 1, with the tool that writes the tables |
| Line breaks | Yes | **Alpha 2.** Long lines wrap on its screen | ½ to 1 |
| Words | Yes: "by a word" answers "not supported" until then | **Alpha 3,** for Control with an arrow | ½ |
| Normalization | Yes: no call takes or gives a normalized text | **When something first compares two texts:** a file's name, a search, or a password before it is hashed | ½ |
| Scripts | Yes: a run already has the place for it | **With Hindi and Telugu,** the first time one line needs two fonts | Under ½, not in the plan's 2 to 3 |
| Direction | Yes: a line is already a list of runs with directions | **M8, with Arabic,** as the plan says | 1 to 2, not in the plan's 2 to 3 |

- **I found one reason against waiting, and it does not hold for Alphas 2 and 3.** Some fonts have "é" only as one drawing, so the engine may have to join "e" and its accent to find it (C). The US layout types neither. If the chosen font needs it, that small part comes with the first layout that types accents. TASKS item 447 counted where Noto Sans Regular has no rule for a letter and an accent: 8,530 of the 34,583 pairs that it could compare with the development Mac's engine (`docs/engineering/provenance/intuence-font/447-second-reader.md`).
- **One reason to be careful:** passwords must be normalized the same way for ever, or a person is locked out after an update. So the design for storing passwords, which comes before Alpha 4, says whether it needs this step.
- **What it saves Alpha 2:** about one batch.
- **What it changes in the plan the owner approved (item 605):** one line of `ALPHA_PLAN.md`. Unicode's rules for words move from Alpha 2 to Alpha 3. The Founder session decided this, because it is order inside an approved plan and can be turned back at no cost before Alpha 2 is built. The owner is told of it by name. The line changes in the pull request that carries this record. `AFTER_THE_ALPHA.md`, task 2, is split the same way.

**What holds for every step:**

- **What Alpha 2 cannot do, it says.** For a text in Arabic it gives boxes, and an answer that so many letters could not be drawn. It never shows Arabic letters unjoined or in the wrong order as if that were right.
  - *Note of 2026-12-24 (TASKS item 445; decided by the Founder session, owner items 440 and 615):* this holds for every writing whose letters join, change places or run from right to left, Hindi and Telugu among them. The release's Noto Sans Regular has no letters of such a writing, so they are boxes. A test with the font fails if that changes. A font that has them comes into a release only together with the rules that set them. The answer on how many letters could not be drawn comes with the first text from outside, because part of it is known only when a letter's outline is read. Until then a control shows only the release's own words and what its keyboard layouts can type, and a test holds that the font has a drawing for each of those letters.
- **Whole numbers only, no fractions of the processor's own kind.** The same text then gives the same pixels on every computer, so a picture made on the development computer can be compared bit for bit with the one on QEMU's screen. The renderer's first frame is already checked so (ADR-0021, U3).
- **Shades of grey only.** Coloured edges, which some systems use to sharpen letters, depend on the order of colours inside the screen's pixels, which nothing here can read.
- **One version of Unicode's data,** 18.0.0, announced on 2026-09-16, in tables that a host tool writes from Unicode's files, each file named by its SHA-256. The engine asks the compiler's own tables for nothing, so a new compiler cannot change where a line breaks. Each version can change where a line or a letter ends: 18.0 changed rules for both.
- **Which files:** letters and line breaks read six, about 3.8 MB as listed, and two test files, about 3.1 MB. The other steps bring theirs when they are built. Direction is the largest, with about 14.4 MB, nearly all of it tests. The exact list for every step, 25 files and about 26 MB, stands in `docs/engineering/DATA_AND_FONT_INVENTORY.md`, with the three fonts. Each file's address, date and SHA-256 are entered there when it is fetched.

#### Unicode's terms, and what they ask of this work

The Chief Researcher read them on 2026-12-22. This is not legal advice, and no lawyer has looked at them. Four questions for an attorney on these terms are in the ledger (A-1 to A-4).

- **The licence** (Unicode License v3) lets us use, change, publish and sell the data and the test files. It asks that its notice goes with every copy, or into the papers that come with it.
- **So each written table names that licence in its first lines** (`Unicode-3.0`). The full notice goes into the third-party notices of the repository and of every image or program file that holds a table. The rest of the engine stays under the project's own licence. Rust's library does the same with its Unicode tables. The repository already carries this licence for them, with the alpha's notices, but only for them. Our tables get an entry of their own, with the text as it stands on the day of the download.
- **The licence says that downloading the files is accepting it.** No session accepts terms. **The owner accepted it on 2026-12-23** (item 625), knowing that no lawyer has looked at it. They saw the Founder session's summary, with "25 files, about 26 MB", and not the names. On the same day, after the yes, the owner was sent the list of names. The list of names is this session's, and nobody fetches a file that is not on it without a new question to the owner.
- **How files are fetched,** by the Founder session's rules of that day, which hold for the font too: each group only when its work starts; one session, once, and one file at a time; the licence's text first. If that is not Unicode's version 3, or not version 1.1 for the font, it stops there. Alpha 2's eight files come together, when the work on letters starts. The font's address goes to the Founder session before the first request.
- **The annexes' own text may not be published.** The repository cites them and says things in its own words.
- **How we may say it:** "implements the Unicode® Standard", and never "supports Unicode". The logo is not used.
- **Where the files are kept:** in the repository, beside the tool, so that test X2 needs no network (the coordinating session's choice, on 2026-12-23, as I recommended). That is about 6.9 MB for Alpha 2, before compression. The font's file and its licence go there too, in a folder of their own. *A dated note (2026-12-31, TASKS item 442; decided by the Founder session, owner items 440 and 615):* the font's file and its licence lie in `assets/fonts/noto-sans/`, and not beside the tool. The program carries the font's bytes, and a program that ships should not take them from a tool's folder. Unicode's files stay beside the tool, which alone reads them.

### T5. What the engine gives to a control, and nothing else (question 4)

| Call | Gives |
|---|---|
| **System font** (a name from the release's list) | A system font. Controls take no other kind (T2 (c)) |
| **Open a font** (bytes) | An opened font, or a refusal with its reason |
| **Lay out** (a text, a list of fonts, a size, a width, working memory) | Lines, each with its runs; or "too long", "too much work" or "no room" |
| **Draw** (the lines, a canvas, a place, a colour) | Pixels, never outside the canvas it was given |
| **Where is this position?** | One line, one place on it, and a height: where the cursor is drawn |
| **What is at this point?** | The nearest position: for a click, later |
| **What covers these letters?** | A list of rectangles. In mixed directions a selection can be in pieces |
| **Move** (a position, by a letter, a word, a line, a line's end or the whole text; towards a side of the screen, or forwards or backwards in the text) | The next position |

- **(a) A position is a byte place in the text and a side.** The place is always at the edge of a letter. The side says whether it belongs to the letter before or the letter after. Two cases need it: the end of a line that wrapped, and the seam between Latin and Arabic words, where one place in the text is two places on the screen. Leaving the side out is invisible in English on one line, and adding it later would change every program that keeps a cursor.
- **(b) Bytes, not letters or characters.** What counts as one letter changes between versions of Unicode, so a count of letters saved today could point elsewhere after an update. A byte place cannot move while the text is the same. A place inside a letter is moved to its start. `editbuffer.rs` counts characters today, so it changes when it moves out of the kernel.
- **(c) What Backspace removes is one function of the engine.** It takes one whole letter, as `AFTER_THE_ALPHA.md` says. Whether a person who writes Hindi or Telugu expects the last sign alone to go is asked of them when those languages are built (A). The answer changes that function and no control.

**Note of 2026-12-24 to T5, on "Move", the call that moves a position (TASKS item 445; decided by the Founder session, owner items 440 and 615).** Alpha 2 doesn't have this call at all, by a word or in any other way, since no control in it moves its cursor: the field takes and removes words at its end alone. The call comes with the first control that moves the cursor, and "by a word" answers "not supported" there for as long as words aren't built.

### T6. A control is a node first, and a picture second (question 3)

Each control is a node in one tree. Drawing reads the node, a test reads the node, and a screen reader will read the node. So the three cannot disagree.

| Part of a node | What it holds |
|---|---|
| **Number** | Its own for as long as the program runs, and never used again |
| **Role** | `window`, `group`, `label`, `button` or `text field` |
| **Name** | A text (T3). Never empty, blank or made only of invisible characters |
| **Named by** | Instead of a name of its own: the label that names it. The words then exist once |
| **Help** | A second text, if one is needed |
| **Value** | A text field's words, and its selection as two positions |
| **States** | `can have the keyboard`, `has the keyboard`, `pressed`, `cannot be used now` (its help must say why), `read only`, `many lines`, `secret`, `say changes aloud` |
| **Actions** | `press`, `take the keyboard`, `replace words`, `select`, `bring into view` |
| **Place** | Its start, top, length and height, in units (T8) |
| **Children** | In reading order, which is also the order of the Tab key |

- **(a) No name, no control.** Making one without a name is refused, in the call that makes it. Grey words inside an empty field are help, and never a name.
- **(b) A key and an action run the same code.** "Press" from a test or, later, from a screen reader does exactly what Enter does.
- **(c) Changes are told once a turn,** in one numbered list: added, removed, changed (and what), the keyboard moved, words changed (where, how many bytes went, how many came). Whoever missed a number reads the tree again.
- **(d) Status lines,** such as "This page is full", are labels with `say changes aloud`. A person who cannot see them must hear them, and cannot if they are only drawn.
- **(e) A field for a secret cannot be made in this version.** The state has its place, and asking for it answers "not supported" until the compositor's own prompt exists (ADR-0022, condition KB6). When it can be made, its node says that it is secret and whether it is empty, and never its words or their number.
- **(f) Who may read the tree now: the program itself, and its tests.** Reading another program's tree, and acting on it, are two rights that come with the compositor (item 588).

### T7. The first label, button and text field, and their keys (question 3)

| Control | What it is | Its keys |
|---|---|---|
| **Label** | Words to read. It can name another control. It never takes the keyboard | None |
| **Button** | One action, with the action's name on it | Enter or Space presses it, at the key's press. A held key presses once: a repeat does nothing |
| **Text field** | One line or many. It has a cursor or a selection, and typing replaces the selection | See below |

**Between controls:** Tab goes to the next, Shift+Tab to the one before, and after the last comes the first. Tab never types anything, so no field can hold the keyboard fast. The control with the keyboard always shows it, by a line around it and not by colour alone. If that control goes away, the keyboard goes to the next one, never to nothing.

**In a text field:**

| Keys | What they do |
|---|---|
| Left, Right | One letter towards that side **of the screen,** in every script (A) |
| Control with Left or Right | One word, the same way |
| Up, Down | One line, keeping the place across as well as it can |
| Home, End | The start and the end of the line. In Arabic the start is on the right |
| Control with Home or End | The start and the end of the text |
| Shift with any of these | The same move, and the words between are selected |
| Control with A | All of the text |
| Backspace, Delete | The selection; or the letter before the cursor, or the one after |
| Enter | A new line in a field of many lines. In a field of one line, the program is told |
| Esc | Nothing in the field: the program decides (T12). While an accent waits for its letter, Esc clears the accent first (T11 (c)) |

- **"Left" stays left only here:** the Left and Right keys have arrows printed on them. Everything else says "start" and "end".
- **The cursor is steady.** It does not blink, so nothing flashes and no timer runs (A: that a steady line, two units thick, is easy to find).
- **A field shows whole lines only, and the line with the cursor is always one of them.** While lines before are out of view, no row at the field's end stays empty. That lines are out of view is said in words, by a label.
- **Not in this version, by name:** copy and paste, whose rule is the compositor's (§52); undo, which has room, because every change goes through "replace these words by those"; and dragging with a pointer.

### T8. Sizes are in units, and there are two scales (question 4)

- **(a) One unit is the pixel that WCAG measures with.** WCAG 2.2 takes it from CSS (Values and Units, Level 3): what 1/96 of an inch looks like at arm's length, about 28 inches. On a screen that is seen from further away, one unit is larger. So "a target of at least 24 by 24 units" and "text at 200%" (`INTERACTION.md` §5) can be tested as they are written.
- **(b) Two scales, in whole percent.** One is for everything. The other is for words only, from 100 to 200. The thin layer tells both to the program and says when they change.
- **(c) Who sets them now:** nothing can read a screen's real size yet, so the layer starts at 100 and 100: one unit is one pixel. Settings lets a person change them later. Tests use 125, 150 and 200.
- **(d) A scale that is not a whole number:** the edges of a box are rounded to pixels, and never its length. So two boxes that touch still touch, with no gap and no overlap. A line is never thinner than one pixel. Letters are drawn at their true size, not rounded.
- **(e) Inside, a length is a whole number of 64ths of a unit,** so no sum depends on how a processor rounds.

### T9. Limits, so that no font or text can use up a program

Each figure is a hypothesis, set before anything is measured (§53), and each is tested by going past it.

| What | Limit | Past it |
|---|---|---|
| A font's file | 4 MiB for the reader. T2 (g)'s budget for Alpha 2 is lower | Refused |
| Parts inside parts of one drawing | 8 deep | That drawing is a box |
| Points in one drawing | 10,000 | The same |
| Characters shaped as one letter | 64 | The rest is shown as letters of their own |
| Bytes laid out in one call | 65,536 | "Too long": the control lays out the part in view |
| Work in one call | A count of steps fixed by the length of the text, never by the clock | "Too much work": the text is shown in plain drawings, without the font's own rules |

**The careful treatment of outside words is never cut short.** It comes first (T3 (d)) and is not part of the work that is counted. Every fallback keeps it: the signs, the edges between parts, and the cut to the box. Otherwise a hostile text could make itself expensive and so switch its own treatment off.

**Nothing is drawn outside a control's box,** however many marks a letter carries. So a text cannot paint over the control beside it.

**Note of 2026-12-24 to T9 (TASKS item 445; decided by the Founder session, owner items 440 and 615). Where a line is cut.**

- **Above and below, each line is cut to its own height.** So a pile of accents can't paint over the line before it in the same control. The height comes from the font, rounded up to a whole unit, and it is the same for every line of one size.
- **Sideways, a line is cut to the inner edge of its control's box,** and not where its words begin and end. Some letters reach a little past their own place, and the control leaves room for that on both sides.
- **A test with the release's font holds** that no letter which the release's keyboard layouts can type, and no text of its own controls, loses anything at any of the four sides, at every size and scale that the release offers. When a language comes whose letters don't fit, that test fails, and the question is asked again.

**Note of 2026-12-23 to T9 (TASKS item 442; decided by the Founder session, owner items 440 and 615; the code comes with TASKS item 442).** Each figure is a hypothesis, as T9's others are.

| What | Limit | Past it |
|---|---|---|
| Parts in one drawing, counted in all | 256 | That drawing is a box |
| Lines in one drawing, once its curves are cut | 65,536, and never more than the program gives room for | The same |
| Work in one layout | A count of steps fixed by the length of the text, never by the clock | The letters stand side by side by their own widths, without kerning and without the font's places for accents. That takes no more than a fixed number of steps for each letter |
| Work in drawing | A count of steps for the call, and a smaller one for each letter, never by the clock. Reading the outline, cutting its curves and filling it all count in the same one | A letter for which too few steps are left is a box |

The last two rows take the place of T9's row "Work in one call". It said that a text past its limit is shown "in plain drawings". A plain drawing can cost as much as any other, so drawing needs a limit of its own.

**Three rules for what a font may do to a letter:**

- **An empty drawing is a box,** with two exceptions: a space, which is a character of the general category `Zs`; and a character that the engine itself leaves undrawn by T3 (d), such as a joiner where the spelling allows one. The engine names both. The font never does.
- **No letter's place lies on the one before it.** The place where the next letter goes never moves back, and each letter keeps at least half of its own width, whatever the kerning says. A letter whose own width is 0 is a box, and a box has a width of its own. The exceptions are an accent, which is a character of the category `Mn` or `Me`, and what the engine leaves undrawn.
- **Only an accent is drawn away from its place in the line.** Kerning changes how far away the next letter stands, and nothing else: its shifts to the side and up are left out. The font's rules for accents move only a character that is `Mn` or `Me`, whatever the font calls an accent.

**These rules hold a letter's place, and not what its drawing covers.** A font can still draw a letter outside its own width. Against a font that does so on purpose, only T2 (c) helps: a control takes the release's own fonts and no other. For the release's font, a test, which comes with the font, measures it once for every character that the engine can draw: how far each drawing reaches past its width and past the line's height, the narrowest width, and the most that any pair takes away. The figures stand in the test, so a new version of the font that changes them fails it.

**Note of 2026-12-24 to T9 (TASKS item 442; decided by the Founder session, owner items 440 and 615, after the release's font was measured).** Each figure is a hypothesis, as T9's others are.

| What | Limit | Past it |
|---|---|---|
| The size of a letter | 64 pixels to the em, after both of T8's scales | The size is refused when it is set, with an error of its own |
| Work in one layout | 32 steps for each byte of the text | As the note of 2026-12-23 says: the letters stand side by side by their own widths |

- **Why the size has a limit:** each place where an outline crosses a line of the filler takes room in the program's memory, and a larger letter has more of them. The program gives room for 10,000. Past a certain size some letters of a text would be boxes, and others would not. So the size is refused as a whole, before anything is drawn. With both scales at 200, a text of 16 units has just this size.
- **A size is never made smaller in silence.** Before a person can change a scale (T8 (c)), the scale for everything gets a highest value, and this limit rises until the largest words of the release's own controls fit with both scales at their highest. A host test comes with that change: the largest size in those controls, times both highest values, is within the limit. Until then X10 takes 200 for one scale at a time where a heading is drawn. Both at 200 with a heading is the test of the refusal.
- **What an accent is, in these rules:** a character of the category `Mn` or `Me` that is not hidden (T3 (d)'s list). A hidden character never reaches the font as an accent: it is shown as a sign or left undrawn, as T3 (d) says.
- **Rules of the font that are left out, for Alpha 2:** OpenType numbers its kinds of rules for placing from 1 to 9. The reader uses pairs (2), an accent on a letter (4) and an accent on an accent (6), also where a rule of kind 9 leads to one of them. It leaves out one drawing by itself (1), joined handwriting (3), an accent on joined letters (5), and the two kinds that look at the drawings around them (7 and 8). So the distance between some letters can differ from what the font's maker meant. No letter is lost by it. What it changes in the release's font is listed before the first release that is not an alpha.
- **A program draws the lines in view, and no more.** How many steps one call of drawing may take is decided once the time for each kind of step has been measured. It follows from the slowest kind, and not from the average. That time comes from the development Mac, so for a PC it is a hypothesis. The first boot with letters in it measures there again.
- **The test that comes with the font** draws each of its characters at 64 pixels, and none may be a box for lack of room. It also lays out the text that was found to take the most steps, and stays under the 32.

**Note of 2026-12-24 to T9 (TASKS item 445; decided by the Founder session, owner items 440 and 615, in the words of the Chief Security Architect, an AI session). A letter that is too long or too wide.** It takes the place of T9's row "Characters shaped as one letter".

| What | Limit | Past it |
|---|---|---|
| Characters in one letter | 64 | The whole letter is shown as one sign |
| How wide one letter is | A whole line | The same |

- **A letter that has more than 64 characters, or that is wider than a whole line, is shown as one sign.** Characters are counted on the text as it is shown. A whole line is the full width that the control gave, and not what is left of it: a letter that fits a whole line goes to the next one.
- **It is the sign of T3 (d).** One sign stands for more than one character only here and in the note on what drawing may cost. A letter holds at most one hidden character, and that one gets no sign of its own here.
- **No part of a sign lies outside its line.** In a line narrower than the sign, the sign is as narrow as the line.
- **Nothing else changes.** The text keeps its bytes. The letter stays one letter for the cursor and for Backspace, and the places where a line may end stay the same.

**Note of 2026-12-24 to T9 (TASKS item 445; decided by the Founder session, owner items 440 and 615). How a line stands when it is placed again.**

- **A space to which the font gives no width is a box,** as any letter without a width is.
- **A paragraph past its steps is marked in the record of each of its lines.** A line that is placed again for drawing, or to find the cursor, goes by that mark, and never by what it costs by itself.
- **A line placed by itself stands as it stood in its paragraph,** but for its last letter. That holds for a font in which no pair rule moves the second of its two drawings. The test that comes with the release's font holds that it has none.
- **A box that shows only when the outline is read,** for a drawing made of empty parts or a broken one, takes the place and the width of its letter.

**Note of 2026-12-24 to T9 (TASKS item 445; decided by the Founder session, owner items 440 and 615; the code comes with the drawing step). What drawing may cost.** Each figure is a hypothesis, as T9's others are.

| What | Limit | Past it |
|---|---|---|
| Drawing one letter, with its accents | 50,000 steps | The letter is a box |
| Drawing one line | A fixed count of steps: at least twice what the most costly line takes that the release's own program can draw | The letters that are left in this line are boxes |
| The picture of one letter | 192 by 128 pixels | A letter that is wider is a box. What lies above or below its line is cut there, and needs no room |

- **The limits guard against a drawing that costs too much, and never against a full page.** No letter of the release's font that its keyboard layouts can type, and none in the words of its own controls, ever becomes a box because of them. A host test holds that, over every size, every scale and every width of the screen that the release offers. Another holds that each character of the font, by itself, is drawn within the first and the third limit at 64 pixels.
- **The most costly line is worked out, and not looked for by trying:** from the steps and the least width of each letter that can be typed.
- **Each line counts by itself.** So what a line shows depends on that line alone, and never on what else was drawn with it.
- **In a line with more than one part (T3 (d)), each part counts by itself.** So a name that costs much can't turn the program's own words beside it into boxes, nor another name. It is built with the first text that has a part from outside. Alpha 2 has none beside its own words.
- **A letter is drawn whole, or it is a box.** If one of its drawings can't be drawn, the box takes the place and the width of the whole letter. If the letter holds a sign, wherever it stands in it, the whole letter is shown as one sign and not as a box. It stands at the letter's place, as wide as every sign, and the rest of the letter's width stays empty, so the letters after it stand where they stood. A character that the font lacks isn't such a case: it has had a box of its own since the line was laid out. So a letter of 64 characters or fewer can still be a box, because of the first limit.
- **All drawings of a letter are filled in one go.** What lies over each other counts once, in any order, and never darker than full. That is right only for a font in which all winding numbers that aren't 0, in all drawings with their parts put together, have the same sign, and the test that comes with the release's font holds that. Before anything is drawn with a font that isn't the release's own (T2 (c)), this is decided again. The limit of 65,536 straight lines and the room for 10,000 crossings, which the notes of 2026-12-23 and 2026-12-24 set, then count for the whole letter. Of those 10,000 places, 16 go to each row of pixels.
- **The picture is only as large as what is drawn in it,** up to 192 by 128 pixels: each pixel and each row of it costs steps, also an empty one.
- **Smoothness isn't kept with boxes.** If a picture takes too long, the program draws whole lines and goes on in its next turn, or drawn letters are kept.
- **If drawn letters are kept,** the store belongs to one program and is never shared, and a field for a secret doesn't use it. A kept letter counts as many steps as it did when it was drawn. So nothing looks different because of what was typed before.
- **What one letter took is told by no call.** A count of steps is given for a whole picture at most, and no program that a release carries prints or passes on a count for words that somebody typed.

The tests with the release's font that these notes name come with the font. Until then none of them is in the tree, and the requirement rows say so. *Since 2026-12-31 (TASKS item 442) they are in the tree, but for two that need the drawing step: that no typed letter loses anything at the four sides of its line, and that none becomes a box at any size, scale or width.*

### T10. One thin layer between a control and the screen (question 4)

A control knows two things about the world, and nothing else: a **canvas** to draw on, in units, cut to its own box; and a **stream of events**, in order, each with its time.

| Event | Sent in Alphas 2 and 3? |
|---|---|
| **Key:** the key's number, pressed, released or repeated, and the modifier keys (ADR-0022's fields) | Yes |
| **Words typed:** a string, from the layout. A control takes words from this event and never from a key | Yes |
| **Words being composed,** by a typing method, not final yet | No: its place is kept (item 588) |
| **Pointer:** where, which button, which pointer | No: its place is kept |
| **Keyboard gained, keyboard lost** | Yes |
| **New size, new scale** | At the start |
| **The screen is gone:** stop drawing, and treat every key as released | Yes: ADR-0022's `loan_ended` |
| **Please end** | No: its place is kept, for M8's close button |

- **Two layers now:** the lent screen and keyboard, and one on the development computer that draws into memory, for tests. **A third at M8:** a window. A control cannot tell which it has.
- **An event a control does not know is skipped,** and is never an error (item 583's rule).
- **The program draws in its own memory,** and the layer copies the changed rectangles to the screen. It never reads the screen back. A full picture of 1280 by 800 is 4,096,000 bytes.

**Note, 2026-12-23 (TASKS item 445; decided by the Founder session under items 440 and 615; the code comes with TASKS item 445).** Alpha 2's program tells a person two things that the table above has no event for. So there is one mark more and one event more:

- **A key event also says that keys were lost before it.** It is bit 0 of ADR-0022's `flags`. The kernel sets it on whatever event is read next, so it can stand on a key that was pressed, repeated or released, and it reaches the controls on each of them. *(2027-01-02, found by the HCI Architect session by reading the code: "read next" could mislead. It is the next event that the kernel takes in after the loss. The events that already wait, 64 at most, are read before it. The letting go of a key is such an event too. The code is unchanged.)*
- **One event more: the number pad is off.** It comes when a digit or the full stop of the number pad is pressed or held while Num Lock is off. Nothing is typed then.
- **Where keys were lost, an accent that waits for its letter (T11) is cleared first.** Its letter may be among the lost keys, and the accent would join the wrong one. That is one more thing for the list in T11 (c).

### T11. Keyboard layouts are a small machine with a memory (question 4)

Key events go in, and words come out. Today's `to_char` gives one character or none, and remembers nothing.

- **(a) One key gives none, one or several characters,** eight at most.
- **(b) A waiting key:** an accent waits for its letter. If the next key fits, one letter comes out. If it does not, both come out. Nothing typed is lost.
- **(c) What clears a waiting key without typing it:** Esc or Backspace, which then do nothing else; and an arrow, Tab, losing the keyboard, a new layout, or the end of the loan (A).
- **(d) Layers:** plain, Shift, the right Alt key, and both. Caps Lock acts on the keys that the layout marks as letters.
- **(e) With Control held, no words come out.** A shortcut goes by the Latin letter on the key, which each layout names, so that Control with A selects everything while a person writes Telugu too (A).
- **(f) A layout is data,** a table in the release, and not code. Nothing loads one from a file.
- **(g) The first layouts for Hindi and Telugu** are the ones India's own standard gives, called InScript: IS 16350:2016, from the Bureau of Indian Standards. **No free source with clear terms was found.** The Bureau's catalogue has download links, which nobody followed, so whether they need a sign-in, and on what terms, is not known. Other systems' layouts are not used. Until the owner has the standard and its terms allow this use, typing Hindi and Telugu answers "not supported". Showing them does not wait for it. The layouts are built with their languages (item 604).
- **(h) A made-up layout, used by tests only,** does what the US layout never does: one key with two characters, one that waits, and one layer. No person is offered it.

### T12. Alpha 2's program (question 5)

**What a tester sees,** drawn with labels, one text field that the heading names, and one label for the status. The words are first proposals (A):

> **Type something**
> This is a first test of typing. Your words appear below.
> The keys work as on a US keyboard. On others, some give another letter or sign.
> This program does not save what you type, and sends it nowhere.
> Never type a password here.
>
> (one row, empty until lines are out of view: "There is more above. It is not lost, but this version cannot move up to it.")
> (the field)
>
> Esc ends this program.

- **It starts after the checks,** with their result already in the record (item 598). It has the whole screen, and it is alone on it.
- **It starts only on a screen that shows the pages,** from 640 by 400 to 1280 by 800 pixels. On any other the record says why it did not start, before its last line, and the result does not ask for a report because of it.
- **The sentence about the US keyboard goes on the screen once a trial on a Mac has shown it true,** with a keyboard layout that is not the US one. It is true only if QEMU passes on which key was pressed, and not the letter that the key has on the person's own keyboard. **For Linux and Windows, QEMU's manual is enough, and the project's pages say that nobody has tried it there.** As the coordinating session read the manual on 2026-12-23, a PC with Linux or Windows does not normally need the option for the keyboard's language; its examples of systems that do are Macs, a VNC or curses display, and some X11 servers, which a Linux computer can have. If a tester reports that the sentence is not true, it goes. The same holds for the two rows on the keyboard in `START-HERE.txt`.
- **The key that ends it is Esc,** and its own screen says so at all times. If nothing was typed, one press ends it. If something was, the status line says: "Press Esc again to end. Your words will be gone. To go on, keep typing." Any other key takes the question away and does its ordinary work. A held Esc counts once.
- **Then the result page comes back.** Nobody has to do anything for that.
- **What it does with keys:** letters, Enter and Backspace, at the end of the text. The cursor stays at the end. Moving, selecting and the button are Alpha 3's.
- **When the text is longer than the field,** its last lines are in view, and the row above the field says that there is more.
- **When the field is full,** at 4,096 bytes: "This page is full. Backspace makes room."
- **"Does not save, and sends nowhere" is true because the program cannot do otherwise.** Beside the handles to itself that every program has, it is given the screen and the keyboard and no other door: no file, no network, no channel to another program, and no right to write to the record.
- **What the kernel must do around this program stands once, in the amendment to ADR-0021, and not here:** who starts it, how what it holds is checked before it starts, what the record may say about it, and what is emptied and cleared after it. **All of it must be built before anybody outside gets the program.**
- **One thing nobody here can promise:** the tester's own system may write QEMU's memory to its disk, as it may for any program. That is one more reason for the line about passwords.
- **It never asks for a secret,** and no field in it can be marked secret (T6 (e)).
- **If it stops answering,** Control, Alt and Delete take the screen and the keys back (ADR-0022 I4). TASKS item 313, on that chord, lands before this program. The screen does not say so until that chord's words for each host exist (condition KB7). Until then the way out that a page may name is closing QEMU's window.
- **A start without a window needs nothing new.** The kernel writes the verdict and the record's last line first, and starts the program after them. The start file already ends a start without a window at that last line, so nobody waits for keys that cannot come. In a window it counts no two minutes, so a person may think as long as they like. A test that types keys starts QEMU itself. This is the coordinating session's reading of the start file, and **a test must show it** (X12).
- **What it adds to a start:** before the last line, only the reading and checking of its file, if that is done before the checks. For the chosen font that is about 22 ms by T2 (g)'s sums, against the 36 to 42 seconds that the test guide gives for an alpha's start on QEMU's software processor, on GitHub's machines. After the last line it adds starting the program and drawing its first screen, which nobody has measured, and then the time that a person spends in it. Row CL85 gets both figures.
- **If it ends by a fault,** the result page comes back all the same and says that the program ended early. Those words are owed. *2026-12-31, TASKS item 444:* they are there now: a row on the last page, and the start files' own rows. `docs/design/ALPHA_SCREENS.md` has them.

*Addition of 2026-12-23, decided by the Founder session under items 440 and 615:*

- **When keys were lost** (bit 0 of an event's `flags`, ADR-0022 I7), the status line says: "Some keys did not arrive. The rest of what you typed is here." **If the page is full, it says the first sentence alone,** because a full page takes no more, and the second would not be true. The line goes away with the first key that was pressed at least two seconds after it was drawn, by the times of the keys themselves. So keys that were already waiting do not take it away before anybody could read it. Two seconds is a first figure (A).
- **The number pad types** its digits, its full stop and its signs. Num Lock counts as on when the program starts, and its key switches it. Shift changes nothing on the pad. If a digit or the full stop of the pad is pressed while Num Lock is off, nothing is typed, and the status line says: "The number pad is off. Num Lock turns it on." It goes away with the next key that does something else. The page itself does not speak of the pad.
- **A Mac has no key with that name (C).** Its "clear" key may be the one: Apple's documentation treats the two as one key, and QEMU's manual does not say what its window passes on (looked up on 2026-12-23). A person presses it at the early sitting. *(2027-01-01, the Founder session, owner items 440 and 615: a tool sends this key into QEMU's window on a Mac. No person has tried it with a number pad, and the texts say so.)* If it arrives as Num Lock, the line becomes: "The number pad is off. Num Lock turns it on; on a Mac, the clear key." *(2027-01-02, TASKS item 425: it does. A tool sent macOS's key code 71 to QEMU 11.2.0 with its window on one Mac. The pad went off, and on again with the next press. So the line becomes the one above, in Alpha 2. No person has pressed this key on a real number pad.)*
- **The status line shows one thing at a time,** in this order: the question after Esc, lost keys, the full page, the number pad. A line that had to wait comes back if it is still true.

*Second addition of 2026-12-23, decided by the Founder session under items 440 and 615:*

- **The second Esc has to be an answer to the question.** It ends the program only if it was pressed at least 300 ms after the question was drawn, by the times of the keys themselves, and if no keys were lost before it. So Esc pressed twice in a hurry does not throw words away before anybody could read the question. 300 ms is a first figure (A). Three rules go with it:
  - An Esc that comes too early leaves the question standing, and does not start the time again.
  - When the question goes, its time goes with it. The next question's time starts when that question is drawn.
  - If more keys are lost while the line on lost keys stands, its two seconds start again, even though the words stay the same.
- **The sentences above the field are one paragraph,** with every word as it is. "Never type a password here." keeps a row of its own.
- **On a screen lower than 480 units,** the space at the edges and between the rows is half as large, so that the field has its three lines at 640 by 400 pixels (X12 (b)). A line's height is a whole number of units at the plain scale. If the real font leaves fewer than three lines there, the question goes back to the Founder session. Until then nobody shortens a sentence or changes the test.
- **Where these rules leave something open:** Esc counts whatever modifier keys are down, so that none of them can close the way out. If keys are lost while the question stands, the first Esc after that leaves it standing. The next one counts again, by the same 300 ms. A modifier key alone takes the question away like any other key, but leaves the line on the pad. The pad's signs and its Enter take that line away, and so does a digit of the pad that is pressed with Control or the left Alt key. If a person saw the question instead of the line on lost keys, that line's two seconds start when it is back. If the page becomes full, they run on. Esc on an empty page ends the program, also when keys were lost. Nobody has tried these rules with people.

### T13. What programs may rely on, and from when (question 6)

- **Until the first public SDK, nothing.** Only the project's own programs use these libraries, all are built together in one release, and any part can still change. This needs no exception: ADR-0011 Amendment 4, T5, has a class for modules that only the release's own programs use, with no promise across releases, and inside one process a plain Rust interface serves it.
- **At the first public SDK,** the same shapes are written once in the system's interface language and get a C form (ADR-0011 N7 and Amendment 4, T3). That language cannot describe a library call yet (Amendment 2, L4; VIDL §18), so nothing is written in it now.
- **From then on, only additions.** A program that meets a role, a state or an event it does not know goes on (item 583).
- **The parts, and who may use whom:** the engine knows nothing of controls. The nodes know nothing of drawing. The controls use both, and the layer. None of these depends on the kernel, and the kernel uses none of these. How many libraries that becomes is the building lane's choice.

## Alternatives

| Instead | For | Against | What changing to it later costs |
|---|---|---|---|
| **T1:** one text service for all programs | One place to fix; one copy of each font | It sees every program's text; one fault takes everybody's; a round trip for each text. It would also have to exist before Alpha 2 | Small for controls: T5's calls stay the same and are answered from elsewhere |
| **T1:** a helper process for each program | A bad font reaches only text | A process for each program, for fonts that all come from the signed release today | Small, and likely one day for fonts from documents (T2 (c)) |
| **T2:** draw our own letters, as for the kernel's console | No licence, no font reader | Practical only for Latin at one size (`AFTER_THE_ALPHA.md`), and thrown away with the first Hindi word | A font reader, and every size and width in every program changes |
| **T2:** run the instructions inside fonts | Sharper small letters on coarse screens | An interpreter for untrusted code | An addition inside the engine. Letters change width a little |
| **T2 (h):** IBM Plex or Anek | Plex has a clearer I and l (C). Anek is one design for nine Indian scripts | Plex has no Telugu, Anek no Arabic, so each needs a partner from another design | A file, its widths, and every test picture. No interface |
| **T2 (h):** Noto with instructions, or cut down | Sharper on coarse screens; or a smaller file | An interpreter; or a changed font, and the question of its name | The same |
| **T4:** English only, in the simplest way: one character, one drawing, one width | Alpha 2 comes sooner | Every control would be built on what is false for Hindi, Telugu and Arabic | High: every control and every program that places text is written again |
| **T5:** a position without a side | One number, simpler | Wrong at a wrapped line's end, and between Latin and Arabic words | Every program that keeps a cursor or a selection |
| **T5:** count letters, or characters | Friendlier numbers | The count changes with Unicode's version, or cuts a letter in two | The same |
| **T6:** add names and roles at M8, with the screen reader | Less to write now | Controls that other code already uses change; the review of 2026-12-22 found this fault in the earlier plan | High: every program must then name what it had left unnamed |
| **T7:** Left and Right go backwards and forwards in the text | Simpler to build | In Arabic the cursor would go the other way than the arrow on the key | One function, and people's habit |
| **T8:** pixels | Nothing to convert | Tiny on a fine screen, and "200%" cannot be said | Every size in every program |
| **T10:** controls draw straight on the lent screen and read the keyboard's handle | Less code for Alpha 2 | At M8 a program has neither | Every program |
| **T11:** keep `to_char` until Hindi is built | Nothing to do | Programs would take one character from one key, which Indian layouts do not fit | Every control that takes typing |
| **T12:** end with Esc at the first press, always | One rule | One slip loses what was typed | None |
| **T12:** a key that is harder to press by accident, such as F10 | No question needed | Harder to find, and some keyboards hide it (A) | The words on one screen |

## Evidence

- **From this repository,** read today and named in the table at the top. Nothing in this record was run or measured.
- **From decisions:** item 597 gives five of the rules (named nodes; start and end; units; a language for every text; the thin layer) and the layout machine. Item 598 gives Alpha 2's program its place. This record says what each leaves open.
- **From guidance that `INTERACTION.md` §8 already names:** contrast, 200% text, targets of 24 units, the keyboard reaching everything, a visible focus, a name for every control, and nothing by colour alone.
- **From the Chief Researcher's ledger,** `b35807de`, `30da8d3c`, `ac848d6a` and `b5451d70`: the revisions of Unicode's annexes, the names and sizes of its files, and its terms; the four font families, their files and their licence; OpenType's version and terms; what shaping may be tested against; the rules for joined consonants, for a text's direction and for scripts without spaces; the pixel of WCAG and CSS; and the standard behind InScript. They read public pages on 2026-12-22 and opened no data file and no font. No person has reviewed it.
- **From the coordinating session,** on 2026-12-22: the number, the start record's two roles, how a start without a window ends, and the class of T13. I read the two roles and the class myself, and not the start file again.
- **From the Chief Security Architect,** on 2026-12-22: a ruling on draft 2's threats, from reading code and records. No person has reviewed it.
- **From the Founder session,** on 2026-12-22: the decision on this record, with its five conditions (`founder-decisions-2026-12-22-delegation-renewed.md`, part 2, SHA-256 `6201e5d7…`).
- **From the owner,** on 2026-12-23, as the coordinating session passed it on: items 625 and 628. With them came the Founder session's rules for fetching and its two conditions for the font's reader. I have not seen the two items in the decision sheet.
- **Not read by anybody for this draft:** the inside of any font, Unicode's data files, most of OpenType's chapters, and the InScript standard. A statement that rests on them is marked (C).
- **No other system's text engine, controls, wording or source was looked at.** But the session that writes this is an AI model trained on public text, code included. So the lane that builds it follows §3, and writes from the standards.

## Trade-offs

- **Alpha 2 takes longer than the shortest way to letters on a screen,** by 1 to 2 batches (an estimate). Unicode's rules for letters and lines are built for every script, for a screen that shows English; and the layout machine, the pretend script and the thin layer are built before a person sees any use of them. In return Alpha 3's controls are built once.
- **Each program carries the engine's code and its own copy of the font,** until programs can share them.
- **A name for everything is a small burden on each program,** at the moment its author would rather go on.
- **Plain grey letters without grid fitting look softer** than people may be used to on a coarse screen, and a virtual machine's window is one. Noto's own page says that this build is for fine screens. The other side is an interpreter for untrusted code. Only a person can say whether the softness is acceptable, so a person sees the program's picture before the alpha goes out.

## Cost

Unmeasured, owed (ADR-0018 V3). The model, for one key typed into the field:

1. ADR-0022's path from the keyboard to the program (ledger row CL73, budget B27, 100 µs, a hypothesis).
2. The layout machine: one look-up.
3. Laying out the changed paragraph again: a step or more for each letter of it, 4,096 bytes at most in Alpha 2.
4. Drawing the changed lines in the program's memory, and copying their rectangles to the screen (ledger row CL65).

The first target from a key to its letter on the screen is 100 ms (item 599), a hypothesis. It judges nothing under QEMU's software processor (ADR-0018 V9). Nothing here touches the switch, the tick or the system calls' path. Nothing crosses a process for a text (T1), and there is no system call for each letter.

**At a start,** the font's size costs what T2 (g) works out, and the program adds what T12 says. Row CL85 holds those two figures and this model's.

## Threats

The attackers are whoever made a font, whoever made a text, and a program that wants to mislead. The Chief Security Architect, an AI session, ruled on this table on 2026-12-22 by reading, and ran nothing. This is the table with their changes. The rows named FS are in the system-call model (`THREAT_MODEL_SYSCALLS.md`), and those named AC and EX in the system's threat model.

| Threat | Cover | Test |
|---|---|---|
| A broken or hostile font reads past its end, loops, or uses up memory | Checked reads; T9's limits; working memory of a fixed size; no instructions run (T2 (d)). **X4 must run, and what it finds must be fixed, before the alpha is given to anyone** | X3, X4, X5 |
| A font shows other letters than the text has | Two kinds of font, and controls take only the release's own (T2 (b) and (c)). This binds the system's own programs, and no other program in its own window | X11 |
| A file's name uses hidden or direction-changing characters to look like something else | Every part counts as from outside unless the program says otherwise (T3 (d)), so a program that forgets is still safe. Nothing joins across the edge, and the mark ends at the program's edge | X6 |
| A text makes itself expensive, so that its careful treatment is switched off | The treatment comes first, is not counted, and every fallback keeps it (T9) | X5 and X6 together |
| Look-alike letters, such as a Cyrillic letter that looks like a Latin one | **Accepted by name, with an end:** until the first screen that asks a person to choose between two names, or to give a right to one. It is decided before that screen: accounts, file names, or who made a program. The two joining characters of Hindi and Telugu belong to it, since two names can differ in one of them alone | None |
| A letter with a pile of characters, or one too wide for its line, hides what is in it | The whole letter is one sign (T9). A letter of up to 64 characters is drawn as it comes, or it is one box, or one sign if it holds one, where it costs too much to draw or is too wide for its picture (T9). Its accents can lie exactly on each other, or be cut at the line's edge, and a box or a sign tells nothing of what is in it. So two names that differ can look the same: **accepted by name,** until the first screen that shows a name from outside | X5 and X6 |
| A name costs so much to draw that other words in its line become boxes, for example the program's own question | Each part of a line counts by itself (T9) | X5, with the first text that has a part from outside |
| A pile of marks paints over the control beside it | Drawing is cut to the box (T9) | X9 |
| A text without a break, or a very long one, stops the program | T9 | X5 |
| Words that were typed reach the record, a crash report or another program | The program has no right that could carry them (T12). No type that holds typed words can be printed for debugging. **Since 2026-12-24 (TASKS items 441 and 442; decided by the Founder session, owner items 440 and 615, in the words of the Chief Security Architect, an AI session):** every type, in whatever crate, that keeps a `Rect`, a `Place` or a `Length` of one letter, or the cursor's place, prints its name alone. `Layer::show` can be given such a `Rect`, and so can whoever implements `Layer`. What the kernel itself may write is the amendment's to ADR-0021 | X12, and the amendment's tests |
| Typed words outlive the program: in its memory, on the screen, or in the queue of keys | The amendment to ADR-0021 | The amendment's |
| Keys can be guessed from the time between them | Alpha 2: no other program runs. Afterwards it is EX17's in the system's threat model, before any prompt for a secret exists | EX17's |
| The tester's own system writes QEMU's memory to its disk | **Accepted already, under AC1** of the system's threat model, which trusts whoever runs the virtual machine. The condition is the line on the program's screen that says never to type a password | None |
| A secret is shown, read aloud or counted | No secret field can be made yet (T6 (e)) | X11 |
| The engine's own copies of a secret, once there are secret fields | None now. **To be decided with the first secret field:** the engine's working memory is wiped after each call | X11 until then |
| A program draws a false report or a false prompt | **Not covered by this record.** Item 598's rows FS1 and FS2 cover it, with EX14 in the system's threat model. The signature is no cover: its test key is public | The coordinating session's |
| Unicode's data or the font is swapped before it reaches the build | Each file is named by its SHA-256, and a gate compares what the tool writes with what is in the repository | X2 |

## Tests, each with a planted fault that must be caught

| | Test | Where | The planted fault |
|---|---|---|---|
| X1 | Each step that is built, against Unicode's own test file for it, every line. For Alpha 2: letters and line breaks. The number of lines run is compared with the number in the file | Development computer | One rule taken out of each; a reader that stops early |
| X2 | The tables in the repository are what the tool writes from the named files | The same | One entry changed by hand; one byte of an input changed |
| X3 | A small made-up font, written by our own tool, gives exactly the shades worked out by hand, with one kerned pair and one accent in its place | The same | A place in the file off by one; the kerning left out; the check of a table's end taken out; a drawing that contains itself |
| X4 | Fuzzing: any bytes as a font; any bytes as a text, laid out and drawn; any keys into any layout | CI | A fault behind the first check, which the fuzzer must find in its ordinary time |
| X5 | Each limit of T9, by going past it. Work is counted in steps, so a slow computer changes nothing. A name with hidden marks that also goes past the limit still shows its signs | Development computer | One loop that does not count its steps; a fallback that draws the raw text |
| X6 | No break inside a letter; every byte in exactly one line; a name with hidden marks cannot reorder its neighbours, **also when the program says nothing about where it comes from;** a name read at run time cannot be passed as the program's own words, even from a buffer that lives as long as the program; a name that begins with a loose accent leaves the letter before it as it was; one character from each group of T3 (d)'s list, the zero-width space U+200B among them, gets its sign | The same | Breaking by character, shown by "e" with a separate accent; **the default turned round, so that silence means "my own words";** the signs for hidden marks left out, for all groups and for one; a run-time name accepted as own words; a letter that may join across the edge |
| X7 | **The pretend script** (below): each control's tests run a second time | The same | A control that adds up letter widths; one that takes the left edge for the start; one that moves the cursor by characters |
| X8 | The tree is printed, and every action is done through it | The same, and QEMU | A name taken away; a label's words copied and then changed in one place; a state changed and not reported |
| X9 | Tab reaches every control and comes round; nothing is drawn outside a box | The same | A field that keeps Tab; the keyboard left nowhere when a control goes; the cut to the box taken out |
| X10 | At 125, 150 and 200 percent, no word is cut off, and boxes that touch still touch | Development computer | Rounding lengths in place of edges |
| X11 | Every key of the US layout; the made-up layout; a secret field is refused; a control that is given an opened font is refused or does not compile | The same | A waiting key that outlives the loss of the keyboard; each refusal taken out |
| X12 | **Alpha 2's program in QEMU:** keys are typed; the picture equals the one made on the development computer; Esc once with words does not end it, and twice does; a held Esc does not; the result page comes back; the program was given the screen and the keyboard and nothing more; none of the typed test words is in the record, neither as letters, nor as the numbers of their letters or of their keys, nor as the numbers of the font's drawings (the keys' numbers and the drawings' since 2026-12-24, TASKS items 444 and 442); a start without a window ends at the record's last line; the two figures of T12 are printed | QEMU, in CI | One Esc ends it; a repeat counts as a press; a third door given; one typed word written to the record; the number of each key written to the record; the program started before the last line |
| X12 (a) | **More lines than the field holds:** the line with the cursor is in view, the first line is not, and the label stands above. Backspace until all fits: the first line is back, and the label is gone | QEMU, in CI | The view stays at the first line; the label is left out; half a line is shown |
| X12 (b) | **At 640 by 400 pixels,** every word of the screen is whole, and the field has at least three lines | QEMU, in CI | A row that runs past the edge |
| X12 (c) | **At 1920 by 1080 pixels,** the program does not start, the line stands before the record's last one, and the result does not ask for a report because of it | QEMU, in CI | The bounds taken out; the line left out; it is counted as "not tested" |

*A dated note, 2027-01-01 (TASKS item 444; decided by the Founder session, owner items 440 and 615). It changes X12 twice for Alpha 2:*

- **Changed: three of its points aren't in CI's QEMU yet,** a held Esc, X12 (a) and X12 (b). Host tests hold them, with the program's own library and the release's font. In QEMU they are in the list of tests that QA runs on the package itself before it goes out (TASKS item 425). "QEMU, in CI" stays the aim, and TASKS item 485 is for that.
- **Changed: the numbers of the keys and of the font's drawings aren't searched for,** as X12 has asked since 2026-12-24. The record is searched for the typed word's letters and for the numbers of its letters. The Chief Security Architect session, an AI session, agrees. Behind the record's last line about the checks each line is held against its fixed words. The package's kernel has no number in them. With the record open, numbers stand at fixed places alone: the kernel's own counts and times, and a process's number. A planted line with a key's number was told there.
- **As X12 has it, in CI, in QEMU,** in each typed start: the keys, each picture pixel for pixel, the question after the first Esc and the end after the second, the result page, the two loans and nothing more, the search for the letters, and X12 (c). Both figures of T12 are printed there. The start without a window is in the package's own tests.

**The pretend script (X7).** English cannot show whether a control is ready for other scripts. So the tests have a second, false engine behind T5's calls. It lays every line out from right to left, joins pairs of letters into one drawing, and gives some letters two characters. The controls do not know. A control that works with both engines makes no assumption that English hides. That is the evidence for "Hindi, Telugu and Arabic change no control". It does not show that those languages will be right, which only their own rules and readers can.

**What Unicode's files cannot test:** shaping. Unicode publishes no test for it. What Alpha 2's kerning and marks are checked against is the project's own: the made-up font of X3 has one pair that is kerned and one accent with its place, worked out by hand.

**For Hindi, Telugu and Arabic, later:** the project's own cases, written from Microsoft's pages on each script and from Unicode's core text, and checked by people who read the language. Unicode also publishes rendering cases under its licence. Which scripts they cover, and under what terms their fonts are, nobody could read yet. Another engine's results are never used.

*A dated note, 2026-12-24 (TASKS item 447; decided by the Founder session, owner items 440 and 615):* the last sentence stays, and it holds for every test in every language: no expected answer comes from another engine. One comparison beside the tests is allowed, for the release's Noto Sans Regular alone. Once our two readers agree on the file, their figures are compared with those of the development computer's own font engine. A difference is a question. It is settled from the format's published pages and the file's bytes, and the other engine's answer is never the reason for a change. None of its figures goes into the repository. Shaping for Hindi, Telugu and Arabic is not part of this.

**What only a person can judge,** and nobody has:

- whether I and l, and O and 0, can be told apart in Noto Sans;
- whether the letters are pleasant and easy to read, and evenly spaced, at 100 and at 200 percent;
- whether a tester finds the way out, and understands the question after the first Esc;
- whether typing feels immediate;
- whether the steady cursor is found at once, by someone with low vision too;
- whether a screen reader's user finds the names useful, once there is a reader;
- Hindi, Telugu and Arabic: each by a person who reads it, whom the owner arranges (item 492).

## Migration: what a later change costs

- **Now to Alpha 2:** nothing. There is no program.
- **From Alpha 2 to the first public SDK:** the project's own programs, one in Alpha 2, two or three by the smallest desktop. All are changed in the same release.
- **After it:** a published interface only grows (rule 39). What would be costly to change then is a position's side (T5), the node's parts (T6), units (T8) and the events (T10). That is why they are settled before the first program.
- **If a lawyer says no to the papers on the font's format** (T2 (i)): the crate with the font's reader is written again. Its interface, the controls and the programs stay. Copies that are already published still hold the old one.
- **Existing code:** `ui/rendering` gains one call, which fills a shape from its shades of grey. `runtime/keys` becomes the US layout's table under T11 and keeps its tests. `text.rs` and `editbuffer.rs` move out of the kernel, where no code uses them. That move waits for TASKS item 416, which settles how a new crate enters the coverage list.
  - **Note, 2026-12-23 (TASKS item 445; decided by the Founder session under items 440 and 615; the code comes with TASKS item 445):** `editbuffer.rs` is deleted and not moved, in a commit of its own. Nothing in the kernel uses it but the lines in `lib.rs` that name it, and the text field in `ui/controls` keeps its text in another way. `text.rs` waits until the letters and line breaks of TASKS item 441 stand. Then the same question is asked of it.

## Open

**Facts:**

1. **How line breaking treats Thai and similar scripts when no such rules are there.** The default in UAX #14 (rule LB1) was not read. T4 says "at spaces only", and X1 shows whether that agrees with Unicode's test file.
2. **InScript:** the standard itself, and its terms (T11 (g)). It holds up typing in Hindi and Telugu, and nothing before that.
3. **The three (C) on fonts that are left:** Noto's I and l, Plex's, and whether "é" exists only as one drawing. Two others are answered in T3 (d). Default_Ignorable_Code_Point covers the variation selectors, and the characters that look blank need no line in the list of hidden ones.
4. **The inside of the font's file.** It is read first, when the work on the font's reader starts.
5. **Nine questions for an attorney** (A-1 to A-9 in the ledger). **All nine stay open,** and are due before the first full release, together with the project's own licence.
   - **A-1 to A-4, on Unicode's terms:** Alpha 2 does not wait for them (item 625).
   - **A-5 and A-6, on the papers about the font's format:** Alpha 2 does not wait for them (item 628).
   - **A-7 to A-9, on names:** neither of the owner's two answers speaks of them, and I see nothing in Alpha 2 that needs them answered first. A-7 does not arise, because the font is not changed. A-8 asks what must stand beside the name "Unicode"; until it is answered, the name is used only as T4 says. A-9 asks whether the names of roles in the W3C's WAI-ARIA may be used as identifiers. T6's five roles are ordinary words, and no W3C text is copied.

**With the coordinating session, after Alpha 1's steps:**

6. **Who may lend the screen and the keyboard to Alpha 2's program.** Today only a boot proof may (ADR-0021 G4). **Answered on 2026-12-23 by ADR-0021's Amendment 2:** one named place in the kernel starts one signed program after the verdict, and the kernel itself lends it both. The Loader Service makes the program ready and never holds either. The threat rows FS1 to FS8 go with it.
7. **Tasks:** those of the amendment, which the coordinating session has numbered; TASKS item 441, letters and line breaks; TASKS item 442, the font's reader and its drawing; TASKS item 445, the keyboard layouts and the first controls; and TASKS item 444, the program. TASKS item 313 comes before the program.

## The questions: what is decided, and by whom

Nothing in this table waits for the owner any more. What is still open stands under "Open".

| | Question | Answer | Who decides |
|---|---|---|---|
| 1 | **T1:** is the text engine a library inside each program? | **Yes** | Decided by the Founder session |
| 2 | **T2:** are the system's own words drawn only in the system's own fonts, with no other font taken in this version? | **Yes** | Decided by the Founder session |
| 3 | **T6 and T7:** are controls named nodes from their first line, with this first label, button and text field and these keys? | **Yes** | Decided by the Founder session |
| 4 | **T3, T4, T5, T8, T10 and T11:** do programs get this form of a text, a position, a size, an event and a layout, and do Unicode's rules for words move from Alpha 2 to Alpha 3? | **Yes** | Decided by the Founder session |
| 5 | **T12:** does Alpha 2's program do this, and end with Esc? | **Yes** | Decided by the Founder session |
| 6 | **T13:** does all of it stay free to change until the first public SDK? | **Yes** | Decided by the Founder session |
| 7 | **T4:** may the project take Unicode's data and test files under Unicode's licence? | **Yes,** for 25 files | The owner, on 2026-12-23 (item 625) |
| 8 | **T2 (h):** is the system's font Noto, starting with Noto Sans Regular, unchanged? | **Yes.** Its licence is accepted for 3 files | The choice: decided by the Founder session. The licence: the owner, on 2026-12-23 (item 625) |
| 9 | **T2 (i):** may the font's reader for Alpha 2 be written now from the published papers on the format, and a lawyer be asked before the first full release? | **Yes,** with the Founder session's two conditions | The owner, on 2026-12-23 (item 628) |
| | **The nine questions for an attorney** ("Open" 5): must any be answered before Alpha 2? | **No** for A-1 to A-6. The owner's answers do not speak of A-7 to A-9 | The owner, on 2026-12-23 (items 625 and 628) |

"Decided by the Founder session" means on 2026-12-22, under items 440 and 615.
