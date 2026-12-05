# RX-alpha board integration gates

No physical target crate or flashable image exists yet. Do not flash synthetic
ELFs, test fixtures, or library artifacts. Keep TX and all SPI writes absent.

Reference sources: [pinned board roles](https://github.com/FerriteFW/ferrite/blob/b5fd2a7baa71a3cea2b58ac99e045617849b8c73/firmware/src/board.rs),
[pinned linker map](https://github.com/FerriteFW/ferrite/blob/b5fd2a7baa71a3cea2b58ac99e045617849b8c73/firmware/memory.x),
[pinned packaging notes](https://github.com/FerriteFW/ferrite/blob/b5fd2a7baa71a3cea2b58ac99e045617849b8c73/tools/btf.py).
Use factual reference information only; do not copy restricted implementation.

## Next hardware tasks

1. Confirm MCU variant, reset state and clock/FPU configuration from manufacturer
   documentation. Audit bootloader handoff, vector relocation and interrupt
   state. Provide independent startup and fault handlers.
2. Establish RF PA inhibit electrical levels from board evidence, including DAC,
   PA gating, chip outputs, pin direction transitions and power-on defaults.
   Do not assume a software TX flag or GPIO output is a physical guarantee.
3. Build a minimal board backend for power hold, LCD and keys, with TX held
   inactive. No optional GPS, BLE, RF initialization or writes on first boot.
4. Implement SPI read transport for the observed JEDEC ID and 4 MiB capacity.
   Verify SPI mode, chip-select timing and error behavior. Validate calibration
   against an independently supplied local fingerprint. Do not embed private
   data or accept an unknown fingerprint automatically.
5. Review target ELF sections, complete vector table and reset disassembly,
   stack/RAM use and bootloader envelope. Preserve marker and bootloader.
6. Before installation, establish appropriate bench monitoring and recovery
   procedure. Official reader-to-Ferrite recovery was demonstrated, but
   recovery after a faulty Z-Link application remains untested.

The current branch adds only pure, offline abstractions and synthetic tests.
CI success is not evidence of electrical safe startup or target execution.

## Reference-address layout experiment

The second offline ARM link experiment exercises reference vector addresses
and stack/reset/trap layout, but intentionally omits valid model tags, runtime
and board setup. It must not be packaged or installed. GPIO, DAC and RF
safety still require independent implementation and physical evidence.

Pinned upstream board roles describe active-high RF path selects and PA drive
on PA5, with DAC held inactive; power hold PA11 and SPI select PB12 have
distinct required states. These are upstream claims, not a measurement of this
unit. Establish reset and fault requirements for all paths before driving them.

## Register and panel protocol work

The independent reference_gpio module models clock gating, DAC reset and
low output-latch/configuration sequencing for the seven RF-related outputs.
Register facts were checked against Artery's AT32F403A/407 device headers:
https://github.com/ArteryTek/AT32F403A_407_Firmware_Library/tree/master/libraries/drivers/inc
and board roles against the pinned upstream board reference. This is a
partial RF-off sequence on a mock register backend only; do not install.
The panel_transfer module transfers bounded RGB565 tiles via a command/data
abstraction for a previously initialized ST7789 panel. GPIO strobes,
reset/init timing, orientation and backlight remain to be implemented.

## Target-specific offline candidates

The reference-layout experiment now retains an independently implemented
restricted volatile GPIO/CRM backend and an interrupt-quiesce instruction
sequence for disassembly. Both are unreachable from its actual reset and
fault vectors, and both invalid model tags remain. The volatile backend only
permits the RF-off register sequence's reference addresses and checks allowed
bit changes and readable configuration. It does not read electrical pin levels,
verify PA output, hold power, or handle reset/fault safely. The quiesce code
uses the reference 96 external interrupt count; it does not establish stack,
privilege, VTOR, FPU, runtime data initialization or DMA state. No executable
physical startup is established. The next gate is reviewing emitted code and
completing a board-specific startup and power/fault design.

## Diagnostic control model

The core now includes reference_board_control (power hold, peripheral select,
reset and inactive control sequencing) and panel_init (minimal ST7789 reset,
sleep-out, RGB565 setup and configurable orientation/inversion). Both operate
on abstract interfaces; no physical display bus or measured timing is yet
established. Backlight stays off until the caller draws a valid frame.
The candidate settings and reference wiring require board validation.

## Candidate physical LCD bus

The offline target ELF now retains a restricted 8080 GPIO bus for the
reference LCD pins, including preloaded idle control levels, reset, backlight,
command/data strobes and a complete row-at-a-time sample communication screen
transfer. No full framebuffer. It is unreachable from reset/fault vectors.
Controller settings, clock upper bound, strobe timing, GPIO readback and
board electrical behavior require independent review; no panel was operated.
Both deliberately invalid model tags remain. No flashable BTF is produced.

## Candidate SPI and input logic

The offline ARM ELF retains a bit-banged mode-0 SPI transport with a
strict read-opcode allowlist, bounded reads and JEDEC probe. It integrates
calibration capture against a caller-supplied fingerprint; no private data
is embedded or exported. Timing, alternate-function ownership, fault and
chip-select behavior require review. The pure input model debounces single
matrix keys, rejects ambiguous multi-key samples and tracks quadrature cycles.
No physical keypad scanning or encoder wiring is proven yet. Both invalid
bootloader tags and unreachable candidate routines remain in place.

The offline target also retains candidate physical matrix scan and encoder/
power-switch sampling. Unselected rows are high-impedance inputs, no PTT
is interpreted, and raw matrix positions are not mapped to key labels.
JTAG pin ownership, pull-ups, timing, actual board wiring and power semantics
remain unresolved. No candidate code is called from reset or fault.

## Integrated diagnostic snapshot

A new pure diagnostic flow sequences RF-off acknowledgement, board control,
optional private calibration verification, raw input sampling and display.
Prerequisite failure stops and attempts inhibit again; calibration/input errors
are shown without RF permission. A target-specific adapter and tiled diagnostic
renderer are retained in the offline ELF but not called from reset. The UI uses
its existing restricted font subset; numeric 1 means operation acknowledgement,
not physical safety. This is a one-shot snapshot, not a runtime loop.

Important packaging gate: the pinned Ferrite flash.py classifies images lacking
its known firmware/reader/restorer marks as stock and can pad them through the
stock marker page. Do not use it in its default stock-restore mode for Z-Link.
No BTF has been produced. Independently review envelope, exact transferred
blocks, erase extents and recovery route before implementing an uploader.

## Parallel reset, preflight and UI work

An offline native reset candidate sets MSP/CONTROL, VTOR, interrupt state
and FPU access before candidate board operations. Its stackless fault stop
attempts RF low latches and DAC reset; it cannot establish safe pin modes,
external RF state, or power-off/recovery on every fault. Neither candidate is
referenced by the actual vectors. There is no initialized writable static
storage; the reference ELF verifier rejects it. Bootloader handoff privilege,
DMA, clocks, watchdog, board isolation and electrical measurements remain open.

The offline decoded-image preflight checks explicit SHA-256, both model tags,
reset/stack, exact 1 KiB transferred content/padding and candidate 2 KiB erase
extent below the marker. It emits no BTF, opens no port and grants no flash
authorization. Test fixtures are synthetic. The actual bootloader erase and
transfer semantics must still be verified. Do not use default stock restore.

Diagnostic rendering now has full-frame versus row rendering tests and status
change tests. The waiting label uses supported font glyphs only.

## Native vector integration (supersedes the inert vector experiment)

The reference-address ELF now links its actual vector table to the candidate
native reset and fault-stop functions. The startup checks Thread/privilege,
sets MSP and VTOR, quiesces interrupts, permits FPU, requests RF-off and board
control, then calls the integrated one-shot diagnostic. The panel reference
settings are MADCTL 0xC0 and inversion on, as documented by the pinned upstream
ST7789 driver. A 240 MHz upper bound is used for conservative delay loops,
not a measured clock. The private expected calibration CRC is deliberately
absent, so verification is skipped and stays waiting. Both model tags are
still invalid, no BTF is produced, and hardware execution is prohibited.
The verifier now checks actual vector targets against ELF symbols.

The fault candidate remains best-effort only: it does not guarantee safe GPIO
configuration after arbitrary faults, and the one-shot success path has no
watchdog management, power-off loop or live input refresh. DMA and clock
handoff, GPIO state, panel timing and electrical safety remain blockers.

An independent offline BTF inspector now checks a canonical all-zero key block,
package and decoded SHA-256, exact decoded/padded content and transfer extent
below the marker. It does not generate or transfer a package. The pinned
Ferrite flash.py source has an --as-is option that skips stock restoration
padding; this is a possible future transfer route, not approved for use yet.

## Native diagnostic polling and guarded extraction

The native wrapper now retains the initialized panel and refreshes only the
input rows on changed samples. Three consecutive raw power-off samples
request a candidate shutdown (blank display, reassert inhibit, release power
hold); input errors stop. Sample cadence, JTAG ownership, electrical power
semantics, watchdog and inherited DMA/clock state remain unverified. The
loop is not a proven debouncer or lossless rotary event capture.

Optional local build variable ZLINK_LOCAL_CAL_CRC accepts exactly eight hex
characters; unset on public CI. It embeds a private fingerprint in a local
experiment only; never publish such build output. No actual value is committed.

extract_guarded.py extracts verified PT_LOAD segments in memory, reports size
and digest only and proves the production-oriented decoded preflight rejects
the invalid tags. It does not write or generate an installable binary/BTF.
Both invalid tags remain; no serial access or physical execution authorized.

## Peripheral handoff and fault-state hardening

The guarded native startup now includes stackless DMA channel disable/readback
and clock gating before relying on MSP, followed by bounded internal oscillator
selection after RF-off/board control. Prescalers and PLL settings are preserved.
Vendor register facts are pinned to Artery firmware library commit
29f8bfd95b190fa38070d2e0fbbb9f3871b0b3f5. The stackless fault path now sets
reference low RF/audio/reset latches and high chip selects, then configures
those pins as push-pull outputs. It remains best effort; bus faults, watchdog
reset loops, alternate pin ownership and actual electrical behavior are not
proven safe. No watchdog configuration or option bytes are changed. Both
invalid model tags remain. See FIRST_DIAGNOSTIC_GATE.md for concrete evidence
needed before an installable image may be authorized.

## No-bench offline validation

At user confirmation, recovery media are available but RF and electrical
bench equipment are not confirmed. Physical deployment remains blocked.
The watchdog observer is retained only for inspection, unreachable from
reset, reads fixed configuration/status addresses, and does not feed or
start either watchdog or alter options. Software-active state remains unknown.
The local recovery checker tests existing files against external fingerprints;
no private bytes or fingerprints are included in the repository.
