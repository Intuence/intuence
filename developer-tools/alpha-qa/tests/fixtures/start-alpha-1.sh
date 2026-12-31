#!/bin/sh
# Starts Intuence Operating System in QEMU, from the folder this file is in. START-HERE.txt says what it is.
# It asks for no administrator rights. It installs, downloads and sends nothing. It writes only in
# this folder: in run/, and the record, intuence-log.txt.
set -u

say() { printf '%s\n' "$@"; }
stop() {
    say "" "$@" "" "Intuence Operating System was not started."
    exit 1
}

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
    stop "Please leave one out: --full-screen fills the screen, and --headless has no window."
fi

if [ "$(id -u)" = 0 ]; then
    stop "Please start this as an ordinary user, without sudo. It needs no administrator rights."
fi
CDPATH='' cd -- "$(dirname -- "$0")" || stop "Its own folder cannot be opened."

say "Intuence Operating System, Alpha 1 (0.1.0-alpha.1), a development snapshot" ""
cat <<'TEXT'
  * NEVER use it for real data.
  * Use it only in QEMU. It has never fully started elsewhere.
  * AI tools wrote almost all of it. No person has reviewed it line by line.
  * Its signature uses a test key that anyone can use. To check your copy,
    compare the file's SHA-256 with the published one.
TEXT
say ""

# The whole package, as it was made?
[ -f MANIFEST.txt ] || stop \
    "The package's other files are not here. Unpack the whole ZIP file first, and start this from" \
    "the folder that comes out of it."
cat MANIFEST.txt >/dev/null 2>&1 || stop \
    "The files in this folder cannot be read. On a Mac it may be that macOS does not let Terminal read" \
    "this folder. Move it to your home folder, and start it there."
if command -v shasum >/dev/null 2>&1; then
    checked=$(shasum -a 256 -c MANIFEST.txt 2>/dev/null)
elif command -v sha256sum >/dev/null 2>&1; then
    checked=$(sha256sum -c MANIFEST.txt 2>/dev/null)
else
    say "This computer has no program that checks the package's files, so they were not checked."
fi || stop "These files are missing or damaged. Unpack the ZIP file again:" \
    "$(printf '%s\n' "$checked" | grep -v ': OK$')"

# What the machine writes goes into run/, and the package's own files never change.
if ! mkdir -p run 2>/dev/null || [ ! -w run ] || [ ! -w . ]; then
    stop "This folder cannot be written to. Move it to a place of your own, for example your" \
        "Documents, and start it there."
fi
other=$(cat run/process 2>/dev/null)
case $other in
'' | *[!0-9]*) ;;
*)
    if kill -0 "$other" 2>/dev/null; then
        stop "It is already running from this folder, as process $other. Close its window first." \
            "If it is not running, delete the folder run and start this again."
    fi
    ;;
esac
echo $$ >run/process
trap 'rm -f run/process' EXIT
trap 'exit 130' HUP INT TERM

# QEMU itself.
qemu=$(command -v qemu-system-x86_64)
if [ -z "$qemu" ]; then
    for folder in /opt/homebrew/bin /usr/local/bin /opt/local/bin; do
        if [ -x "$folder/qemu-system-x86_64" ]; then
            qemu=$folder/qemu-system-x86_64
            break
        fi
    done
fi
[ -n "$qemu" ] || stop \
    "It needs QEMU, a free program that runs a computer inside yours, and cannot find it: there is" \
    "no qemu-system-x86_64 in your PATH, nor in /opt/homebrew/bin /usr/local/bin /opt/local/bin." \
    "START-HERE.txt says how to get it."
version=$("$qemu" --version 2>/dev/null | sed -n 's/^QEMU emulator version \([0-9.]*\).*/\1/p')
[ -n "$version" ] || stop "$qemu does not say which version it is."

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
    "QEMU is here, but not its UEFI firmware for x86-64, which Intuence Operating System starts from. None of the" \
    "lists in these folders names one:" "$(lists)" \
    "START-HERE.txt says how to get it."
