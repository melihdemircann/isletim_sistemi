use crate::drivers::display;

/// Basit 2D sprite
pub struct Sprite {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
    pub color: u32,
    pub visible: bool,
}

impl Sprite {
    pub fn new(x: i32, y: i32, width: u32, height: u32, color: u32) -> Self {
        Self {
            x,
            y,
            width,
            height,
            color,
            visible: true,
        }
    }
    
    pub fn draw(&self) {
        if !self.visible {
            return;
        }
        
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
    
    pub fn move_to(&mut self, x: i32, y: i32) {
        self.x = x;
        self.y = y;
    }
    
    pub fn move_by(&mut self, dx: i32, dy: i32) {
        self.x += dx;
        self.y += dy;
    }
    
    pub fn collides_with(&self, other: &Sprite) -> bool {
        if !self.visible || !other.visible {
            return false;
        }
        
        self.x < other.x + other.width as i32
            && self.x + self.width as i32 > other.x
            && self.y < other.y + other.height as i32
            && self.y + self.height as i32 > other.y
    }
    
    pub fn contains_point(&self, x: i32, y: i32) -> bool {
        x >= self.x
            && x < self.x + self.width as i32
            && y >= self.y
            && y < self.y + self.height as i32
    }
}