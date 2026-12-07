OUTPUT_FORMAT(elf64-x86-64)
OUTPUT_ARCH(i386:x86-64)
ENTRY(_start)

PHDRS
{
    text PT_LOAD FLAGS(5);
    rodata PT_LOAD FLAGS(4);
    data PT_LOAD FLAGS(6);
}

SECTIONS
{
    . = 0xffffffff80000000;

    .text ALIGN(4096) : {
        *(.text .text.*)
    } :text

    .rodata ALIGN(4096) : {
        *(.rodata .rodata.*)
    } :rodata

    /* Limine discovers these by their output section names. */
    .requests_start ALIGN(8) : {
        KEEP(*(.requests_start))
    } :rodata

    .requests ALIGN(8) : {
        KEEP(*(.requests))
    } :rodata

    .requests_end ALIGN(8) : {
        KEEP(*(.requests_end))
    } :rodata

    .data ALIGN(4096) : {
        *(.data .data.*)
    } :data

    .bss ALIGN(4096) : {
        *(.bss .bss.*)
        *(COMMON)
    } :data

    /DISCARD/ : {
        *(.eh_frame*)
        *(.note .note.*)
        *(.interp)
    }
}