code=$(printf '%s\n' "$firmware" | sed -n 1p)
variables=$(printf '%s\n' "$firmware" | sed -n 2p)
# QEMU's own template for the firmware's variables, where it has one. Where it has none, as QEMU 11.2 has none for
# x86-64, the package's one store, QEMU 11.1.3's own empty template, for a code file of 3653632 bytes; a code
# file of any other length is refused (TASKS item 389). Either is copied into run/ for each start, and named there by
# its name, never its path, which can hold the person's own name.
from="QEMU's own template, ${variables##*/}"
if [ ! -r "$variables" ]; then
    length=$(($(wc -c <"$code")))
    store=
    case $length in
    3653632) store=firmware-variables/528k.fd ;;
    esac
    [ -n "$store" ] || stop \
        "QEMU's UEFI firmware for x86-64 is here, but not the file for its settings." \
        "This folder has one of its own, but only for firmware of 3653632 bytes," \
        "and yours is $length bytes. Please get QEMU the way START-HERE.txt says." \
        "If yours came that way, please report it, with your QEMU's version, $version." \
        "START-HERE.txt says how."
    variables=$store
    from=$store
fi

# The processor: the computer's own where Linux lends it and it has what Intuence Operating System needs.
processor=software
if [ $software = no ] && [ "$(uname -sm)" = "Linux x86_64" ] && [ -r /dev/kvm ] && [ -w /dev/kvm ]
then
    flags=" $(sed -n 's/^flags[^:]*: //p' /proc/cpuinfo | sed -n 1p) "
    missing=
    for flag in lm fpu cmov sse sse2 pni ssse3 sse4_1 sse4_2 popcnt cx16 lahf_lm avx avx2 fma f16c bmi1 bmi2 abm movbe xsave; do
        case $flags in
        *" $flag "*) ;;
        *) missing="$missing $flag" ;;
        esac
    done
    if [ -z "$missing" ]; then
        processor=kvm
    else
        say "Your computer's processor lacks what Intuence Operating System needs:$missing."
    fi
fi
if [ $processor = software ] && [ "${version%%.*}" -lt 9 ]; then
    # The other way out, where this computer has KVM and only this start did not use it.
    set -- "Please get a newer QEMU."
    if [ "$(uname -sm)" = "Linux x86_64" ] && [ -e /dev/kvm ] && [ -z "${missing:-}" ]; then
        group=$(ls -l /dev/kvm | awk '{ print $4 }')
        if [ $software = yes ]; then
            set -- "Please start this without --software, or get a newer QEMU."
        elif [ "$group" != root ]; then
            set -- "Please get a newer QEMU, or use your computer's own processor, through KVM. That is for" \
                "the members of its group $group: an administrator of this computer can add you to it," \
                "and you sign in again."
        fi
    fi
    stop "Your QEMU is $version. Its software processor has no x2APIC, which Intuence Operating System needs. The first" \
        "one that has it is QEMU 9.0." "$@"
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
        "This QEMU has no window of its own. On Ubuntu, the package qemu-system-gui adds it." \
        "Without a window: sh start.sh --headless"
fi
# The system draws no mouse pointer, and these two would hide the person's own while it is over the window.
pointer=
case $display in cocoa | sdl) pointer=,show-cursor=on ;; esac
# A Mac's window that fills the screen from the start. Nobody has seen GTK's or SDL's do so and come back.
size=
if [ $filled = yes ]; then
    [ $display = cocoa ] || stop \
        "Please start this without --full-screen, which has been tried only in QEMU's own window on a Mac."
    size=,zoom-to-fit=on,full-screen=on
    # Its lines have to be seen too.
    [ -t 0 ] && [ -t 1 ] ||
        stop "Please start this in Terminal: --full-screen waits until you press Enter there."
    # It hides this window, so how to leave comes first, with the time that a person needs to read it. Nothing of an
    # earlier start has been touched yet.
    not_started() {
        say "" "Stopped. Intuence Operating System was not started."
        exit 130
    }
    trap not_started HUP INT QUIT TERM
    say "" "In full screen, a Mac hides the window's buttons." \
        "To leave, press Command+Tab to come back to this window, and then Control+C." \
        "Press Enter, and it fills your screen. To stop now, press Control+C."
    # An input that ends without Enter is no Enter, and neither is a "no", or a line typed before the question.
    read -r answer && [ -z "$answer" ] || not_started
    trap 'exit 130' HUP INT QUIT TERM
