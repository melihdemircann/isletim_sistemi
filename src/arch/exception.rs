use core::arch::asm;

/// Exception seviyeleri
#[repr(u8)]
pub enum ExceptionLevel {
    EL0 = 0, // User
    EL1 = 1, // Kernel
    EL2 = 2, // Hypervisor
    EL3 = 3, // Secure Monitor
}

/// Exception türleri
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct ExceptionContext {
    pub x0: u64,
    pub x1: u64,
    pub x2: u64,
    pub x3: u64,
    pub x4: u64,
    pub x5: u64,
    pub x6: u64,
    pub x7: u64,
    pub x8: u64,
    pub x9: u64,
    pub x10: u64,
    pub x11: u64,
    pub x12: u64,
    pub x13: u64,
    pub x14: u64,
    pub x15: u64,
    pub x16: u64,
    pub x17: u64,
    pub x18: u64,
    pub x19: u64,
    pub x20: u64,
    pub x21: u64,
    pub x22: u64,
    pub x23: u64,
    pub x24: u64,
    pub x25: u64,
    pub x26: u64,
    pub x27: u64,
    pub x28: u64,
    pub x29: u64,
    pub x30: u64,
    pub sp: u64,
    pub pc: u64,
    pub pstate: u64,
}

/// Exception handler'ları başlat
pub fn init() {
    unsafe {
        // Exception vector tablosunu ayarla
        setup_exception_vectors();
        
        // Interrupts'ı etkinleştir
        enable_interrupts();
    }
}

/// Exception vector tablosunu ayarla
unsafe fn setup_exception_vectors() {
    extern "C" {
        static exception_vector_table: u64;
    }
    
    asm!(
        "adr {tmp}, {vector_table}",
        "msr vbar_el1, {tmp}",
        tmp = out(reg) _,
        vector_table = sym exception_vector_table,
        options(nomem, nostack)
    );
}

/// Interrupt'ları etkinleştir
pub unsafe fn enable_interrupts() {
    asm!(
        "msr daifclr, #2" // IRQ enable
    );
}

/// Interrupt'ları devre dışı bırak
pub unsafe fn disable_interrupts() {
    asm!(
        "msr daifset, #2" // IRQ disable
    );
}

/// Mevcut exception level'ı al
pub fn get_current_el() -> ExceptionLevel {
    let el: u64;
    unsafe {
        asm!(
            "mrs {el}, CurrentEL",
            el = out(reg) el,
        );
    }
    
    match (el >> 2) & 0x3 {
        0 => ExceptionLevel::EL0,
        1 => ExceptionLevel::EL1,
        2 => ExceptionLevel::EL2,
        3 => ExceptionLevel::EL3,
        _ => ExceptionLevel::EL1,
    }
}

// Exception handlers (Rust tarafı)
#[no_mangle]
pub extern "C" fn sync_exception_handler(ctx: &mut ExceptionContext) {
    crate::drivers::uart::println("Synchronous Exception!");
    print_exception_context(ctx);
    loop {
        unsafe { asm!("wfe") }
    }
}

#[no_mangle]
pub extern "C" fn irq_exception_handler(_ctx: &mut ExceptionContext) {
    // IRQ handler
    crate::drivers::timer::tick();
}

#[no_mangle]
pub extern "C" fn fiq_exception_handler(ctx: &mut ExceptionContext) {
    crate::drivers::uart::println("FIQ Exception!");
    print_exception_context(ctx);
}

#[no_mangle]
pub extern "C" fn serror_exception_handler(ctx: &mut ExceptionContext) {
    crate::drivers::uart::println("SError Exception!");
    print_exception_context(ctx);
    loop {
        unsafe { asm!("wfe") }
    }
}

fn print_exception_context(ctx: &ExceptionContext) {
    use crate::drivers::uart;
    
    uart::println("Exception Context:");
    uart::print("PC:     0x");
    print_hex(ctx.pc);
    uart::print("SP:     0x");
    print_hex(ctx.sp);
    uart::print("PSTATE: 0x");
    print_hex(ctx.pstate);
}

