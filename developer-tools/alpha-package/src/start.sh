#!/bin/sh
# Starts @NAME@ in QEMU, from the folder this file is in. START-HERE.txt says what it is.
# It asks for no administrator rights. It installs, downloads and sends nothing. It writes only in
# this folder: in run/, and the record, @LOG@.
set -u

say() { printf '%s\n' "$@"; }
stop() {
    say "" "$@" "" "@NAME@ was not started."
    exit 1
}
# Until its machine runs, Ctrl+C, Ctrl+\, a terminal that closes and a program that ends this start all come here. The
# status 130 is for "Stopped." without a result, and for nothing else (TASKS item 428).
not_started() {
    say "" "Stopped. @NAME@ was not started."
    exit 130
}
trap not_started HUP INT QUIT TERM
# What somebody types into this terminal during a start is thrown away, so that the shell doesn't take it for commands
# once this file has ended (TASKS item 444). A line with Enter would run then, and stand in the shell's history. Words
# without Enter would wait at its prompt.
#
# "$1" is how long no key may have come before this ends, in tenths of a second. The terminal then gives at once what
# has been typed, without Enter too, and shows no key. The count is the bound, for a key that is held down. Whoever calls
# this ignores the signals first, that of Ctrl+Z too, since each would leave the terminal so.
#
# It does nothing without a terminal, and nothing where this start runs behind its shell: whoever sets the terminal there
# is stopped for good. A ps that can't say so counts as that.
throw_away() {
    [ -t 0 ] || return 0
    case $(ps -o stat= -p $$ 2>/dev/null) in
    *+*) ;;
    *) return 0 ;;
    esac
    as_it_was=$(stty -g 2>/dev/null) || return 0
    stty -icanon -echo min 0 time "$1" 2>/dev/null
    dd bs=1024 count=40 >/dev/null 2>&1
    stty "$as_it_was" 2>/dev/null
}
# For the last time, whatever way this file ends. What is typed from then on is the shell's.
leaves() {
    trap '' HUP INT QUIT TERM TSTP
    throw_away 0
}
trap leaves EXIT

window=yes
software=no
filled=no
for option in "$@"; do
    case $option in
    --headless) window=no ;;
    --software) software=yes ;;
    --full-screen) filled=yes ;;
    *)
        say "Usage: sh start.sh [--full-screen | --headless] [--software]" \
            "  --full-screen  on a Mac, over the whole screen; it first says how to leave" \
            "  --headless     without a window, for a computer you reach from another one" \
            "  --software     always with QEMU's software processor"
        stop "It does not know the option \"$option\"."
        ;;
    esac
done
if [ $filled = yes ] && [ $window = no ]; then
    stop "Please leave one out: --full-screen fills the screen," "and --headless has no window."
fi

if [ "$(id -u)" = 0 ]; then
    stop "Please start this as an ordinary user, without sudo." "It needs no administrator rights."
fi
CDPATH='' cd -- "$(dirname -- "$0")" || stop "Its own folder cannot be opened."

say "@NAME@, @VERSION@@SNAPSHOT@" ""
cat <<'TEXT'
@LIMITS@
TEXT
say ""

# The whole package, as it was made?
[ -f MANIFEST.txt ] || stop \
    "The package's other files are not here. Unpack the whole ZIP file first, and" \
    "start this from the folder that comes out of it."
cat MANIFEST.txt >/dev/null 2>&1 || stop \
    "The files in this folder cannot be read. On a Mac it may be that macOS does not" \
    "let Terminal read this folder. Move it to your home folder, and start it there."
if command -v shasum >/dev/null 2>&1; then
    checked=$(shasum -a 256 -c MANIFEST.txt 2>/dev/null)
elif command -v sha256sum >/dev/null 2>&1; then
    checked=$(sha256sum -c MANIFEST.txt 2>/dev/null)
else
    say "This computer has no program that checks the package's files," "so they were not checked."
fi || stop "These files are missing or damaged. Unpack the ZIP file again:" \
    "$(printf '%s\n' "$checked" | grep -v ': OK$')"

# What the machine writes goes into run/, and the package's own files never change.
if ! mkdir -p run 2>/dev/null || [ ! -w run ] || [ ! -w . ]; then
    stop "This folder cannot be written to. Move it to a place of your own, for example" \
        "your Documents, and start it there."
fi
# A QEMU that outlived its start file, which was killed, would write to the same record and disk as this start's.
# run/machine has the number of this folder's QEMU, from before it runs until its start file has seen it end. No process
# is ended here: the rows name it, and the person decides (TASKS item 424). This look comes first, since the advice of
# the next one takes run/machine away.
left=$(cat run/machine 2>/dev/null)
case $left in
'' | 0* | *[!0-9]*) ;;
*)
    if kill -0 "$left" 2>/dev/null; then
        # Another program can have that number by now, and then this start goes on. Where ps says nothing, nobody can tell.
        case $(ps -ww -o args= -p "$left" 2>/dev/null) in
        '')
            stop "An earlier start may still run, from this folder or from a copy of it, as" "process $left." \
                "The start file cannot see what that is: it may be another program of yours." \
                "If an earlier start's window is still open, close it, and start this again." \
                "If you see none, do not end that process unless you know what it is." \
                "You can unpack the ZIP file into a new folder and start it there."
            ;;
        *qemu-system-x86_64*run/test-disk.img*)
            stop "An earlier start still runs, from this folder or from a copy of it: QEMU, as" "process $left." \
                "If you see its window, close it. If you see none, type this line here," \
                "and press Enter. It ends that QEMU and nothing else:" \
                "  kill $left" \
                "Then start this again."
            ;;
        esac
    fi
    ;;
esac
other=$(cat run/process 2>/dev/null)
case $other in
'' | *[!0-9]*) ;;
*)
    if kill -0 "$other" 2>/dev/null; then
        stop "It is already running from this folder, as process $other." "Close its window first." \
            "If it is not running, delete the folder run and start this again."
    fi
    ;;
esac
echo $$ >run/process
trap 'rm -f run/process; leaves' EXIT

# QEMU itself.
qemu=$(command -v qemu-system-x86_64)
if [ -z "$qemu" ]; then
    for folder in @FOLDERS@; do
        if [ -x "$folder/qemu-system-x86_64" ]; then
            qemu=$folder/qemu-system-x86_64
            break
        fi
    done
fi
[ -n "$qemu" ] || stop \
    "It needs QEMU, a free program that runs a computer inside yours, and cannot" \
    "find it: there is no qemu-system-x86_64 in your PATH, nor in these folders:" \
    "  @FOLDERS@" \
    "START-HERE.txt says how to get it."
