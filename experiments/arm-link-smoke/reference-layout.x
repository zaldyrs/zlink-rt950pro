/* Offline reference layout only. Intentionally invalid model tags. */
ENTRY(reference_reset)
MEMORY {
  APP (rx) : ORIGIN = 0x08003000, LENGTH = 948K
}
SECTIONS {
  .offline_vectors ORIGIN(APP) : { KEEP(*(.offline_vectors)) } > APP
  .invalid_tag_a (ORIGIN(APP) + 0x3e0) : { LONG(0); LONG(0); LONG(0); } > APP
  .invalid_tag_b (ORIGIN(APP) + 0x7e0) : { LONG(0); LONG(0); LONG(0); } > APP
  .text (ORIGIN(APP) + 0x800) : { *(.text.reference_reset) *(.text .text.*) *(.rodata .rodata.*) } > APP
  /DISCARD/ : { *(.ARM.exidx .ARM.exidx.*) *(.ARM.extab .ARM.extab.*) }
}
ASSERT(SIZEOF(.offline_vectors) == 448, "unexpected reference vector count");
ASSERT(ADDR(.text) + SIZEOF(.text) <= 0x080f0000, "marker overlap");