fi

rm -f run/test-disk.img run/firmware-variables.fd
cp test-disk.img run/test-disk.img && cp "$variables" run/firmware-variables.fd &&
    chmod u+w run/test-disk.img run/firmware-variables.fd &&
    printf '%s\n' "$from" >run/firmware-variables-from.txt ||
    stop "The files that the machine writes to could not be copied into run/. Is the disk full?"
[ ! -f intuence-log.txt ] || mv -f intuence-log.txt intuence-log-before.txt

# The machine. A comma inside a path is written twice for QEMU.
code=$(printf '%s\n' "$code" | sed 's/,/,,/g')
if [ $processor = kvm ]; then
    set -- \
        -machine q35,i8042=off,accel=kvm,kernel-irqchip=split \
        -cpu host
else
    set -- \
        -machine q35,i8042=off \
        -cpu max
fi
set -- "$@" \
    -nodefaults \
    -no-user-config \
    -no-reboot \
    -name 'Intuence Operating System' \
    -m 512M \
    -smp 2 \
    -object memory-backend-ram,id=onuma0,size=256M \
    -object memory-backend-ram,id=onuma1,size=256M \
    -numa node,nodeid=0,memdev=onuma0 \
    -numa node,nodeid=1,memdev=onuma1 \
    -numa dist,src=0,dst=1,val=21 \
    -drive if=pflash,format=raw,readonly=on,file="$code" \
    -drive if=pflash,format=raw,file=run/firmware-variables.fd \
    -device intel-iommu,intremap=on,eim=on \
    -drive if=none,id=nvme0,format=raw,file=run/test-disk.img \
    -device nvme,serial=TESTDISK0001,drive=nvme0 \
    -netdev user,id=net0,restrict=on,tftp=net \
    -device virtio-net-pci,netdev=net0,mac=52:54:00:aa:bb:cc,disable-legacy=on,iommu_platform=on \
    -drive if=none,id=boot,format=raw,readonly=on,file=fat:boot \
    -device virtio-blk-pci,drive=boot,disable-legacy=on,bootindex=0 \
    -vga std \
    -device virtio-tablet-pci,disable-legacy=on \
    -display $display$pointer$size \
    -monitor none \
    -serial file:intuence-log.txt
# The MiB of memory that this file gives the machine, after its -m, for a start that had too little (TASKS item 264).
given=
next=no
for argument in "$@"; do
    if [ $next = yes ]; then
        given=${argument%M}
        break
    fi
    [ "$argument" != -m ] || next=yes
done

say "QEMU: $version. Intuence Operating System was tested with 11.2.0."
if [ $processor = kvm ]; then
    say "Processor: this computer's own, through KVM."
else
    say "Processor: QEMU's software processor, which is much slower than your computer's own."
