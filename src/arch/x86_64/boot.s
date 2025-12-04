# Multiboot header sabitleri
.set MULTIBOOT_MAGIC,       0x1BADB002
.set MULTIBOOT_FLAGS,       0x00000003
.set MULTIBOOT_CHECKSUM,    -(MULTIBOOT_MAGIC + MULTIBOOT_FLAGS)

# Stack boyutu
.set STACK_SIZE, 0x4000

# Multiboot header
.section .multiboot
.align 4
multiboot_header:
    .long MULTIBOOT_MAGIC
    .long MULTIBOOT_FLAGS
    .long MULTIBOOT_CHECKSUM

# Boot code
.section .text.boot
.global _start
.type _start, @function

_start:
    cli
    
    # Stack ayarla
    movl $stack_top, %esp
    movl $stack_top, %ebp
    
    # EFLAGS sıfırla
    pushl $0
    popf
    
    # BSS sıfırla
    movl $__bss_start, %edi
    movl $__bss_end, %ecx
    subl %edi, %ecx
    xorl %eax, %eax
    rep stosb
    
    # Multiboot bilgisi
    pushl %ebx
    pushl %eax
    
    # Rust kernel çağır
    call kernel_main
    
halt:
    cli
    hlt
    jmp halt

.size _start, . - _start

# Stack
.section .bss
.align 16
stack_bottom:
    .skip STACK_SIZE
stack_top: