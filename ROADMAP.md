# Roadmap

## M0 — reference and simulator (current)

- [x] Confirm the Z-Link repository.
- [x] Pin and audit Ferrite `v0.9.10` as a hardware reference.
- [x] Record licence and trademark boundaries.
- [x] Create a static simulator and GitHub Pages workflow.
- [x] Keep all radio and flashing operations disabled.
- [ ] Resolve GitHub Pages eligibility for this private repository, then set `ZLINK_PAGES_ENABLED=true` and verify a deployment URL.

## M1 — read-only hardware inventory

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

## M3 — transport and safety gate

- [ ] Implement read-only transport behind a feature flag.
- [ ] Verify the stock bootloader protocol and image envelope from captures,
  never by guessing.
- [ ] Validate release integrity, signature policy, battery threshold,
  full-chip backup and an independently tested recovery procedure.
- [ ] Obtain an explicit go/no-go decision before adding any write or flash code.

## M4 — firmware feasibility

- [ ] Decide whether to develop original firmware, make a properly noticed
  noncommercial derivative, or stop at a manager/simulator.
- [ ] If source is imported, preserve upstream notices/licences and publish a
  provenance manifest before changes.