version=$("$qemu" --version 2>/dev/null | sed -n 's/^QEMU emulator version \([0-9.]*\).*/\1/p')
[ -n "$version" ] || stop "This does not say which version of QEMU it is:" "  $qemu"

# QEMU's firmware, by the lists that come with it. QEMU's documents (docs/interop/firmware.json)
# say how to read them: the first one by its file's name that fits, where a folder that is later
# here goes before an earlier one, and an empty file hides the others of its name.
lists() {
    printf '%s\n' "$(dirname -- "$qemu")/../share/qemu/firmware" /usr/share/qemu/firmware \
        /etc/qemu/firmware "${XDG_CONFIG_HOME:-${HOME:-}/.config}/qemu/firmware"
}
# The code and the variables that a list names, on a line each, if it is a UEFI firmware for this
# machine that has no Secure Boot keys and needs no SMM.
named() {
    LC_ALL=C awk '
        { all = all " " $0 }
        function value(from, name) {
            if (!match(from, "\"" name "\"[ \t\r]*:[ \t\r]*\"")) return ""
            from = substr(from, RSTART + RLENGTH)
            return substr(from, 1, index(from, "\"") - 1)
        }
        function file(name,   at) {
            if (!match(all, "\"" name "\"[ \t\r]*:[ \t\r]*[{]")) return ""
            at = substr(all, RSTART + RLENGTH)
            at = substr(at, 1, index(at, "}"))
            name = value(at, "filename")
            return value(at, "format") == "raw" && name !~ /\\/ ? name : ""
        }
        END {
            if (all !~ /"uefi"/ || all !~ /"x86_64"/ || all !~ /"pc-q35-/) exit
            if (all ~ /"requires-smm"/ || all ~ /"enrolled-keys"/) exit
            if (value(all, "device") != "flash") exit
            if (value(all, "mode") != "" && value(all, "mode") != "split") exit
            if (file("executable") == "" || file("nvram-template") == "") exit
            print file("executable")
            print file("nvram-template")
        }' "$1"
}
firmware=$(
    lists | while IFS= read -r folder; do ls "$folder" 2>/dev/null; done | grep '\.json$' |
        LC_ALL=C sort -u | while IFS= read -r name; do
        list=$(lists | while IFS= read -r folder; do
            [ ! -e "$folder/$name" ] || printf '%s\n' "$folder/$name"
        done | tail -n 1)
        [ -s "$list" ] || continue
        files=$(named "$list")
        code=$(printf '%s\n' "$files" | sed -n 1p)
        # The list's template need not be there: QEMU 11.2's names one it does not have (TASKS item 389).
        if [ -r "$code" ]; then
            printf '%s\n' "$files"
            break
        fi
    done
)
[ -n "$firmware" ] || stop \
    "QEMU is here, but not its UEFI firmware for x86-64," \
    "which @NAME@ starts from." \
    "None of the lists in these folders names one:" "$(lists)" \
    "START-HERE.txt says how to get it."
code=$(printf '%s\n' "$firmware" | sed -n 1p)
variables=$(printf '%s\n' "$firmware" | sed -n 2p)
# QEMU's own template for the firmware's variables, where it has one. Where it has none, as QEMU 11.2 has none for
# x86-64, the package's one store, QEMU 11.1.3's own empty template, for a code file of @STORE_CODE@ bytes; a code
# file of any other length is refused (TASKS item 389). Either is copied into run/ for each start, and named there by
# its name, never its path, which can hold the person's own name.
from="QEMU's own template, ${variables##*/}"
if [ ! -r "$variables" ]; then
    length=$(($(wc -c <"$code")))
    store=
    case $length in
@LAYOUTS@
    esac
    [ -n "$store" ] || stop \
        "QEMU's UEFI firmware for x86-64 is here, but not the file for its settings." \
        "This folder has one of its own, but only for firmware of @STORE_CODE@ bytes," \
        "and yours is $length bytes. Please get QEMU the way START-HERE.txt says." \
        "If yours came that way, please report it, with your QEMU's version, $version." \
        "START-HERE.txt says how."
    variables=$store
    from=$store
fi

# The processor: the computer's own where Linux lends it and it has what @NAME@ needs.
processor=software
if [ $software = no ] && [ "$(uname -sm)" = "Linux x86_64" ] && [ -r /dev/kvm ] && [ -w /dev/kvm ]
then
    flags=" $(sed -n 's/^flags[^:]*: //p' /proc/cpuinfo | sed -n 1p) "
    missing=
    for flag in @FLAGS@; do
        case $flags in
        *" $flag "*) ;;
        *) missing="$missing $flag" ;;
        esac
    done
    if [ -z "$missing" ]; then
        processor=kvm
    else
        say "Your computer's processor lacks what @NAME@ needs:$missing."
    fi
fi
if [ $processor = software ] && [ "${version%%.*}" -lt @X2APIC_SINCE@ ]; then
    # The other way out, where this computer has KVM and only this start did not use it.
    set -- "Please get a newer QEMU."
    if [ "$(uname -sm)" = "Linux x86_64" ] && [ -e /dev/kvm ] && [ -z "${missing:-}" ]; then
        group=$(ls -l /dev/kvm | awk '{ print $4 }')
        if [ $software = yes ]; then
            set -- "Please start this without --software, or get a newer QEMU."
        elif [ "$group" != root ]; then
            set -- "Please get a newer QEMU, or use your computer's own processor, through KVM." \
                "That is for the members of its group $group:" \
                "an administrator of this computer can add you to it, and you sign in again."
        fi
    fi
    stop "Your QEMU is $version. Its software processor has no x2APIC," \
        "which @NAME@ needs. The first one that has it is QEMU @X2APIC_SINCE@.0." "$@"
fi

# The window that this QEMU has.
display=none
if [ $window = yes ]; then
    shown=$("$qemu" -display help 2>/dev/null)
    for kind in cocoa gtk sdl; do
        if printf '%s\n' "$shown" | grep -q "^$kind\$"; then
            display=$kind
            break
        fi
    done
    [ $display != none ] || stop \
        "This QEMU has no window of its own." \
        "On Ubuntu, the package qemu-system-gui adds it." \
        "Without a window: sh start.sh --headless"
