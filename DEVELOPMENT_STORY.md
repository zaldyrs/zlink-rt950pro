# Development story

## Origin

Z-Link OS is a fresh project for the Radtel RT-950 Pro. Earlier Z-Link feature
experiments and radio artifacts stay outside this repository. They are neither
the source of truth for this project nor a release candidate.

## M0 — reference before modification

On 2026-12-04, we created this repository as a clean project and audited
Ferrite `v0.9.10` before importing any upstream source. The audit provides a
hardware map, safety boundaries and build references, not permission to ignore
the upstream licence or branding restrictions.

The first deliverable is intentionally a browser simulator. It lets us settle
the control model and data shapes without touching the radio, changing Ferrite,
or guessing the stock bootloader protocol.

## What this project is not

- Not a fork of Ferrite at M0.
- Not an RT-950 Pro programming utility.
- Not a firmware release, signed image or recovery tool.
- Not evidence that an A/B/C UI or any RF feature works on physical hardware.

## Next narrative checkpoint

M1 must start only after a repeatable, read-only hardware inventory and a
backup/recovery plan are approved. If upstream source is ever incorporated,
the exact import commit, required notices, third-party licences, and a
noncommercial distribution decision must be recorded first.

## M0 deployment correction

The first Actions run proved the static tests but stopped at `configure-pages`:
the new private repository had no Pages site. The deployment workflow was
corrected to request Pages enablement through GitHub's official action. This is
an infrastructure correction only; it does not change simulator or hardware
capabilities.

The direct Pages API then reported that the account's current plan does not
support Pages for this private repository. The workflow now always runs tests,
but deploys only after the owner resolves Pages eligibility and sets
`ZLINK_PAGES_ENABLED=true`. No public deployment URL is claimed.

## Public Pages preparation

The owner selected a public repository on 2026-12-04. A source review found a
stale radar element reference which would interrupt the browser render; it was
removed and the default range aligned with the visible range selector. Public
visibility does not establish a project licence.

The owner chose public visibility, allowing Pages to be enabled. Workflow run
47337493620 deployed successfully, and a browser smoke check verified the page,
profile B and simulated seek. Firmware flashing remains disabled.

## Simulator backup safety — 2026-12-04

The simulator's version 1 importer previously substituted defaults for invalid
backup content and reported success, potentially overwriting local work. APRS
frequency input could also silently revert to a default. We added strict backup
checks, bounded file size and explicit replacement confirmation; writing the
restored state now precedes replacing the in-memory view. Round-trip and invalid
input tests pass locally. Hardware and radio backup remain out of scope: this
feature only stores the browser simulator state. Next: validate the live import
flow and extend the data schema before adding any device transport.

## M1 independent state foundation — 2026-12-04

Started original, dependency-free `no_std` Rust code for three UI profiles,
frequency/mode state and unconditional refusal of transmit requests. Host
tests exercised independent profile updates, zero-frequency rejection and TX
refusal across profiles and modes. WSL host tests and `cargo check` passed;
the Windows host has no Rust toolchain and no ARM target was installed. No
board initialization, electrical safety behaviour, firmware image or hardware
validation exists yet. Next: define a hardware abstraction and requirements,
then verify hardware and recovery with a separate authorized procedure.

## SDR-inspired receiver study — 2026-12-04

Reviewed the pinned upstream audio, scope, UART, memory, display and chip
drivers and the MCU vendor datasheet. The evidence supports an RF sweep and a
demodulated-audio path as areas to investigate, but does not establish raw I/Q
access. Added an independently written browser-only synthetic swept-level
visualization, waterfall, marker, peak hold/seek, tuning, memory/favorites,
signal log and CSV export. Kept the existing radio firmware and flashing gates.

Local tests and browser interaction checks passed; generator-only host timing
is documented separately from unknown radio performance. No real RF, audio FFT,
decoder, streaming or physical radio validation is claimed. A future milestone
must establish ownership, cancellation, measured timing, capture and recovery
before any hardware integration.

## Audio FFT experiment — 2026-12-05

Added an independently implemented browser-only FFT and one-pole low-pass using
generated test tones. Host tests check peak frequency, level, filter attenuation
and invalid frames. Local browser checks showed the 3 kHz tone reduced by the
500 Hz filter. This is not embedded DSP or a capture path; performance on the
radio and all digital decoders remain unverified.

## Approved UI and M0–M10 alignment — 2026-12-05

Objective: reconcile the new master instruction and approved image with the
existing independent project. Previously the roadmap used different milestone
names and the preview used a monochrome green theme. Saved the supplied original
image and recorded its SHA-256, documented all 18 reference screens and their
gaps, aligned the roadmap with M0–M10, and began a dark-theme home and A/B/C
communication preview. Existing simulator functions were retained. Added manual
spherical APRS geometry and first-order satellite Doppler calculations with
host tests; neither has a GPS, TLE, device or RF connection.

