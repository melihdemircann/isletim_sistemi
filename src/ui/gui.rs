use crate::drivers::{display, gpio};

pub struct Button {
    x: u32,
    y: u32,
    width: u32,
    height: u32,
    text: &'static str,
    color: u32,
    text_color: u32,
}

impl Button {
    pub fn new(x: u32, y: u32, width: u32, height: u32, text: &'static str) -> Self {
        Self {
            x,
            y,
            width,
            height,
            text,
            color: display::rgb(50, 50, 100),
            text_color: display::WHITE,
        }
    }
    
    pub fn draw(&self) {
        // Buton arka planı
        display::draw_rect(self.x, self.y, self.width, self.height, self.color);
        
        // Kenarlık
        self.draw_border();
        
        // Metin
        let text_x = self.x + (self.width / 2) - (self.text.len() as u32 * 4);
        let text_y = self.y + (self.height / 2) - 4;
        display::draw_string(text_x, text_y, self.text, self.text_color);
    }
    
    fn draw_border(&self) {
        let border_color = display::rgb(100, 100, 150);
        
        // Üst
        for i in 0..self.width {
            display::draw_pixel(self.x + i, self.y, border_color);
            display::draw_pixel(self.x + i, self.y + self.height - 1, border_color);
        }
        
        // Yan
        for i in 0..self.height {
            display::draw_pixel(self.x, self.y + i, border_color);
            display::draw_pixel(self.x + self.width - 1, self.y + i, border_color);
        }
    }
    
    pub fn is_touched(&self, touch_x: u32, touch_y: u32) -> bool {
        touch_x >= self.x
            && touch_x < self.x + self.width
            && touch_y >= self.y
            && touch_y < self.y + self.height
    }
}

pub struct Menu {
    buttons: [Button; 5],
    selected: usize,
}

impl Menu {
    pub fn new() -> Self {
        Self {
            buttons: [
                Button::new(250, 100, 300, 50, "Snake Oyunu"),
                Button::new(250, 170, 300, 50, "Pong Oyunu"),
                Button::new(250, 240, 300, 50, "Space Shooter"),
                Button::new(250, 310, 300, 50, "Ayarlar"),
                Button::new(250, 380, 300, 50, "Sistem Bilgisi"),
            ],
            selected: 0,
        }
    }
    
    pub fn draw(&self) {
        display::clear_screen(display::BLACK);
        
        // Başlık
        display::draw_string(250, 30, "GAME CONSOLE MENU", display::CYAN);
        
        // Butonları çiz
        for (i, button) in self.buttons.iter().enumerate() {
            if i == self.selected {
                // Seçili buton vurgusu
                display::draw_rect(
                    button.x - 5,
                    button.y - 5,
                    button.width + 10,
                    button.height + 10,
                    display::YELLOW,
                );
            }
            button.draw();
        }
        
        // Talimatlar
        display::draw_string(200, 450, "Joystick: Seç | Buton: Onayla", display::WHITE);
    }
    
    pub fn handle_input(&mut self, input: &gpio::Input) -> Option<usize> {
        // Yukarı/aşağı hareket
        if input.joy_up && self.selected > 0 {
            self.selected -= 1;
            self.draw();
        } else if input.joy_down && self.selected < self.buttons.len() - 1 {
            self.selected += 1;
            self.draw();
        }
        
        // Seçim
        if input.button_a {
            return Some(self.selected);
        }
        
        None
    }
    
    pub fn get_selected(&self) -> usize {
        self.selected
    }
}