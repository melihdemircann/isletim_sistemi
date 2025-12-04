use crate::drivers::{gpio, display, timer};

pub struct GameEngine {
    running: bool,
    fps: u32,
}

impl GameEngine {
    pub fn new() -> Self {
        Self {
            running: false,
            fps: 60,
        }
    }
    
    pub fn start(&mut self) {
        self.running = true;
    }
    
    pub fn stop(&mut self) {
        self.running = false;
    }
    
    pub fn is_running(&self) -> bool {
        self.running
    }
    
    pub fn run_game_loop<F>(&mut self, mut update_fn: F)
    where
        F: FnMut(&gpio::Input) -> bool,
    {
        let frame_time_us = 1_000_000 / self.fps;
        
        while self.running {
            let frame_start = timer::get_time_us();
            
            // Kullanıcı girişini al
            let input = gpio::read_input();
            
            // Oyun güncelleme fonksiyonunu çağır
            if !update_fn(&input) {
                self.running = false;
                break;
            }
            
            // FPS sabit tut
            let frame_end = timer::get_time_us();
            let elapsed = frame_end - frame_start;
            
            if elapsed < frame_time_us as u64 {
                let sleep_time = (frame_time_us as u64 - elapsed) as u32;
                timer::delay_us(sleep_time);
            }
        }
    }
}

// Sprite yapısı
pub struct Sprite {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
    pub color: u32,
}

impl Sprite {
    pub fn new(x: i32, y: i32, width: u32, height: u32, color: u32) -> Self {
        Self { x, y, width, height, color }
    }
    
    pub fn draw(&self) {
        if self.x >= 0 && self.y >= 0 {
            display::draw_rect(
                self.x as u32,
                self.y as u32,
                self.width,
                self.height,
                self.color,
            );
        }
    }
    
    pub fn move_by(&mut self, dx: i32, dy: i32) {
        self.x += dx;
        self.y += dy;
    }
    
    pub fn collides_with(&self, other: &Sprite) -> bool {
        self.x < other.x + other.width as i32
            && self.x + self.width as i32 > other.x
            && self.y < other.y + other.height as i32
            && self.y + self.height as i32 > other.y
    }
}