All 16 web logic tests passed locally. The isolated browser could not reach the
localhost preview (`ERR_CONNECTION_TIMED_OUT`); no visual acceptance or saved
simulator screenshots are claimed. Browser validation on Pages is the next
check. Original Ferrite and the physical radio were not modified. The project
still lacks an embedded image, validated backup/recovery, hardware testing and
installation authorization. The commit containing this entry is the traceable
record of this change; M9/M10 are not complete.

The pushed UI change `468b4cb` passed GitHub Actions run `47408228130` and was
deployed to Pages. A browser check exercised Home → Communication, manual
coordinate geometry, manual Doppler and the disabled flash control. The
reference remains only partially implemented and no screenshot was saved.
The M0 reference index now separates upstream pin, memory, RF and licence notes
while keeping incomplete source reviews and hardware validation explicit.

## Independent browser profiles and channel memory — 2026-12-05

M2/M3: the prior A/B/C values were fixed sample constants, and channels could
only be added or deleted. Added independent browser-local profile editing for
frequency, mode, bandwidth and simulated seek catalog; a channel memory
preview, edit/copy/search, deletion confirmation and the 128-channel limit.
Profile and memory save failures roll back the attempted changes in memory.
Version 2 backups retain profiles, reject incomplete or duplicate profiles,
and import version 1 data with sample profile defaults. A separate v2 browser
storage key prevents older open tabs from overwriting the new storage key;
older tabs are not synchronized and cannot import v2 backups.

Local `npm run test:web` passed 19 tests, including v1 migration, v2 round-trip,
profile rejection and channel limit. The seek catalog, profiles and preview
remain simulation data, with no device connection. Full profile settings,
zone editing, native UI acceptance and hardware validation remain open. The
commit containing this entry records these changes.

### Pages deployment reliability

The first `7c945f8` Pages deployment uploaded its artifact, but the deployment
API returned no matching artifact immediately afterwards. Re-running that
workflow produced two identically named artifacts and failed again. The Pages
workflow now uses a distinct name per run attempt and waits for the named
artifact to appear in the Actions API before deployment. The API wait is
bounded; a later deployment result must be checked independently.

Workflow fix `cfe12cf` passed run `47410489477`: tests, artifact metadata
wait and deployment all succeeded. On the deployed page, profile selection,
the expanded profile form, memory-screen navigation, channel edit/cancel and
the disabled flash control were observed. Saving a profile or channel through
the deployed UI was not exercised in that check; tests cover the underlying
validation and list operations, not full browser persistence.

## APRS and satellite UI previews — 2026-12-05

The approved image has separate APRS and Satellite applications, but the prior
preview combined them in a single placeholder. Added native-sized browser
previews for synthetic APRS radar, station detail and setup; separate satellite
selection, split-frequency tracking and Doppler unavailable states; and scan,
receiver and decoder previews. Added screen softkeys, radar range/orientation
and station selection. Out-of-range stations are not drawn on the radar edge.
GPS, packets, full scan, decoding, orbit prediction and device control remain
unimplemented; simulator values are not presented as measured radio data.

Local Node tests pass 22 cases, including range bounds, out-of-range filtering,
heading transformation and empty/rotating station selections. The approved
screen image remains the design reference; no firmware screens, physical
display validation or complete visual acceptance are claimed. The commit
containing this entry is the source record.

Commit `a942991` passed Pages workflow run `47412472362`. The live browser
displayed the radar and satellite previews; radar zoom changed 20 km to 10 km,
station detail and next selection worked, and satellite tracking displayed
separate nominal uplink and downlink with unavailable orbital data. The test
restored the prior range and station selection. Screenshots were inspected in
the browser but not saved to the repository; visual acceptance remains open.

## M1 host-only startup safety model — 2026-12-05

The independent core previously represented profile state only. Added an
original `no_std` startup sequence with strict action ordering, a fail-stop
path that requests a second inhibit acknowledgement after each failure, and
unconditional software refusal of transmit in every modeled state. Tests cover
the successful sequence, failure at every stage with both recovery outcomes,
duplicate/out-of-order actions and the terminal states. The model takes only
abstract acknowledgements and cannot initialize hardware or verify a physical
TX inhibit. Startup order and optional-device behavior require target review.

WSL `cargo test --workspace --locked --offline` passed 6 tests and `cargo check`
passed. A formatting check initially identified nonstandard formatting; running
`cargo fmt --all` corrected it and the formatting check passed. No firmware
image, radio interaction or recovery test was performed. The commit containing
this entry records the change; see `docs/STARTUP_SAFETY.md` for remaining gates.

Commit `12eb1f1` also passed GitHub Actions run `47415909148` for host tests
and `cargo check`. No embedded build or device validation was performed.

## Connected-radio inventory and existing backup — 2026-12-05