fi
# The system draws no mouse pointer, and these two would hide the person's own while it is over the window.
pointer=
case $display in cocoa | sdl) pointer=,show-cursor=on ;; esac
# A Mac's window that fills the screen from the start. Nobody has seen GTK's or SDL's do so and come back.
size=
if [ $filled = yes ]; then
    [ $display = cocoa ] || stop \
        "Please start this without --full-screen, which has been tried only in QEMU's" \
        "own window on a Mac."
    size=,zoom-to-fit=on,full-screen=on
    # Its lines have to be seen too.
    [ -t 0 ] && [ -t 1 ] ||
        stop "Please start this in Terminal: --full-screen waits until you press Enter there."
    # Only what is typed after the question answers it. Behind this, Ctrl+C stops the start as before.
    trap '' HUP INT QUIT TERM TSTP
    throw_away 0
    trap not_started HUP INT QUIT TERM
    trap - TSTP
    # It hides this window, so how to leave comes first, with the time that a person needs to read it. Nothing of an
    # earlier start has been touched yet.
    say "" "In full screen, a Mac hides the window's buttons." \
        "To leave, press Command+Tab to come back to this window, and then Control+C." \
        "Once it fills your screen, press no key until the typing program comes." \
        "If settings or a list to choose from appear, leave as above and start again." \
        "Press Enter, and it fills your screen. To stop now, press Control+C."
    # An input that ends without Enter is no Enter, and neither is a "no".
    read -r answer && [ -z "$answer" ] || not_started
fi

# QEMU's own lines name the files that it is given, and where its firmware lies can hold the person's name. So every file
# that it is given here comes from this folder, a copy of its firmware's code too (TASKS item 390).
rm -f run/test-disk.img run/firmware-variables.fd run/@OWN_CODE@
cp test-disk.img run/test-disk.img && cp "$code" run/@OWN_CODE@ && cp "$variables" run/firmware-variables.fd &&
    chmod u+w run/test-disk.img run/firmware-variables.fd &&
    { printf '%s\n' "$from" >run/@VARIABLES_FROM@ && printf '' >run/machine; } 2>/dev/null ||
    stop "The files that the machine writes to could not be copied into run/." "Is the disk full?"
# Beside the record of an earlier start none is started: that one's result could be told as this one's (TASKS item 454).
# So the record has to be gone, whatever mv says, and what it says is in English, which is plain ASCII.
mv() { LC_ALL=C command mv "$@" && [ ! -f "$2" ]; }
[ ! -f @LOG@ ] || mv -f @LOG@ @LOG_BEFORE@ ||
    stop "The last start's record, @LOG@, could not be renamed to" \
        "@LOG_BEFORE@. Is one of them locked, or open in another program?" \
        "Please unlock or close it, and start this again. If that does not help," \
        "unpack the ZIP file into a new folder and start it there."

# The machine. Every file of it is named from this folder.
if [ $processor = kvm ]; then
    set -- \
@KVM@
else
    set -- \
@SOFTWARE@
fi
set -- "$@" \
@MACHINE@
    -display $display$pointer$size \
    -monitor none \
    -serial file:@LOG@
# The MiB of memory that this file gives the machine, after its -m, for a start that had too little (TASKS item 264).
# QEMU takes a number alone and one with M as MiB, and one with G as GiB. Nothing, where it is none of these (TASKS item
# 443).
given=
next=no
for argument in "$@"; do
    if [ $next = yes ]; then
        given=${argument%[MmGg]}
        case $given in
        '' | 0* | *[!0-9]*) given= ;;
        esac
        case $argument in
        *[Gg]) [ -z "$given" ] || given=$((given * 1024)) ;;
        esac
        break
    fi
    [ "$argument" != -m ] || next=yes
done

say "QEMU: $version. @NAME@ was tested with @TESTED@."
if [ $processor = kvm ]; then
    say "Processor: this computer's own, through KVM."
else
    say "Processor: QEMU's software processor," "which is much slower than your computer's own."
