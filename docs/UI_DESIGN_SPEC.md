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

## Comparison against the original composite

| Reference | Current implementation | Remaining acceptance work |
| --- | --- | --- |
| 01 Startup | Not implemented | Startup sequence, progress, diagnostics and electrical safety. |
| 02 Home | Partial interactive preview, dark colors and six links | Approved icons, control focus/navigation, real status and visual acceptance. |
| 03 Communication | Partial A/B/C rows, selection and browser-local frequency/mode editing | Further profile fields, softkeys, accurate layout and hardware behavior. |
| 04 Memory | Browser edit/copy/search and partial native-sized list preview | Full native screen navigation, zone operations and radio persistence. |
| 05 Scanning | Synthetic seek panel | Native screen and scan controls. |
| 06 Receiver | Partial preview and synthetic tools | Full screen and verified hardware functionality. |
| 07 Spectrum | Synthetic plot and preview | Reference comparison, physical sweep and signal measurement. |
| 08 Waterfall | Synthetic browser waterfall | Native screen and real sampled sweeps. |
| 09 Decoder | Generated-tone FFT only | Menu, decoders and real audio capture. |
| 10 Radar | Synthetic browser canvas | Native screen, validated heading, GPS and packet input. |
| 11 Station detail | Browser station list only | Native detail, nullable fields and messaging. |
| 12 APRS setup | Browser form | Native setup, validation and radio integration. |
| 13 Satellite selection | Browser single plan | Database and native selection. |
| 14 Satellite tracking | Browser split plan | SGP4, GPS/UTC and native tracking. |
| 15 Doppler | Browser manual calculator | Native screen, predictor, rounding and reference validation. |
| 16 Settings | Partial preview and forms | Full navigation and actual device settings. |
| 17 Web connection | Partial preview, disconnected | Verified protocol and transport. |
| 18 Web Manager | Published browser prototype | Reference layout and missing device management functions. |

No screen is accepted against the image until actual 240 × 320 screenshots,
clipping, navigation, readability and device resource checks are recorded.
