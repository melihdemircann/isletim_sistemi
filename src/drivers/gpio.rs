use core::ptr::{read_volatile, write_volatile};

// Raspberry Pi 5 GPIO adresleri
const GPIO_BASE: usize = 0x1_0720_0000;
const GPFSEL0: *mut u32 = (GPIO_BASE + 0x00) as *mut u32;
const GPSET0: *mut u32 = (GPIO_BASE + 0x1C) as *mut u32;
const GPCLR0: *mut u32 = (GPIO_BASE + 0x28) as *mut u32;
const GPLEV0: *mut u32 = (GPIO_BASE + 0x34) as *mut u32;
const GPPUD: *mut u32 = (GPIO_BASE + 0x94) as *mut u32;
const GPPUDCLK0: *mut u32 = (GPIO_BASE + 0x98) as *mut u32;

// Buton ve joystick pinleri (örnek)
const BUTTON_A_PIN: u32 = 17;
const BUTTON_B_PIN: u32 = 27;
const JOYSTICK_UP_PIN: u32 = 22;
const JOYSTICK_DOWN_PIN: u32 = 23;
const JOYSTICK_LEFT_PIN: u32 = 24;
const JOYSTICK_RIGHT_PIN: u32 = 25;

pub struct Input {
    pub button_a: bool,
    pub button_b: bool,
    pub joy_up: bool,
    pub joy_down: bool,
    pub joy_left: bool,
    pub joy_right: bool,
}

impl Input {
    pub fn button_pressed(&self) -> bool {
        self.button_a || self.button_b
    }
    
    pub fn get_selection(&self) -> u8 {
        if self.joy_up { return 1; }
        if self.joy_down { return 2; }
        0
    }
}

pub fn init() {
    // Buton pinlerini giriş olarak ayarla
    set_pin_function(BUTTON_A_PIN, PinFunction::Input);
    set_pin_function(BUTTON_B_PIN, PinFunction::Input);
    set_pin_function(JOYSTICK_UP_PIN, PinFunction::Input);
    set_pin_function(JOYSTICK_DOWN_PIN, PinFunction::Input);
    set_pin_function(JOYSTICK_LEFT_PIN, PinFunction::Input);
    set_pin_function(JOYSTICK_RIGHT_PIN, PinFunction::Input);
    
    // Pull-up resistor ayarla
    set_pull(BUTTON_A_PIN, Pull::Up);
    set_pull(BUTTON_B_PIN, Pull::Up);
    set_pull(JOYSTICK_UP_PIN, Pull::Up);
    set_pull(JOYSTICK_DOWN_PIN, Pull::Up);
    set_pull(JOYSTICK_LEFT_PIN, Pull::Up);
    set_pull(JOYSTICK_RIGHT_PIN, Pull::Up);
}

pub fn read_input() -> Input {
    Input {
        button_a: !read_pin(BUTTON_A_PIN),
        button_b: !read_pin(BUTTON_B_PIN),
        joy_up: !read_pin(JOYSTICK_UP_PIN),
        joy_down: !read_pin(JOYSTICK_DOWN_PIN),
        joy_left: !read_pin(JOYSTICK_LEFT_PIN),
        joy_right: !read_pin(JOYSTICK_RIGHT_PIN),
    }
}

#[repr(u8)]
pub enum PinFunction {
    Input = 0b000,
    Output = 0b001,
    Alt0 = 0b100,
    Alt1 = 0b101,
    Alt2 = 0b110,
    Alt3 = 0b111,
    Alt4 = 0b011,
    Alt5 = 0b010,
}

#[repr(u8)]
pub enum Pull {
    Off = 0,
    Down = 1,
    Up = 2,
}

fn set_pin_function(pin: u32, function: PinFunction) {
    let reg_offset = (pin / 10) as usize;
    let bit_offset = (pin % 10) * 3;
    
    unsafe {
        let reg = GPFSEL0.add(reg_offset);
        let mut val = read_volatile(reg);
        val &= !(0b111 << bit_offset);
        val |= (function as u32) << bit_offset;
        write_volatile(reg, val);
    }
}

fn set_pull(pin: u32, pull: Pull) {
    unsafe {
        write_volatile(GPPUD, pull as u32);
        crate::arch::delay(150);
        
        write_volatile(GPPUDCLK0, 1 << pin);
        crate::arch::delay(150);
        
        write_volatile(GPPUD, 0);
        write_volatile(GPPUDCLK0, 0);
    }
}

fn read_pin(pin: u32) -> bool {
    unsafe {
        (read_volatile(GPLEV0) & (1 << pin)) != 0
    }
}

pub fn set_pin(pin: u32) {
    unsafe {
        write_volatile(GPSET0, 1 << pin);
    }
}

pub fn clear_pin(pin: u32) {
    unsafe {
        write_volatile(GPCLR0, 1 << pin);
    }
}