# Roadmap

## M0 — reference and simulator (current)

- [x] Confirm the Z-Link repository.
- [x] Pin and audit Ferrite `v0.9.10` as a hardware reference.
- [x] Record licence and trademark boundaries.
- [x] Create a static simulator and GitHub Pages workflow.
- [x] Keep all radio and flashing operations disabled.
- [x] Resolve GitHub Pages eligibility, set `ZLINK_PAGES_ENABLED=true` and verify the public deployment URL.

## M1 — independent foundation and read-only hardware inventory

- [x] Add original host-tested `no_std` profile state and unconditional TX
  refusal. This has no physical output or hardware target.
- [ ] Define hardware abstraction and startup safety requirements before any
  board-specific implementation.

- [ ] Photograph/record the target radio model, hardware revision and stock
  firmware information.
- [ ] Produce a whole-device backup with a known-good vendor-supported tool.
- [ ] Identify the USB device mode and capture a read-only serial/USB trace.
- [ ] Verify the display, keypad, GPS, flash and RF chip assumptions against
  the actual hardware without transmitting.

## M2 — simulator contract

- [ ] Define versioned schemas for channels, settings, APRS history and
  satellite records.
- [ ] Add an import/export compatibility test suite.
- [ ] Connect the browser simulator to a read-only mock transport.
- [ ] Specify data-loss, cancellation and recovery UX.

### Universal Receiver / SDR

- [x] Document source-backed sweep, audio, memory, display and I/Q limits.
- [x] Prototype synthetic swept spectrum, waterfall, marker/peak controls,
  memory/favorites, CSV export and a 240×320 scope preview.
- [x] Prototype a generated-tone audio FFT and one-pole low-pass in the browser.
- [ ] Measure real tuning/settling, RSSI, sweep time, CPU, memory, display and
  battery use after hardware access and safety gates are met.
- [ ] Design chip ownership and restore-on-exit around communications/APRS.
- [ ] Evaluate audio FFT and decoders with captured audio and resource budgets.
- [ ] Demonstrate a raw I/Q/IF path before claiming true SDR or I/Q streaming.

## M3 — transport and safety gate

- [ ] Implement read-only transport behind a feature flag.
- [ ] Verify the stock bootloader protocol and image envelope from captures,
  never by guessing.
- [ ] Validate release integrity, signature policy, battery threshold,
  full-chip backup and an independently tested recovery procedure.
- [ ] Obtain an explicit go/no-go decision before adding any write or flash code.

## M4 — firmware implementation

- [x] Begin an original independent Z-Link firmware foundation.
- [ ] Define the hardware abstraction and build/test an embedded target after
  the board and recovery boundaries are established.
- [ ] If source is imported, preserve upstream notices/licences and publish a
  provenance manifest before changes.
