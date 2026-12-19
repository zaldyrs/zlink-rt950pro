# Roadmap — approved master instruction

**Current execution priority (owner approved): [First Boot Sprint](docs/FIRST_BOOT_SPRINT.md).** Logo and basic menu first; GPS and functional features follow. Preserve A1.1 and all physical safety gates. Token-efficient handoff and canonical GitHub status updates mandatory.


## A1.1 — Navigation First (2026-12-19, owner approved)
Supersedes A1 release ordering and satellite deferral only; retain Rust no_std, existing UI, safety, storage, bootloader and independent implementation. P0 recovery/CI remains mandatory. Alpha 01 startup/LCD/watchdog/GPS/USB/guarded BTF; Alpha 02 APRS RX/AX.25/KISS/station list; Alpha 03 original Garmin-style radar/waypoints/breadcrumb/GPX; Alpha 04 satellite TLE/SGP4/pass prediction/Doppler; Alpha 05 VHF/UHF FM RX/TX/VFO/memory; Alpha 06 scan/spectrum; Alpha 07 HF/AM/SSB/USB/LSB/CW RX; Alpha 08 CW/FT8/FT4 DSP; Alpha 09 DMR/YSF lab; v1.0 gate-passed release. APRS requires minimum VHF RX/AFSK before full radio milestone; TX separately gated. Preserve all earlier acceptance criteria by capability, not old alpha number. See [satellite specification](docs/SATELLITE_TRACKING_SPEC.md).


Status is evidence-based; a prototype or host test is not completion of a
hardware deliverable. Milestone numbers below supersede the earlier labels.

| Milestone | Current status | Remaining work |
| --- | --- | --- |
| M0 — hardware and licensing audit | In progress | Reference commit and licence pinned; read-only Console identification and local backup consistency checks recorded. Interrupts, complete storage map, packaging, recovery, licences and physical mappings still need evidence. |
| M1 — independent firmware foundation | In progress | `no_std` profiles, startup model, simulated backend executor and caller-configured storage-range guard have host tests. Read-only calibration integrity module added for CI review. Offline candidate GPIO, LCD, SPI and input backends and diagnostic flow are linked; electrical startup remains unverified. No installable image exists. |
| M2 — approved UI and simulator | In progress | Browser previews, an RGB565 drawing surface and an early host-rendered A/B/C communication screen exist. Implement the display driver and remaining screens, refine the approved layout, and measure device resources. |
| M3 — communication, memory and scanning | In progress | Browser-only independent editable profiles, local channel editing/copy/search, paged on-screen recall and synthetic seek exist. Independent RX route, tuning encoding and finite scan planner added; hardware scanning and persistence remain. |
| M4 — universal receiver and SDR | In progress | Synthetic sweep/waterfall and generated-audio FFT exist; independent receive-only chip routing and tuning encodings are modeled; real audio capture, RF performance and I/Q path remain unverified. See `docs/SDR_FEASIBILITY.md`. |
| M5 — APRS radar and navigation | In progress | Synthetic radar and manual coordinate geometry exist; real packets/GPS, compass heading, station history, persistence on radio and messaging remain. |
| M6 — satellite tracking and Doppler | In progress | Browser split plan and manual first-order Doppler estimator exist. TLE metadata, SGP4, UTC/GPS validation, actual hardware tuning and independently validated reference cases remain. |
| M7 — USB protocol and Web Manager | In progress | Public Pages manager and local backup exist; there is no device protocol, transport, radio backup or flashing. |
| M8 — firmware build and integration testing | In progress | Independent core builds for the candidate Cortex-M4F target and links in synthetic and deliberately non-installable reference-address experiments. Verify the actual embedded target, application, image format, size budget and integration tests; there is no firmware image. |
| M9 — hardware validation and recovery testing | In progress | Fresh full SPI/calibration backups verified in user logs; official Ferrite recovery and nine post-recovery hardware checks reported successful. Z-Link hardware safety, fault recovery and post-recovery header evidence remain open. |
| M10 — approved physical deployment | Blocked | Requires M8/M9 safety gates and explicit user authorization for installation; no unverified image may be flashed. |

Parallel work can proceed before earlier milestones are complete, but cannot
turn prototypes into evidence of hardware capability. Never modify Ferrite or
existing VPS services, or enable flashing before the safety gates.