fi
recorded() { LC_ALL=C grep -q -F "$1" @LOG@ 2>/dev/null; }
finished() { recorded '@LAST_LINE@'; }
# Whether the record has a line after which neither the system nor its loader goes on: a refusal, a processor that lacks
# what the system needs, a fault in its own code, or the loader's closing line, which stands under every refusal of its own
# (TASKS items 338 and 428).
stopped() { LC_ALL=C grep -q -F @STOP_LINES@ @LOG@ 2>/dev/null; }
# The text of the file "$1", or without one of what comes in, as a terminal may have it (SF-47). A program in the machine
# can write to the record, and can cause lines among QEMU's words. So this is the first step of whatever says a part of
# either: a line's end stays and one CR right before it goes, and every other byte that is no printable ASCII is a "?".
# The other bytes go first, since a sed may take a NUL for the line's end.
plain() {
    {
        LC_ALL=C cat "$@" | LC_ALL=C tr -c '\012\015\040-\176' '?' |
            LC_ALL=C sed "s/$(printf '\r')\$//" | LC_ALL=C tr '\015' '?'
    } 2>/dev/null
}
# Whether the system's console says that lines of the record were lost, "before" the checks' last line or "behind" it, as
# "$1" asks (TASKS item 444).
lost() {
    for notice in @LOST@; do
        plain @LOG@ | LC_ALL=C awk -v begins="$notice" -v asked="$1" -v last='@LAST_LINE@' '
            index($0, last) { behind = 1 }
            index($0, begins) == 1 && (behind ? "behind" : "before") == asked { found = 1; exit }
            END { exit !found }' && return 0
    done
    return 1
}
# Where the record is, as the last row of a start that has the checks' last line. "$1" is its result.
where_it_is() {
    if lost before; then
        say "The record is in @LOG@, in this folder."
        if [ -n "$1" ]; then
            say "Some of its lines were lost, but the result above is still right."
        else
            say "Some of its lines were lost."
        fi
        return
    fi
    say "The full record is in @LOG@, in this folder."
}
# What the record says of a stop, on one row two spaces in, without the first word of its line, and cut to @FAULT_WIDTH@
# characters with "..." (TASKS item 338). "$1" is what the start file looked for, and "$2" which line to say:
#   line    the line that has "$1";
#   before  the last line before it that has "$3", which names an exception, where "$1" has only its registers;
#   panic   a fault's line, whose words Rust writes on the next line: those words first, if that line is not the
#           system's or its loader's own, and then the place, without its colon.
said() {
    plain @LOG@ | LC_ALL=C awk -v from="$1" -v how="$2" -v named="${3:-}" -v width=@FAULT_WIDTH@ \
        -v kernel='@KERNEL_PREFIX@' -v loader='@LOADER_PREFIX@' '
        next_one {
            if (index($0, kernel) != 1 && index($0, loader) != 1) words = $0
            exit
        }
        how == "before" && index($0, named) { last = $0 }
        (at = index($0, from)) {
            line = substr($0, at)
            if (how == "before" && last != "") line = last
            found = 1
            if (how != "panic") exit
            next_one = 1
        }
        END {
            if (!found) exit
            sub(/^[^:]*: /, "", line)
            if (how == "panic" && match(line, /^[a-z]+: panicked at /)) {
                what = substr(line, 1, index(line, ":") - 1)
                place = substr(line, RSTART + RLENGTH)
                sub(/:$/, "", place)
                line = words != "" ? what ": " words " (at " place ")" : what ": panicked at " place
            } else if (words != "") line = line " " words
            if (length(line) > width) line = substr(line, 1, width - 3) "..."
            print "  " line
        }'
}
# The row that a start which ended early begins with: the caller's, unless it is the one that each reason's own rows say
# in their words.
lead() {
    if [ "$1" = "It ended before @NAME@ had finished." ]; then say ""; else say "" "$1"; fi
}
# Whether this file was changed to give the machine other memory than it came with, and the manifest with it. No, where it
# can't tell how much.
changed() { [ -n "$given" ] && [ "$given" != @GIVEN_MIB@ ]; }
# What to do after a start without a result, "$@", a row each. Where this file was changed, one thing takes the place of
# all that, a report too: a start from the file as it came, with how much this one gave (TASKS items 264, 338 and 424).
advice() {
    if changed; then
        say "It was started with $given MiB. The start file gives it @GIVEN_MIB@ MiB: start it again" \
            "from the start file, unchanged."
    else
        say "$@"
    fi
}
# The same after a start that had too little memory: with what this file gives, that is a fault of the system's. Nothing,
# where it can't tell how much that was.
enough() {
    [ -z "$given" ] ||
        advice "The start file gave it @GIVEN_MIB@ MiB, which should be enough. Please keep" \
            "@LOG@ and report it, with your QEMU's version, $version." \
            "START-HERE.txt says how."
}
# The rows for a processor that lacks what the system needs, whose names are "$1", each after a space (QA's E3,
# TASKS items 22, 338 and 374). The version is this computer's.
lacking() {
    say "$ended Its record," "@LOG@, says the processor it was given lacks what" "@NAME@ needs:$1."
    if [ $processor = kvm ]; then
        advice "That is your computer's own processor, through KVM. Start it again as before," \
            "with --software after start.sh. If that ends so too, please keep" \
            "@LOG@ and report it. START-HERE.txt says how."
    else
        advice "It was given QEMU's software processor, which should have all that" \
            "@NAME@ needs. Please keep @LOG@ and report it," \
            "with your QEMU's version, $version. START-HERE.txt says how."
    fi
}
# The rows for a check that failed which the system cannot go on without, whose names are "$1" (ADR-0013, TASKS items
# 338 and 374).
refusing() {
    say "$ended Its record," "@LOG@, says what failed that it cannot go on without:" "$1."
    ! changed || say "So it stopped."
    advice "So it stopped. Please keep @LOG@ and report it." "START-HERE.txt says how."
}
# For whoever left a start that had not finished: whether something went wrong, and what to keep then.
unfinished() {
    ended="It ended before @NAME@ had finished."
    if recorded '@TIMER_WRONG@'; then
        # The system refused its timer, which a busy or slow computer can make it do (TASKS item 269). These rows take
        # the place of the three below, and the first of them begins as the start that ended early does.
        lead "$1"
        say "$ended Its record," "@LOG@, says \"@TIMER_WORDS@\"." \
            "That can happen when your computer is slow or has too much else to do."
        advice "Close other programs and try again: each start is a new one." \
            "If it happens again, please keep @LOG@ and report it." "START-HERE.txt says how."
        return
    fi
    if recorded '@TOO_LITTLE@'; then
        # The system had too little memory for its checks, and said so last (TASKS item 264). These rows take the place
        # of the three below, as the timer's do. The first line that begins so counts, and its words say how early the
        # system stopped: before it knew what it had for its checks, or after (TASKS item 424). The figures are the
        # record's, each of 1 to 4 digits; a line in neither form is said without them.
        lead "$1"
        short=$(plain @LOG@ | LC_ALL=C sed -n -e '/^@TOO_LITTLE@/!d' \
            -e 's/^@TOO_LITTLE@\([0-9]\{1,4\}\)@TOO_LITTLE_AT_MOST@\([0-9]\{1,4\}\) MiB.*$/most \1 \2/p' \
            -e 's/^@TOO_LITTLE@\([0-9]\{1,4\}\)@TOO_LITTLE_FREE@\([0-9]\{1,4\}\) MiB.*$/free \1 \2/p' \
            -e q)
        figures=${short#* }
        case ${short%% *} in
        most)
            say "$ended Its record," \
                "@LOG@, says it had too little memory: it could use ${figures% *} MiB at most," \
                "where its checks need ${figures#* } MiB."
            ;;
        free)
            say "$ended Its record," \
                "@LOG@, says it had too little memory: ${figures% *} MiB free as its checks" \
                "began, where they need ${figures#* } MiB."
            ;;
        *) say "$ended Its record," "@LOG@, says it had too little memory." ;;
        esac
        enough
        return
    fi
    # The other lines after which the system or its loader stops, each with rows of its own in place of the three below
    # (TASKS item 338). The names, the words and the version are the record's and this computer's. The processor's rows
    # are the same where its loader refused it, before the system started (TASKS item 22).
    if recorded '@BASELINE@' || recorded '@LOADER_BASELINE@'; then
        lead "$1"
        lacks=$(plain @LOG@ | LC_ALL=C sed -n -e 's/^.*missing:\(.*\)@BASELINE@.*$/\1/p' \
            -e 's/^.*missing:\(.*\)@LOADER_BASELINE@.*$/\1/p' | head -n 1)
        lacking "$lacks"
        return
    fi
    # Its loader refused a processor without NX. That line names nothing after "missing:", so the name is this file's
    # (TASKS item 428).
    if recorded '@NO_NX@'; then
        lead "$1"
        lacking " NX"
        return
    fi
    # The system cannot keep itself from user pages (TASKS item 374). Where the line before names a feature of the
    # processor as false, the rows are the processor's, naming it; where the processor has them all and a test of them
    # failed, they are those of a check that failed, named as the record names it.
    if recorded '@ISOLATION@'; then
        lead "$1"
        lacks=
        for feature in @ISOLATION_FEATURES@; do
            plain @LOG@ | LC_ALL=C grep -F '@ISOLATION_INCOMPLETE@' | LC_ALL=C grep -q -F "$feature false" &&
                lacks="$lacks $feature"
        done
        if [ -n "$lacks" ]; then
            lacking "$lacks"
        else
            refusing "$(plain @LOG@ | LC_ALL=C sed -n 's/^.*@ISOLATION@: \(.*\) failed.*$/\1/p' | head -n 1)"
        fi
        return
    fi
    if recorded '@REFUSED@'; then
        lead "$1"
        refusing "$(plain @LOG@ | LC_ALL=C sed -n 's/^.*@REFUSED@: \(.*\) failed; .*$/\1/p' | head -n 1)"
        return
    fi
    if recorded '@PANIC@' || recorded '@EXCEPTION@'; then
        lead "$1"
        say "${ended%.}: it stopped on an error" "in its own code. Its record, @LOG@, says:"
        if recorded '@PANIC@'; then said '@PANIC@' panic; else said '@EXCEPTION@' before '@EXCEPTION_NAMED@'; fi
        advice "Please keep @LOG@ and report it. START-HERE.txt says how."
        return
    fi
    # A halt on an error in its own code that has no place to name, such as a kernel that did not start on its boot flow
    # (TASKS item 378): a fault's rows, with its line.
    for line in @HALTED@; do
        recorded "$line" || continue
        lead "$1"
        say "${ended%.}: it stopped on an error" "in its own code. Its record, @LOG@, says:"
        said "$line" line
        advice "Please keep @LOG@ and report it. START-HERE.txt says how."
        return
    done
    # The memory map and the start-up information that the loader handed it, which it could not use.
    for line in @UNUSABLE@; do
        recorded "$line" || continue
        lead "$1"
        say "${ended%.}: it could not use" "what its loader handed it. Its record, @LOG@, says:"
        said "$line" line
        advice "Please keep @LOG@ and report it, with your QEMU's version, $version." \
            "START-HERE.txt says how."
        return
    done
    if recorded '@LOADER_PANIC@'; then
        lead "$1"
        say "It ended before @NAME@ had started: its loader stopped on an" \
            "error in its own code. Its record, @LOG@, says:"
        said '@LOADER_PANIC@' panic
        advice "Please keep @LOG@ and report it. START-HERE.txt says how."
        return
    fi
    # The loader could not get memory for the kernel or for what it hands it, and ended the start (TASKS item 424). Its
    # line has no first word here, and is said as the last line below is. "@NO_MEMORY@" alone is no such line.
    last=$(plain @LOG@ | LC_ALL=C awk -v width=@FAULT_WIDTH@ -v loader='@LOADER_PREFIX@' '
        index($0, loader) == 1 {
            line = substr($0, length(loader) + 1)
            if (index(line, "@NOT_ALLOCATED@") != 1 &&
                !(index(line, "@NOT_READ@") == 1 && index(line, "@NO_MEMORY@"))) next
            if (length(line) > width) line = substr(line, 1, width - 3) "..."
            print "  " line
            exit
        }')
    if [ -n "$last" ]; then
        lead "$1"
        say "It ended before @NAME@ had started: its loader could not" \
            "get the memory it needs. Its record, @LOG@, says:" "$last"
        enough
        return
    fi
    # The loader found no kernel that it can use: it refused the one it was given, or its file is missing or not whole
    # (TASKS item 428).
    for line in @NO_KERNEL@; do
        recorded "$line" || continue
        lead "$1"
        say "It ended before @NAME@ had started: its loader found no"
        ! changed || say "kernel that it can use."
        advice "kernel that it can use. Unpack the ZIP file again." \
            "If it ends so again, please report it. START-HERE.txt says how."
        return
    done
    # Its closing line stands under every refusal. So one that has no rows above is told of here with the loader's reason,
    # and so is one that a later loader brings. That is its last own line, said as the one on memory is (TASKS item 428).
    for line in @LOADER_CLOSED@; do
        recorded "$line" || continue
        lead "$1"
        say "It ended before @NAME@ had started: its loader could not go" \
            "on. Its record, @LOG@, says:"
        plain @LOG@ | LC_ALL=C awk -v width=@FAULT_WIDTH@ -v loader='@LOADER_PREFIX@' '
            index($0, loader) == 1 { line = substr($0, length(loader) + 1) }
            END {
                if (line == "") exit
                if (length(line) > width) line = substr(line, 1, width - 3) "..."
                print "  " line
            }'
        advice "Please keep @LOG@ and report it, with your QEMU's version, $version." \
            "START-HERE.txt says how."
        return
    done
    if [ -n "${silent:-}" ]; then
        lead "$1"
        if [ ! -s @LOG@ ]; then
            say "${ended%.}: it wrote no record in" "@QUIET_WORDS@, so the start file ended it."
            advice "Please try again: each start is a new one." \
                "If it happens again, please report it, with your QEMU's version, $version." \
                "START-HERE.txt says how."
            return
        fi
        # The last line of the system's or its loader's own in the record, whole with its first word, two spaces in, as
        # printable ASCII and cut to @FAULT_WIDTH@ characters with "..." (TASKS item 374), so that a stop without its
        # own rows does not end bare.
        last=$(plain @LOG@ | LC_ALL=C awk -v width=@FAULT_WIDTH@ -v kernel='@KERNEL_PREFIX@' -v loader='@LOADER_PREFIX@' '
            index($0, kernel) == 1 || index($0, loader) == 1 { line = $0 }
            END {
                if (line == "") exit
                if (length(line) > width) line = substr(line, 1, width - 3) "..."
                print "  " line
            }')
        if [ -n "$last" ]; then
            say "${ended%.}: nothing new came in its" \
                "record, @LOG@, for @QUIET_WORDS@, so the start file ended it." \
                "The last line it wrote there was:" "$last"
            advice "Please keep @LOG@, which says how far it came, and try again:" \
                "each start is a new one." \
                "If it happens again, please report it. START-HERE.txt says how."
        else
            # The record has lines of the firmware's alone, or of nobody that is ours. None of them is said here.
            say "It ended before @NAME@ had started: QEMU's firmware never" \
                "started it. Nothing new came for @QUIET_WORDS@, so the start file ended it."
            advice "Please try again: each start is a new one." \
                "If it happens again, please keep @LOG@ and report it, with your" \
                "QEMU's version, $version. START-HERE.txt says how."
        fi
        return
    fi
    # The person chose to leave, or the window is gone, and the record gives no reason. Here alone nothing may be wrong,
    # and the rows say that before they ask whether something was (TASKS item 428). Without a window the person saw no
    # dots or page to ask about.
    case "$window $1" in
    "no Stopped.")
        if [ ! -s @LOG@ ]; then
            say "" "$1" "It had not finished, and had written no record yet."
        else
            say "" "$1" "It had not finished. Its record, @LOG@, says how far it came."
        fi
        ;;
    "yes Stopped.")
        say "" "$1" "There is no result, because you left before it came." \
            "If you only wanted to leave, nothing is wrong."
        if [ ! -s @LOG@ ]; then
            advice "It had written no record yet. If it had shown nothing for @QUIET_WORDS@," \
                "please start it again: each start is a new one." \
                "If that happens again, please report it. START-HERE.txt says how."
        else
            advice "Had no new dot come for @QUIET_WORDS@, or had its page given way to small" \
                "technical lines? Then please keep @LOG@, which says how far it" \
                "came, and try again: each start is a new one." \
                "If that happens again, please report it. START-HERE.txt says how."
        fi
        ;;
    "yes "*)
        say "" "There is no result, because the window closed before it came." \
            "If you closed it to leave, nothing is wrong."
        # What to do after these keys is advice, so a file that was changed does not say that (TASKS item 425).
        say "Ctrl, Alt and Delete can restart the simulated computer, and the window closes."
        if [ ! -s @LOG@ ]; then
            advice "If you pressed them, please start it again." \
                "It had written no record yet. If it closed by itself, or had shown nothing" \
                "for @QUIET_WORDS@, please start it again: each start is a new one." \
                "If that happens again, please report it. START-HERE.txt says how."
        else
            advice "If you pressed them, please start it again." \
                "Did it close by itself, had no new dot come for @QUIET_WORDS@, or had its page" \
                "given way to small technical lines? Then please keep @LOG@, which" \
                "says how far it came, and try again: each start is a new one." \
                "If that happens again, please report it. START-HERE.txt says how."
        fi
        ;;
    *)
        say "" "$1"
        advice "Did it end by itself, had no new dot come for @QUIET_WORDS@, or had its page given" \
            "way to small technical lines? Then please keep @LOG@, which says how" \
            "far it came, and try again: each start is a new one."
        ;;
    esac
}
# QEMU is begun by a shell that writes its own number into run/machine and then becomes QEMU. So the number is there
# before QEMU runs, even if this start file is killed in that moment (TASKS item 424). The file was made empty above, so
# that a folder which cannot take it is told of there, and not as an error of QEMU's.
begin='echo $$ >run/machine && exec "$0" "$@"'
# Sees QEMU end, which ended by itself or was asked to. One that does not act on that has @END_WAIT@ seconds, and then
# this file makes it quit, once a second for 10 more at most, so that this start ends in any case (TASKS item 443). A
# shell may have collected the ended process already, and its number can be another program's by then. So ps has to
# show QEMU with this folder's disk each time, as for an earlier start's, before anything is made to quit. Where QEMU is
# not seen to end, run/machine stays, and the next start tells of it.
# bash says on the terminal how a program behind it ended, if a signal ended it, with the words of its start. Nobody can
# use that row, so it goes where the errors of each wait go, here and below.
sees_it_end() {
    looks=0
    forced=no
    ended_with=1
    while kill -0 $machine 2>/dev/null && [ $looks -lt $((@END_WAIT@ + 10)) ]; do
        if [ $looks -ge @END_WAIT@ ]; then
            case $(ps -ww -o args= -p $machine 2>/dev/null) in
            *qemu-system-x86_64*run/test-disk.img*) kill -9 $machine 2>/dev/null && forced=yes ;;
            esac
        fi
        looks=$((looks + 1))
        sleep 1
    done 2>/dev/null
    if kill -0 $machine 2>/dev/null; then
        say "" "QEMU may still be running: the start file could not make sure that it ended." \
            "If you see its window, close it. If it stays, or you see none, nothing is" \
            "urgent: QEMU ends at the latest when you restart your computer." \
            "It ran as process $machine. Another program can have that number by now, so" \
            "do not end that process unless you know what it is."
        return
    fi
    wait $machine 2>/dev/null
    ended_with=$?
    rm -f run/machine
    [ $forced = no ] ||
        say "" "QEMU did not quit when asked, so after @END_WAIT@ seconds the start file made it quit."
}
# From here on no signal takes the result away, or QEMU's time to end. What was typed until QEMU's end is thrown away
# before the result, and what comes after it too, until nobody has typed for a second.
is_over() {
    trap '' HUP INT QUIT TERM TSTP
    sees_it_end
    throw_away 10
}
if [ $window = yes ]; then
    # Where it fills the screen, how to leave was said before.
    if [ $filled = no ]; then
        say "It is running in its own window. To leave, close that window." \
            "If you do not see it, it may be behind other windows or on another desktop." \
            "Press no key in it until the typing program comes." \
            "If settings or a list to choose from appear, close that window and start again."
        # It opens with the machine's screen of 1280 by 800 as it is. With zoom-to-fit=on alone it would open so
        # small that nobody can read it. On a Mac another start fills the screen. In GTK's window another size is
        # the person's to choose. SDL's has no way that we have seen work.
        case $display in
        cocoa)
            say "To see it fill your screen, close that window and start it again," \
                "with --full-screen after start.sh." \
                "It keeps its shape, so a wider screen, such as 16:9, shows black bands" \
                "at the sides." \
                "Please do not click its green button: it does not make the page larger," \
                "and it hides the window's buttons."
            ;;
        gtk)
            say "To make it larger or smaller, wait for the typing program. Then press Ctrl, Alt" \
                "and the plus or the minus key together."
            ;;
        esac
        # The machine's tablet keeps QEMU from taking the pointer. A Mac's title and SDL's speak of releasing it all the
        # same, and the keys are for a QEMU that does take it. Nobody can wait for the program without a pointer, so these
        # are the one exception to "Press no key in it", whatever the keyboard's check makes of them.
        keys="Ctrl, Alt and G"
        [ $display != cocoa ] || keys="Control, Option and G"
        say "Your mouse pointer can leave the window, whatever its title says." \
            "If not, press $keys together, at any time."
    fi
    # Ctrl+C in this window does what closing the machine's does: the machine ends, and then comes its result, if it had
    # one, or else what to do with the record. It is how to leave a full screen, and in any other window it must not end
    # in silence (TASKS item 424). Ctrl+C reaches QEMU too, or not, since a shell starts a program behind it without that
    # signal. The same is true of Ctrl+\. So the machine is asked to end here as well, and the record is whole only once
    # it has.
    stopping=
    trap 'stopping=yes' HUP INT QUIT TERM
    /bin/sh -c "$begin" "$qemu" "$@" >run/qemu-said.txt 2>&1 &
    machine=$!
    trap 'stopping=yes; kill $machine 2>/dev/null' HUP INT QUIT TERM
    [ -z "$stopping" ] || kill $machine 2>/dev/null
    # Once a signal has come, the wait has a bound. A signal that comes right before a "wait" begins does not end that
    # one: the next signal does (TASKS item 443).
    while [ -z "$stopping" ]; do
        wait $machine 2>/dev/null
        outcome=$?
        kill -0 $machine 2>/dev/null || break
    done
    # A second Ctrl+C does not take the result away. Nor do held keys use up the time that QEMU has to end: each would
    # end the sleep and the ps in there too (TASKS item 443).
    is_over
    if [ -n "$stopping" ]; then
        finished || {
            unfinished "Stopped."
            exit 130
        }
        outcome=0
    fi
