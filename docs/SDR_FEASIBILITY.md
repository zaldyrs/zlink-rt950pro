# RT-950 Pro SDR feasibility — reference audit and simulator

**Audit date:** 2026-12-04. **Reference:** Ferrite v0.9.10 commit
[`b5fd2a7baa71a3cea2b58ac99e045617849b8c73`](https://github.com/FerriteFW/ferrite/tree/b5fd2a7baa71a3cea2b58ac99e045617849b8c73).
Ferrite is PolyForm Noncommercial 1.0.0; Z-Link has not copied its source or
drivers. Source references here describe upstream behavior and must not be
mistaken for tests on this particular radio or for a Z-Link implementation.

## Conclusions

1. A sequential RF-level sweep is plausible: upstream retunes a BK4829 and
   reads RSSI at each point. It is **not** instantaneous wideband SDR. The
   current Z-Link spectrum and waterfall use synthetic numbers only.
2. Audio DSP is plausible on demodulated receive audio. Upstream source
   describes a 48 kHz, 12-bit ADC path and decoder processing. Z-Link now has
   a browser-only FFT and simple filter for generated test tones; it has not
   implemented or benchmarked radio audio capture, embedded DSP or decoders.
3. **Raw I/Q or suitable IF access remains unverified.** No usable path was
   established in the reviewed references. This is not proof that none exists.
   Do not claim true SDR, software RF demodulation or raw I/Q streaming.
4. No physical hardware was read, opened, flashed or measured in this audit.

## Evidence and boundaries

| Subject | What the sources say | What remains unknown |
| --- | --- | --- |
| CPU / DSP | [AT32F403A datasheet](https://www.arterychip.com/download/DS/DS_AT32F403A_V2.04_EN.pdf) describes a Cortex-M4F with DSP instructions, single-precision FPU and up to 240 MHz. [Ferrite clock code](https://github.com/FerriteFW/ferrite/blob/b5fd2a7baa71a3cea2b58ac99e045617849b8c73/firmware/src/hal/clock.rs) describes 120 MHz normal and 24 MHz low-power configurations, with other bench settings. | Actual fitted part/revision and available cycles under Z-Link/APRS workloads. Datasheet maxima are not measured radio performance. |
| BK4829 | [Board map](https://github.com/FerriteFW/ferrite/blob/b5fd2a7baa71a3cea2b58ac99e045617849b8c73/firmware/src/board.rs) identifies two BK4829s; [driver](https://github.com/FerriteFW/ferrite/blob/b5fd2a7baa71a3cea2b58ac99e045617849b8c73/drivers/bk4829/src/lib.rs) exposes RSSI, tuning and narrow/wide settings. | RF routing, calibration, interference and actual simultaneous use must be verified on the target radio. |
| SI4732 | [Upstream driver](https://github.com/FerriteFW/ferrite/blob/b5fd2a7baa71a3cea2b58ac99e045617849b8c73/drivers/si4732/src/lib.rs) provides FM, AM and patched SSB paths, quality readings and audio-bandwidth settings. It states FM 64–108 MHz and AM/SSB 149–30,000 kHz for that driver. | Board-specific input routing, usable range, patch availability and Z-Link performance. The simulator presets are not promises of coverage. |
| ADC / baseband | [Audio core](https://github.com/FerriteFW/ferrite/blob/b5fd2a7baa71a3cea2b58ac99e045617849b8c73/crates/ferrite-core/src/audio.rs) describes 12-bit PA2 audio capture at 48 kHz, decimated to 24 kHz. [Audio HAL](https://github.com/FerriteFW/ferrite/blob/b5fd2a7baa71a3cea2b58ac99e045617849b8c73/firmware/src/hal/audio.rs) identifies the BK4829 EARO path and DMA buffers; its comments flag bench confirmation. The MCU datasheet advertises 12-bit ADCs up to 2 MSPS under its conditions. | The 2 MSPS device specification does not prove RF/IF wiring, usable sample bandwidth, or sustained radio sampling. Only one demodulated-audio path was identified; no accessible I/Q pair is established. |
| DMA | The MCU datasheet specifies a 14-channel DMA controller; the [upstream HAL](https://github.com/FerriteFW/ferrite/blob/b5fd2a7baa71a3cea2b58ac99e045617849b8c73/firmware/src/hal/audio.rs) uses DMA1 for ADC capture and DMA2 for DAC playback. | Contention, latency, buffers and loss in a Z-Link build. |
| RSSI and switching | [Scope implementation](https://github.com/FerriteFW/ferrite/blob/b5fd2a7baa71a3cea2b58ac99e045617849b8c73/firmware/src/tasks/radio/scope.rs) tunes successive points, reads RSSI and says points are at least 2 ms apart; it keeps the same chip/relay path and the other chip sleeps in scope mode. | The 2 ms cadence is an upstream design constraint, not an observed Z-Link sweep time. Retune settling, actual resolution, calibrated RSSI and impact on other modes need measurement. |
| RAM / flash | [Upstream linker map](https://github.com/FerriteFW/ferrite/blob/b5fd2a7baa71a3cea2b58ac99e045617849b8c73/firmware/memory.x) allocates 96 KiB RAM and a 1012 KiB app region after the stock bootloader. The MCU family datasheet describes variant-dependent flash and up to 96+128 KiB SRAM. | Actual remaining headroom in a Z-Link image. A 240×320 RGB565 full frame is 153,600 bytes, more than the upstream linker's 96 KiB RAM allocation; this calculation does not establish all physical RAM arrangements. |
| Display | [Panel interface](https://github.com/FerriteFW/ferrite/blob/b5fd2a7baa71a3cea2b58ac99e045617849b8c73/crates/ferrite-ui/src/panel.rs) says 240×320 RGB565; [board map](https://github.com/FerriteFW/ferrite/blob/b5fd2a7baa71a3cea2b58ac99e045617849b8c73/firmware/src/board.rs) describes an ST7789V parallel bus. | Actual spectrum/waterfall frame rate and power use on the target radio; upstream timing observations are not Z-Link benchmarks. |
| Cable / USB | The MCU datasheet lists USB full-speed capability, but [upstream link task](https://github.com/FerriteFW/ferrite/blob/b5fd2a7baa71a3cea2b58ac99e045617849b8c73/firmware/src/tasks/link.rs) describes a programming cable through UART4. [Upstream raw-audio notes](https://github.com/FerriteFW/ferrite/blob/b5fd2a7baa71a3cea2b58ac99e045617849b8c73/crates/ferrite-core/src/rawaudio.rs) describe bench-only 12-bit PCM at 12 kHz over 230400 baud or 16 kHz requiring 460800, with reported cable throughput limits. | Whether this user's cable can sustain a future stream and whether any MCU USB pins are connected. These are audio samples, not I/Q. Z-Link has no transport or streaming implementation. |
| FFT / decoders | Upstream includes a [fixed-point FFT](https://github.com/FerriteFW/ferrite/blob/b5fd2a7baa71a3cea2b58ac99e045617849b8c73/digimodes/udsp/src/fft.rs) and audio decoders. Z-Link's separately written browser prototype processes generated samples only. | Z-Link embedded performance, noise performance and feasibility for CW, FT8, FT4, RTTY and SSTV remain unmeasured. |

## Measurements

| Measurement | Result | Meaning |
| --- | --- | --- |
| Z-Link radio sweep time, settling, resolution, RSSI calibration | Not measured | No real sweep has been performed. |
| CPU load, radio RAM / flash use, frame rate and battery draw | Not measured | No Z-Link embedded image or hardware run exists. |
| Upstream 101 points × 2 ms | At least 202 ms in the idealized case | Arithmetic illustration using upstream's minimum point cadence; no settling, pauses, overhead or missing points included. It is not a measured sweep or a Z-Link guarantee. |
| Synthetic JS generator, Windows x64, Node v24.20.0 | 2,000 sweeps × 101 bins in 73.70 ms; mean 0.0369 ms/sweep | One host run, generator only, excluding browser rendering, hardware, RF and power. Reproduce with `node tools/bench-spectrum.mjs`; results vary. |

## Z-Link implementation and next steps

The Web Manager can draw fabricated sequential relative-level sweeps, a
waterfall, peak hold, markers and CSV export. It can save and recall the
selected synthetic frequency in browser memory. Frequencies, modes, signal
strength, sample update interval and scope traces do not represent hardware
support or actual RF. The browser model is intentionally independent from the
Rust core and from the radio.

The native-sized browser preview now has a waterfall of the same synthetic
sweep history as the larger plot. Its run/hold and span controls operate on that
browser generator, not a radio; the number of visible rows reflects only
generated sweeps and is not a measured scan speed.

The audio lab runs a 1,024-sample Hann-windowed FFT at a simulated 48 kHz
sample rate and displays generated tones from 0–6 kHz, in mathematical dBFS.
Its optional one-pole low-pass is a software demonstrator; it is not calibrated
audio hardware. It neither captures a microphone nor plays or receives audio.

For a real receiver: establish read-only chip ownership and cancellation,
measure RSSI/settle time and display load, protect communications/APRS, and
test existing calibration-preserving recovery procedures. Then evaluate a
bounded audio FFT using recorded audio, with CPU, latency and dropout tests.
Keep I/Q explicitly unsupported until the actual signal path is demonstrated.
