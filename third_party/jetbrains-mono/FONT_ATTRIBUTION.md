# JetBrains Mono font attribution

`JetBrainsMono-Bold.ttf` is from [JetBrains Mono](https://github.com/JetBrains/JetBrainsMono)
at commit `19371302b95d218af43299bce79ddbddd0bc364d`, Git blob
`cd1bee0704e05a899cd70f0640a801f1afe046b2`, SHA-256
`d22c4f3821d725eb01210d278d95dfcfcaadc34699a06658d47c8a5cc5830ada`.

Copyright 2020 The JetBrains Mono Project Authors. The font and the generated
glyph subset in `core/src/generated_font.rs` are distributed under the SIL Open
Font License 1.1 in [OFL.txt](OFL.txt). The subset is generated from the
unmodified original using `tools/generate_ui_font.py`; it is not the modified
Ferrite-specific font. Ferrite is not a Z-Link runtime dependency.

The same unmodified font and its license are copied into `web-manager/assets/`
for the browser's radio-screen preview. The rest of the Web Manager retains its
existing system font.

The recorded masks use Pillow 13.0.0 to rasterize a limited character set at
12 and 24 pixels into four-bit coverage. Pillow is a generation-time tool, not
a radio runtime dependency. Regeneration was checked byte-for-byte locally;
FreeType/Pillow versions may affect rasterization on other systems.
