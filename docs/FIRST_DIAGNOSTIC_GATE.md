# First diagnostic flash — evidence gate

Status: BLOCKED. No installable image or radio action authorized by this file.

## Confirmed offline and recovery evidence

- Two independently captured fresh SPI backups and calibration fingerprint
  agreed in user logs; official signed Ferrite reader-to-Ferrite recovery
  succeeded, with nine post-recovery hardware checks reported passed.
- Public CI at 7818c1f passed the linked guarded native diagnostic, polling,
  offline extraction and package checks. New commits require their own CI.
- Default stock restore padding is not permitted for Z-Link. The existing
  pinned uploader documents an as-is mode; exact transfer and erase extents
  must be checked against a specific future image.

## Open blockers and acceptance evidence

| Gate | Required evidence |
| --- | --- |
| Electrical safe state | Independent board review plus suitable RF dummy load, calibrated RF monitoring and current monitoring; observe startup and fault behavior without relying on software indicators. |
| Bootloader handoff | Establish privileged Thread mode, MCU variant, memory map and actual interrupt/DMA/watchdog state. Candidate early DMA isolation and internal oscillator selection are not hardware-tested. |
| Watchdog | Establish whether WDT is already running or hardware-enabled via option configuration, its prescaler/reload and worst-case diagnostic latency. Do not start, blindly feed or write option bytes to hide an unverified watchdog condition. |
| Physical display/input | Check LCD reset timing, clock-derived delays, JTAG pin ownership, GPIO levels and power-switch behavior. |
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
