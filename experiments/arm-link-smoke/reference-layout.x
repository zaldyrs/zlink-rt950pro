/* Offline reference layout only. Intentionally invalid model tags. */
ENTRY(reference_reset)
MEMORY {
  APP (rx) : ORIGIN = 0x08003000, LENGTH = 948K
}
PHDRS {
  metadata PT_LOAD FLAGS(4);
  code PT_LOAD FLAGS(5);
}
SECTIONS {
  .offline_vectors ORIGIN(APP) : { KEEP(*(.offline_vectors)) } > APP :metadata
  .invalid_tag_a (ORIGIN(APP) + 0x3e0) : { KEEP(*(.offline_tag_a)) } > APP :metadata
  .invalid_tag_b (ORIGIN(APP) + 0x7e0) : { KEEP(*(.offline_tag_b)) } > APP :metadata
  .text (ORIGIN(APP) + 0x800) : { *(.text.reference_reset) KEEP(*(.offline_candidate)) *(.text .text.*) *(.rodata .rodata.*) } > APP :code
  /DISCARD/ : { *(.ARM.exidx .ARM.exidx.*) *(.ARM.extab .ARM.extab.*) }
}
ASSERT(SIZEOF(.offline_vectors) == 448, "unexpected reference vector count");
ASSERT(SIZEOF(.invalid_tag_a) == 12 && SIZEOF(.invalid_tag_b) == 12, "missing offline guards");
ASSERT(ADDR(.text) + SIZEOF(.text) <= 0x080f0000, "marker overlap");
