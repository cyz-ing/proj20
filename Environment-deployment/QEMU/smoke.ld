ENTRY(_start)

SECTIONS
{
    /* S-mode payload address above the OpenSBI firmware on QEMU virt. */
    . = 0x80200000;
    .text : { *(.text) }
    .rodata : { *(.rodata) }
}
