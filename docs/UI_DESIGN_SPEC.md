# Approved UI reference and implementation status

The user supplied the approved composite on 2026-12-05. The original is
[`visual-references/ZLink_OS_v060_Approved_UI.png`](visual-references/ZLink_OS_v060_Approved_UI.png),
SHA-256 `5a20f23ca86f7db81f1d4641b97fc4ea1564d742067184e6b251cfcfeca5246d`.
It is a visual reference, not a functional simulator or a source of actual
callsigns, operating frequencies, GPS positions or satellite status.

Target: 240 × 320 portrait RGB565 display. The approved reference uses a very
dark background, white prominent values, cyan icons, turquoise selections,
green signal indicators and four bottom softkeys. Home has six applications
in three columns and two rows in the supplied image. Time, date, GPS, battery,
Bluetooth and connections must indicate unavailable when not backed by data.
Functional correctness and safe TX behavior take precedence over appearance.

RGB565 conversion is `((r >> 3) << 11) | ((g >> 2) << 5) | (b >> 3)`.
Tokens: background `#050D16` → `0x0062`, panel `#102333` → `0x1106`,
selection `#19C7AC` → `0x1E35`, text `#FFFFFF` → `0xFFFF`, secondary
`#A6B6C8` → `0xA5B9`, signal `#43F55C` → `0x47AB`, radar `#168CC9` →
`0x1479`, warning `#FFC857` → `0xFE4A`, error `#FF4545` → `0xFA28`.
Browser CSS colors are not proof of display output.

## Independent display foundation

The independent `no_std` core provides RGB888-to-RGB565 conversion and a
caller-owned, stride-aware drawing surface for pixels and clipped rectangles.
It can use a small tile and allocates no framebuffer. A full 240 × 320 RGB565
buffer alone needs 153,600 bytes (150 KiB), more than the upstream reference's
96 KiB linker allocation; neither that allocation nor total physical SRAM has
been independently measured on this unit. Tile size, available RAM and display
transfer strategy remain design and measurement work.

The core also contains an early A/B/C communication-screen renderer with
licensed JetBrains Mono Bold glyphs, RGB565 colors and caller-supplied profile values. It
draws into horizontal tiles without allocating a full screen, shows unavailable
signal data, and includes a host-only preview generator. A synthetic
[240 × 320 preview](visual-references/communication-ui-mono-20261205.bmp)
was generated and visually inspected; it is an early approximation and is not
accepted against the reference. The font is a four-bit antialiased subset of
the original open-licensed JetBrains Mono Bold, similar to Ferrite's typography
but not its modified frequency font. Icons and layout require further refinement.
Font source, license and generation details are recorded in
[`FONT_ATTRIBUTION.md`](../third_party/jetbrains-mono/FONT_ATTRIBUTION.md).
The browser radio preview uses the same font family; the surrounding Web
Manager retains its system font. A local browser check covered the A/B/C and
radar previews, not full screen-by-screen visual acceptance.

There is no panel driver or complete implementation of the approved screens.
The renderer does not define wire byte order, access hardware or prove the
physical display's colors, timing or layout.

## Comparison against the original composite

| Reference | Current implementation | Remaining acceptance work |
| --- | --- | --- |
| 01 Startup | Native-sized browser preview with simulated visual progress and a Home action | Visual acceptance, actual startup sequence, real progress, diagnostics and electrical safety. |
| 02 Home | Partial interactive preview, dark colors and six links | Approved icons, control focus/navigation, real status and visual acceptance. |
| 03 Communication | Partial browser preview and independent host-rendered, tiled RGB565 prototype | Further profile fields, working softkeys, accurate layout, display driver and hardware behavior. |
| 04 Memory | Browser edit/copy/search plus native-sized paged selection and simulated recall | On-screen editing, zone operations, visual acceptance and radio persistence. |
| 05 Scanning | Native-sized menu and browser synthetic seek | Actual VFO/memory/zone scans, settings and hardware behavior. |
| 06 Receiver | Native-sized frequency/mode preview and synthetic tools | Full controls and verified hardware functionality. |
| 07 Spectrum | Native-sized synthetic plot with span, marker and tuning controls | Reference comparison, physical sweep and signal measurement. |
| 08 Waterfall | Native-sized synthetic sweep-history preview with span and run/hold controls | Full reference controls, visual acceptance and real sampled sweeps. |
| 09 Decoder | Native-sized unavailable-mode list and generated-tone FFT | Decoders and real audio capture. |
| 10 Radar | Native-sized synthetic radar with zoom, simulated orientation and selected station; browser canvas | Actual heading, GPS, packet input and visual acceptance. |
| 11 Station detail | Native-sized synthetic detail and next-station selection | More fields, messaging and live data. |
| 12 APRS setup | Native-sized read-only summary and browser form | On-screen editing, validation and radio integration. |
| 13 Satellite selection | Native-sized single-plan preview | Database and native selection. |
| 14 Satellite tracking | Native-sized split-frequency preview with unavailable tracking fields | SGP4, GPS/UTC and actual tracking. |
| 15 Doppler | Native-sized unavailable-state preview and browser manual calculator | On-screen calculator, predictor, rounding and reference validation. |
| 16 Settings | Native-sized menu links to simulated radio, receiver, APRS and satellite views; GPS, Display and System are disabled | Actual device settings, full navigation and visual acceptance. |
| 17 Web connection | Partial preview, disconnected | Verified protocol and transport. |
| 18 Web Manager | Published browser prototype | Reference layout and missing device management functions. |

No screen is accepted against the image until actual 240 × 320 screenshots,
clipping, navigation, readability and device resource checks are recorded.
