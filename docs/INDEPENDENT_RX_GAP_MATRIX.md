# RT-950 Pro independent RX: implementation gap matrix

Reviewed 2026-12-05 against `ROADMAP.md`, `docs/M0_HARDWARE_REFERENCE_AUDIT.md`, and `docs/INDEPENDENT_RX_DEPLOYMENT_PLAN.md`. This is a source/document audit, **not** a fresh CI run or physical verification.

| Subsystem | Existing Z-Link evidence | Reference hardware fact | Gate to close | Status |
|---|---|---|---|---|
| MCU startup/linker | ARM library and noninstallable synthetic link experiments | AT32F403A; upstream app origin 0x08003000, marker at 0x080F0000 | Real vector/reset, interrupt/fault, watchdog, SRAM/flash boundaries and map inspection | BLOCKED |
| LCD/UI | Host RGB565 screen, A/B/C UI model | ST7789V 8080 8-bit PD8–PD15; PD0–PD3 controls | Own bus timing/initialization and panel bring-up tests | BLOCKED |
| Keypad/encoder | Candidate input backend and host tests | PC0–PC3 drive; PD4–PD7 sense; PE5/PA12 direct | Debounce, physical key mapping, ownership and timing | BLOCKED |
| VHF/UHF | Independent RX routing/tuning model | Two BK4829, shared PE10/PE11, selects PE8/PE15 | Own transaction and readback tests, safe receive sequencing | BLOCKED |
| HF/AM/SSB | Independent SI4732 candidate | I2C PB6/PB7, reset PA6, address 0x11 | Own transport, patch provenance and RF path validation | BLOCKED |
| Audio | Host models, no verified device audio | ADC PA2, DAC PA4, DMA/timers, PC12 route (upstream evidence) | Safe independent playback and RX audio routing | BLOCKED |
| Storage/calibration | Read-only integrity and range guards in host tests | W25Q SPI2 PB12–PB15; calibration 0x00F000–0x00FFFF | No-write proofs, layout/resource tests, preserve recovery | BLOCKED |
| USB/packaging | No independent installable image | FFW container and original loader demonstrated with Ferrite-based experiment | Own image framing, model tags, CRC, boundaries, offline parser and malformed cases | BLOCKED |
| RX-only safety | Guard/interlock models | Safe RF-off startup referenced upstream | Prove PA/PTT disabled at reset, fault, watchdog and runtime | BLOCKED |
| Physical recovery | User-reported successful official recovery, duplicate SPI backup | Existing reference experiment installed | Verify recovery files locally before future approval; independent rollback not proven | PARTIAL |

## Next CI work in order
1. Inspect source files and CI jobs to replace documentary 'candidate' claims with concrete test names and file paths.
2. Finish independent startup/linker/fault/clock/watchdog and verify map; maintain invalid synthetic tags.
3. Run host and ARM checks; publish a manifest with source SHA and test results.
4. Integrate LCD/input and RX-only mocked hardware transactions.
5. Only after protected-write and packaging review, propose a named RX image for a separate flash approval.

**STOP:** Do not generate a valid installable model tag, connect COM14 or flash the radio based on this matrix alone. No TX activation.
