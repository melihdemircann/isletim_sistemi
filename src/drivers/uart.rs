// Raspberry Pi 3 PL011 UART (UART0) adresleri - QEMU'da daha iyi çalışır
const UART_BASE: usize = 0x3F20_1000;

const UART_DR: *mut u32 = (UART_BASE + 0x00) as *mut u32;
const UART_FR: *mut u32 = (UART_BASE + 0x18) as *mut u32;
const UART_IBRD: *mut u32 = (UART_BASE + 0x24) as *mut u32;
const UART_FBRD: *mut u32 = (UART_BASE + 0x28) as *mut u32;
const UART_LCRH: *mut u32 = (UART_BASE + 0x2C) as *mut u32;
const UART_CR: *mut u32 = (UART_BASE + 0x30) as *mut u32;
const UART_IMSC: *mut u32 = (UART_BASE + 0x38) as *mut u32;
const UART_ICR: *mut u32 = (UART_BASE + 0x44) as *mut u32;

const FR_TXFF: u32 = 1 << 5; // Transmit FIFO full
const FR_RXFE: u32 = 1 << 4; // Receive FIFO empty

pub fn init() {
    unsafe {
        // UART'ı kapat
        UART_CR.write_volatile(0);
        
        // Tüm interrupt'ları temizle
        UART_ICR.write_volatile(0x7FF);
        
        // Baud rate ayarla (115200 @ 3MHz)
        // IBRD = 3000000 / (16 * 115200) = 1.627 -> 1
        // FBRD = integer((0.627 * 64) + 0.5) = 40
        UART_IBRD.write_volatile(1);
        UART_FBRD.write_volatile(40);
        
        // 8N1, FIFO enable
        UART_LCRH.write_volatile((1 << 4) | (3 << 5));
        
        // Interrupt'ları kapat
        UART_IMSC.write_volatile(0);
        
        // UART'ı aç: TX, RX enable
        UART_CR.write_volatile((1 << 0) | (1 << 8) | (1 << 9));
    }
}

pub fn putc(c: u8) {
    unsafe {
        // FIFO dolu olmadığı sürece bekle
        while (UART_FR.read_volatile() & FR_TXFF) != 0 {}
        UART_DR.write_volatile(c as u32);
    }
}

pub fn getc() -> Option<u8> {
    unsafe {
        // FIFO boş mu?
        if (UART_FR.read_volatile() & FR_RXFE) != 0 {
            None
        } else {
            Some((UART_DR.read_volatile() & 0xFF) as u8)
        }
    }
}

pub fn print(s: &str) {
    for byte in s.bytes() {
        // Carriage return ekle
        if byte == b'\n' {
            putc(b'\r');
        }
        putc(byte);
    }
}

pub fn println(s: &str) {
    print(s);
    putc(b'\r');
    putc(b'\n');
}

// core::fmt::Write trait implementasyonu
use core::fmt::{self, Write};

pub struct UartWriter;

impl Write for UartWriter {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        print(s);
        Ok(())
    }
}

#[macro_export]
macro_rules! print {
    ($($arg:tt)*) => {{
        use core::fmt::Write;
        let _ = write!($crate::drivers::uart::UartWriter, $($arg)*);
    }};
}

#[macro_export]
macro_rules! println {
    () => ($crate::print!("\n"));
    ($($arg:tt)*) => {{
        use core::fmt::Write;
        let _ = write!($crate::drivers::uart::UartWriter, $($arg)*);
        $crate::drivers::uart::putc(b'\r');
        $crate::drivers::uart::putc(b'\n');
    }};
}