fi
recorded() { LC_ALL=C grep -q -F "$1" intuence-log.txt 2>/dev/null; }
finished() { recorded 'intuence-kernel: M1 entry complete; halting'; }
# Whether the record has a line after which neither the system nor its loader goes on: a refusal, a processor that lacks
# what the system needs, a fault in its own code, or a kernel that the loader refused (TASKS item 338).
stopped() { LC_ALL=C grep -q -F -e 'intuence-kernel: boot refused' -e ': CPU baseline failed' -e '; the kernel is not started' -e 'intuence-kernel: supervisor protection from user pages is not in force' -e 'intuence-kernel: panic:' -e 'intuence-kernel: rsp ' -e 'intuence-kernel: the kernel did not start on the boot flow' -e 'intuence-kernel: the memory map needs more page tables than can be counted' -e 'intuence-kernel: no usable region can hold' -e 'intuence-kernel: frame allocator: TooManyReserved' -e 'intuence-kernel: frame allocator: BitmapTooSmall' -e 'intuence-kernel: invalid boot info' -e 'intuence-kernel: invalid image' -e 'intuence-boot: kernel rejected' -e 'intuence-boot: panic:' intuence-log.txt 2>/dev/null; }
# What the record says of a stop, on one row two spaces in, without the first word of its line, and cut to 76
# characters with "..." (TASKS item 338). "$1" is what the start file looked for, and "$2" which line to say:
#   line    the line that has "$1";
#   before  the last line before it that has "$3", which names an exception, where "$1" has only its registers;
#   fault   a fault's line, whose words Rust writes on the next line: those words first, if that line is not the
#           system's or its loader's own, and then the place, without its colon.
said() {
    LC_ALL=C awk -v from="$1" -v how="$2" -v named="${3:-}" -v width=76 \
        -v kernel='intuence-kernel: ' -v loader='intuence-boot: ' '
        { sub(/\r$/, "") }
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
        }' intuence-log.txt
}
# The row that a start which ended early begins with: the caller's, unless it is the one that each reason's own rows say
# in their words.
lead() {
    if [ "$1" = "It ended before Intuence Operating System had finished." ]; then say ""; else say "" "$1"; fi
}
# Where this file was changed to give the machine other memory than it came with, and the manifest with it: how much,
# and that the start file gives what it came with (TASKS items 264 and 338).
given_row() {
    [ "$given" = 512 ] ||
        say "It was started with $given MiB. The start file gives it 512 MiB: start it again from the start file, unchanged."
}
# The rows for a processor that lacks what the system needs, whose names are "$1", each after a space (QA's E3,
# TASKS items 22, 338 and 374). The version is this computer's.
lacking() {
    say "$ended Its record, intuence-log.txt," "says the processor it was given lacks what Intuence Operating System needs:$1."
    if [ $processor = kvm ]; then
        say "That is your computer's own processor, through KVM. Start it again as before, with --software" \
            "after start.sh. If that ends so too, please keep intuence-log.txt and report it. START-HERE.txt says how."
    else
        say "It was given QEMU's software processor, which should have all that Intuence Operating System" \
            "needs. Please keep intuence-log.txt and report it, with your QEMU's version, $version." \
            "START-HERE.txt says how."
    fi
}
# The rows for a check that failed which the system cannot go on without, whose names are "$1" (ADR-0013, TASKS items
# 338 and 374).
refusing() {
    say "$ended Its record, intuence-log.txt," "says what failed that it cannot go on without: $1. So it stopped." \
        "Please keep intuence-log.txt and report it. START-HERE.txt says how."
}
# For whoever left a start that had not finished: whether something went wrong, and what to keep then.
unfinished() {
    ended="It ended before Intuence Operating System had finished."
    if recorded ': APIC timer is wrong'; then
        # The system refused its timer, which a busy or slow computer can make it do (TASKS item 269). These rows take
        # the place of the three below, and the first of them begins as the start that ended early does.
        lead "$1"
        say "$ended Its record, intuence-log.txt, says \"APIC timer is wrong\"." \
            "That can happen when your computer is slow or has too much else to do." \
            "Close other programs and try again: each start is a new one." \
            "If it happens again, please keep intuence-log.txt and report it. START-HERE.txt says how."
        return
    fi
    if recorded 'intuence-kernel: too little memory: '; then
        # The system had too little memory for its checks, and said so last (TASKS item 264). These rows take the place
        # of the three below, as the timer's do. The figures are the record's.
        lead "$1"
        short=$(LC_ALL=C sed -n 's/^intuence-kernel: too little memory: \([0-9]*\) MiB free as the checks began, and they need \([0-9]*\) MiB.*$/\1 \2/p' intuence-log.txt | head -n 1)
        say "$ended Its record, intuence-log.txt," \
            "says it had too little memory: ${short% *} MiB free as its checks began, where they need ${short#* } MiB."
        given_row
        return
    fi
    # The other lines after which the system or its loader stops, each with rows of its own in place of the three below
    # (TASKS item 338). The names, the words and the version are the record's and this computer's. The processor's rows
    # are the same where its loader refused it, before the system started (TASKS item 22).
    if recorded ': CPU baseline failed' || recorded '; the kernel is not started'; then
        lead "$1"
        lacks=$(LC_ALL=C sed -n -e 's/^.*missing:\(.*\): CPU baseline failed.*$/\1/p' \
            -e 's/^.*missing:\(.*\); the kernel is not started.*$/\1/p' intuence-log.txt | head -n 1)
        lacking "$lacks"
        return
    fi
    # The system cannot keep itself from user pages (TASKS item 374). Where the line before names a feature of the
    # processor as false, the rows are the processor's, naming it; where the processor has them all and a test of them
    # failed, they are those of a check that failed, named as the record names it.
    if recorded 'intuence-kernel: supervisor protection from user pages is not in force'; then
        lead "$1"
        lacks=
        for feature in SMEP SMAP; do
            LC_ALL=C grep -F ': supervisor isolation from user pages incomplete' intuence-log.txt 2>/dev/null | LC_ALL=C grep -q -F "$feature false" &&
                lacks="$lacks $feature"
        done
        if [ -n "$lacks" ]; then
            lacking "$lacks"
        else
            refusing "$(LC_ALL=C sed -n 's/^.*intuence-kernel: supervisor protection from user pages is not in force: \(.*\) failed.*$/\1/p' intuence-log.txt | head -n 1)"
        fi
        return
    fi
    if recorded 'intuence-kernel: boot refused'; then
        lead "$1"
        refusing "$(LC_ALL=C sed -n 's/^.*intuence-kernel: boot refused: \(.*\) failed; .*$/\1/p' intuence-log.txt | head -n 1)"
        return
    fi
    if recorded 'intuence-kernel: panic:' || recorded 'intuence-kernel: rsp '; then
        lead "$1"
        say "${ended%.}: it stopped on an error in its own" "code. Its record, intuence-log.txt, says:"
        if recorded 'intuence-kernel: panic:'; then said 'intuence-kernel: panic:' panic; else said 'intuence-kernel: rsp ' before 'intuence-kernel: exception '; fi
        say "Please keep intuence-log.txt and report it. START-HERE.txt says how."
        return
    fi
    # A halt on an error in its own code that has no place to name, such as a kernel that did not start on its boot flow
    # (TASKS item 378): a fault's rows, with its line.
    for line in 'intuence-kernel: the kernel did not start on the boot flow'; do
        recorded "$line" || continue
        lead "$1"
        say "${ended%.}: it stopped on an error in its own" "code. Its record, intuence-log.txt, says:"
        said "$line" line
        say "Please keep intuence-log.txt and report it. START-HERE.txt says how."
        return
    done
    # The memory map and the start-up information that the loader handed it, which it could not use.
    for line in 'intuence-kernel: the memory map needs more page tables than can be counted' 'intuence-kernel: no usable region can hold' 'intuence-kernel: frame allocator: TooManyReserved' 'intuence-kernel: frame allocator: BitmapTooSmall' 'intuence-kernel: invalid boot info' 'intuence-kernel: invalid image'; do
        recorded "$line" || continue
        lead "$1"
        say "${ended%.}: it could not use what its loader" "handed it. Its record, intuence-log.txt, says:"
        said "$line" line
        say "Please keep intuence-log.txt and report it, with your QEMU's version, $version. START-HERE.txt says how."
        given_row
        return
    done
    if recorded 'intuence-boot: kernel rejected'; then
        lead "$1"
        say "It ended before Intuence Operating System had started: its loader refused the kernel" \
            "it was given. Unpack the ZIP file again." \
            "If it ends so again, please report it. START-HERE.txt says how."
        return
    fi
    if recorded 'intuence-boot: panic:'; then
        lead "$1"
        say "It ended before Intuence Operating System had started: its loader stopped on an error in its own" \
            "code. Its record, intuence-log.txt, says:"
        said 'intuence-boot: panic:' panic
        say "Please keep intuence-log.txt and report it. START-HERE.txt says how."
        return
    fi
    if [ -n "${silent:-}" ]; then
        lead "$1"
        # The last line of the system's or its loader's own in the record, whole with its first word, two spaces in, as
        # printable ASCII and cut to 76 characters with "..." (TASKS item 374), so that a stop without its
        # own rows does not end bare.
        last=$(LC_ALL=C awk -v width=76 -v kernel='intuence-kernel: ' -v loader='intuence-boot: ' '
            { sub(/\r$/, "") }
            index($0, kernel) == 1 || index($0, loader) == 1 { line = $0 }
            END {
                if (line == "") exit
                gsub(/[^ -~]/, "?", line)
                if (length(line) > width) line = substr(line, 1, width - 3) "..."
                print "  " line
            }' intuence-log.txt 2>/dev/null)
        if [ -n "$last" ]; then
            say "${ended%.}: nothing new came in its record," \
                "intuence-log.txt, for 2 minutes, so the start file ended it." \
                "The last line it wrote there was:" "$last" \
                "Please keep intuence-log.txt, which says how far it came, and try" \
                "again: each start is a new one." \
                "If it happens again, please report it. START-HERE.txt says how."
        else
            say "${ended%.}: nothing new came in its record," \
                "intuence-log.txt, for 2 minutes, so the start file ended it. Please keep intuence-log.txt," \
                "which says how far it came, and try again: each start is a new one." \
                "If it happens again, please report it. START-HERE.txt says how."
        fi
        return
    fi
    # Ctrl+C without a window: the person chose to leave, and saw no dots or page to ask about.
    if [ "$1" = Stopped. ] && [ $window = no ]; then
        say "" "$1" "It had not finished. Its record, intuence-log.txt, says how far it came."
        return
    fi
    say "" "$1" \
        "Did it end by itself, had no new dot come for 2 minutes, or had its page given way to small" \
        "technical lines? Then please keep intuence-log.txt, which says how far it came, and try" \
        "again: each start is a new one."
}
if [ $filled = yes ]; then
    # How to leave was said before. Ctrl+C in this window is the way, and does what closing the machine's does:
    # the machine ends, and then comes its result, if it had one, or else what to do with the record. Ctrl+C reaches
    # QEMU too, or not, since a shell starts a program behind it without that signal. The same is true of Ctrl+\. So the
    # machine is asked to end here as well, and the record is whole only once it has.
    stopping=
    trap 'stopping=yes' HUP INT QUIT TERM
    "$qemu" "$@" 2>run/qemu-said.txt &
    machine=$!
    trap 'stopping=yes; kill $machine 2>/dev/null' HUP INT QUIT TERM
    [ -z "$stopping" ] || kill $machine 2>/dev/null
    while :; do
        wait $machine
        status=$?
        kill -0 $machine 2>/dev/null || break
    done
    # A second Ctrl+C does not take the result away.
    trap '' HUP INT QUIT TERM
    if [ -n "$stopping" ]; then
        finished || {
            unfinished "Stopped."
            exit 130
        }
        status=0
    fi
elif [ $window = yes ]; then
    say "It is running in its own window. To leave, close that window."
    # It opens with the machine's screen of 1280 by 800 as it is. With zoom-to-fit=on alone it would open so
    # small that nobody can read it. On a Mac another start fills the screen. In GTK's window another size is
    # the person's to choose. SDL's has no way that we have seen work.
    case $display in
    cocoa)
        say "To see it fill your screen, close that window and start it again, with --full-screen after start.sh." \
            "It keeps its shape, so a wider screen, such as 16:9, shows black bands at the sides." \
            "Please do not click its green button: it does not make the page larger, and it hides the window's buttons."
        ;;
    gtk) say "To make it larger or smaller: press Ctrl, Alt and the plus or the minus key together." ;;
    esac
    # The machine's tablet keeps QEMU from taking the pointer. A Mac's title and SDL's speak of releasing it all the
    # same, and the keys are for a QEMU that does take it.
    keys="Ctrl, Alt and G"
    [ $display != cocoa ] || keys="Control, Option and G"
    say "Your mouse pointer can leave the window, whatever its title says. If not, press $keys together."
    "$qemu" "$@" 2>run/qemu-said.txt
    status=$?
