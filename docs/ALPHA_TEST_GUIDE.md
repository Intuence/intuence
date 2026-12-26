# Try Intuence Operating System's alpha: a guide for testers

**Alpha 1 is out for testing.** [Its page](https://github.com/Intuence/intuence/releases/tag/v0.1.0-alpha.1) has the file and the file's SHA-256. [The lines below](#1-get-it-and-let-your-computer-check-it) fetch the file, check it and start it.

With QEMU already on your computer, the whole test should take less than ten minutes. If you need longer, please tell us, because then this page has a fault. Read only the lines for your own system, and "Report a fault" only if you have one.

## What it is

A **development snapshot, build 0**, of a new operating system: an early test version, not a product. It starts in a window on your Mac or PC, checks itself, shows the result and stops.

**What you must know first:**

- **Use it only in QEMU.** It has never fully started elsewhere.
- **Keep its files in the folder you unpack them to.** Never copy them to the partition a computer starts from, its EFI system partition. Copied over that computer's own `EFI\BOOT\BOOTX64.EFI`, this version's boot file could start it on that computer, or stop the computer from starting its own system.
- **Start it only with its start file, and do not change QEMU's command,** for example to connect the machine to your own network. Its network is QEMU's own private one, and nothing outside QEMU takes part in it. Its network check runs only on QEMU's own network. On any other, the last page says of it: "Not checked. Not QEMU's own network, so it sent nothing more."
- **Never use it for real data.**
- **AI tools wrote almost all of it. No person has reviewed the code line by line.** The [statement of authorship](AUTHORSHIP.md) says more.
- **It trusts a test key that anyone can sign with.** The key's secret part is public, in the project's repository, so anyone could make a file that this build accepts. That is why it is a development snapshot and not a release: a release waits for the project's own keys. To check your copy, compare the file's SHA-256 with the published one.

**What it does:** it starts its own kernel on two processors, runs small test programs, and shows that a program which breaks a memory rule is ended while the rest goes on. It writes to a small test disk of its own and fetches one small file over a network inside QEMU.

**What it cannot do yet:** take anything you type or click, run your programs, keep your files, reach the internet, or be installed. There is no desktop.

## What you need

- **A Mac, or a PC with 64-bit Linux or Windows 10 or 11,** with about 1 GB of free memory.
- **[QEMU](https://www.qemu.org/download/) 9.0 or newer,** a free program that runs a computer inside yours, with its UEFI firmware. **Start this version only in QEMU, with its start file:** never in another virtual machine program, and never on a computer itself. It has none of the protections that a real computer needs.

The alpha is tested with QEMU 11.2.0. Another version may work. On Linux that can be one older than 9.0, if the computer lends QEMU its own processor, through KVM. The start file says which version it found, and stops if that one is too old.

Getting QEMU can take longer than the test. It can also ask for your administrator password. **The alpha itself never needs that:** start it as an ordinary user.

**On a Mac,** type this in the Terminal app. It uses [Homebrew](https://brew.sh):

```bash
brew install qemu
```

If the answer is `command not found: brew`, install Homebrew first. Its page has the line to type, and asks for macOS 15 or newer. If it prints "Next steps" at the end, do them too.

**On Ubuntu:**

```bash
sudo apt install qemu-system-x86 qemu-system-gui ovmf
```

On another Linux the packages have other names. You need QEMU for x86-64 with its window, and the UEFI firmware called OVMF or edk2.

**On Windows,** QEMU's page leads to [a list of 64-bit installers](https://qemu.weilnetz.de/w64/) by Stefan Weil, sorted by date. Our tests use `qemu-w64-setup-20261218.exe`, in the folder `2026`. Install it in the folder that it proposes. That site calls QEMU for Windows experimental.

## Start it

### 1. Get it, and let your computer check it

Paste the lines for your system. With them your computer makes a folder `intuence-test` in your home folder, fetches the ZIP file (about 21 MB), compares its SHA-256 with the published one, and unpacks it only if they are the same.

**On a Mac,** in the Terminal app:

```bash
mkdir -p ~/intuence-test && cd ~/intuence-test && curl --fail --location --output intuence.zip 'https://github.com/Intuence/intuence/releases/download/v0.1.0-alpha.1/intuence-operating-system-0.1.0-alpha.1-5067f4165a29.zip'
if echo '22b4106fa0dfae39f419cff89b01b001ef40239c2e343e3341a19f666fcf1b25  intuence.zip' | shasum -a 256 -c -
then unzip -q -o intuence.zip && echo 'This is the published file, and it is unpacked. You can start it.' || echo 'This is the published file, but it could not be unpacked.'
else echo 'Do NOT start it. This is not the published file, or it did not arrive whole.'
fi
```

**On Linux,** in a terminal:

```bash
mkdir -p ~/intuence-test && cd ~/intuence-test && curl --fail --location --output intuence.zip 'https://github.com/Intuence/intuence/releases/download/v0.1.0-alpha.1/intuence-operating-system-0.1.0-alpha.1-5067f4165a29.zip'
if echo '22b4106fa0dfae39f419cff89b01b001ef40239c2e343e3341a19f666fcf1b25  intuence.zip' | sha256sum -c -
then unzip -q -o intuence.zip && echo 'This is the published file, and it is unpacked. You can start it.' || echo 'This is the published file, but it could not be unpacked.'
else echo 'Do NOT start it. This is not the published file, or it did not arrive whole.'
fi
```

**On Windows,** in PowerShell:

```powershell
New-Item -ItemType Directory -Force "$HOME\intuence-test" | Out-Null
Set-Location "$HOME\intuence-test"
curl.exe --fail --location --output intuence.zip "https://github.com/Intuence/intuence/releases/download/v0.1.0-alpha.1/intuence-operating-system-0.1.0-alpha.1-5067f4165a29.zip"
if ((Get-FileHash intuence.zip -Algorithm SHA256).Hash -eq "22b4106fa0dfae39f419cff89b01b001ef40239c2e343e3341a19f666fcf1b25") {
    Expand-Archive intuence.zip . -Force -ErrorAction Stop
    "This is the published file, and it is unpacked. You can start it."
} else {
    "Do NOT start it. This is not the published file, or it did not arrive whole."
}
```

They end with one of these lines:

- "This is the published file, and it is unpacked. You can start it."
- "Do NOT start it. This is not the published file, or it did not arrive whole." Then do not start it.
- On a Mac and on Linux also: "This is the published file, but it could not be unpacked." Then unpack `intuence.zip` in the folder `intuence-test` yourself.

**If macOS asks whether Terminal may access a folder,** such as Downloads, you can allow it, here and in step 2. The start file changes nothing outside its own folder. If you do not want that, or have already refused, move the ZIP file or the unpacked folder into your home folder and go on there.

**A folder and no ZIP file?** Your browser may have unpacked it after the download, as Safari does. For a folder that your browser unpacked, there is one line for macOS and Linux. It compares `MANIFEST.txt` with its published SHA-256, and each file that `MANIFEST.txt` names with it. It ends with "The published files are all here and unchanged, so you can start it. Nothing else in the folder was checked." or with "Do NOT start it. A file in this folder is missing, damaged or not the published one." To use it, type `cd` and a space, drag the folder into the terminal's window, click in that window and press Enter. Then paste the line.

On a Mac:

```bash
echo '45a7dfc537caa9c39121aab56ed530c40dc03d0edb68b8c621a36b549588f11d  MANIFEST.txt' | shasum -a 256 -c - && shasum -a 256 -c MANIFEST.txt && echo 'The published files are all here and unchanged, so you can start it. Nothing else in the folder was checked.' || echo 'Do NOT start it. A file in this folder is missing, damaged or not the published one.'
```

On Linux:

```bash
echo '45a7dfc537caa9c39121aab56ed530c40dc03d0edb68b8c621a36b549588f11d  MANIFEST.txt' | sha256sum -c - && sha256sum -c MANIFEST.txt && echo 'The published files are all here and unchanged, so you can start it. Nothing else in the folder was checked.' || echo 'Do NOT start it. A file in this folder is missing, damaged or not the published one.'
```

**A ZIP file you got another way:** work out its SHA-256, and compare it with the published one, `22b4106fa0dfae39f419cff89b01b001ef40239c2e343e3341a19f666fcf1b25`. A different number means a damaged or different file: do not start it. GitHub adds two files called "Source code" to the page by itself. They are not Alpha 1.

- **On a Mac,** open the Terminal app. Type `shasum -a 256` and a space, drag the ZIP file into the window, click in that window and press Enter.
- **On Linux,** do the same with `sha256sum`.
- **On Windows,** open Command Prompt. Type `certutil -hashfile` and a space, drag the ZIP file into the window, and click in that window. Type a space and `SHA256`, and press Enter.

Then unpack the whole ZIP file: it does not start from inside it. On Windows, right-click the file and choose Extract All.

### 2. Start it

**Keep your computer awake while it starts; if it sleeps in between, start again.**

**If you used the lines above,** paste the line for your system. It starts the package in the folder that they unpacked.

On a Mac and on Linux:

```bash
cd ~/intuence-test/intuence-operating-system-alpha-1-5067f4165a29 && sh start.sh
```

On Windows, in PowerShell:

```powershell
& "$HOME\intuence-test\intuence-operating-system-alpha-1-5067f4165a29\start.cmd"
```

**Otherwise,** start it as follows.

**On a Mac,** open the Terminal app. Type `sh` and a space, drag the file `start.sh` into the window, click in that window and press Enter.

**On Linux,** open a terminal in the folder, type `sh start.sh` and press Enter.

**On Windows,** double-click `start.cmd`, which Windows may show as `start`.

- **Windows may ask you first, or not start it,** because it does not know who made the file. If it does not start, open Command Prompt, drag the file into its window, click in that window and press Enter. Change no setting of Windows for it.
- **If Windows says that Smart App Control blocked something,** please stop there. [It cannot let a single program through](https://support.microsoft.com/en-us/windows/security/threat-malware-protection/smart-app-control-frequently-asked-questions), and it is not worth turning off for this test. Use another computer.

If something is missing, the start file says what it is and does not start the system.

## What you will see

1. **A few lines of text in the first window:** its own four limits, your QEMU's version, and which processor is used. Leave that window open, because the result comes there too.
2. **A second window opens.** After some technical lines, it shows the first page: what this is, and how to leave.
   - **On a Mac,** to see it fill your screen, close that window and start it again, with `--full-screen` after `start.sh`. It keeps its shape, so a wider screen, such as 16:9, shows black bands at the sides. In full screen, a Mac hides the window's buttons, so the start file first says how to leave: press Command and Tab to come back to Terminal, and then Control and C. Please do not click the window's green button: it does not make the page larger, and it hides the window's buttons.
   - **On Linux and Windows,** with the QEMU named above, it is about 1280 by 825 pixels inside. Click in the window and press Ctrl, Alt and the plus key together to make it larger, or the minus key to make it smaller: a screen of 1366 by 768 needs it smaller. The first window says so where that works. The lines at the bottom, with the dots, must be in sight.
3. **Six rows of dots grow under the text.** Each dot is a check that passed. An X is one that failed. A question mark means not measured or not checked. A check is not measured when the computer had too much else to do at the time, and not checked when the network was not QEMU's own. Neither is counted as passed, and the last page asks you to report it. A start on an idle computer may measure it. The window can go black for a moment while a check uses the screen.
4. **A sunset over water fills the window for about 8 seconds.** It is a test picture, and nothing in it can be clicked.
5. **The last page is the result, and it stays.** Read it, then close the window. The first window then shows the result once more.

**That is the whole test.** If it went as this page says, you need not report anything.

**How long it takes:** half a minute to a minute on the Mac where it was measured, with an Apple M1 Max. A slower computer needs longer.

### If it does not get that far

- **Small technical lines take the page's place, and stay,** or the window says "This start has stopped, for the reason above." Then it could not go on.
- **No new dot comes for 2 minutes.** Then it is stuck. This figure comes from the same Mac.

In both cases close the window. **The first window then says why it stopped, where its record says, and what to do: please do that.** Before you start it again, copy `intuence-log.txt` to another folder, because the next start renames it. [Report it](#report-a-fault) if the first window asks you to, or if it stops the same way again.

### Is a FAILED line normal?

**One is, and with KVM on Linux there can be two.**

- **On a Mac and on Windows,** a normal start shows one X, in the row "Processors", and the last page has the line `FAILED: speculation controls (expected here)`.
- **On Linux,** look at the line "Processor:" in the terminal. With KVM, a normal start shows one X in the row "Disk and network", and the last page has the line `FAILED: remapped I/O APIC (expected here)`. It can show a second X in the row "Processors", with the line `FAILED: speculation controls (expected here)`. Without KVM it is as on a Mac.

The result line then ends "as expected here." Then there is nothing to report.

**If the first window says that your computer's own processor lacks something,** start it again with `sh start.sh --software`. It then uses QEMU's software processor, which is slower. Report it only if that ends the same way.

**The "speculation controls"** keep one program from learning another's secrets by timing. QEMU's software processor, which every Mac and every Windows PC uses here, has none of them, so the check always fails there.

**The check "remapped I/O APIC"** looks whether a filter for signals from devices stops what it must stop. KVM, Linux's fast way to run virtual machines, does not filter one kind of them. That is a known limit of KVM, and no fault of your computer.

With either, the full record calls the result "degraded".

**Please report any other X,** also `FAILED: network card`. The start file makes its own network inside QEMU, and yours has no part in it. A start on another network, with a QEMU command of your own, shows a ? in the row "Disk and network", and the last page has the line `NOT CHECKED: network card`: "Not checked. Not QEMU's own network, so it sent nothing more." This page asks you not to start it that way. Without KVM, so on every Mac and every Windows PC, please report `FAILED: remapped I/O APIC` too: there it should pass.

If the first window says under the result that your computer was probably busy or slow, so some checks took longer, you need not report that: it is no fault. If it says so of a start that ended early, close other programs and start it again: each start is a new one. Report it only if it happens again, and keep `intuence-log.txt` for that.

**Some checks have nothing to test here, and still count as passed.** In Alpha 1 these are three of the 87: two are for a keyboard, which this simulated computer does not have, and one is for a signed program, which Alpha 1 does not carry. With QEMU's software processor there is a fourth, for a guard that this processor lacks. A few more can test only a part. `intuence-log.txt` says so for each.

**On a slow computer, or on one that is itself a virtual machine,** three things can come from the computer and not from a fault in the system:

- **"APIC timer is wrong"** in the first window: the system measured its timer, and what it found was too far off to trust: too slow, too fast, no answer, or settings that had changed. So it stopped.
- **`FAILED: scheduler weights`** on the last page: the system measured how fairly it shares out the processor just after the computer had paused.
- **`NOT MEASURED:`** on the last page, with a check's name such as "scheduler weights", "wait timing" or "CPU accounting": the computer had too much else to do at the time to measure that check. That is no failure.

In each case, close other programs and start it again first, even where the last page asks you to report it: each start is a new one. [Report it](#report-a-fault) only if the same comes back, and keep `intuence-log.txt` for that.

## Leave it, and remove it

- **To leave,** close its window. You can do that at any time. If you are asked whether to quit, say yes.
- **To remove it,** delete the folder and the ZIP file. It wrote nothing outside that folder.
- **QEMU stays until you remove it.** If you do not need it for anything else, use `brew uninstall qemu` on a Mac, or `sudo apt remove qemu-system-x86 qemu-system-gui ovmf` on Ubuntu. On Windows, uninstall it in Settings, under Apps.

**If you start it with `--headless`, without a window, leave it with Ctrl and C, and not with Ctrl and `\`.** On a Mac, Ctrl and `\` was seen to end the start file and leave QEMU running where you can't see it, and Linux should do the same. If that happens, end `qemu-system-x86_64` in Activity Monitor, or in your system's list of processes, before you start the package again. Alpha 2 is to mend this.

**On Windows, Ctrl and C in the first moment of such a start, before QEMU has begun, can leave QEMU running where you can't see it.** If you leave it that early, say yes where Windows asks you to confirm, and then close that window too. That should end QEMU as well.

**With `--headless`, a start can show you the last start's result as its own.** That can happen where it can't rename `intuence-log.txt`, because that file or `intuence-log-before.txt` is locked, or open in another program. An error message of your computer's own then stands above the line that begins with `QEMU:`. Another sign is a result that comes within a few seconds, while `intuence-log.txt` still has the date and time of an earlier start. If you see either sign, please do not use or report that result. Unlock or close the file, and start again. If that does not help, unpack the ZIP file into a new folder and start it there.

**What it does on your computer:** it installs nothing, downloads nothing and sends nothing. The system in the window sees none of your disks, and its network ends inside QEMU.

## Report a fault

Please report it if:

- it did not start, or could not go on, and the first window asked you to report it;
- it stopped in the same way twice, or no new dot came for 2 minutes twice;
- you saw an X that is not explained above;
- a page was cut off or could not be read;
- a step on this page did not work, or you did not understand it.

**Keep the file `intuence-log.txt`.** It is in the folder you unpacked, and says how far the start came. The next start renames it to `intuence-log-before.txt`, and the one after that replaces it. So copy it to another folder before you try again.

**What is in it:** what the system said while it started, the date and time, and which processor it was given. On Linux that can be your computer's own: its maker, its model numbers and its speed. The form asks you to leave out network addresses. The ones in this log are QEMU's own, the same on every computer, so you can leave them in. It should hold no name and no file of yours. Near its beginning the record says that this loader "must never ship". It means a release: this version accepts a test key, and no release may. Please look through it before you send it, because **a report is public.**

**Where:** the [bug report form](https://github.com/Intuence/intuence/issues/new?template=bug_report.yml) on GitHub, for which you need a free account. The form was made for programmers, so this is what to write:

| Field | What to write |
|---|---|
| Title | A few words after "Bug:" |
| What happened | What you saw, and what you expected. **Then drag `intuence-log.txt` into this field** |
| How to reproduce it | "sh start.sh", or on Windows "double-click start.cmd". Leave out the folders before the file's name: they can hold your own name |
| Source revision | The long number after "commit" in the second line of `MANIFEST.txt` |
| Where it ran | "QEMU, software processor (TCG)" on a Mac and on Windows. On Linux, the line "Processor:" in the terminal says which: choose "QEMU under KVM" or "QEMU, software processor (TCG)" |
| Environment details | Your system and its version, and your QEMU's version, which the first window shows. Leave out `rustc` |
| Output | If it did not start, the text in the first window. It can name your folders, and so your user name: take that out first |

**A way to attack the system** does not belong in a public report. [`SECURITY.md`](../SECURITY.md) says how to send it privately.

The project has one maintainer. Each report is welcome, and no answer by a certain date is promised.

## What has been tried, as of 23 December 2026

**The file tested is the one on Alpha 1's page:** its SHA-256 is `22b4106fa0dfae39f419cff89b01b001ef40239c2e343e3341a19f666fcf1b25`, and it is made from the project's source at commit `5067f416`. [QA's report 10](engineering/QA_REPORT_ALPHA_10.md) is the full account.

| Where | What |
|---|---|
| A Mac with an Apple M1 Max, macOS 27.0.1, QEMU 11.2.0 | On 23 December 2026 an AI session ran the project's whole list of tests on that file, with its tool and scripts. **One test failed:** with only 64 MiB of memory, the start stops early, and its message doesn't say that memory was the reason. The start file gives 512 MiB, so leave that number as it is. Three tests were not run in full, and nine are for a person. So by the project's own rule the file has not passed the whole list. Started as this page says, it came to the result described above each time, after about 36 seconds |
| The same Mac | On the same day Claude started it on the owner's behalf, following `START-HERE.txt` from its first line, once in a window and once in full screen. Both came to the result described above. It did not try the mouse pointer, the window's close button, or Command and Tab in full screen. That is not a start by a person |
| The same Mac, with an earlier package | One person, the project's owner, downloaded it with Safari on that Mac on 4 December 2026 and started it twice in Terminal. Both starts came to the result described above. What that person met has changed the package since (owner item 472): the window says beside the dots which X is expected, `start.command` is gone, the mouse pointer can leave the window or the first window names the keys that free it, and a larger window is easier to get |
| GitHub's Mac, macOS 26.7.3, QEMU 11.1.4 from Homebrew | An automatic test made the same file and started it three times, on QEMU's software processor. Each start came to the last page, after 44.1, 43.7 and 50.0 seconds. In the first and the third, one check was not measured, "CPU accounting", because that computer was too slow at the time |
| Windows Server 2025, QEMU 11.2.0 | An automatic test made Windows's own file, whose SHA-256 is another one, `eee2414080a15dbd21e339223e9b46b5ce13de94cafcfc6e8d4b35896d270817` (owner item 517), and came to the last page after 37.9 seconds. The file on Alpha 1's page has other bytes. That page says whether it has been started on Windows. **Windows 10 and 11 have not been tried** |
| Ubuntu 24.04 | Two automatic tests made the same file: one with QEMU 11.2.0, which came to the last page after 38.1 seconds with KVM and after 36.1 seconds with QEMU's software processor, and one with Ubuntu's own QEMU 8.2.2, which runs it only with KVM, after 39.2 seconds. **No person has started it on Linux, and no other Linux has been tried** |

**The automatic tests ran on GitHub's computers, not on a tester's.** Each made the package itself from the same source code, and started it with its start file. The times above are of starts without the window. They are in one run, [number 51213654328](https://github.com/Intuence/intuence/actions/runs/51213654328).

**Not tried by a person yet:** this file, on any system, and this page from its first line to its last. The project's owner decided that Alpha 1 can be published without that. If something on this page does not work, that is a fault of the page, and a report helps.

An AI session wrote this page. No person has reviewed it yet.