fn print_hex(value: u64) {
    use crate::drivers::uart;
    
    let hex_chars = b"0123456789abcdef";
    let mut buffer = [0u8; 16];
    
    for i in 0..16 {
        let nibble = ((value >> (60 - i * 4)) & 0xf) as usize;
        buffer[i] = hex_chars[nibble];
    }
    
    if let Ok(s) = core::str::from_utf8(&buffer) {
        uart::println(s);
    }
}

// Exception vector table (assembly)
core::arch::global_asm!(
    r#"
.section .text.exception_vectors
.align 11

.global exception_vector_table
exception_vector_table:

// Current EL with SP0
.align 7
    b default_exception_handler
.align 7
    b default_exception_handler
.align 7
    b default_exception_handler
.align 7
    b default_exception_handler

// Current EL with SPx
.align 7
    b sync_exception_entry
.align 7
    b irq_exception_entry
.align 7
    b fiq_exception_entry
.align 7
    b serror_exception_entry

// Lower EL using AArch64
.align 7
    b default_exception_handler
.align 7
    b default_exception_handler
.align 7
    b default_exception_handler
.align 7
    b default_exception_handler

// Lower EL using AArch32
.align 7
    b default_exception_handler
.align 7
    b default_exception_handler
.align 7
    b default_exception_handler
.align 7
    b default_exception_handler

default_exception_handler:
    wfe
    b default_exception_handler

// Exception entry points - context kaydet
.macro save_context
    sub sp, sp, #272
    stp x0, x1, [sp, #16 * 0]
    stp x2, x3, [sp, #16 * 1]
    stp x4, x5, [sp, #16 * 2]
    stp x6, x7, [sp, #16 * 3]
    stp x8, x9, [sp, #16 * 4]
    stp x10, x11, [sp, #16 * 5]
    stp x12, x13, [sp, #16 * 6]
    stp x14, x15, [sp, #16 * 7]
    stp x16, x17, [sp, #16 * 8]
    stp x18, x19, [sp, #16 * 9]
    stp x20, x21, [sp, #16 * 10]
    stp x22, x23, [sp, #16 * 11]
    stp x24, x25, [sp, #16 * 12]
    stp x26, x27, [sp, #16 * 13]
    stp x28, x29, [sp, #16 * 14]
    str x30, [sp, #16 * 15]
.endm

.macro restore_context
    ldp x0, x1, [sp, #16 * 0]
    ldp x2, x3, [sp, #16 * 1]
    ldp x4, x5, [sp, #16 * 2]
    ldp x6, x7, [sp, #16 * 3]
    ldp x8, x9, [sp, #16 * 4]
    ldp x10, x11, [sp, #16 * 5]
    ldp x12, x13, [sp, #16 * 6]
    ldp x14, x15, [sp, #16 * 7]
    ldp x16, x17, [sp, #16 * 8]
    ldp x18, x19, [sp, #16 * 9]
    ldp x20, x21, [sp, #16 * 10]
    ldp x22, x23, [sp, #16 * 11]
    ldp x24, x25, [sp, #16 * 12]
    ldp x26, x27, [sp, #16 * 13]
    ldp x28, x29, [sp, #16 * 14]
    ldr x30, [sp, #16 * 15]
    add sp, sp, #272
.endm

sync_exception_entry:
    save_context
    mov x0, sp
    bl sync_exception_handler
    restore_context
    eret

irq_exception_entry:
    save_context
    mov x0, sp
    bl irq_exception_handler
    restore_context
    eret

fiq_exception_entry:
    save_context
    mov x0, sp
    bl fiq_exception_handler
    restore_context
    eret

serror_exception_entry:
    save_context
    mov x0, sp
    bl serror_exception_handler
    restore_context
    eret
"#
);