else
    say "It is running without a window, and ends when it has finished or has stopped." \
        "To leave before, press Ctrl+C. If nothing happens, press it again."
    # A signal that comes before the machine's number is known is acted on once it is, so that none
    # leaves QEMU running. Ctrl+\ is one of them: a shell keeps it from what runs behind it (TASKS item 424).
    stopping=
    trap 'stopping=yes' HUP INT QUIT TERM
    /bin/sh -c "$begin" "$qemu" "$@" >run/qemu-said.txt 2>&1 &
    machine=$!
    trap 'stopping=yes; kill $machine 2>/dev/null' HUP INT QUIT TERM
    [ -z "$stopping" ] || kill $machine 2>/dev/null
    # The machine is ended here once the record has the system's last line, or @SETTLE@ seconds after a line after which
    # neither the system nor its loader goes on, so that what they write right after it is in the record too. A record
    # that has not grown for @QUIET@ seconds is of a start that is stuck, by START-HERE.txt's own rule, which nobody
    # can see here (TASKS item 338). Each round takes a second at least, so neither ends it sooner than its count says.
    # Not "status": zsh keeps that name for itself. A start by zsh died here, and left its QEMU running (TASKS item 443).
    outcome=
    since=0
    quiet=0
    size=
    silent=
    while [ -z "$stopping" ] && kill -0 $machine 2>/dev/null; do
        if finished; then
            outcome=0
        elif stopped; then
            since=$((since + 1))
            [ $since -le @SETTLE@ ] || outcome=0
        fi
        now=$(LC_ALL=C wc -c @LOG@ 2>/dev/null)
        if [ "$now" = "$size" ]; then quiet=$((quiet + 1)); else size=$now; quiet=0; fi
        [ $quiet -lt @QUIET@ ] || {
            silent=yes
            outcome=0
        }
        [ -z "$outcome" ] || break
        sleep 1
    done 2>/dev/null
    [ -z "$outcome" ] || kill $machine 2>/dev/null
    is_over
    # Nobody asked it to end, so how it ended counts.
    [ -n "$stopping$outcome" ] || outcome=$ended_with
    # Ctrl+C, as in a window: the result, if it had one, or else what to do with the record.
    if [ -n "$stopping" ]; then
        finished || {
            unfinished "Stopped."
            exit 130
        }
        outcome=0
    fi