else
    say "It is running without a window, and ends when it has finished or has stopped. To leave before, press Ctrl+C."
    # A signal that comes before the machine's number is known is acted on once it is, so that none
    # leaves QEMU running.
    stopping=
    trap 'stopping=yes' HUP INT TERM
    "$qemu" "$@" 2>run/qemu-said.txt &
    machine=$!
    trap 'stopping=yes; kill $machine 2>/dev/null' HUP INT TERM
    [ -z "$stopping" ] || kill $machine 2>/dev/null
    # The machine is ended here once the record has the system's last line, or 3 seconds after a line after which
    # neither the system nor its loader goes on, so that what they write right after it is in the record too. A record
    # that has not grown for 120 seconds is of a start that is stuck, by START-HERE.txt's own rule, which nobody
    # can see here (TASKS item 338). Each round takes a second at least, so neither ends it sooner than its count says.
    status=
    since=0
    quiet=0
    size=
    silent=
    while [ -z "$stopping" ] && kill -0 $machine 2>/dev/null; do
        if finished; then
            status=0
        elif stopped; then
            since=$((since + 1))
            [ $since -le 3 ] || status=0
        fi
        now=$(LC_ALL=C wc -c intuence-log.txt 2>/dev/null)
        if [ "$now" = "$size" ]; then quiet=$((quiet + 1)); else size=$now; quiet=0; fi
        [ $quiet -lt 120 ] || {
            silent=yes
            status=0
        }
        [ -z "$status" ] || break
        sleep 1
    done
    [ -z "$status" ] || kill $machine 2>/dev/null
    while :; do
        wait $machine
        ended_with=$?
        kill -0 $machine 2>/dev/null || break
    done
    # A second Ctrl+C does not take the result away.
    trap '' HUP INT TERM
    [ -n "$status" ] || status=$ended_with
    # Ctrl+C, as in a full screen: the result, if it had one, or else what to do with the record.
    if [ -n "$stopping" ]; then
        finished || {
            unfinished "Stopped."
            exit 130
        }
        status=0
    fi
