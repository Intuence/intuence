# TASKS item 459: a datagram that the network card's check damages is always thrown away

- **Files:** `framekernel/src/net.rs`: `Udp::damage`, new, with its host test; `framekernel/src/virtionet.rs`: `transmit_dhcp` and
  `send_udp`, which call it
- **Authoring agent or contributor:** lane B (Claude Opus 5.6), 2026-12-26. The coordinating session, an AI session, found the fault
  and its cause in a boot's log, and the Founder session set what the change must do
- **Applicable specifications:** RFC 768, for a UDP checksum of zero; RFC 1071, for the sum
- **Architecture decision:** none new
- **Source dependencies:** unchanged
- **Toolchain requirements:** unchanged
- **Code review:** no person has reviewed it
- **Licensing status:** unchanged
- **Test evidence:** the crate's host test `a_damaged_datagram_is_refused_whatever_its_checksum_was`, and one planted fault in it
- **Known external firmware/data dependencies:** none
- **Open-source references consulted (§3):** none

## Narrative

The network card's check shows that the kernel sends a lost message again. To lose one, it damages the checksum of its first DHCP
DISCOVER and of its first TFTP request, and the server throws each away.

**What was wrong.** The damage turned over the checksum's low byte. If the true checksum is 0x00FF, that leaves 0, and in UDP 0 means
that there is no checksum. The server then accepts the message, nothing is sent again, and the check fails, since it asks for exactly
one message sent again. So it could give a wrong "failed", and never a wrong "passed".

**How often.** The DISCOVER's checksum changes with its random transaction ID, and about 1 in 65,536 gives 0x00FF. The TFTP request's
changes with its port, and none of the 16,384 ports that the kernel takes gives it.

**What changed.** One function damages the datagram in both places. It turns over the same byte as before, and writes all ones where that
would leave 0. The check still asks for exactly one message sent again.

**The test** builds a whole datagram for each of the 65,535 checksums that `Udp::write` can give. Each is accepted before the damage and
refused after it.
