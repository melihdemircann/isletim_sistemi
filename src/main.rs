#![no_std]
#![no_main]

use core::panic::PanicInfo;

// --- Multiboot2 minimal header ---
// magic, architecture, header_len, checksum
#[link_section = ".multiboot_header"]
#[no_mangle]
pub static MULTIBOOT2_HEADER: [u32; 4] = [
    0xE85250D6, // magic
    0x00000000, // arch = 0
    0x00000010, // header length = 16 bytes
    0x17adaf1a, // checksum = -(magic + arch + length) mod 2^32
];

// --- Panic handler ---
#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    loop {}
}

// --- Entry point ---
// name must match ENTRY in the linker script
#[no_mangle]
pub extern "C" fn _start() -> ! {
    // VGA text mode buffer (BIOS text mode)
    let vga_buffer = 0xb8000 as *mut u8;

    unsafe {
        *vga_buffer.add(0) = b'R';
        *vga_buffer.add(1) = 0x0f;
        *vga_buffer.add(2) = b'u';
        *vga_buffer.add(3) = 0x0f;
        *vga_buffer.add(4) = b's';
        *vga_buffer.add(5) = 0x0f;
        *vga_buffer.add(6) = b't';
        *vga_buffer.add(7) = 0x0f;
    }

    loop {}
}