fi

if [ $status != 0 ]; then
    if grep -q "'fat'\|vvfat" run/qemu-said.txt; then
        say "" "This QEMU cannot show a folder as a disk, and Intuence Operating System needs that to start." \
            "Some Linux distributions leave it out. QEMU said:"
    else
        say "" "QEMU stopped with an error. It said:"
    fi
    cat run/qemu-said.txt
    say "" "Intuence Operating System was tested with QEMU 11.2.0. Yours is $version."
    exit 1
fi
if finished; then
    said_after() { LC_ALL=C sed -n "s/^$1//p" intuence-log.txt | tr -d '\r' | tail -n 1; }
    # The result is the last page's own sentence, which says whether a failure is expected. That is the system's
    # to say and not this file's: it knows more of the machine than the names of the checks.
    result=$(said_after 'intuence-kernel: alpha: RESULT: ')
    verdict=$(said_after 'intuence-kernel: boot verdict: ' | sed 's/ proofs / checks /')
    say "" "Intuence Operating System started, checked itself and finished. Its result:" "  ${result:-$verdict}"
    failed=${verdict#*; failed: }
    [ -z "$result" ] || [ "$failed" = "$verdict" ] || say "  FAILED: $failed"
    parts=$(said_after 'intuence-kernel: alpha: did not work, or was not tested: ')
    [ -z "$parts" ] || say "  Did not work, or was not tested: $parts"
    # The checks that could not be measured, which are not counted as passed (TASKS item 278).
    unmeasured=$(said_after 'intuence-kernel: alpha: not measured: ')
    [ -z "$unmeasured" ] || say "  NOT MEASURED: $unmeasured" '    The computer had too much else to do at the time to measure this check.' '    It is not counted as passed. A start on an idle computer may measure it.'
    # The kernel's timer came late, and it went on. That alone is no fault, and it is said only where the result says
    # that nothing else is one: not under a result that asks for a report, and not under one that is not whole.
    case $result in
    'all 87 checks passed.' | *'as expected here.')
        ! recorded 'late under a hypervisor' ||
            say "  Your computer was probably busy or slow, so some checks took longer. That is no fault."
        ;;
    esac
    say "The full record is in intuence-log.txt, in this folder."
    exit 0
fi
unfinished "It ended before Intuence Operating System had finished."
[ $window = yes ] || exit 1
