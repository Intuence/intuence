@echo off
rem Starts @NAME@ in QEMU, from the folder this file is in. START-HERE.txt says what it is.
rem It asks for no administrator rights. It installs, downloads and sends nothing. It writes only in
rem this folder: in run\, and the record, @LOG@.
setlocal EnableExtensions DisableDelayedExpansion
set "system=%SystemRoot%\System32"
rem The 95 printable characters of ASCII, in which alone the record's text is said (TASKS item 385). The quotation mark
rem is last, so that every other one is inside the quotes, and the per cent sign is doubled.
@CMD_PRINTABLE@

rem The two halves of a start without a window, which this file starts itself, below.
if "%~1"=="--the-machine" goto the_machine
if "%~1"=="--its-end" goto its_end

set "window=yes"
if "%~1"=="" goto known
if "%~1"=="--headless" if "%~2"=="" set "window=no" & goto known
if "%~1"=="--full-screen" goto no_full_screen
if "%~1"=="--headless" if "%~2"=="--full-screen" goto no_full_screen
echo Usage: start.cmd [--headless]
echo   --headless  without a window, for a computer you reach from another one
goto stopped
:no_full_screen
echo Please start this without --full-screen, which has been tried only on a Mac.
goto stopped
:known

cd /d "%~dp0" 2>nul && goto here
echo This folder has no drive letter. Copy it to a place of your own, for example
echo your Documents, and start it there.
goto stopped
:here
title @NAME@