fi

if [ $outcome != 0 ]; then
    # By QEMU's own text, before the filter below. It has none where something else ended QEMU (TASKS item 443).
    if [ ! -s run/qemu-said.txt ]; then
        say "" "QEMU stopped with an error, and did not say why."
    elif grep -q "'fat'\|vvfat" run/qemu-said.txt; then
        say "" "This QEMU cannot show a folder as a disk," "and @NAME@ needs that to start." \
            "Some Linux distributions leave it out. QEMU said:"
    else
        say "" "QEMU stopped with an error. It said:"
    fi
    # The person's home folder shows as "~", since its name can be theirs. That comes before the filter, which would
    # change a letter outside ASCII in it. A NUL would end the line in awk, so it is a "?" before that.
    LC_ALL=C tr '\000' '?' <run/qemu-said.txt | LC_ALL=C awk '
        BEGIN { home = ENVIRON["HOME"]; sub(/\/+$/, "", home) }
        {
            row = ""
            while (home != "" && (at = index($0, home "/"))) {
                row = row substr($0, 1, at - 1) "~"
                $0 = substr($0, at + length(home))
            }
            print row $0
        }' | plain
    say "" "@NAME@ was tested with QEMU @TESTED@. Yours is $version."
    # The two rows for a file that was changed, as after every other ending without a result (TASKS item 443).
    ! changed || advice
    exit 1
