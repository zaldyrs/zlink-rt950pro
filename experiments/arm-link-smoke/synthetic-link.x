/* Deliberately NOT a radio memory map: offline link inspection only.
   No vector table, startup, flashable image, or hardware support. */
ENTRY(link_smoke_entry)
MEMORY
{
    CODE (rx)  : ORIGIN = 0x00010000, LENGTH = 128K
    DATA (rwx) : ORIGIN = 0x20000000, LENGTH = 32K
}
SECTIONS
{
    .text : { *(.text .text.*) *(.rodata .rodata.*) } > CODE
    .data : { *(.data .data.*) } > DATA AT > CODE
    .bss (NOLOAD) : { *(.bss .bss.*) *(COMMON) } > DATA
    /DISCARD/ : { *(.ARM.exidx .ARM.exidx.*) *(.ARM.extab .ARM.extab.*) }
}
