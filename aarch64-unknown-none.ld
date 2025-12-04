ENTRY(_start)

SECTIONS
{
    . = 0x80000;
    
    .text.boot : {
        KEEP(*(.text.boot))
    }
    
    .text : {
        *(.text*)
    }
    
    .rodata : ALIGN(8) {
        *(.rodata*)
    }
    
    .data : ALIGN(8) {
        *(.data*)
    }
    
    .bss : ALIGN(8) {
        __bss_start = .;
        *(.bss*)
        *(COMMON)
        __bss_end = .;
    }
    
    /DISCARD/ : {
        *(.comment)
        *(.gnu*)
        *(.note*)
        *(.eh_frame*)
        *(.ARM.exidx*)
    }
}