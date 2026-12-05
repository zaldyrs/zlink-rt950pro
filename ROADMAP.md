# Roadmap — approved master instruction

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
