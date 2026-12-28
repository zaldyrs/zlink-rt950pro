# C0 checkpoint — 2026-12-28

- Local CEC Manager archive, Dock firmware archive, and SPI Tool matched official release SHA-256 + file sizes.
- Two offline preflight tests passed (synthetic integrity and missing SDK).
- Python 3.14.7, Pillow 13.0.0, .NET Desktop Runtime 8.0.34 observed.
- No local SDK checkout found in inspected locations; make and arm-none-eabi-gcc not found on PATH. SDK checkenv/sample not run.
- A recent CEC quick backup exists locally; its completeness, identity and recovery were not validated. Historical independent calibration records remain unchanged.
- No radio connection, firmware update, app installation, SPI manipulation, calibration change or TX.
- Next gate: obtain pinned SDK checkout, run vendor checkenv, authorize any prerequisite installation, build unchanged hello sample and run vendor emulator tests before C1.

**C0 blocked; no deployable CPK.** The verified baseline is a prerelease; firmware hardware qualification is not claimed.

## Host prerequisite installation - 2026-12-28

Owner approved official development prerequisite installation and reported RT950 Pro running CEC Dock 1.9. Physical firmware/UID/calibration remain unverified during this task.

- SDK checked out at pinned commit 47115b38ff8354b0116bc1a3c13e701db01a58fe in C:\workspace\CECDockSDK; tracked files unchanged.
- Python 3.14.7, Pillow 13.0.0 (isolated venv), GNU Make 4.4.1 and .NET 8 Desktop Runtime 8.0.34 pass SDK checkenv.
- GNU Make archive SHA256 (Microsoft winget manifest): fb66a02b530f7466f6222ce53c0b602c5288e601547a034e4156a512dd895ee7
- Official Arm GNU Toolchain 14.2.rel1 Windows x86 and x64 archives downloaded, extracted and matched vendor checksums:
  - x86: 6facb152ce431ba9a4517e939ea46f057380f8f1e56b62e8712b3f3b87d994e1
  - x64: f074615953f76036e9a51b87f6577fdb4ed8e77d3322a6f68214e92e7859888f
- Windows rejected both compiler executables with "Illegal System DLL Relocation" before compilation. Portable tool folders remain local; no system security settings changed. x64 is the only compiler configured in host-env.ps1.
- Vendor checkenv after x64 setup: 8 OK, 1 MISS (Arm GNU compiler execution). Emulator and bundled Dock firmware paths detected, but runtime sample testing not performed.
- Bundled emulator firmware SHA256: 29c95065c3a8567d5326d949f118ccbf2f64ed15b8512fbfbc8c80b270adaf47 (emulator only, not a device image for deployment).
- C0 remains **BLOCKED** before unchanged hello build/emulator test; no CPK produced. C1 acceptance contract prepared; app development not started.
- Next: run the x64 compiler from a normal Windows PowerShell outside the managed execution environment. If it executes, run the unchanged SDK checkenv, hello build and vendor docktest; otherwise diagnose the host issue via official Windows/Arm support without altering SDK or radio.
- No radio connection, flash, app install, SPI clear, calibration modification or transmission.

## Superseding result on 2026-12-28 - C0 PASS in normal Windows PowerShell

On dev/cec-dock at 81f1baa, the owner ran validate_hello.py in Windows PowerShell. All nine SDK checks passed with GCC 14.2.1. The unmodified Hello build produced 5000 bytes with SHA256 85259adaecadbb902dc42f8b783b05f5aed405411215ce6d16502e6f6f8e8467, independently checked on disk. Vendor tests passed including simulated storage, input, exit, 2092 bytes of unused stack and no CPU fault. Reviewed hello, counter, textin and launcher screenshots. This supersedes the earlier host blocker for normal PowerShell. The managed shell still cannot start the compiler. No CI or hardware qualification follows from this result.

C1 source is in cec/hub. Run cec/validate_hub.py with the same isolated Python interpreter. It checks the pinned SDK, generates and tests a clean app template first, then builds and tests the Hub. Review cec/hub/build/shots and the local hub-validation.log. The manual passed mkmanual. Hub compilation and emulator results remain pending. No physical installation authorized.