fi
if finished; then
    # A line after which the system does not go on, in a record that has the checks' last line: it went on after them, and
    # then a fault stopped it. Nobody should take the result for the outcome, so it is not said. Nor is the stop's own
    # line: the person may have typed just before, and people copy these rows into public reports (TASKS item 428).
    if stopped; then
        say "" "@NAME@ finished its checks, and then it stopped by itself." \
            "That is a fault, even if every check passed." \
            "What it said last is at the end of its record, @LOG@."
        if [ $window = yes ] && lost behind; then
            say "  The end of the record is missing some lines."
        fi
        advice "Please keep that file and report it. START-HERE.txt says how."
        exit 1
    fi
    # What follows "$1" in each line of the record that begins with it, before the checks' last line. What stands
    # after that line can be a program's in the machine, and is none of the result (TASKS item 428).
    each_before() {
        plain @LOG@ | LC_ALL=C awk -v begins="$1" -v last='@LAST_LINE@' '
            index($0, last) { exit }
            index($0, begins) == 1 { print substr($0, length(begins) + 1) }'
    }
    # The same of the first such line alone.
    said_before() { each_before "$1" | LC_ALL=C sed -n 1p; }
    # The same of each such line behind the checks' last one.
    each_behind() {
        plain @LOG@ | LC_ALL=C awk -v begins="$1" -v last='@LAST_LINE@' '
            behind && index($0, begins) == 1 { print substr($0, length(begins) + 1) }
            index($0, last) { behind = 1 }'
    }
    # The result is the last page's own sentence, which says whether a failure is expected. That is the system's
    # to say and not this file's: it knows more of the machine than the names of the checks.
    result=$(said_before '@RESULT@')
    verdict=$(said_before '@VERDICT@' | sed 's/ proofs / checks /')
    shown=${result:-$verdict}
    # The system does not know whether this start has a window. Without one nobody can have pressed a key, so where it
    # asks for a new start because keys came, the row asks for a report (TASKS item 429).
    if [ $window = no ]; then
        case $shown in
        *'@AGAIN@') shown="${shown%@AGAIN@}@REPORT@" ;;
        esac
    fi
    say "" "@NAME@ started, checked itself and finished. Its result:" "  $shown"
    failed=${verdict#*; failed: }
    [ -z "$result" ] || [ "$failed" = "$verdict" ] || say "  FAILED: $failed"
    # The checks that had nothing to test, a row each with its reason (TASKS item 430).
    each_before '@EMPTY@' | while IFS= read -r empty; do
        say "  Nothing to test: $empty"
    done
    parts=$(said_before '@PARTS@')
    [ -z "$parts" ] || say "  Did not work, or was not tested: $parts"
    # The checks that could not be measured, which are not counted as passed (TASKS item 278).
    unmeasured=$(said_before '@UNMEASURED@')
    [ -z "$unmeasured" ] || say "  NOT MEASURED: $unmeasured" @UNMEASURED_SAY@
    # The checks that could not check what they are for, a row each with its reason (TASKS item 429). If that is the
    # keyboard's, because keys kept coming, what to do stands under it: to start again, where the result asks for that.
    each_before '@UNCHECKED@' | while IFS= read -r unchecked; do
        say "  Not checked: $unchecked"
        [ "$unchecked" = '@KEYS_CAME@' ] || continue
        if [ $window = no ]; then
            say "    This start has no window, so nobody can have pressed a key." \
                "    That is a fault. Please keep @LOG@ and report it." \
                "    START-HERE.txt says how."
            continue
        fi
        case $result in
        *'@AGAIN@') say @AGAIN_SAY@ ;;
        esac
    done
    # Two results are good, and only they give the status 0: every check passed, or whatever did not was expected here. Any
    # other gives 1, so one that asks for a report or for a new start, one that is not whole, none at all, and one that a
    # later system brings (TASKS item 428). The kernel's timer came late, and it went on: that alone is no fault, and it
    # is said only under those two.
    outcome=1
    case $result in
    '@PASSED@' | *'@EXPECTED@')
        outcome=0
        ! recorded '@LATE@' ||
            say "  Your computer was probably busy or slow, so some checks took longer." \
                "  That is no fault."
        # Somebody ended the test picture from the keyboard, which is no fault either (TASKS item 425). The last page says
        # so too, but it comes behind the typing program, where a person may have closed the window. That line of the
        # record's counts as a whole, and before the checks' last line alone. Without a window nobody can have done it.
        if [ $window = yes ] && each_before '@PICTURE@' | LC_ALL=C grep -q -x -F '@TAKEN_BACK@'; then
            say "  The test picture was ended early from the keyboard. That is no fault."
        fi
        ;;
    esac
    # What became of the program that a person types into. It runs behind the checks' last line, so the result says nothing
    # of it (TASKS item 444; ADR-0021's Amendment 2, P5). These rows are only for a start with a window: without one this
    # file ends the machine at that line, and behind it only a stop of the system counts. And they are only under a result.
    # Each is this file's own, and has nothing from the record. "asks" is what the start asks for in the end: nothing, or
    #   report   a report, for a row that says what is wrong;
    #   memory   the same, for memory that was not shown to be free;
    #   gaps     the same, for the lines that the record's end lacks, where nothing else asks;
    #   busy     another start, for memory that could not be counted in time;
    #   again    another start, since the program had not started yet;
    #   running  a report only if the person did not leave by themselves.
    asks=
    gaps=
    if [ $window = yes ] && lost behind; then
        gaps=yes
    fi
    if [ $window = yes ] && [ -n "$result" ]; then
        # Behind the line that says it started, the first one is on its end and the next one on its memory. Only the first
        # of the two comes if it did not start.
        about=$(each_behind '@PROGRAM@')
        ending=$(printf '%s\n' "$about" | LC_ALL=C grep -v -x -F '@STARTED@' | LC_ALL=C sed -n 1p)
        memory=$(printf '%s\n' "$about" | LC_ALL=C grep -v -x -F '@STARTED@' | LC_ALL=C sed -n 2p)
        case $ending in
        '@DID_NOT_START@')
            say "  The typing program FAILED: it did not start."
            asks=report
            ;;
        '@BY_A_FAULT@'*)
            say "  The typing program FAILED: an error ended it."
            asks=report
            ;;
        '')
            if [ -n "$about" ]; then
                # Whoever pressed Ctrl+C left while it ran, and knows that.
                [ -n "$stopping" ] || {
                    say "  The typing program was still running when the window closed."
                    asks=running
                }
            elif [ -z "$gaps" ] && [ -z "$(each_before '@PROGRAM@')" ]; then
                # Not where lines are missing, since its line can be one of those. Nor where a line before the last one
                # says why it was not to start.
                say "  The typing program had not started yet."
                asks=again
            fi
            ;;
        esac
        case $memory in
        '@NOT_ACCOUNTED_FOR@')
            say "  The system could not show that the typing program's memory was free again."
            asks=${asks:+report}
            asks=${asks:-memory}
            ;;
        '@NOT_IN_TIME@')
            say "  The typing program's memory could not be counted in time."
            asks=${asks:+report}
            asks=${asks:-busy}
            ;;
        esac
    fi
    if [ -n "$gaps" ]; then
        say "  The end of the record is missing some lines."
        case $asks$outcome in
        0 | running0) asks=gaps ;;
        *) asks=report ;;
        esac
    fi
    [ -z "$asks" ] || say ""
    case $asks in
    report | memory | gaps)
        [ $asks != memory ] || say "That is the simulated computer's memory, and not yours."
        [ $asks != gaps ] || say "One of them may have said that the typing program failed."
        say "Please keep @LOG@, in this folder, and report it." "START-HERE.txt says how."
        exit 1
        ;;
    esac
    # Under a result that asks for something itself, its own request is the one that stands. So nobody is asked to start
    # again there, or told that nothing is wrong. Nor is whoever pressed Ctrl+C before the program had started: they know
    # that they left. The row stays, since they may not know that it never came.
    case $asks$outcome in
    busy0)
        say "That is the simulated computer's memory, and not yours." \
            "Your computer may only have been busy. Please close other programs and start" \
            "it again: each start is a new one." \
            "If this happens twice, please keep @LOG@ and report it." \
            "START-HERE.txt says how."
        exit 1
        ;;
    again0)
        [ -n "$stopping" ] || {
            say "If you left at that moment, nothing is wrong." \
                "Please start it again: each start is a new one." \
                "If this happens twice, please keep @LOG@ and report it." \
                "START-HERE.txt says how."
            exit 1
        }
        ;;
    esac
    where_it_is "$result"
    if [ "$asks" = running ] && [ $outcome = 0 ]; then
        say "If you closed the window to leave, nothing is wrong. If it closed by itself," \
            "or the program had stopped answering, please report it." \
            "START-HERE.txt says how."
    fi
    exit $outcome
fi
unfinished "It ended before @NAME@ had finished."
exit 1
