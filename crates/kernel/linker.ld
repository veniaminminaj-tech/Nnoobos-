OUTPUT_FORMAT(elf64-x86-64)
OUTPUT_ARCH(i386:x86-64)
ENTRY(_start)

/*
 * Limine protocol kernels must execute in the higher canonical half.
 * Limine creates the required virtual mapping before transferring control.
 */
KERNEL_VMA = 0xffffffff80000000;

PHDRS
{
    text PT_LOAD FLAGS(5);
    rodata PT_LOAD FLAGS(4);
    data PT_LOAD FLAGS(6);
}

SECTIONS
{
    . = KERNEL_VMA;
    __kernel_start = .;

    .text ALIGN(4096) : {
        __text_start = .;
        *(.text .text.*)
        __text_end = .;
    } :text

    .rodata ALIGN(4096) : {
        *(.rodata .rodata.*)
        *(.srodata .srodata.*)
    } :rodata

    /* Limine discovers these markers by their output section names. */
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
        *(.got .got.*)
    } :data

    .bss ALIGN(4096) (NOLOAD) : {
        __bss_start = .;
        *(.bss .bss.*)
        *(COMMON)
        __bss_end = .;
    } :data

    /* Dedicated, non-empty output section guarantees exported stack symbols. */
    .stack ALIGN(4096) (NOLOAD) : {
        __stack_bottom = .;
        . += 65536;
        __stack_top = .;
    } :data

    __kernel_end = .;

    /DISCARD/ : {
        *(.eh_frame*)
        *(.note .note.*)
        *(.interp)
    }
}
