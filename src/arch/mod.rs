pub mod memory;
pub mod exception;

use core::arch::{asm, global_asm};

// Boot kodu - doğrudan assembly olarak
global_asm!(
    r#"
    .section ".text.boot"
    .global _start
    
_start:
    // Sadece core 0 çalışsın
    mrs     x0, mpidr_el1
    and     x0, x0, #0x3
    cbz     x0, core_0
    
    // Diğer core'lar uyusun
halt:
    wfe
    b       halt

core_0:
    // Stack pointer ayarla
    ldr     x0, =_start
    mov     sp, x0
    
    // BSS temizle
    ldr     x0, =__bss_start
    ldr     x1, =__bss_end
clear_bss:
    cmp     x0, x1
    b.ge    clear_done
    str     xzr, [x0], #8
    b       clear_bss

clear_done:
    // Rust'a atla
    bl      kernel_main
    
    // Asla buraya gelmesin
    b       halt
    "#
);

#[inline(always)]
pub fn nop() {
    unsafe {
        asm!("nop");
    }
}

#[inline(always)]
pub fn delay(count: u32) {
    for _ in 0..count {
        unsafe {
            asm!("nop");
        }
    }
}

pub fn wait_forever() -> ! {
    loop {
        unsafe {
            asm!("wfe");
        }
    }
}

pub fn memory_barrier() {
    unsafe {
        asm!("dsb sy");
    }
}