The user connected the reported RT-950 Pro and supplied an existing backup.
Windows identified a CH340 cable; the existing Ferrite Console connected at
115200 baud and reported Ferrite v0.9.10, TX build and protocol 1. The radio ID
matched the backup manifest. We disconnected Console after the identification
session. No radio configuration, RF transmit or flash operation was requested.

The selected `.fbin` archive and its 4 MiB SPI image passed archive CRC,
manifest SHA-256/CRC and nonblank calibration checks. Two other local backups
with the same manifest identity also passed archive/hash checks and had the
same calibration-region hash. These checks do not prove a working restore or
live calibration identity. The selected backup does not include stock menu
icons or a complete MCU application/bootloader image. Original stock recovery
materials and an independently tested recovery procedure remain outstanding.
No device identifiers, private backup contents or user settings are committed.

The upstream backup reader is loaded via the bootloader; its read-only data
operations must not be confused with a non-invasive installation. It was not
loaded. No Z-Link firmware image exists and physical deployment stays blocked.

## Offline recovery-candidate inspection — 2026-12-05

The connected radio remained disconnected from Console while the local recovery
files were inspected. The non-Pro RT-950 V0.29 `.BTF` failed both RT-950 model
tag checks from the pinned upstream reference. Distinct RT-950 Pro V0.27 and
V0.29 candidates and a file labelled V0.30 SSB patch passed the same structural
checks and did not contain the known Ferrite, reader or restorer markers. No
file was flashed, modified or copied to this repository. Structural checks do
not establish authenticity, originality, target compatibility or restoration.

A closer manifest check corrected an earlier statement: the selected backup
contains 16 recorded marker bytes, but they are all erased, not a recognized
stock model marker. Stock icons were absent from all three local `.fbin` files
examined. See `docs/RECOVERY_MATERIALS.md` for hashes and remaining gates. The
commit containing this entry records the results.

## Official Ferrite fallback selected — 2026-12-05

The user chose original Ferrite firmware as the fallback and instructed that
files which failed checks must not be used. Downloaded the official Ferrite
0.9.10 `.ffw` release to a separate local recovery folder outside the Z-Link
repository. The package SHA-256 matches GitHub release metadata; ZIP CRC and
all six manifest payload hashes and sizes match. The pinned upstream `ffw.py`
checker, run in memory with its pinned `minisign.pub`, verified the manifest
signature and accepted the package. It reports v0.9.10, build `b5fd2a7`,
model `RT-950`, TX build, layout 3. Temporary verification material was removed.

No failed candidate or backup contents were used, no radio was accessed or
flashed, and no recovery was attempted. A verified release package is not a
backup of this unit's calibration, settings or channels, and does not prove
recovery from a future failed Z-Link installation. The original firmware and
Z-Link remain independent. See `docs/RECOVERY_MATERIALS.md` for gates and the
commit containing this entry for the record.

## Receiver waterfall and radar range — 2026-12-05

M2/M4: the browser's 240 × 320 receiver preview lacked a waterfall, although
the larger synthetic laboratory had one. Added a preview that draws the
laboratory's actual generated sweep-history rows and shares its span and
run/hold state; its softkeys use the same marker and tuning model as the larger
plot. No past sweeps are invented when the history is empty. Added a shared
relative-level palette. The large synthetic radar previously placed out-of-range
stations on its outer edge; it now omits them and breaks trails across missing
out-of-range points. This changes neither hardware nor existing stored data.

These views remain synthetic, uncalibrated browser demonstrations; no actual
RF sweep, device control, screenshot acceptance or hardware timing is proven.
The commit containing this entry records the implementation.

The initial `69d055b` deployment passed Actions, but a browser loaded the older
unversioned JavaScript and did not show the new softkey. To avoid mixing cached
modules after future releases, the Pages workflow now copies the static site to
a temporary artifact and replaces `?v=zlink-build` asset markers with the
commit SHA in HTML and module imports. The repository source stays usable for
local previews; the generated artifact is verified in its own deployment.

The versioned-asset fix `363892d` passed workflow `47414607423`, including all
24 web tests and Pages deployment. In the live browser, the 240 × 320 waterfall
opened, generated rows increased from 1 to 10, HOLD stopped them, and SPAN
changed the synthetic span from 500 kHz to 1 MHz while resetting its history.
The screenshot was viewed but not saved; no visual or physical display
acceptance is claimed. The browser's previous screen selection was restored.

On 2026-12-05 the user requested a font similar to Ferrite. The pinned Ferrite
reference identifies JetBrains Mono for labels and a modified condensed variant
for frequency digits. Z-Link now uses its own rasterized subset of the original
JetBrains Mono Bold, obtained from the official upstream project and distributed
with its SIL OFL license. The synthetic 240 × 320 preview was inspected; it is
not the physical radio screen or an accepted full UI.
The same licensed family is included in the browser's radio preview, whose
A/B/C and radar views were checked locally; the Web Manager's other typography
was left as-is.
