#!/usr/bin/env bash
# TASKS item 379's CONTROL, on a control branch only, never merged (its plan t379-own-qemu-plan-v2, section 4, job 1).
# Is QEMU 11.2.0's release archive signed by the key that QEMU's own download page names?
#
# The archive comes from download.qemu.org and the key from keys.openpgp.org, two places. The fingerprint and the key's
# address are as https://www.qemu.org/download/ gave them on 2026-12-22. The archive's SHA-256 is the one that
# Homebrew's formula gives for it.
#
# It passes only if gpgv, which is given this one key, finds a good signature by it and says nothing against it; and if
# the same check of a copy with one byte changed fails as a bad signature. It prints no name and no mail address from
# the key. Nothing is kept but the log, and two outputs for the next job: the digest of the file that passed, and its
# length in bytes.
set -euo pipefail

readonly VERSION=11.2.0
readonly ARCHIVE=qemu-$VERSION.tar.xz
readonly ADDRESS=https://download.qemu.org/$ARCHIVE
readonly SHA256=baae6eac4a6dbeffaff194e23f0fe7f72514480071bb2d0f0e9b70c3b4aaded5
readonly FINGERPRINT=CEACC9E15534EBABB82D3FA03353C9CEF108B584
readonly KEY_ADDRESS=https://keys.openpgp.org/vks/v1/by-fingerprint/$FINGERPRINT
# The byte that the control changes, counted from 0.
readonly CHANGED_AT=4096

say() {
  echo "signature: $*"
}

stop() {
  echo "::error::signature: $*" >&2
  exit 1
}

# fetch ADDRESS FILE: over HTTPS alone, also where the site sends the request on, which is said. Only 200 is taken. What
# came is checked by what follows, by its digest, its signature or its fingerprint, and never by where it came from.
fetch() {
  local answer code redirects last
  answer=$(curl -sSL --max-time 900 --proto '=https' --proto-redir '=https' -o "$2" \
    -w '%{http_code} %{num_redirects} %{url_effective}' "$1") || stop "$1 could not be fetched"
  read -r code redirects last <<< "$answer"
  [[ $code == 200 ]] || stop "$1 answered $code"
  [[ -s $2 ]] || stop "$1 gave an empty file"
  [[ $redirects == 0 ]] || say "$1 was sent on $redirects time(s), and came from the host $(cut -d/ -f3 <<< "$last")"
}

# The one key: it must be alone in its file, have the fingerprint above, and be neither expired nor revoked.
check_key() {
  local listed=$1 count validity fingerprint
  count=$(awk -F: '$1 == "pub" { n++ } END { print n + 0 }' "$listed")
  [[ $count == 1 ]] || stop "the key file holds $count keys, not one"
  validity=$(awk -F: '$1 == "pub" { print $2 }' "$listed")
  fingerprint=$(awk -F: '$1 == "pub" { seen = 1; next } seen && $1 == "fpr" { print $10; exit }' "$listed")
  [[ $fingerprint == "$FINGERPRINT" ]] || stop "the key's fingerprint is $fingerprint, not $FINGERPRINT"
  case $validity in
    *[dDeEiIrR]*) stop "gpg calls this key disabled, expired, invalid or revoked: $validity" ;;
  esac
  awk -F: '$1 == "pub" { printf "signature: the key: %s bits, algorithm %s, made at %s, expires %s\n", $3, $4, $6, $7 == "" ? "never" : $7 }' "$listed"
  say "the key's fingerprint, computed here: $fingerprint, as QEMU's download page prints it"
}

# verify FILE NAME: gpgv's own words on FILE go to NAME.status and NAME.words. Its exit status is the function's.
verify() {
  gpgv --homedir "$PWD/home" --keyring "$PWD/key.gpg" --status-fd 3 "$ARCHIVE.sig" "$1" 3> "$2.status" 2> "$2.words"
}

# The status words of NAME, without any name or mail address. The first five say one after the key's id, so they are cut
# there. The next six hold ids, numbers and times alone, and are printed whole. Of every other line only its first word
# is printed: NEWSIG, for one, can hold the signer's mail address.
words() {
  sed -n -E \
    -e 's/^\[GNUPG:\] (GOODSIG|BADSIG|EXPSIG|EXPKEYSIG|REVKEYSIG) ([0-9A-F]+).*$/\1 \2/p; t' \
    -e 's/^\[GNUPG:\] ((VALIDSIG|ERRSIG|NO_PUBKEY|KEYEXPIRED|KEYREVOKED|SIGEXPIRED)( .*)?)$/\1/p; t' \
    -e 's/^\[GNUPG:\] ([A-Z_]+).*$/\1/p' \
    "$1.status"
}

