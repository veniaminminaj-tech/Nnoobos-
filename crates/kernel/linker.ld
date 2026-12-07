OUTPUT_FORMAT(elf64-x86-64)
OUTPUT_ARCH(i386:x86-64)
ENTRY(_start)

KERNEL_VMA = 0xffffffff80000000;
KERNEL_PHYS = 0x00100000;

PHDRS
{
    text PT_LOAD FLAGS(5);
    rodata PT_LOAD FLAGS(4);
    data PT_LOAD FLAGS(6);
}

SECTIONS
{
    . = KERNEL_VMA;
    __kernel_virtual_start = .;

    /* Keep the kernel in the high-half virtual map, but load it at 1 MiB. */
    .text ALIGN(4096) : AT(ADDR(.text) - KERNEL_VMA + KERNEL_PHYS) {
        __text_start = .;
        *(.text .text.*)
        __text_end = .;
    } :text

    .rodata ALIGN(4096) : AT(ADDR(.rodata) - KERNEL_VMA + KERNEL_PHYS) {
        *(.rodata .rodata.*)
        *(.srodata .srodata.*)
    } :rodata

    /* Limine discovers these markers by their output section names. */
    .requests_start ALIGN(8) : AT(ADDR(.requests_start) - KERNEL_VMA + KERNEL_PHYS) {
        KEEP(*(.requests_start))
    } :rodata

    .requests ALIGN(8) : AT(ADDR(.requests) - KERNEL_VMA + KERNEL_PHYS) {
        KEEP(*(.requests))
    } :rodata

    .requests_end ALIGN(8) : AT(ADDR(.requests_end) - KERNEL_VMA + KERNEL_PHYS) {
        KEEP(*(.requests_end))
    } :rodata

    .data ALIGN(4096) : AT(ADDR(.data) - KERNEL_VMA + KERNEL_PHYS) {
        *(.data .data.*)
        *(.got .got.*)
    } :data

    .bss ALIGN(4096) (NOLOAD) : AT(ADDR(.bss) - KERNEL_VMA + KERNEL_PHYS) {
        __bss_start = .;
        *(.bss .bss.*)
        *(COMMON)
        __bss_end = .;
    } :data

    __kernel_virtual_end = .;
    __kernel_physical_start = KERNEL_PHYS;
    __kernel_physical_end = __kernel_virtual_end - KERNEL_VMA + KERNEL_PHYS;

    /DISCARD/ : {
        *(.eh_frame*)
        *(.note .note.*)
        *(.interp)
    }
}