---

## Active release sequence A1 — 2026-12-19
Owner direction: independent firmware/console, APRS/Garmin-compatible tracking, SSB/HF/AM/USB/LSB/CW, FT8/FT4, scanning and DMR/YSF feasibility; simple original UI. Preserve M0–M10 as workstream IDs and past evidence above. **Current release status resides in [PROJECT_STATUS.md](PROJECT_STATUS.md); the original milestone table is historical as of the pre-audit main snapshot.** See [architecture A1](docs/ARCHITECTURE_BASELINE.md) and [pinned references](docs/REFERENCE_EVIDENCE.md).

| Release gate | M workstreams | Scope and acceptance criteria | State |
|---|---|---|---|
| P0 repository recovery | M0/M8 | Full 231-entry green tree retained; working branch derived from 7b7a167, review candidate manifest changes narrowly; correct invalid source_commit fixture without weakening digest/NO-GO assertions. No unexpected file removal; focused unit and full host/ARM CI green; record commit and runs. | Recovery anchor created; fix/retest pending |
| Diagnostic Alpha 01 | M0/M1/M8/M9/M10 | Current guarded offline BTF, original startup and LCD/watchdog/input; complete safety and rights review, actual inherited handoff and clock/watchdog margin, protected map, whole-path stack/fault review, monitored RF/current and rollback plan, separate exact-image approval. No valid flash package until cleared. On authorized bench only: startup and watchdog/fault/stop observation with TX inhibited. | BLOCKED; guarded offline result already exists |
| Alpha 02 | M1/M2/M3/M7 | Basic FM RX, A/B/C profile routing and S-meter/squelch, key/encoder, original UI and read-only Console protocol; compare real tuning and audio with validated test signal; CPS read/export first, safe write gates separately. | Planned; core mocks exist |
| Alpha 03 | M3/M4 | Bounded channel/frequency/priority scan, hold/seek and blacklist, RSSI sweep/waterfall. Verify tune/read-back, scan timings, stop, busy behavior and no unsolicited TX; display relative values unless calibrated. | Planned; finite scan models/prototype exist |
| Alpha 04 | M5/M7 | GPS NMEA UTC/fix, AX.25/APRS RX, station list history and KISS capture/replay; prove live RF packet RX on appropriate bench. Messages and beacon TX only after separate calibrated TX interlocks, legal operation and approval. | Planned |
| Alpha 05 | M5/M2/M7 | Original navigation radar, bearing/distance, stale fix indicator, waypoint and breadcrumb tracks, GPX 1.1 import/export (WGS84 UTC); validate roundtrip, coordinate/date-line and invalid-fix tests. Garmin device exchange optional only after model/protocol selection. | Planned; browser manual geometry, isolated reference branch geo/track only |
| Alpha 06 | M4 | HF/AM/FM receive, USB/LSB/CW receive through SI4732; BFO/bandwidth/AGC, verified board patch rights/compatibility and physical audio. No HF transmit promise. | Planned |
| Alpha 07 | M4/M7/M8 | CW decode and FT8/FT4 offline WAV on Console, UTC/reference vectors, measured decode rate/CPU/memory and verified live audio path. Native MCU only if real peak memory/timing fits and regression passes; otherwise Console remains complete deliverable. | Planned |
| Alpha 08 / Lab | M4/M8 | DMR and YSF RX frame feasibility isolated from release; baseband/4FSK or C4FM timing and codec rights/hardware verified before any voice claim. If not feasible, independent external MMDVM gateway integration is optional. | Research; no native commitment |
| Secondary satellite | M6 | Preserve existing satellite vision; independently validate TLE/SGP4, UTC, observer, Doppler and hardware step size. No uncontrolled TX; not prerequisite for first APRS/RX release. | Deferred until core/scan stable |
| v1.0 | M8/M9/M10 | Stable release of only gate-passed capabilities; exact source, reproducible package, SBOM/notices, user docs, recovery tested, device-specific review and explicit installation authorization. | Blocked |

Each release uses **reference evidence -> independent implementation -> host tests -> ARM build/size -> guarded packaging -> recovery -> appropriate physical validation -> release**. Documentation advances in parallel; software completion never implies hardware passed. No schedule or percentage guesses. Owner approval for architecture changes; no unreviewed physical flashing.