echo @NAME@, @VERSION@@SNAPSHOT@
echo(
@CMD_LIMITS@
echo(
"%system%\fltmc.exe" >nul 2>nul || goto ordinary
echo You started this as an administrator.
echo It does not need that, and is better started without.
:ordinary

rem What the machine writes goes into run\, and the package's own files never change.
mkdir run 2>nul
2>nul (echo this folder can be written to>run\writable)
if not exist run\writable goto unwritable
del run\writable

rem A start has run\process open for as long as it lasts, and so has its QEMU. Windows opens it for
rem writing once, so a second start from this folder ends here. Only what Windows says to that is
rem hidden. An error in the start is shown.
set "alone="
set "status=1"
set "interrupted="
set "after="
3>&2 2>nul (
    9>run\process call :start 2>&3
)
if defined alone goto over
echo(
echo It is already running from this folder. Close its window first.
echo If you just ended it, wait a few seconds and try again.
goto stopped

:unwritable
echo(
echo This folder cannot be written to. Move it to a place of your own, for example
echo your Documents, and start it there.

:stopped
set "status=1"
echo(
echo @NAME@ was not started.
:over
if "%window%"=="yes" echo( & pause
exit /b %status%


rem ------------------------------------------------------------------------------------------------
:start
set "alone=yes"

rem The whole package, as it was made?
if exist MANIFEST.txt goto listed
echo The package's other files are not here. Unpack the whole ZIP file first, and
echo start this from the folder that comes out of it.
goto not_started
:listed
set "damaged="
for /f "usebackq eol=# tokens=1,*" %%h in ("MANIFEST.txt") do call :check "%%h" "%%i"
if defined damaged goto not_started

rem QEMU itself.
set "qemu="
for %%q in (qemu-system-x86_64.exe) do set "qemu=%%~$PATH:q"
if not defined qemu if exist "@CMD_FOLDER@\qemu-system-x86_64.exe" set "qemu=@CMD_FOLDER@\qemu-system-x86_64.exe"
if defined qemu goto found
echo(
echo It needs QEMU, a free program that runs a computer inside yours, and cannot
echo find it: there is no qemu-system-x86_64.exe in your PATH, nor in this folder:
echo   "@CMD_FOLDER@"
echo START-HERE.txt says how to get it.
goto not_started
:found
set "version="
for /f "tokens=4" %%v in ('^""%qemu%" --version^"') do if not defined version set "version=%%v"
if defined version goto versioned
echo(
echo This does not say which version of QEMU it is:
echo   "%qemu%"
goto not_started
:versioned
for /f "delims=." %%m in ("%version%") do set "major=%%m"
if %major% GEQ @X2APIC_SINCE@ goto new_enough
echo(
echo Your QEMU is %version%. Its software processor has no x2APIC,
echo which @NAME@ needs. The first one that has it is QEMU @X2APIC_SINCE@.0.
echo Please get a newer QEMU.
goto not_started
:new_enough

rem QEMU's firmware: the files that QEMU itself comes with.
for %%q in ("%qemu%") do set "home=%%~dpq"
set "firmware="
if exist "%home%share\@CODE@" set "firmware=%home%share"
if defined firmware goto complete
echo(
echo QEMU is here, but not its UEFI firmware for x86-64,
echo which @NAME@ starts from.
echo This folder does not have @CODE@:
echo   "%home%share"
echo START-HERE.txt says how to get it.
goto not_started
:complete
rem QEMU's own template for the firmware's variables, where it has one. Where it has none, as QEMU 11.2 has none, the
rem package's one store, QEMU 11.1.3's own empty template, for a code file of @STORE_CODE@ bytes; a code file of any
rem other length is refused (TASKS item 389). Either is copied into run\ for each start, and named there by its name,
rem never its path, which can hold the person's own name.
set "variables=%firmware%\@VARIABLES@"
set "from=QEMU's own template, @VARIABLES@"
if exist "%variables%" goto stored
set "length="
for %%f in ("%firmware%\@CODE@") do set "length=%%~zf"
set "store="
@CMD_LAYOUTS@
if defined store goto empty_store
echo(
echo QEMU's UEFI firmware for x86-64 is here, but not the file for its settings.
echo This folder has one of its own, but only for firmware of @STORE_CODE@ bytes,
echo and yours is %length% bytes. Please get QEMU the way START-HERE.txt says.
echo If yours came that way, please report it, with your QEMU's version, %version%.
echo START-HERE.txt says how.
goto not_started
:empty_store
set "variables=%store%"
set "from=%store:\=/%"
:stored

rem The window that this QEMU has.
set "display=none"
if "%window%"=="no" goto shown
for %%k in (gtk sdl) do call :window %%k
if not "%display%"=="none" goto shown
echo(
echo This QEMU has no window of its own. Without a window: start.cmd --headless
goto not_started
:shown

del /f /q run\test-disk.img run\@OWN_VARIABLES@ run\@OWN_CODE@ run\status run\quiet run\asked run\asked-2 run\watching run\qemu.pid run\refused run\ended run\made-quit run\ended-nothing run\qemu-said.txt 2>nul
rem Without a window, the other half ends only this start's QEMU, by the number in run\qemu.pid, and only where none of
rem its files is left from an earlier start (TASKS item 399).
set "may_end="
if not exist run\qemu.pid if not exist run\ended if not exist run\made-quit if not exist run\ended-nothing set "may_end=yes"
rem The file of QEMU's errors tells the other half that this start's QEMU has begun. One of an earlier start that could
rem not be removed tells nothing (TASKS item 415).
set "said_new="
if not exist run\qemu-said.txt set "said_new=yes"
rem The other half leaves a word in run\asked that it told QEMU to quit. Where an earlier start's could not be removed,
rem this start's has another name (TASKS item 415).
set "asked=asked"
if exist run\asked set "asked=asked-2"
rem The other half has run\watching open for as long as it lasts, and the machine's half goes by that (TASKS item 415). Not
rem where a file of an earlier start could not be removed, and not where this folder does not keep an open file closed to
rem others: the start holds run\process open, so nothing may open that here once more.
set "hold="
if not exist run\status if not exist run\watching set "hold=8>run\watching "
2>nul (>>run\process set "hold=")
rem QEMU's own lines name the files that it is given, and where its firmware lies can hold the person's name. So every
rem file that it is given here comes from this folder, a copy of its firmware's code too (TASKS item 390).
copy /b /y "%firmware%\@CODE@" run\@OWN_CODE@ >nul || goto not_copied
copy /b /y @TEST_DISK@ run\@TEST_DISK@ >nul && copy /b /y "%variables%" run\@OWN_VARIABLES@ >nul && goto copied
:not_copied
echo(
echo The files that the machine writes to could not be copied into run\.
echo Is the disk full?
goto not_started
rem Beside the record of an earlier start none is started: that one's result could be told as this one's (TASKS item 454).
:not_moved
echo(
echo The last start's record, @LOG@, could not be renamed to
echo @LOG_BEFORE@. Is one of them locked, or open in another program?
echo Please unlock or close it, and start this again. If that does not help,
echo unpack the ZIP file into a new folder and start it there.
goto not_started
:copied
"%system%\attrib.exe" -r run\@OWN_VARIABLES@
setlocal EnableDelayedExpansion
>run\@VARIABLES_FROM@ echo(!from!
endlocal
if exist @LOG@ move /y @LOG@ @LOG_BEFORE@ >nul& if exist @LOG@ goto not_moved

rem The machine. Every file of it is named from this folder.
set machine=^
@CMD_MACHINE@

echo QEMU: %version%. @NAME@ was tested with @TESTED@.
echo Processor: QEMU's software processor,
echo which is much slower than your computer's own.
if "%window%"=="no" goto without_a_window
echo It is running in its own window. To leave, close that window.
echo If you do not see it, it may be behind other windows or on another desktop.
echo Press no key in it until the typing program comes.
echo If settings or a list to choose from appear, close that window and start again.
rem It opens with the machine's screen of 1280 by 800 as it is. With zoom-to-fit=on it would open so
rem small that nobody can read it, so the way to another size is the person's. SDL's window has none
rem that we have seen work.
if "%display%"=="gtk" echo To make it larger or smaller, wait for the typing program. Then press Ctrl, Alt
if "%display%"=="gtk" echo and the plus or the minus key together.
rem The machine's tablet keeps QEMU from taking the pointer. SDL's title speaks of releasing it all the
rem same, and the keys are for a QEMU that does take it.
echo Your mouse pointer can leave the window, whatever its title says.
echo If not, press Ctrl, Alt and G together, at any time.
rem The system draws no mouse pointer, and SDL would hide the person's own while it is over the window.
if "%display%"=="sdl" set "display=sdl,show-cursor=on"
"%qemu%" %machine% -display %display% -monitor none -serial file:@LOG@ >run\qemu-said.txt 2>&1
set "ended=%errorlevel%"
goto ended
:without_a_window
echo It is running without a window, and ends when it has finished or has stopped.
echo To leave before, press Ctrl+C.
echo Windows may then ask you to confirm, for example "Terminate batch job (Y/N)?".
echo It may ask more than once. Each time, type the letter for Yes and press Enter.
.\start.cmd --its-end %hold%| .\start.cmd --the-machine
set "ended=1"
for /f %%s in (run\status) do set "ended=%%s"
rem QEMU ended without the other half's word, or never began: without a window, that is Ctrl+C (TASKS item 338). Only a
rem machine's half that is later than the other one's 30 looks ends so with nobody's word (TASKS item 415).
if "%ended%"=="0" if not exist run\%asked% set "interrupted=yes"
rem QEMU did not quit when asked: the other half made it quit, or could not, and then only Ctrl+C ended the start
rem (TASKS item 399). Either way the record says what is said, and not QEMU's status; after Ctrl+C, "Stopped." first.
if defined may_end if exist run\made-quit set "ended=0"
if defined may_end if exist run\ended-nothing set "interrupted=yes"
if defined may_end if exist run\ended-nothing set "ended=0"
:ended

rem Whether this file was changed to give the machine other memory than it came with, and the manifest with it: the word
rem after the first -m of what QEMU got says how much. No, where it cannot be read (TASKS items 264, 338 and 424). QEMU
rem takes a number alone and one with M as MiB, and one with G as GiB. Anything else is none here (TASKS item 443).
rem Nothing is filled in behind a value that is taken apart: where that value is empty, cmd.exe goes on behind its name,
rem and what it leaves of such a line can be no command. Then it ends this whole file there, whatever "if" stands first.
set "given=%machine:* -m =%"
for /f "tokens=1" %%m in ("%given%") do set "given=%%m"
if defined given for /f "delims=0123456789MmGg" %%u in ("%given%") do set "given="
set "gib="
if defined given if /i "%given:~-1%"=="G" set "gib=yes"
if defined gib set "given=%given:~0,-1%"
set "mib="
if not defined gib if defined given if /i "%given:~-1%"=="M" set "mib=yes"
if defined mib set "given=%given:~0,-1%"
if defined given for /f "delims=0123456789" %%u in ("%given%") do set "given="
if defined given if "%given:~0,1%"=="0" set "given="
if defined gib if defined given set /a given*=1024 >nul
set "changed="
if defined given if not "%given%"=="@GIVEN_MIB@" set "changed=yes"

if "%ended%"=="0" goto finished
echo(
rem A program in the machine can cause lines among QEMU's words, so they count as its own (SF-47). None has run where the
rem record has no line of the system's or its loader's, and only then are QEMU's words said here.
rem It has /i, as has every search here for more than one text as it is: one that heeds case can miss a line.
rem Before that, whether QEMU said anything: it did not where something else ended it (TASKS item 443).
for %%s in (run\qemu-said.txt) do if "%%~zs"=="0" goto did_not_say
"%system%\findstr.exe" /l /i /c:"@LOADER_PREFIX@" /c:"@KERNEL_PREFIX@" @LOG@ >nul 2>nul && goto said_in_its_file
echo QEMU stopped with an error. It said:
type run\qemu-said.txt
goto said_by_qemu
:said_in_its_file
echo QEMU stopped with an error. What it said is in run\qemu-said.txt.
if defined changed goto said_by_qemu
echo If you did not end it yourself, please copy that file and @LOG@ to
echo another folder before you start again, since the next start replaces them.
echo Then report it, with both files. START-HERE.txt says how.
goto said_by_qemu
:did_not_say
echo QEMU stopped with an error, and did not say why.
:said_by_qemu
echo(
echo @NAME@ was tested with QEMU @TESTED@. Yours is %version%.
if defined changed goto changed_rows
exit /b
:finished
"%system%\findstr.exe" /l /c:"@LAST_LINE@" @LOG@ >nul 2>nul || goto early
rem A line after which the system does not go on, in a record that has the checks' last line: it went on after them, and
rem then a fault stopped it, so its result is not said (TASKS item 428).
"%system%\findstr.exe" /l @CMD_STOP_LINES@ @LOG@ >nul 2>nul && set "after=yes"
rem The number of the checks' last line in the record. What stands after it can be a program's in the machine, and is none
rem of the result (TASKS item 428). So each line of the result's below is the first that begins so, and only if it comes
rem before that one.
set "at="
for /f "delims=:" %%a in ('^""%system%\findstr.exe" /n /l /c:"@LAST_LINE@" @LOG@^"') do if not defined at set "at=%%a"
set /a until=at >nul
rem Whether the system's console says that lines of the record were lost: before the checks' last line, or behind it. The
rem second counts only in a start with a window, and a stop after the checks has a row for it too (TASKS item 444).
set "lost="
set "gaps="
for /f "delims=:" %%a in ('^""%system%\findstr.exe" /n /b /l @CMD_LOST@ @LOG@^"') do if %%a lss %until% (set "lost=yes") else set "gaps=yes"
if "%window%"=="no" set "gaps="
if defined after goto early
rem The result is the last page's own sentence, which says whether a failure is expected. That is the
rem system's to say and not this file's: it knows more of the machine than the names of the checks.
set "result="
for /f "tokens=1* delims=:" %%a in ('^""%system%\findstr.exe" /n /b /l /c:"@RESULT@" @LOG@^"') do if not defined result if %%a lss %until% set "result=%%b"
set "verdict="
for /f "tokens=1* delims=:" %%a in ('^""%system%\findstr.exe" /n /b /l /c:"@VERDICT@" @LOG@^"') do if not defined verdict if %%a lss %until% set "verdict=%%b"
set "parts="
for /f "tokens=1* delims=:" %%a in ('^""%system%\findstr.exe" /n /b /l /c:"@PARTS@" @LOG@^"') do if not defined parts if %%a lss %until% set "parts=%%b"
rem The checks that could not be measured, which are not counted as passed (TASKS item 278).
set "unmeasured="
for /f "tokens=1* delims=:" %%a in ('^""%system%\findstr.exe" /n /b /l /c:"@UNMEASURED@" @LOG@^"') do if not defined unmeasured if %%a lss %until% set "unmeasured=%%b"
rem The checks that could not check what they are for, a line each with its reason (TASKS item 429). Two checks can come to
rem that, the network card's and the keyboard's, so the first such line and the last are all there are.
set "unchecked="
for /f "tokens=1* delims=:" %%a in ('^""%system%\findstr.exe" /n /b /l /c:"@UNCHECKED@" @LOG@^"') do if not defined unchecked if %%a lss %until% set "unchecked=%%b"
set "other="
for /f "tokens=1* delims=:" %%a in ('^""%system%\findstr.exe" /n /b /l /c:"@UNCHECKED@" @LOG@^"') do if %%a lss %until% set "other=%%b"
rem Whether somebody ended the test picture from the keyboard, which is no fault (TASKS item 425). The last page says so too,
rem but it comes behind the typing program, where a person may have closed the window. That line of the record's counts as a
rem whole, and before the checks' last line alone, and no word of it is kept. Without a window nobody can have done it.
set "taken_back="
for /f "tokens=1* delims=:" %%a in ('^""%system%\findstr.exe" /n /b /l /c:"@PICTURE@@TAKEN_BACK@" @LOG@^"') do if %%a lss %until% if "%%b"=="@PICTURE@@TAKEN_BACK@" set "taken_back=yes"
if "%window%"=="no" set "taken_back="
rem The record's text, read above with delayed expansion off, is touched from here to :told only under it, so that
rem it is never read again as a command, and is said in the printable characters alone (TASKS items 385 and 392).
setlocal EnableDelayedExpansion
if defined verdict set "verdict=!verdict:~@VERDICT_LENGTH@!"
if defined verdict set "verdict=!verdict: proofs = checks !"
echo(
echo @NAME@ started, checked itself and finished. Its result:
set "again="
if defined result goto its_own
set "said=!verdict!"
call :printable said 8191
echo(  !said!
goto judged
:its_own
set "said=!result:~@RESULT_LENGTH@!"
call :printable said 8191
rem The system does not know whether this start has a window. Without one nobody can have pressed a key, so where it asks
rem for a new start because keys came, the row asks for a report (TASKS item 429).
if "!result:*@AGAIN@=!"=="" set "again=yes"
if defined again if "%window%"=="no" set "said=!said:@AGAIN@=@REPORT@!"
echo(  !said!
set "failed="
if defined verdict set "failed=!verdict:*; failed: =!"
if "!failed!"=="!verdict!" set "failed="
call :printable failed 8191
if defined failed echo(  FAILED: !failed!
:judged
call :nothing_to_test
if defined parts set "parts=!parts:~@PARTS_LENGTH@!"
call :printable parts 8191
if defined parts echo(  Did not work, or was not tested: !parts!
if not defined unmeasured goto measured
set "unmeasured=!unmeasured:~@UNMEASURED_LENGTH@!"
call :printable unmeasured 8191
echo(  NOT MEASURED: !unmeasured!
@CMD_UNMEASURED@
:measured
if not defined unchecked goto checked
if "!other!"=="!unchecked!" set "other="
call :not_checked unchecked
call :not_checked other
:checked
rem Two results are good, and only they give the status 0: every check passed, or whatever did not was expected here. Any
rem other leaves it 1, so one that asks for a report or for a new start, one that is not whole, none at all, and one that
rem a later system brings (TASKS item 428). The kernel's timer came late, and it went on: that alone is no fault, and it
rem is said only under those two, and so is the picture's row (TASKS item 425). What ends as below has nothing left once
rem all up to there is taken away.
if not defined result goto told
if "!result:*@EXPECTED@=!"=="" goto late
if not "!result:~@RESULT_LENGTH@!"=="@PASSED@" goto told
:late
"%system%\findstr.exe" /l /c:"@LATE@" @LOG@ >nul 2>nul || goto good
echo   Your computer was probably busy or slow, so some checks took longer.
echo   That is no fault.
:good
if defined taken_back echo   The test picture was ended early from the keyboard. That is no fault.
endlocal
set "status=0"
goto kept
:told
endlocal
:kept
rem What became of the program that a person types into. It runs behind the checks' last line, so the result says nothing
rem of it (TASKS item 444; ADR-0021's Amendment 2, P5). The rows are start.sh's, letter for letter but for the two under
rem :if_you_closed, and only for a start with a window: without one the other half ends the machine at that line, and
rem behind it only a stop of the system counts. And they are only under a result. "asks" is what the start asks for in
rem the end: nothing, or
rem   report   a report, for a row that says what is wrong;
rem   memory   the same, for memory that was not shown to be free;
rem   gaps     the same, for the lines that the record's end lacks, where nothing else asks;
rem   busy     another start, for memory that could not be counted in time;
rem   begin    another start, since the program had not started yet;
rem   running  a report only if the person did not leave by themselves.
set "asks="
if "%window%"=="no" goto where_it_is
if not defined result goto ends_missing
rem Of the record's lines on that program only the numbers are kept, and never the text. So nothing of the record's can
rem reach a row here, or a line that is read again (SF-48). One before the checks' last line says why the program was not
rem to start. Behind it, the first that does not say that it started is on its end, and the next one on its memory.
set "reason="
set "about="
for /f "delims=:" %%a in ('^""%system%\findstr.exe" /n /b /l /c:"@PROGRAM@" @LOG@^"') do if %%a lss %until% (set "reason=yes") else set "about=yes"
set "ending="
set "memory="
for /f "tokens=1* delims=:" %%a in ('^""%system%\findstr.exe" /n /b /l /c:"@PROGRAM@" @LOG@^"') do if %%a gtr %until% if not "%%b"=="@PROGRAM@@STARTED@" if not defined ending (set /a ending=%%a >nul) else if not defined memory set /a memory=%%a >nul
rem What those two lines say: each as a whole, but for the one on an error, whose kind follows and is not said.
set "became="
for /f "tokens=1* delims=:" %%a in ('^""%system%\findstr.exe" /n /b /l /c:"@PROGRAM@@DID_NOT_START@" @LOG@^"') do if "%%a"=="%ending%" if "%%b"=="@PROGRAM@@DID_NOT_START@" set "became=did_not_start"
for /f "delims=:" %%a in ('^""%system%\findstr.exe" /n /b /l /c:"@PROGRAM@@BY_A_FAULT@" @LOG@^"') do if "%%a"=="%ending%" set "became=by_a_fault"
if defined about if not defined ending set "became=running"
rem Not where lines are missing, since its line can be one of those.
if not defined about if not defined reason if not defined gaps set "became=not_yet"
set "freed="
for /f "tokens=1* delims=:" %%a in ('^""%system%\findstr.exe" /n /b /l /c:"@PROGRAM@@NOT_ACCOUNTED_FOR@" @LOG@^"') do if "%%a"=="%memory%" if "%%b"=="@PROGRAM@@NOT_ACCOUNTED_FOR@" set "freed=memory"
for /f "tokens=1* delims=:" %%a in ('^""%system%\findstr.exe" /n /b /l /c:"@PROGRAM@@NOT_IN_TIME@" @LOG@^"') do if "%%a"=="%memory%" if "%%b"=="@PROGRAM@@NOT_IN_TIME@" set "freed=busy"
if "%became%"=="did_not_start" echo   The typing program FAILED: it did not start.
if "%became%"=="did_not_start" set "asks=report"
if "%became%"=="by_a_fault" echo   The typing program FAILED: an error ended it.
if "%became%"=="by_a_fault" set "asks=report"
if "%became%"=="running" echo   The typing program was still running when the window closed.
if "%became%"=="running" set "asks=running"
if "%became%"=="not_yet" echo   The typing program had not started yet.
if "%became%"=="not_yet" set "asks=begin"
if not defined freed goto ends_missing
if "%freed%"=="memory" echo   The system could not show that the typing program's memory was free again.
if "%freed%"=="busy" echo   The typing program's memory could not be counted in time.
if defined asks (set "asks=report") else set "asks=%freed%"
:ends_missing
if not defined gaps goto what_it_asks
echo   The end of the record is missing some lines.
if "%asks%"=="running" set "asks="
if not defined asks if "%status%"=="0" set "asks=gaps"
if not "%asks%"=="gaps" set "asks=report"
:what_it_asks
if defined asks echo(
if "%asks%"=="memory" echo That is the simulated computer's memory, and not yours.
if "%asks%"=="gaps" echo One of them may have said that the typing program failed.
for %%k in (report memory gaps) do if "%asks%"=="%%k" goto report_it
rem Under a result that asks for something itself, its own request is the one that stands. So nobody is asked to start
rem again there, or told that all is well.
if not "%status%"=="0" goto where_it_is
if "%asks%"=="busy" goto busy_computer
if "%asks%"=="begin" goto begin_again
:where_it_is
if defined lost goto some_lost
echo The full record is in @LOG@, in this folder.
goto if_you_closed
:some_lost
echo The record is in @LOG@, in this folder.
if defined result echo Some of its lines were lost, but the result above is still right.
if not defined result echo Some of its lines were lost.
rem These rows are this file's own. After Ctrl+C Windows asks a question of its own, and whoever answers it with N comes
rem back here, where nothing tells that from a window that was closed. So they name both ways to leave.
:if_you_closed
if not "%asks%"=="running" exit /b
if not "%status%"=="0" exit /b
echo If you closed the window or pressed Ctrl+C to leave, nothing is wrong.
echo If it closed by itself, or the program had stopped answering, please report it.
echo START-HERE.txt says how.
exit /b
:report_it
set "status=1"
echo Please keep @LOG@, in this folder, and report it.
echo START-HERE.txt says how.
exit /b
:busy_computer
set "status=1"
echo That is the simulated computer's memory, and not yours.
echo Your computer may only have been busy. Please close other programs and start
echo it again: each start is a new one.
goto if_twice
:begin_again
set "status=1"
echo If you left at that moment, nothing is wrong.
echo Please start it again: each start is a new one.
:if_twice
echo If this happens twice, please keep @LOG@ and report it.
echo START-HERE.txt says how.
exit /b
:early
if defined after goto stopped_after
rem After Ctrl+C without a window, "Stopped." comes first, and the status is 130, as start.sh's (TASKS item 338).
if defined interrupted set "status=130"
if defined interrupted echo(
if defined interrupted echo Stopped.
"%system%\findstr.exe" /l /c:"@TIMER_WRONG@" @LOG@ >nul 2>nul && goto refused_timer
"%system%\findstr.exe" /b /l /c:"@TOO_LITTLE@" @LOG@ >nul 2>nul && goto too_little
rem The other lines after which the system or its loader stops, each with rows of its own (TASKS item 338).
"%system%\findstr.exe" /l /c:"@NO_NX@" @LOG@ >nul 2>nul && goto no_nx
"%system%\findstr.exe" /l /c:"@BASELINE@" @LOG@ >nul 2>nul && goto below
"%system%\findstr.exe" /l /c:"@LOADER_BASELINE@" @LOG@ >nul 2>nul && goto loader_below
"%system%\findstr.exe" /l /c:"@ISOLATION@" @LOG@ >nul 2>nul && goto unprotected
"%system%\findstr.exe" /l /c:"@REFUSED@" @LOG@ >nul 2>nul && goto refused
"%system%\findstr.exe" /l /c:"@PANIC@" @LOG@ >nul 2>nul && goto panicked
"%system%\findstr.exe" /l /c:"@EXCEPTION@" @LOG@ >nul 2>nul && goto excepted
"%system%\findstr.exe" /l @CMD_HALTED@ @LOG@ >nul 2>nul && goto halted
"%system%\findstr.exe" /l @CMD_UNUSABLE@ @LOG@ >nul 2>nul && goto unusable
"%system%\findstr.exe" /l /c:"@LOADER_PANIC@" @LOG@ >nul 2>nul && goto loader_panicked
"%system%\findstr.exe" /b /r /c:"@LOADER_PREFIX@@NOT_ALLOCATED@" /c:"@LOADER_PREFIX@@NOT_READ@.*@NO_MEMORY@" @LOG@ >nul 2>nul && goto no_memory
"%system%\findstr.exe" /l @CMD_NO_KERNEL@ @LOG@ >nul 2>nul && goto no_kernel
"%system%\findstr.exe" /l @CMD_LOADER_CLOSED@ @LOG@ >nul 2>nul && goto loader_refused
if not defined interrupted if exist run\quiet goto quiet
rem Whether the record has anything in it, for the rows of a start that somebody left (TASKS item 428).
set "size="
for %%f in (@LOG@) do set "size=%%~zf"
if not defined size set "size=0"
if defined interrupted goto stopped_early
if "%window%"=="yes" goto window_closed
echo(
echo It ended before @NAME@ had finished.
if defined changed goto changed_rows
echo Did it end by itself, had no new dot come for @QUIET_WORDS@, or had its page given
echo way to small technical lines? Then please keep @LOG@, which says how
echo far it came, and try again: each start is a new one.
exit /b
:stopped_early
if "%size%"=="0" echo It had not finished, and had written no record yet.
if not "%size%"=="0" echo It had not finished. Its record, @LOG@, says how far it came.
exit /b
rem The window is gone, and the record gives no reason. Here alone nothing may be wrong, and the rows say that before they
rem ask whether something was (TASKS item 428). What to do after Ctrl, Alt and Delete is advice, so a file that was changed
rem does not say that (TASKS item 425).
:window_closed
echo(
echo There is no result, because the window closed before it came.
echo If you closed it to leave, nothing is wrong.
echo Ctrl, Alt and Delete can restart the simulated computer, and the window closes.
if defined changed goto changed_rows
echo If you pressed them, please start it again.
if "%size%"=="0" goto closed_unrecorded
echo Did it close by itself, had no new dot come for @QUIET_WORDS@, or had its page
echo given way to small technical lines? Then please keep @LOG@, which
echo says how far it came, and try again: each start is a new one.
echo If that happens again, please report it. START-HERE.txt says how.
exit /b
:closed_unrecorded
if defined changed goto changed_rows
echo It had written no record yet. If it closed by itself, or had shown nothing
echo for @QUIET_WORDS@, please start it again: each start is a new one.
echo If that happens again, please report it. START-HERE.txt says how.
exit /b
rem The system finished its checks, went on, and then a fault stopped it. Neither the result nor the stop's own line is
rem said: nobody should take the first for the outcome, and the person may have typed just before the second.
:stopped_after
echo(
echo @NAME@ finished its checks, and then it stopped by itself.
echo That is a fault, even if every check passed.
echo What it said last is at the end of its record, @LOG@.
if defined gaps echo   The end of the record is missing some lines.
if defined changed goto changed_rows
echo Please keep that file and report it. START-HERE.txt says how.
exit /b
rem The processor lacks what the system needs: its names, from the record. Where its loader refused it, before the
rem system started, the rows are the same (TASKS item 22). Each line is read with delayed expansion off, and its text
rem touched only under it, in one block to its rows' endlocal; the host's own text comes after that (TASKS item 392).
rem The loader's line on NX names nothing after "missing:", so the name is this file's (TASKS item 428).
:no_nx
setlocal EnableDelayedExpansion
set "lacks= NX"
goto lacks
:loader_below
call :line "@LOADER_BASELINE@"
setlocal EnableDelayedExpansion
set "lacks="
if defined line set "lacks=!line:*missing:=!"
call :strip_end lacks "@LOADER_BASELINE@"
goto lacks
:below
call :line "@BASELINE@"
setlocal EnableDelayedExpansion
set "lacks="
if defined line set "lacks=!line:*missing:=!"
call :strip_end lacks "@BASELINE@"
:lacks
call :printable lacks 8191
if not defined interrupted echo(
echo It ended before @NAME@ had finished. Its record,
echo @LOG@, says the processor it was given lacks what
echo @NAME@ needs:!lacks!.
endlocal
if defined changed goto changed_rows
echo It was given QEMU's software processor, which should have all that
echo @NAME@ needs. Please keep @LOG@ and report it,
echo with your QEMU's version, %version%. START-HERE.txt says how.
goto told_early
rem The system cannot keep itself from user pages (TASKS item 374). Where the line before names a feature of the
rem processor as false, the rows are the processor's, naming it; where the processor has them all and a test of them
rem failed, they are those of a check that failed, named as the record names it. A feature is named false where the
rem line has its name and " false" after it; the names are the file's own words (TASKS item 392).
:unprotected
call :line "@ISOLATION_INCOMPLETE@"
setlocal EnableDelayedExpansion
set "lacks="
if defined line for %%f in (@ISOLATION_FEATURES@) do if not "!line:%%f false=!"=="!line!" set "lacks=!lacks! %%f"
if defined lacks goto lacks
endlocal
call :line "@ISOLATION@"
setlocal EnableDelayedExpansion
set "checks="
if defined line set "checks=!line:*@ISOLATION@: =!"
call :strip_end checks " failed"
goto checks
:refused
call :line "@REFUSED@"
setlocal EnableDelayedExpansion
set "checks="
if defined line set "checks=!line:*@REFUSED@: =!"
call :strip_end checks " failed; "
:checks
call :printable checks 8191
if not defined interrupted echo(
echo It ended before @NAME@ had finished. Its record,
echo @LOG@, says what failed that it cannot go on without:
echo(!checks!.
endlocal
if defined changed echo So it stopped.
if defined changed goto changed_rows
echo So it stopped. Please keep @LOG@ and report it.
echo START-HERE.txt says how.
goto told_early
:panicked
if not defined interrupted echo(
echo It ended before @NAME@ had finished: it stopped on an error
echo in its own code. Its record, @LOG@, says:
call :panic_row "@PANIC@"
if defined changed goto changed_rows
echo Please keep @LOG@ and report it. START-HERE.txt says how.
goto told_early
:excepted
if not defined interrupted echo(
echo It ended before @NAME@ had finished: it stopped on an error
echo in its own code. Its record, @LOG@, says:
call :named_exception
if defined changed goto changed_rows
echo Please keep @LOG@ and report it. START-HERE.txt says how.
goto told_early
rem A halt on an error in its own code that has no place to name, such as a kernel that did not start on its boot flow
rem (TASKS item 378): a fault's rows, with the first line of the record that has one of them.
:halted
set "line="
for /f "delims=" %%r in ('^""%system%\findstr.exe" /l @CMD_HALTED@ @LOG@^"') do if not defined line set "line=%%r"
if not defined interrupted echo(
echo It ended before @NAME@ had finished: it stopped on an error
echo in its own code. Its record, @LOG@, says:
call :row
if defined changed goto changed_rows
echo Please keep @LOG@ and report it. START-HERE.txt says how.
goto told_early
:unusable
set "line="
for /f "delims=" %%r in ('^""%system%\findstr.exe" /l @CMD_UNUSABLE@ @LOG@^"') do if not defined line set "line=%%r"
if not defined interrupted echo(
echo It ended before @NAME@ had finished: it could not use
echo what its loader handed it. Its record, @LOG@, says:
call :row
if defined changed goto changed_rows
echo Please keep @LOG@ and report it, with your QEMU's version, %version%.
echo START-HERE.txt says how.
goto told_early
rem The loader found no kernel that it can use: it refused the one it was given, or its file is missing or not whole
rem (TASKS item 428).
:no_kernel
if not defined interrupted echo(
echo It ended before @NAME@ had started: its loader found no
if defined changed echo kernel that it can use.
if defined changed goto changed_rows
echo kernel that it can use. Unpack the ZIP file again.
echo If it ends so again, please report it. START-HERE.txt says how.
goto told_early
:loader_panicked
if not defined interrupted echo(
echo It ended before @NAME@ had started: its loader stopped on an
echo error in its own code. Its record, @LOG@, says:
call :panic_row "@LOADER_PANIC@"
if defined changed goto changed_rows
echo Please keep @LOG@ and report it. START-HERE.txt says how.
goto told_early
rem The loader could not get memory for the kernel or for what it hands it, and ended the start (TASKS item 424). Only
rem its line that says so counts: the firmware's word for it alone is in lines after which the loader goes on.
:no_memory
set "line="
for /f "delims=" %%r in ('^""%system%\findstr.exe" /b /r /c:"@LOADER_PREFIX@@NOT_ALLOCATED@" /c:"@LOADER_PREFIX@@NOT_READ@.*@NO_MEMORY@" @LOG@^"') do if not defined line set "line=%%r"
if not defined interrupted echo(
echo It ended before @NAME@ had started: its loader could not
echo get the memory it needs. Its record, @LOG@, says:
call :row
goto enough
rem The loader's closing line stands under every refusal. So one that has no rows of its own is told of here with the
rem loader's reason, which is its last own line, and so is one that a later loader brings (TASKS item 428).
:loader_refused
set "line="
for /f "delims=" %%r in ('^""%system%\findstr.exe" /b /l /c:"@LOADER_PREFIX@" @LOG@^"') do set "line=%%r"
if not defined interrupted echo(
echo It ended before @NAME@ had started: its loader could not go
echo on. Its record, @LOG@, says:
call :row
if defined changed goto changed_rows
echo Please keep @LOG@ and report it, with your QEMU's version, %version%.
echo START-HERE.txt says how.
goto told_early
rem The record stayed the same for the bound. Its last line of the system's or its loader's own is said whole, two
rem spaces in and cut to @FAULT_WIDTH@ characters with "...", so that a stop without its own rows does not end bare
rem (TASKS item 374). Where none is there, only the firmware wrote, and none of its lines is said here; and a record
rem with nothing in it, or none at all, has rows of its own (TASKS item 424).
:quiet
if not defined interrupted echo(
set "size="
for %%f in (@LOG@) do set "size=%%~zf"
if not defined size goto no_record
if "%size%"=="0" goto no_record
set "last="
for /f "delims=" %%r in ('^""%system%\findstr.exe" /b /l /i /c:"@KERNEL_PREFIX@" /c:"@LOADER_PREFIX@" @LOG@^"') do set "last=%%r"
if not defined last goto never_started
echo It ended before @NAME@ had finished: nothing new came in its
echo record, @LOG@, for @QUIET_WORDS@, so the start file ended it.
echo The last line it wrote there was:
setlocal EnableDelayedExpansion
call :printable last @FAULT_WIDTH@
if not "!last:~@FAULT_WIDTH@!"=="" set "last=!last:~0,@FAULT_CUT@!..."
echo(  !last!
endlocal
if defined changed goto changed_rows
echo Please keep @LOG@, which says how far it came, and try again:
echo each start is a new one.
echo If it happens again, please report it. START-HERE.txt says how.
goto told_early
:never_started
echo It ended before @NAME@ had started: QEMU's firmware never
echo started it. Nothing new came for @QUIET_WORDS@, so the start file ended it.
if defined changed goto changed_rows
echo Please try again: each start is a new one.
echo If it happens again, please keep @LOG@ and report it, with your
echo QEMU's version, %version%. START-HERE.txt says how.
goto told_early
:no_record
echo It ended before @NAME@ had finished: it wrote no record in
echo @QUIET_WORDS@, so the start file ended it.
if defined changed goto changed_rows
echo Please try again: each start is a new one.
echo If it happens again, please report it, with your QEMU's version, %version%.
echo START-HERE.txt says how.
:told_early
exit /b
rem The system refused its timer, which a busy or slow computer can make it do (TASKS item 269).
:refused_timer
if not defined interrupted echo(
echo It ended before @NAME@ had finished. Its record,
echo @LOG@, says "@TIMER_WORDS@".
echo That can happen when your computer is slow or has too much else to do.
if defined changed goto changed_rows
echo Close other programs and try again: each start is a new one.
echo If it happens again, please keep @LOG@ and report it.
echo START-HERE.txt says how.
exit /b
rem The system had too little memory for its checks, and said so last (TASKS item 264). The first line that begins so
rem counts, and its words say how early the system stopped: before it knew what it had for its checks, or after (TASKS
rem item 424). The figures are the record's, each the digits that its place begins with, taken under delayed expansion
rem (TASKS item 392), and 1 to 4 of them. A line in neither form is said without figures.
:too_little
set "short="
for /f "delims=" %%r in ('^""%system%\findstr.exe" /b /l /c:"@TOO_LITTLE@" @LOG@^"') do if not defined short set "short=%%r"
setlocal EnableDelayedExpansion
set "rest="
if defined short set "rest=!short:~@TOO_LITTLE_LENGTH@!"
set "form="
call :figures at_most "@TOO_LITTLE_AT_MOST@"
if not defined form call :figures free "@TOO_LITTLE_FREE@"
call :digits had
call :digits need
if not defined interrupted echo(
echo It ended before @NAME@ had finished. Its record,
if "%form%"=="at_most" echo @LOG@, says it had too little memory: it could use !had! MiB at most,
if "%form%"=="at_most" echo where its checks need !need! MiB.
if "%form%"=="free" echo @LOG@, says it had too little memory: !had! MiB free as its checks
if "%form%"=="free" echo began, where they need !need! MiB.
if not defined form echo @LOG@, says it had too little memory.
endlocal
rem With the memory that this file gives, that is a fault of the system's. Nothing, where it cannot tell how much it gave.
:enough
if not defined given goto told_early
if defined changed goto changed_rows
echo The start file gave it @GIVEN_MIB@ MiB, which should be enough. Please keep
echo @LOG@ and report it, with your QEMU's version, %version%.
echo START-HERE.txt says how.
goto told_early
rem This file was changed to give the machine other memory than it came with: how much, and that the start file gives
rem what it came with (TASKS items 264 and 338).
:changed_rows
echo It was started with %given% MiB. The start file gives it @GIVEN_MIB@ MiB: start it again
echo from the start file, unchanged.
goto told_early

rem The first line of the record that has %1, in line.
:line
set "line="
for /f "delims=" %%r in ('^""%system%\findstr.exe" /l /c:%1 @LOG@^"') do if not defined line set "line=%%r"
exit /b

rem The variable %1 without the first %2 in it and all that follows: %2 becomes a mark that the record's lines do
rem not have, and what comes before the first mark is kept. It runs in its caller's block, under delayed expansion,
rem and finds the mark by its place, so that no for variable carries the record's text (TASKS item 392).
:strip_end
if not defined %1 exit /b
set "value=!%1:%~2=`!"
set "cut="
for /l %%i in (0,1,8191) do if not defined cut if "!value:~%%i,1!"=="`" set "cut=%%i"
if defined cut set "%1=!value:~0,%cut%!"
exit /b

rem The variable %1 in the 95 printable characters of ASCII, as start.sh says the record's last line (TASKS item 385):
rem its first %2 + 1 characters, each that is not one of them made a question mark, and the rest left out, which is
rem enough for its caller to know where to cut it. Each character is compared with each printable one in turn, never
rem by findstr's ranges, which do not follow ASCII's order. It runs in its caller's block, under delayed expansion,
rem with no setlocal of its own, so that what it keeps stays there (TASKS item 392).
:printable
if not defined %1 exit /b
set "kept="
for /l %%i in (0,1,%2) do if not "!%1:~%%i,1!"=="" (set "char=!%1:~%%i,1!" & set "like=?" & (for /l %%j in (0,1,94) do if "!char!"=="!printable:~%%j,1!" set "like=!char!") & set "kept=!kept!!like!")
set "%1=!kept!"
exit /b

rem The variable %1 cut to the digits it begins with, at most 20, so that a figure of the record's is said only as
rem digits (TASKS item 392). It runs in its caller's block, under delayed expansion.
:digits
if not defined %1 exit /b
set "figure="
for /l %%i in (0,1,19) do if "!figure!"=="!%1:~0,%%i!" for %%d in (0 1 2 3 4 5 6 7 8 9) do if "!%1:~%%i,1!"=="%%d" set "figure=!figure!%%d"
set "%1=!figure!"
exit /b

rem Whether the variable rest is, from its beginning, a figure, the words %2, a second figure and " MiB", each figure of 1
rem to 4 digits: then form is %1. The figures are had and need. The words are looked for without regard to capitals, so
rem the line is put together again from what was found and compared as it is (TASKS item 424). It runs in its caller's
rem block, under delayed expansion, and its for variable carries the figures and this file's words, never the record's.
:figures
set "had=!rest!"
set "need="
if defined rest set "need=!rest:*%~2=!"
call :digits had
call :digits need
if not defined had exit /b
if not defined need exit /b
if not "!had:~4!"=="" exit /b
if not "!need:~4!"=="" exit /b
set "figures=!had!%~2!need! MiB"
for /f "delims=" %%l in ("!figures!") do if "!figures!!rest:*%%l=!"=="!rest!" set "form=%1"
exit /b

rem The checks that had nothing to test, a row each with its reason, by the record's lines before its last (TASKS item
rem 430). There can be any number of them, so each is looked for behind the one before, by its number in the record. That
rem is done with delayed expansion off, and the line is touched only under it, so that it is never read as a command.
:nothing_to_test
setlocal DisableDelayedExpansion
set "from=0"
:next_empty
set "at="
set "empty="
for /f "tokens=1* delims=:" %%a in ('^""%system%\findstr.exe" /n /b /l /c:"@EMPTY@" @LOG@^"') do if not defined at if %%a gtr %from% if %%a lss %until% set "at=%%a" & set "empty=%%b"
if not defined at goto no_more_empty
set /a from=at >nul
setlocal EnableDelayedExpansion
set "said=!empty:~@EMPTY_LENGTH@!"
call :printable said 8191
echo(  Nothing to test: !said!
endlocal
goto next_empty
:no_more_empty
endlocal
exit /b

rem A check that could not check what it is for, by the record's line in the variable %1, with its reason (TASKS item 429).
rem If that is the keyboard's, because keys kept coming, what to do stands under it: to start again, where the result asks
rem for that, and to report it where the start has no window. It runs in its caller's block, under delayed expansion.
:not_checked
if not defined %1 exit /b
set "said=!%1:~@UNCHECKED_LENGTH@!"
call :printable said 8191
echo(  Not checked: !said!
if not "!said!"=="@KEYS_CAME@" exit /b
if "%window%"=="no" goto no_person
if not defined again exit /b
@CMD_AGAIN@
exit /b
:no_person
echo     This start has no window, so nobody can have pressed a key.
echo     That is a fault. Please keep @LOG@ and report it.
echo     START-HERE.txt says how.
exit /b

rem What the record says of a stop, on one row two spaces in, without the first word of its line, in the printable
rem characters, and cut to @FAULT_WIDTH@ characters with "..." (TASKS items 338 and 385): the variable line.
:row
setlocal EnableDelayedExpansion
set "said="
if defined line set "said=!line:*: =!"
call :printable said @FAULT_WIDTH@
if defined said if not "!said:~@FAULT_WIDTH@!"=="" set "said=!said:~0,@FAULT_CUT@!..."
echo(  !said!
endlocal
exit /b

rem A fault's line, the first that has %1, and its words, which Rust writes on the next line: the words first, if
rem that line is not the system's or its loader's own, and then the place, without its colon, on one row.
:panic_row
set "line="
set "at="
for /f "tokens=1* delims=:" %%a in ('^""%system%\findstr.exe" /n /l /c:%1 @LOG@^"') do if not defined at set "at=%%a" & set "line=%%b"
rem The line after it, by its number among all of the record's lines, the empty ones too: every line is one that
rem does not have two backquotes.
set /a next=at+1 >nul
set "words="
for /f "tokens=1* delims=:" %%a in ('^""%system%\findstr.exe" /n /v /l /c:"``" @LOG@^"') do if "%%a"=="%next%" set "words=%%b"
setlocal EnableDelayedExpansion
set "head=!line:*%~1=!"
if "!head:~0,1!"==" " set "head=!head:~1!"
set "said=panic: !head!"
if "!words:~0,@KERNEL_PREFIX_LENGTH@!"=="@KERNEL_PREFIX@" set "words="
if "!words:~0,@LOADER_PREFIX_LENGTH@!"=="@LOADER_PREFIX@" set "words="
if not "!head:~0,12!"=="panicked at " goto panic_said
set "place=!head:~12!"
if "!place:~-1!"==":" set "place=!place:~0,-1!"
if defined words (set "said=panic: !words! (at !place!)") else set "said=panic: panicked at !place!"
:panic_said
call :printable said @FAULT_WIDTH@
if not "!said:~@FAULT_WIDTH@!"=="" set "said=!said:~0,@FAULT_CUT@!..."
echo(  !said!
endlocal
exit /b

rem An exception's report: its line that names it is the last of the record's that begin so.
:named_exception
set "line="
for /f "delims=" %%r in ('^""%system%\findstr.exe" /l /c:"@EXCEPTION_NAMED@" @LOG@^"') do set "line=%%r"
goto row

:not_started
echo(
echo @NAME@ was not started.
exit /b


rem One file of the manifest: its SHA-256, and its name.
:check
set "file=%~2"
set "file=%file:/=\%"
set "sum="
for /f "skip=1 delims=" %%s in ('^""%system%\certutil.exe" -hashfile "%file%" SHA256 2^>nul^"') do if not defined sum set "sum=%%s"
if not defined sum set "sum=none"
if /i "%sum: =%"=="%~1" exit /b
if not defined damaged echo( & echo These files are missing or damaged. Unpack the ZIP file again:
set "damaged=yes"
echo   %~2
exit /b

rem The first window of the two that this QEMU lists.
:window
if not "%display%"=="none" exit /b
"%qemu%" -display help 2>nul | "%system%\findstr.exe" /x /l /c:"%1" >nul && set "display=%1"
exit /b


rem Without a window, QEMU reads its commands from the other half, which says "quit" once the record
rem has its last line, @SETTLE@ seconds after a line after which neither the system nor its loader goes on, or once
rem the record has stayed the same for @QUIET@ seconds (TASKS item 338). It leaves run\asked when it says so, and
rem run\quiet for the last. The names below are the variables of the start above.
rem Ctrl+C can come before QEMU's line, and the other half can have gone when this one goes on. So QEMU is left out where
rem the other half's file is there and nobody has it open any more (TASKS item 415). Where it is not there, that half has
rem yet to begin, and QEMU starts. The look and QEMU's start are one line, so that as little as possible can come between
rem them. Without QEMU the status is this half's own 0, and nothing that it finds.
:the_machine
set "left="
(if defined hold if exist run\watching (2>nul (>>run\watching set "left=yes"))) & if not defined left "%qemu%" %machine% -display none -pidfile run\qemu.pid -monitor stdio -serial file:@LOG@ >nul 2>run\qemu-said.txt
if defined left (echo 0)>run\status& exit /b
(echo %errorlevel%)>run\status
exit /b
:its_end
set "since=0"
set "quiet=0"
set "size="
set "begun="
set "gone="
set "unseen=0"
set "unheld="
set "unbegun=0"
:its_end_again
if exist run\status exit /b
rem After Ctrl+C the machine's half stands at a question of Windows' own, and writes no status until this half has ended
rem (TASKS item 400). So this half leaves once QEMU has ended: its number file was there and is gone, and the file of its
rem errors, which Windows opens for writing once, can be opened again.
rem Ctrl+C can also come before this half has seen the number file. So once this start's own file of errors has been
rem there for 15 looks without it, the file of errors alone decides (TASKS item 415). That needs a folder in which an
rem open file stays closed to others. The start holds run\process open. If this half can open that too, the file of
rem errors tells nothing here, and this half stays.
if defined may_end if exist run\qemu.pid set "begun=yes"
if defined may_end if defined said_new if not defined begun if exist run\qemu-said.txt set /a unseen+=1 >nul
if %unseen% geq 15 if not defined begun (2>nul (>>run\process set "unheld=yes"))
if %unseen% geq 15 if not defined unheld set "begun=yes"
if defined begun if not exist run\qemu.pid (2>nul (>>run\qemu-said.txt set "gone=yes"))
if defined gone exit /b
"%system%\findstr.exe" /l /c:"@LAST_LINE@" @LOG@ >nul 2>nul && goto asked
"%system%\findstr.exe" /l @CMD_STOP_LINES@ @LOG@ >nul 2>nul && set /a since+=1 >nul
if %since% gtr @SETTLE@ goto asked
set "now="
for %%f in (@LOG@) do set "now=%%~zf"
if "%now%"=="%size%" (set /a quiet+=1 >nul) else (set "size=%now%" & set "quiet=0")
rem Where this start's QEMU has no file of errors after 30 looks, it has not begun. Then there is none to wait for or to
rem tell of, and this half leaves without run\asked (TASKS item 415). Each look starts three programs, and the other half
rem starts none before it makes that file, so a slow computer has the longer for it. The word is for a QEMU that begins at
rem this very moment. Without "hold" the other half would not see that this one has gone, so this one stays.
if defined hold if defined said_new if not exist run\qemu-said.txt set /a unbegun+=1 >nul
if %unbegun% geq 30 echo quit& exit /b
if %quiet% geq @QUIET@ (echo quiet)>run\quiet& goto asked
rem A second, which nothing else counts where there is no keyboard.
"%system%\ping.exe" -n 2 127.0.0.1 >nul
goto its_end_again
:asked
(echo asked)>run\%asked%
echo quit
rem QEMU on Windows has been seen not to act on that (TASKS item 399). So this half waits @END_WAIT@ seconds for its
rem status, looking each second, and then ends that one QEMU itself, by its own number, as start.sh ends its own by
rem its process. From here on it writes only to files and to nul, since its output is QEMU's monitor, and says its
rem rows on its error output, which is the window's.
rem After Ctrl+C no status comes before this half has ended, so each second it also looks for QEMU's own end, as above
rem (TASKS item 415).
set "waited=0"
:end_wait
if exist run\status exit /b
"%system%\ping.exe" -n 2 127.0.0.1 >nul
set /a waited+=1 >nul
if defined begun if not exist run\qemu.pid (2>nul (>>run\qemu-said.txt set "gone=yes"))
if defined gone exit /b
if %waited% lss @END_WAIT@ goto end_wait
rem The number's check (TASKS item 399).
rem The number file must be there, and of 1 to 12 bytes by the size that the file system gives, before anything reads
rem it. Each refusal leaves its reason in run\refused.
if not defined may_end (echo QE1: a file of an earlier start was there)>run\refused& goto end_none
if exist run\status exit /b
if not exist "%system%\taskkill.exe" (echo QE4: the system has no program to end QEMU with)>run\refused& goto end_none
if not exist run\qemu.pid (echo A1: there is no number file)>run\refused& goto end_none
set "sized="
for %%f in ("run\qemu.pid") do if not "%%~zf"=="" if %%~zf geq 1 if %%~zf leq 12 set "sized=yes"
if not defined sized (echo A1: the number file is not of 1 to 12 bytes)>run\refused& goto end_none
rem The number, taken (TASKS item 399).
rem Every line with something in it, as data, with no character that ends a line early or hides it, into a pid and a
rem more made empty first. Then, as the variable it is: one line, digits alone, 1 to 10 of them, no 0 first; and the
rem file no longer than them and one line's end.
setlocal DisableDelayedExpansion
set "pid="
set "more="
for /f usebackq^ delims^=^ eol^= %%p in ("run\qemu.pid") do if not defined pid (set "pid=%%p") else set "more=yes"
setlocal EnableDelayedExpansion
if not defined pid (echo A2: the number file has no line)>run\refused& goto end_refused
if defined more (echo A2: the number file has more than one line)>run\refused& goto end_refused
set "rest=!pid!"
for %%d in (0 1 2 3 4 5 6 7 8 9) do if defined rest set "rest=!rest:%%d=!"
if defined rest (echo A3: the number is not digits alone)>run\refused& goto end_refused
if not "!pid:~10!"=="" (echo A3: the number has more than 10 digits)>run\refused& goto end_refused
if "!pid:~0,1!"=="0" (echo A3: the number begins with 0)>run\refused& goto end_refused
set "padded=!pid!###"
for %%f in ("run\qemu.pid") do if not "!pid:~%%~zf!"=="" (echo A4: the file is shorter than the number)>run\refused& goto end_refused
for %%f in ("run\qemu.pid") do if "!padded:~%%~zf!"=="" (echo A4: the file has more than the number and its line's end)>run\refused& goto end_refused
rem The number, ended (TASKS item 399).
(echo !time! !pid!)>run\ended
"%system%\taskkill.exe" /f /fi "PID eq !pid!" /fi "IMAGENAME eq qemu-system-x86_64.exe" >nul 2>nul
set "waited=0"
:end_seen
if exist run\status goto end_made
"%system%\ping.exe" -n 2 127.0.0.1 >nul
set /a waited+=1 >nul
if !waited! lss 10 goto end_seen
(echo C: QEMU wrote no status in the 10 seconds after it was ended)>run\refused
endlocal
endlocal
goto end_none
:end_made
(echo !time! !pid!)>run\made-quit
>&2 echo QEMU did not quit when asked, so after @END_WAIT@ seconds the start file made it quit.
endlocal
endlocal
exit /b
:end_refused
endlocal
endlocal
:end_none
(echo nothing)>run\ended-nothing
>&2 echo QEMU did not quit, and the start file could not make it quit. Press Ctrl+C.
exit /b