# count NAME WORD: how many status lines of NAME have WORD first.
count() {
  awk -v word="$2" '$1 == "[GNUPG:]" && $2 == word { n++ } END { print n + 0 }' "$1.status"
}

main() {
  [[ -n ${RUNNER_TEMP:-} && -n ${GITHUB_OUTPUT:-} && -n ${GITHUB_STEP_SUMMARY:-} ]] || stop "this script is CI's"
  local work=$RUNNER_TEMP/control-379-signature
  mkdir "$work"
  cd "$work"
  mkdir -m 700 home

  fetch "$ADDRESS" "$ARCHIVE"
  fetch "$ADDRESS.sig" "$ARCHIVE.sig"
  local computed size
  computed=$(sha256sum "$ARCHIVE" | cut -d' ' -f1)
  size=$(stat -c %s "$ARCHIVE")
  [[ $computed == "$SHA256" ]] || stop "$ARCHIVE has the SHA-256 $computed, not $SHA256"
  say "$ARCHIVE: $size bytes, SHA-256 $computed, as Homebrew's formula gives it"

  fetch "$KEY_ADDRESS" key.asc
  gpg --homedir "$PWD/home" --batch --with-colons --show-keys key.asc > key.listed 2> key.words ||
    stop "gpg cannot read the key file"
  check_key key.listed
  gpg --homedir "$PWD/home" --batch --dearmor < key.asc > key.gpg

  local status=0
  verify "$ARCHIVE" whole || status=$?
  words whole | sed 's/^/signature: gpgv on the archive: /'
  [[ $status == 0 ]] || stop "gpgv ended with $status on the archive, so its signature is not good"
  [[ $(count whole GOODSIG) == 1 && $(count whole VALIDSIG) == 1 ]] || stop "gpgv did not give exactly one good signature"
  local against
  for against in BADSIG ERRSIG EXPSIG EXPKEYSIG REVKEYSIG NO_PUBKEY KEYEXPIRED KEYREVOKED SIGEXPIRED; do
    [[ $(count whole "$against") == 0 ]] || stop "gpgv also says $against"
  done
  local signer hash
  signer=$(awk '$2 == "VALIDSIG" { print $NF }' whole.status)
  hash=$(awk '$2 == "VALIDSIG" { print $10 }' whole.status)
  [[ $signer == "$FINGERPRINT" ]] || stop "the signature is by $signer, not by $FINGERPRINT"
  # OpenPGP's own numbers: 8 is SHA-256, 9 is SHA-384 and 10 is SHA-512. 1, 2 and 3 are older and weak.
  case $hash in
    8 | 9 | 10) say "the signature is made over hash algorithm $hash (8 is SHA-256, 9 SHA-384, 10 SHA-512)" ;;
    *) stop "the signature is made over hash algorithm $hash, which is none of SHA-256, SHA-384 and SHA-512" ;;
  esac

  # The control: one byte changed, and nothing else.
  cp "$ARCHIVE" changed
  local old new
  old=$(od -An -tu1 -j "$CHANGED_AT" -N 1 changed | tr -d ' ')
  new=$(((old + 1) % 256))
  # shellcheck disable=SC2059 # the format is the byte itself, in octal
  printf "\\$(printf '%03o' "$new")" | dd of=changed bs=1 seek="$CHANGED_AT" conv=notrunc status=none
  local differing=0
  cmp -l "$ARCHIVE" changed > differing || differing=$?
  [[ $differing == 1 && $(wc -l < differing) == 1 ]] || stop "the control's copy does not differ in exactly one byte"
  status=0
  verify changed changed || status=$?
  words changed | sed 's/^/signature: gpgv on the changed copy: /'
  [[ $status != 0 && $(count changed BADSIG) == 1 && $(count changed GOODSIG) == 0 ]] ||
    stop "the control failed: the changed copy was not refused as a bad signature (gpgv ended with $status)"
  say "the control holds: the copy with byte $CHANGED_AT changed from $old to $new is refused as a bad signature"

  echo "sha256=$computed" >> "$GITHUB_OUTPUT"
  echo "size=$size" >> "$GITHUB_OUTPUT"
  say "$ARCHIVE is signed by $FINGERPRINT; $size bytes; SHA-256 $computed" | tee -a "$GITHUB_STEP_SUMMARY"
}

main "$@"