## Hub 0.1 emulator review and 0.1.1 correction

At b8addcf, the owner ran validate_hub.py and both vendor suites passed. The Hub package was 9896 bytes, SHA256 9a9c1b1b0dfa582a0441bce82f46811674547f534ba115d9cb005688580e0c66, CRC OK, API 12, permissions 0, 2492 bytes of unused stack, no CPU fault. All seven screenshots showed clipping and stale pixels. Do not install this build.

The default app linker reserves 16 canvas rows. Hub uses up to 76. SDK docs/TROUBLESHOOTING.md and sdk/dock.mk specify main_RAM_TOP := 1 for 76 rows with 1024 bytes of static RAM. The existing map showed 124 bytes of BSS and zero data. The 0.1.1 Make dry run selected apptop.ld. New visual checks rejected all seven defective screenshots. Rebuild with validate_hub.py in Windows PowerShell and review new screenshots. The managed compiler still fails at process launch. No physical radio testing or installation.

## Hub 0.1.1 validated on both emulator firmware versions

At 6e78fde, template and Hub build/test passed in owner PowerShell. Hub 9896 bytes, SHA256 84b996e00747f436541384ba8ec1941b7280bff823874839dce3a9618cc08cb7, CRC OK, API 12, perms 0, no settings/data allocations, 2492 bytes remaining stack. All seven visual checks and screenshot review passed.

Independently re-ran unchanged navigation/exit tests with the exact Hub package in the emulator using verified beta0.5 release archive's CECRT950ProBase.BTF (434176 bytes, built 2026-12-19 18:52, SHA256 6de79b05992c238f09c42c1ecc225ef3e8d4c68cf58c2098c6a61dd354f78d2a). The archive SHA256 is recorded in baseline.json and was rechecked. All tests passed, 2456 bytes unused stack, no CPU fault, final TX indicator false. All seven automated visual checks and visual review passed. See cec/evidence/hub-0.1.1-dock19 for simulator evidence. This verifies package compatibility with the released base in the emulator, not the user's actual radio or every installed app.

Existing 2026-12-25 CEC quick backup found in Documents, 1696488 bytes. The vendor describes quick backup as including changed data and calibration. Presence and size only reviewed; identity, contents and recoverability not verified. Preserve it locally. Populated APRS, missing module behavior, simulated PTT interaction and physical smoke test remain unverified. No app TX permission or TX calls; Dock's own PTT behavior remains separate. Installation requires owner authorization and recovery review. Do not reinstall base or clear SPI.


## Physical test preparation - 2026-12-29

Owner authorized Hub physical testing. COM15 enumerated as CH340 (1A86:7523), but managed Windows session denied opening COM15 (PermissionError 13). No command reached radio and no write occurred. Installed pyserial 3.5 in the existing isolated environment for the vendor cpkinstall library. Added install_hub_011.py: require pinned SDK, exact 0.1.1 package hash/CRC and zero permissions, existing quick backup presence and size, operator confirmation of same-radio backup and charged battery, matching Dock CAT identity/API, healthy inventory and free capacity; install only if no same-name package, then read back hash and verify previous inventory. Never retry automatically on an ambiguous failure. Files and identity evidence stay local. Tested package and guarded inventory/readback functions in the exact released Dock emulator, adding Hub beside Hello, with full hash readback and existing inventory preserved. The physical procedure itself is pending normal Windows PowerShell access. No base flash, SPI initialization, calibration change, or TX test.


## Physical preflight blocked by storage - 2026-12-29

