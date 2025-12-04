use crate::drivers::{display, gpio, uart};
use crate::game_engine::engine::{GameEngine, Sprite};

const GRID_SIZE: u32 = 20;
const GAME_WIDTH: u32 = 800;
const GAME_HEIGHT: u32 = 480;
const GRID_WIDTH: u32 = GAME_WIDTH / GRID_SIZE;
const GRID_HEIGHT: u32 = GAME_HEIGHT / GRID_SIZE;

#[derive(Clone, Copy, PartialEq)]
struct Position {
    x: i32,
    y: i32,
}

#[derive(Clone, Copy)]
enum Direction {
    Up,
    Down,
    Left,
    Right,
}

struct Snake {
    body: [Position; 100],
    length: usize,
    direction: Direction,
}

impl Snake {
    fn new() -> Self {
        let mut body = [Position { x: 0, y: 0 }; 100];
        body[0] = Position { x: (GRID_WIDTH / 2) as i32, y: (GRID_HEIGHT / 2) as i32 };
        body[1] = Position { x: (GRID_WIDTH / 2) as i32 - 1, y: (GRID_HEIGHT / 2) as i32 };
        body[2] = Position { x: (GRID_WIDTH / 2) as i32 - 2, y: (GRID_HEIGHT / 2) as i32 };
        
        Self {
            body,
            length: 3,
            direction: Direction::Right,
        }
    }
    
    fn update(&mut self) {
        // Vücudu hareket ettir
        for i in (1..self.length).rev() {
            self.body[i] = self.body[i - 1];
        }
        
        // Başı hareket ettir
        match self.direction {
            Direction::Up => self.body[0].y -= 1,
            Direction::Down => self.body[0].y += 1,
            Direction::Left => self.body[0].x -= 1,
            Direction::Right => self.body[0].x += 1,
        }
    }
    
    fn change_direction(&mut self, new_dir: Direction) {
        // Ters yöne gitmemeli
        let opposite = match self.direction {
            Direction::Up => Direction::Down,
            Direction::Down => Direction::Up,
            Direction::Left => Direction::Right,
            Direction::Right => Direction::Left,
        };
        
        if new_dir as u8 != opposite as u8 {
            self.direction = new_dir;
        }
    }
    
    fn grow(&mut self) {
        if self.length < 100 {
            self.body[self.length] = self.body[self.length - 1];
            self.length += 1;
        }
    }
    
    fn check_collision(&self) -> bool {
        let head = self.body[0];
        
        // Duvar çarpışması
        if head.x < 0 || head.x >= GRID_WIDTH as i32
            || head.y < 0 || head.y >= GRID_HEIGHT as i32
        {
            return true;
        }
        
        // Kendine çarpışma
        for i in 1..self.length {
            if head.x == self.body[i].x && head.y == self.body[i].y {
                return true;
            }
        }
        
        false
    }
    
    fn draw(&self) {
        for i in 0..self.length {
            let pos = self.body[i];
            let color = if i == 0 {
                display::GREEN // Baş
            } else {
                display::rgb(0, 200, 0) // Gövde
            };
            
            display::draw_rect(
                pos.x as u32 * GRID_SIZE,
                pos.y as u32 * GRID_SIZE,
                GRID_SIZE - 2,
                GRID_SIZE - 2,
                color,
            );
        }
    }
}

struct Food {
    pos: Position,
}

impl Food {
    fn new() -> Self {
        Self {
            pos: Position { x: 10, y: 10 },
        }
    }
    
    fn randomize(&mut self, avoid: &Snake) {
        // Basit rastgele konumlandırma (gerçek random yerine)
        use crate::drivers::timer;
        let time = timer::get_time_us();
        
        loop {
            self.pos.x = ((time / 1000) % GRID_WIDTH as u64) as i32;
            self.pos.y = ((time / 500) % GRID_HEIGHT as u64) as i32;
            
            // Yılanın üzerinde değilse
            let mut valid = true;
            for i in 0..avoid.length {
                if self.pos.x == avoid.body[i].x && self.pos.y == avoid.body[i].y {
                    valid = false;
                    break;
                }
            }
            
            if valid {
                break;
            }
        }
    }
    
    fn draw(&self) {
        display::draw_rect(
            self.pos.x as u32 * GRID_SIZE,
            self.pos.y as u32 * GRID_SIZE,
            GRID_SIZE - 2,
            GRID_SIZE - 2,
            display::RED,
        );
    }
}

// no_std için yardımcı fonksiyon
fn u32_to_str(mut num: u32, buf: &mut [u8]) -> &str {
    if num == 0 {
        buf[0] = b'0';
        return core::str::from_utf8(&buf[0..1]).unwrap();
    }
    
    let mut i = 0;
    let mut temp = [0u8; 10];
    let mut temp_i = 0;
    
    while num > 0 {
        temp[temp_i] = (num % 10) as u8 + b'0';
        temp_i += 1;
        num /= 10;
    }
    
    // Ters çevir
    for j in 0..temp_i {
        buf[i] = temp[temp_i - 1 - j];
        i += 1;
    }
    
    core::str::from_utf8(&buf[0..i]).unwrap()
}

pub fn run() {
    uart::println("Snake oyunu başlıyor...");
    
    let mut engine = GameEngine::new();
    let mut snake = Snake::new();
    let mut food = Food::new();
    let mut score = 0u32;
    let mut frame_count = 0u32;
    
    display::clear_screen(display::BLACK);
    
    engine.start();
    engine.run_game_loop(|input| {
        // Her 10 frame'de bir hareket et
        frame_count += 1;
        if frame_count % 10 != 0 {
            return true;
        }
        
        // Yön kontrolü
        if input.joy_up {
            snake.change_direction(Direction::Up);
        } else if input.joy_down {
            snake.change_direction(Direction::Down);
        } else if input.joy_left {
            snake.change_direction(Direction::Left);
        } else if input.joy_right {
            snake.change_direction(Direction::Right);
        }
        
        // Çıkış
        if input.button_b {
            return false;
        }
        
        // Yılanı güncelle
        snake.update();
        
        // Çarpışma kontrolü
        if snake.check_collision() {
            display::clear_screen(display::BLACK);
            display::draw_string(300, 200, "OYUN BITTI!", display::RED);
            uart::println("Oyun bitti!");
            crate::drivers::timer::delay_ms(3000);
            return false;
        }
        
        // Yemek yeme kontrolü
        if snake.body[0].x == food.pos.x && snake.body[0].y == food.pos.y {
            snake.grow();
            score += 10;
            food.randomize(&snake);
            
            // Skoru yazdır (no_std uyumlu)
            let mut buf = [0u8; 32];
            let score_str = u32_to_str(score, &mut buf);
            uart::print("Skor: ");
            uart::println(score_str);
        }
        
        // Ekranı temizle
        display::clear_screen(display::BLACK);
        
        // Çiz
        snake.draw();
        food.draw();
        
        // Skoru göster (no_std uyumlu)
        let mut score_buf = [0u8; 20];
        let score_str = u32_to_str(score, &mut score_buf);
        let mut display_buf = [0u8; 32];
        let mut i = 0;
        
        // "Skor: " yaz
        for &b in b"Skor: " {
            display_buf[i] = b;
            i += 1;
        }
        
        // Sayıyı ekle
        for &b in score_str.as_bytes() {
            display_buf[i] = b;
            i += 1;
        }
        
        let display_text = core::str::from_utf8(&display_buf[0..i]).unwrap();
        display::draw_string(10, 10, display_text, display::WHITE);
        
        true
    });
    
    uart::println("Snake oyunu bitti.");
}