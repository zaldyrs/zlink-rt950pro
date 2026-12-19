# Independent Z-Link OS — active direction

User clarified 2026-12-05: Ferrite is a technical reference only, not a runtime or source overlay. Resume independent source at 0db092f3efbfe7e2143ae8f27c255839d6484506. Preserve the separate Ferrite experiment branch dev/rx-alpha-operation at f12e41e. Do not merge it here.

## Observed hardware reference experiment

User reported successful installation of unsigned RX build 6350b86: 821/821 blocks, five SPI resources read back, layout stamped and restarted. User photographs show Z-Link boot and About, calibration Valid, self-test 6/6, RX-only, SSB patch installed. This is evidence for the reference experiment, not independent firmware or measured receiver performance. No new hardware operation authorized. Keep private recovery data local.

## Implementation gates

1. Review independent startup, linker, watchdog, board routing and license provenance against documented hardware facts. No upstream implementation copied or linked. Keep synthetic image tags invalid.
2. Independently implement and host-test display/input, safe startup and receive-only session orchestration; prove physical timing and pin ownership before any installable image.
3. Preserve calibration and protected flash; verify packaging against documented protocol and keep recovery path.
4. Only after independent RX hardware validation, implement controlled TX with calibration and interlocks; bench equipment and explicit approval required.
5. Own A/B/C UI, receiver, satellite, APRS and web manager. Parallelize offline tasks where independent.

Current gate: independent ARM experiment remains noninstallable; no flash. No Ferrite runtime dependency permitted. Distinguish host tests from target execution. Record provenance and license review for each reference-derived hardware fact.