Owner PowerShell reached the real RT950 Pro through COM15. Dock CAT identity and API 12 passed; app directory contains Basic Skin 1.29 (80 KiB span, active) and CEC Radio 1.9 (48 KiB span). Summary: total 1052 KiB, free 0 KiB, reserved 348 KiB, count 2/64, foreground app none. Hub requires 12 KiB contiguous allocation. Installer stopped before the READY prompt or any package write. The 924 KiB difference between reported pool total and listed package spans is not reported available; content and cause have not been verified. SDK docs/PACKAGE_FORMAT.md section 4 explains that unrecognized data from other firmware is left alone. Vendor Manager 0.6.2 INSTALL.md requires CEC basic install SPI initialization for devices previously using third-party firmware and describes that operation as clearing the 14 Dock areas (1908 KB), including apps/skins and Dock data. Do not infer that initialization was skipped or force an allocation based on the discrepancy. Ask owner whether Step 3 was completed, preserve current backup, recommend a new complete 4 MB backup and verified recovery before any separately authorized official storage initialization. No BTF, app write, calibration writes, SPI clear, or TX in this turn. Local diagnostic report remains private. Hub 0.1.1 package and emulator proof remain valid; physical test pending.


## Owner confirmed skipped initialization - 2026-12-29

Owner confirms CEC Dock 1.9 was installed without prior CEC SPI initialization. This aligns with the vendor installation guide's requirement for former third-party firmware and the reported zero free package space. The official correction sequence is SPI Tool 1.2 in update mode, new Complete 4 MB backup, CEC basic install initialization, reinstall the same beta0.5 Dock archive, check Basic Skin/CEC Radio and existing channels/settings, repeat guarded Hub installer. Initialization clears Dock areas and resets VFO shift; per vendor guide factory calibration and stock areas are excluded, but a device-specific backup and verification are required. No automatic restore of pre-initialization SPI over the clean Dock. Owner authorized prior Hub test only; this separate storage operation requires approval. No change performed.


## Storage recovery authorized; backup checkpoint pending - 2026-12-29

Owner explicitly approved official SPI Tool installation, new complete 4 MB backup, CEC basic install only after backup verification, and reinstall of same Dock 1.9 release. Both locally cached firmware assets rechecked against baseline.json. Manager process launched via managed shell but exited without usable window; COM15 is enumerated, normal PowerShell required for physical serial and PF1/PF2 requires operator action. Existing quick backup preserved; no fresh complete backup observed. Provide official INSTALL.md Steps 1 and 2 to owner, stop before INIT until complete backup saved and reviewed. No radio command, initialization, calibration change or new install performed. Approval scope does not include Erase only, restore, TX, or independent BTF.


## Complete backup checkpoint - 2026-12-29

Owner screenshot confirms official Manager parsed a new Complete 4 MB backup from SPI Tool 1.2, 4096 KiB in one part and explicitly matched the connected radio. Local file present, 4194653 bytes (payload plus container overhead); made a second local copy and verified identical SHA256. Private backup and checksum report are outside Git and must not be uploaded. Restore not tested and no claim of absolute recoverability. With the owner approval already recorded, operator may now use the vendor CEC basic install option only, wait for successful completion, then reinstall the same checksum-verified Dock release. No SPI write was initiated by assistant.


## CEC basic initialization completed - 2026-12-29

Owner screenshot of official SPI Tool reports Done: 253 of 477 sectors erased, remaining sectors already blank; VFO shift off; standard fonts and SSB patch written and verified. This is official tool completion evidence, not an independent full SPI or calibration comparison. Same Dock beta0.5 archive SHA256 rechecked against baseline.json. Next: official Manager reinstallation of CECRT950ProBase_Radio.zip in update mode, wait through default-app installs/restarts, then verify channels/settings and free app pool before Hub installation. Preserve both local full backup copies; do not restore old storage wholesale into initialized Dock. No TX authorization.


## Owner reports Dock reinstall complete - 2026-12-29

Owner reports official Dock release + CEC Radio reinstall complete. Direct managed serial still denied, so live post-reinstall storage/identity/settings remain unverified. Updated installer to require both exact verified full backup copies, reading private local evidence outside Git, and confirms normal RX/channels/settings before the write. Tested local preflight against actual backup copies and validated Hub hash; access denied at COM15 before any device command. Next owner normal PowerShell run: confirm free pool >=12 KiB and expected installed Basic Skin and CEC Radio; proceed only if healthy. No automatic restore or TX.


## First verified physical deployment of Z-Link Hub - 2026-12-29

