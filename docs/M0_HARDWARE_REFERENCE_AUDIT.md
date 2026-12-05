# M0 hardware reference audit — Ferrite v0.9.10

**Audit date:** 2026-12-04
**Scope:** documented upstream reference only. No Ferrite checkout was
modified, no upstream source was copied into Z-Link, and no radio was touched.

## Immutable source pin

| Item | Value |
| --- | --- |
| Upstream repository | `https://github.com/FerriteFW/ferrite` |
| Release tag | `v0.9.10` |
| Annotated tag object | `c89a51164d38e8ba1136a429e951b7624f908f58` |
| Commit | `b5fd2a7baa71a3cea2b58ac99e045617849b8c73` |
| Tag time | 2026-12-03T05:09:03Z |
| Tag verification | Unsigned according to GitHub's tag-object record |
| Upstream project version | `0.9.10` in `Cargo.toml` |

Use the commit SHA, not a moving branch name, in any future provenance record.

## Licensing and marks

Ferrite `LICENSE.md` at the pinned tag has SHA
`e2921d06ece505c5d242a3afff9c8a16be4a0a3a` and declares:

- **PolyForm Noncommercial License 1.0.0** for the repository and included
  chip drivers.
- **Required Notice: Copyright 2026 Alex Harvey (https://ferritefw.dev)**.
- A separate commercial licence is required to sell Ferrite, ship it on radios
  for sale, or sell a service built on it.

Ferrite's README also says that the Ferrite, Ferrite Console and Ferrite Pocket
names and logo are for FerriteFW releases; changed builds need another name.
Z-Link therefore uses no Ferrite name, logo, source, binary, signing key or
release package at M0. The full upstream terms remain at
[`FerriteFW/ferrite/LICENSE.md`](https://github.com/FerriteFW/ferrite/blob/v0.9.10/LICENSE.md).

## Source evidence and hardware map

The following facts were checked against the pinned source. They are still
**upstream-source evidence, not local hardware verification**. Entries marked
*likely* are explicitly marked `(L)` by upstream `board.rs` and are not a
licence to assume a production electrical mapping.

| Area | Source-backed finding | Evidence |
| --- | --- | --- |
| MCU and runtime | ArteryTek **AT32F403A**, Rust on Embassy. | `DEVELOPING.md`; `firmware/Cargo.toml` |
| VHF/UHF chips | Two BK4829 instances: chip 0 is described as VHF, chip 1 as UHF/HF. Shared serial bus is PE10/PE11; chip selects are PE8/PE15. | `firmware/src/board.rs` at `a15fa03…` |
| Receiver | SI4732, bit-banged I²C at address `0x11`; SCL PB6, SDA PB7, reset PA6. RF input selection is PA7/PC5, but source says the path semantics remain a bench question. | `board.rs` |
| Display | ST7789V on 8080 8-bit data bus PD8–PD15; control pins PD0–PD3. UI panel is portrait **240 × 320 RGB565**. | `board.rs`; `crates/ferrite-ui/src/panel.rs` at `24f4ad4…` |
| GPS/Bluetooth | GPS UART is USART3 PB10/PB11; Bluetooth UART is USART1 PA9/PA10. GPS power is PA8 active-low; Bluetooth power is PB9 *likely*. | `board.rs` |
| Keypad / controls | Matrix drive PC0–PC3 and sense PD4–PD7; two direct keys are PE5/PA12; PTT-related inputs are PE3/PE2/PE6. The source calls PE3 “PTT A” and PE2 “PTT B” but maps them to Z-Link-style side-key roles, and says it has no PTT C. **A physical A/B/C profile mapping is therefore not verified.** | `board.rs` |
| Audio and DSP | Capture is ADC1 CH2 on PA2 with TMR4 + DMA1; playback is DAC1 PA4 with TMR6 + DMA2; PC12 routes DAC audio toward BK4829 microphone input. Source says this path is bench-confirmation work, not a verified local fact. | `firmware/src/hal/audio.rs` at `b0740e8…` |
| External flash | W25Q SPI flash: SPI2 PB13/PB14/PB15, chip-select PB12. The store queues writes and guards allowed ranges. | `board.rs`; `firmware/src/store.rs` at `48f9394…` |
| UI/radio model | Upstream describes A, B and C slots and two or three concurrent receivers. RF chip allocation for Z-Link remains unimplemented and must be based on M1 tests. | upstream `README.md` |
| Package format | `.ffw` is the update package; bare `.btf` omits SPI-flash parts and must not be used for an update. | upstream `DEVELOPING.md` |

### Internal flash and bootloader boundary

`firmware/memory.x` at `d143aa80…` is explicit about the upstream firmware
layout: stock bootloader range `0x08000000–0x08002FFF`, application origin
`0x08003000` (1012 KiB to `0x080FFFFF`), and stock marker sector beginning at
`0x080F0000`. It also documents required model tags at application offsets
`0x3E0` and `0x7E0`. This is a precise **upstream implementation reference**,
not permission for Z-Link to emit or write an image.

The upstream safe-start sequence holds RF paths off, PA drive at zero, amplifiers
off and RF chips deselected before RAM initialization. Its `bringup` feature
also says it performs no SPI flash write/erase. These are useful safety patterns
to reproduce only after independent validation.

## Safety-critical reference claims

Ferrite's documentation says its startup holds the transmitter off, and its
developer guide marks these regions as never writable by normal firmware work:

- factory calibration: SPI `0x00F000–0x00FFFF`;
- bootloader update area: SPI `0x300000` and above;
- MCU option bytes.

Those statements are reference information only. Z-Link has not independently
verified the memory map, bootloader envelope, key material, USB framing,
recovery behaviour, battery policy or a safe write path. No M0 output may
write to any of these regions—or to a radio at all.

## Build/reference environment

Upstream documents a pinned Rust nightly, ARM binutils, `just`, Cargo host
tests, simulator/UI tests, and image packaging checks. Its workspace includes
logic, UI, store, radio drivers, firmware, reader/restorer, simulator and
digital-mode crates. The information is useful for later feasibility work but
is not a Z-Link toolchain commitment.

## M0 conclusions

1. The correct baseline identifier is commit `b5fd2a7…`, released as
   `v0.9.10`, not the current upstream `main` branch.
2. Any future code import or derivative must carry the upstream licence and
   required notice, stay noncommercial unless separately licensed, and use
   Z-Link branding rather than Ferrite marks.
3. Hardware behaviour remains unverified until M1 read-only evidence exists.
4. Browser flashing is blocked until M3 safety gates pass.

## Speaker GPIO reference (Dec 5)
Pinned `firmware/src/board.rs` identifies PB8 and PE4 as AMP_EN, both marked likely (L). PE1 is accessory audio routing, not an amplifier enable. No verified correspondence between either amplifier and individual receivers is established. The independent `speaker_gpio` model tests exclusive selection and output-latch readback; no physical enable is bound. PC12/PA4 microphone injection remains excluded from speaker testing.

## BK receive audio gain reference (Dec 6)
Pinned [BK4829 register reference](https://github.com/FerriteFW/ferrite/blob/b5fd2a7baa71a3cea2b58ac99e045617849b8c73/drivers/bk4829/src/lib.rs#L153-L162) and [AF route and gain descriptions](https://github.com/FerriteFW/ferrite/blob/b5fd2a7baa71a3cea2b58ac99e045617849b8c73/drivers/bk4829/src/lib.rs#L412-L428): REG47 bits 11:8 select output, zero selects mute; REG48 gain2 bits 9:4 have 64 settings and DAC bits 3:0 have 16. Reference nominal RX gain word B2BF. Independent bench encoder limits gain2 to 0–9, fixes gain1 and DAC at reference fields, verifies mute and RX configuration before each write, and leaves normal/unmute/tone writes forbidden. Percent is a low-gain register scaling, not calibrated loudness; minimum gain is not silence. On write/readback failure the bus may latch and prevent verified chip shutdown; board isolation is attempted but electrical safety is unproven. No upstream implementation imported or physical audio verified.
