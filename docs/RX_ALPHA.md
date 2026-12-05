# RX Alpha v0.7.0 — independent receive planning

Offline implementation only; not linked to diagnostic hardware startup.
The first release plans a single active receiving path. Profiles A/B/C
remain logical, not fixed hardware assignments. No TX action exists.

| Mode | Initial candidate range | Route |
|---|---|---|
| NFM | 18–580 MHz; 760–1160 MHz | BK1 below 64 MHz; BK0 64–<300; BK1 >=300 |
| AM | 149 kHz–30 MHz | SI4732, 1 kHz grid |
| AM above 30 MHz | Conservative BK ranges | BK routing, 10 Hz grid |
| WFM | 64–108 MHz | SI4732, 10 kHz grid |
| USB/LSB | 149 kHz–30 MHz | SI4732, separately verified compatible patch required; 1 kHz grid only |
| CW / fine BFO | Deferred | No implementation |

BK limits deliberately use the datasheet ranges reported by pinned upstream
rather than extended experimental limits. Actual lock, sensitivity, board
routing and mode setup are not proven. WFM is a distinct RX mode; existing
Profile Mode::Fm maps to NFM only. Existing UI does not yet select WFM.

Sources for factual reference (no upstream implementation copied):
- [Frequency ranges and chip mapping](https://github.com/FerriteFW/ferrite/blob/b5fd2a7baa71a3cea2b58ac99e045617849b8c73/crates/ferrite-core/src/freq.rs)
- [BK4829 register facts](https://github.com/FerriteFW/ferrite/blob/b5fd2a7baa71a3cea2b58ac99e045617849b8c73/drivers/bk4829/src/lib.rs)
- [SI4732 commands and units](https://github.com/FerriteFW/ferrite/blob/b5fd2a7baa71a3cea2b58ac99e045617849b8c73/drivers/si4732/src/lib.rs)

The new core modules implement route and frequency validation, frequency
word/command encoding, signal-quality decoding and bounded finite scans.
BK RSSI is expressed in half-dBm reference units, SI RSSI in dBuV; do not
compare them as calibrated equivalent values. Scans refuse any invalid
point or path change and have a 4096-point cap. No timing or physical RF.

Next: mock receive controller (mute, isolate, tune, settle, sample, stop),
RX-only chip initialization and restricted bus adapters, SI CTS/STC timeout,
receiver-specific quality and audio policy, UI and tests. No physical
activation before diagnostic safety gate; no TX code or SSB patch copied.

## Mock receive lifecycle

A separate controller models mute, isolation, configuration, settling,
readiness polling, signal sampling and cancellation. Timeout, invalid metric,
clock reversal and backend failure latch a fault and attempt both mute and
isolation. No audio unmute or TX exists. The timeout depends on bounded
backend calls and caller-supplied monotonic time; no physical latency proven.
Four tests exercise the lifecycle and injected failures using mocks.

## Receiver command layers

BK4829: independent mock-backed identity probe, idle power readback, NFM
frequency and receive-power subset, frequency/power readback and RSSI. The
NFM path requires caller-supplied evidence that full initialization was
reviewed; it does not implement cold-start AGC, bandwidth, full mode setup,
PLL lock detection or AM. No physical backend supplies that evidence.

SI4732: mock-backed reset, FM/AM power-up, revision query, crystal delay,
CTS polling, STC polling via GET_INT_STATUS, tune-status acknowledgement
and exact frequency readback, quality sampling and power-down. No SSB
patch or BFO, no physical I2C or board reset implementation. Poll bounds
are iteration counts; worst-case duration depends on bounded bus calls.
Source facts: pinned drivers above and Silicon Labs AN332 command guide
(https://www.alldatasheet.es/html-pdf/792103/SILABS/AN332/12094/55/AN332.html).

Both modules use mock buses only, and are not connected to native reset or
RX controller hardware. A fault latches and attempts best-effort shutdown/reset.
Seven tests exercise command order, path/mode guards, failures and timeouts.
No TX, PA enable or physical installation.

## RX operation branch

Added independent audio policy with receiver-specific thresholds, hysteresis,
open delay, hang, volume and immediate mute on invalid/stale data. Timings
are caller-supplied sample timestamps, not measured radio latency. Added
volatile A/B/C RX profile model with distinct WFM; legacy renderer remains
unchanged. Added one-pass seek and survey execution via the mock RX controller,
with minimum dwell, hit reporting, cancellation and finite completion. A hit
leaves the selected receiver active but muted; cancel explicitly isolates it.
The frequency planner now rejects jumps across the BK frequency gap. No
physical audio, register interface, BK AM cold-start or TX implementation.
Seven new tests cover these models; existing scan test extended.

## Staged RX/TX continuation

See [RX_TX_ALPHA.md](RX_TX_ALPHA.md). Restricted wire validation and simulated
TX interlock added; nine new host tests. RX stays the first hardware milestone.
No physical transport or TX backend is present; existing TX refusal unchanged.