Owner installed Hub 0.1.1 on real RT950 Pro in normal PowerShell using guarded installer after official initialization and Dock reinstall. Independently reviewed local installation report: Dock API 12, free pool 912 KiB before and 900 KiB after, total 1052 KiB; package count 3 -> 4. Exact 9896-byte package SHA256 84b996e00747f436541384ba8ec1941b7280bff823874839dce3a9618cc08cb7 read back from radio, install span 12 KiB, no replacement. Existing Basic Skin 1.29, Voice Recorder 2.4 and CEC Radio 1.9 inventory unchanged, all four directory entries live; Hub zero permissions. Physical installation and readback PASS. Recovery corrected the reported free-space blocker. Physical UI/menu navigation, RX behavior after Hub exit, real APRS station data, PTT and long-duration behavior still pending; no TX testing. Owner confirmed preflight operator conditions with READY. No separate calibration readback performed. Next manual smoke: open Hub from Dock menu, inspect all six tiles, turn encoder/arrows, MENU APRS, EXIT twice, verify standard Dock reception remains normal; photo/report, no PTT.


## Physical display launch confirmed - 2026-12-29

Owner provided photo of actual RT950 Pro running Z-Link Hub. All six tiles, header, Dock status bar and bottom key labels visible with no apparent clipping; Comm highlighted. The physical launch and initial screen visual check pass. Photograph is owner material retained privately in chat, no upload to Git. Key/encoder behavior, APRS page, back/exit, normal reception following exit, long-duration behavior and live APRS data still require owner confirmation. No PTT/TX test. Use the verified running C1 as basis for C2 after smoke checks.


## Physical APRS and Satellite pages confirmed - 2026-12-29

Owner photos of actual RT950 Pro show APRS "No stations heard" with MENU refresh/EXIT back, and Satellite "Dock module present"/"Controls planned" with EXIT back. These confirm physical page navigation/opening and rendered empty APRS list; module presence is not proof of satellite tracking. Both photos stay private; no upload. Foreground exit to Dock and normal RX on exit, encoder versus arrows separately, real APRS reception, long-duration test and PTT remain unconfirmed. No need to reinstall the proven Hub for these checks. Preserve v0.1.1 source at 6e78fde and installed hash from earlier checkpoint. C2 design recorded in cec/C2_ACCEPTANCE.md; next development is separate version, no RF permissions.

## C1 smoke closure - 2026-12-29

Owner confirmed EXIT back to CEC Dock and normal receive after exit. Physical launch, APRS empty page, Satellite module status, install/readback and return-to-radio smoke are accepted. Separate encoder-specific behavior, live APRS reception, long-duration and PTT/RF tests not independently established. Calibration not independently re-read. C1 CPK frozen locally outside repository at C:\workspace\cec-tools\stable\zlinkhub-0.1.1.cpk, SHA256 84b996e00747f436541384ba8ec1941b7280bff823874839dce3a9618cc08cb7 (9896 bytes); original cec/hub remains unchanged. No device write.

## C2 emulator and update/rollback verification - 2026-12-29

Production Hub 0.2.0 exact candidate hash 07734ff45abc0b89f0875dd34c1230e8e4f3f90cf5e6358f3af0feb7aab000d8 compiled and passed both emulator firmware suites. Fixture manifest-only correction and both fixture emulator suites passed; screenshot review and Dock 1.9 same-name update/rollback passed. See C2_ACCEPTANCE.md for evidence, limits and installer safety. C1 remains installed physically until owner approves guarded C2 replacement.

## Hub C2 physical package replacement passed - 2026-12-29

Owner approved and completed guarded 0.1.1 to 0.2.0 upgrade. Exact readback, zero package permissions, identical pre/post Dock API 12 storage summary (900 KiB free, 4 packages), other app inventory unchanged verified in local private report. See C2_ACCEPTANCE.md. Physical runtime smoke and real APRS reception still pending. No TX.

## C2 physical runtime smoke accepted - 2026-12-29

Owner photographed APRS empty page and confirmed normal reception after exit. Native CEC APRS not yet configured; real packet and actual GPS navigation validation remain open. C2 exact tested package archived locally, C1 preserved. Native setup to be reviewed before enabling engine, no intentional TX. See C2_ACCEPTANCE.md.
