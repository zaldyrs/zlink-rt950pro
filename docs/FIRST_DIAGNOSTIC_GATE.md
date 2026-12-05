# First diagnostic flash — evidence gate

Status: BLOCKED. No installable image or radio action authorized by this file.

## Smaller first candidate

Scope the first candidate to startup, RF inhibit, a minimal status indication
and a bounded stop. Keep receiver tuning, audio, persistence, and full UI out
of this candidate. If a measurable status signal replaces the display and
keypad, defer their qualification to the RX-only milestone. The initial bench
test can then focus on boot, reset and fault behavior, and recovery.

Run two preparation tracks in parallel:

- Firmware and package: review the reset paths and their inherited state,
  make the diagnostic dependency list explicit, and verify the exact transfer
  and erase plan against the protected ranges before proposing a package.
- Bench and recovery: arrange a monitored bench, confirm bootloader entry
  without issuing update writes, and prepare the verified signed Ferrite
  fallback and fresh private backups. The
  [Ferrite guide](https://ferritefw.dev/manual/) documents the upstream
  interrupted-install behavior. Confirm the route for this candidate and radio.

Bring both tracks together for exact-image preflight and separate approval.

Before the first run, review the bootloader entry assumptions and failure
paths, confirm the fallback and prepare the equipment to detect RF, current
and the diagnostic stop state. Use the first monitored run to obtain Z-Link
startup and watchdog measurements. These are acceptance results for the run.
Display, keypad, audio and continuous receive checks apply to the later
RX-only firmware milestone.

## Confirmed offline and recovery evidence

- Two independently captured fresh SPI backups and calibration fingerprint
  agreed in user logs; official signed Ferrite reader-to-Ferrite recovery
  succeeded, with nine post-recovery hardware checks reported passed.
- Public CI at 148c456 passed the linked guarded native diagnostic, polling,
  offline extraction, package checks, DMA/clock handoff and fault candidate. New commits require their own CI.
- Default stock restore padding is not permitted for Z-Link. The existing
  pinned uploader documents an as-is mode; exact transfer and erase extents
  must be checked against a specific future image.

## Open blockers and acceptance evidence

| Gate | Required evidence |
| --- | --- |
| Electrical safe state | Independent board review plus suitable RF dummy load, calibrated RF monitoring and current monitoring; observe startup and fault behavior without relying on software indicators. |
| Bootloader handoff | Establish privileged Thread mode, MCU variant, memory map and actual interrupt/DMA/watchdog state. Candidate early DMA isolation and internal oscillator selection are not hardware-tested. |
| Watchdog | Establish whether WDT is already running or hardware-enabled via option configuration, its prescaler/reload and worst-case diagnostic latency. Do not start, blindly feed or write option bytes to hide an unverified watchdog condition. |
| Physical display/input | Deferred to the RX-only milestone. The boot-stop build uses neither subsystem. |
| Recovery | Confirm practical non-booting-app recovery path and preserve verified local backups; previous reader-to-Ferrite restoration is not proof of recovery from all faults. |
| Package | Independently review native disassembly and stack use; exact candidate decoded/transfer hashes, model tags, BTF key block and bounded block/erase plan. No marker, bootloader or external SPI writes. |
| Authorization | Explicit approval of specific validated artifact and recovery procedure before any flash. |

## User-side bench preparation (not a flash instruction)

Keep the working Ferrite radio and private backups unchanged. Identify whether
a 50-ohm dummy load rated for the radio's maximum possible RF output and
frequency range, appropriate RF power monitoring, and a current-limited bench
supply or suitable battery-current monitor are available. A second receiver
is supplementary only. No destructive read, option-byte write or radio
disassembly is requested here. A technician with appropriate equipment may
be needed if the available equipment cannot establish electrical safety.

## Equipment availability update (user confirmation)

The latest equipment check confirmed a programming cable only. COM15 has
already returned a valid bootloader reply. The first diagnostic's completion
and fault stops are currently observable through a debugger. Bench review
still needs access to that observation or an independently reviewed status
signal, plus RF and current monitoring to measure startup and fault behavior.

Verified recovery package and fresh SPI backups available. RF dummy load,
calibrated RF monitoring, multimeter/current monitor and current-limited
supply are not confirmed. Continue offline work only. Do not substitute
software acknowledgements or backups for bench evidence. No hardware action
is requested and no purchase is necessary for offline development.

## Watchdog evidence and private recovery recheck

Pinned Artery headers document FLASH USD bit 2 (0 = auto-start enabled),
USD error bit 0, WDT divider/reload/update status and historical reset flags.
Pinned Ferrite hal/wdt.rs documents its software-started watchdog, reset
semantics and 30–60 kHz reference LICK range. Neither source establishes
this unit's option state or active watchdog counter. A new pure decoder and
unreachable read-only observer support future evidence collection. No WDT
commands, feeding, option writes or activation occur. A full reload interval
estimate is not remaining time and is not proof of safe latency.

The private recovery verifier in experiments/arm-link-smoke compares both
full SPI files, previously recorded SHA-256, calibration CRC and signed
recovery package's previously recorded SHA-256. It opens no radio and prints
only pass/fail fields, never bytes/digests. Use only fresh verified backup
files, not failed historical captures. It does not verify package signatures
or prove restoration; use prior independent signature verification evidence.

## Antenna-connected update

User reports antenna attached and requests RX/TX preparation. Antenna does not
replace the unconfirmed controlled bench setup. First physical deployment is
still blocked on electrical and recovery evidence and a specific validated
image. See RX_TX_ALPHA.md for staged RX/TX acceptance gates.

## Local fresh-bundle recheck (2026-12-05)

Fresh SPI and calibration files, marker length, saved report consistency and
recovery-package checksum were rechecked offline. The new verifier rejects
aliased calibration paths and inconsistent saved post-recovery evidence. It
prints no private hashes, CRCs or raw bytes. Its successful result is not a
new radio read, marker-content verification, package signature verification or
proof of restore from an interrupted application. Do not use failed backups.

## Core exception-vector preflight (2026-12-05)

The offline decoded/BTF preflight now requires each non-reserved Cortex-M core
exception handler to be a Thumb address whose first full halfword lies inside
the decoded application code range. Reserved core entries must be zero. This
rejects obvious jumps into the bootloader, protected marker and malformed
addresses, even if the package and decoded hashes match. The check does not
verify instruction semantics, external IRQ vectors, actual memory mapping,
stack use, physical fault behavior or authorization. Synthetic tests only;
the current ARM experiments retain invalid tags and are not flashable.

## Guarded ELF load mapping check — 2026-12-06

The offline reference ELF verifier now requires allocated sections to map to
one matching load segment with consistent file and virtual offsets. It rejects
writable or non-readable load segments, executable metadata, missing code
execute permission, malformed alignment and overlapping file or address ranges.
Mutation tests reproduced four prior missed cases, then passed after the fix.
These checks verify ELF structure only, not the target bootloader's behavior,
physical execution, stack usage, RF safety or a flashable firmware package.
