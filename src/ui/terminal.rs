use crate::drivers::{uart, display};

pub fn show_welcome() {
    uart::println("");
    uart::println("╔═══════════════════════════════════════╗");
    uart::println("║   GAME CONSOLE OS v0.1               ║");
    uart::println("║   Raspberry Pi 5 Powered             ║");
    uart::println("╚═══════════════════════════════════════╝");
    uart::println("");
    
    // Ekrana da yazdır
    display::clear_screen(display::BLACK);
    display::draw_string(200, 100, "GAME CONSOLE OS", display::WHITE);
    display::draw_string(200, 120, "v0.1", display::CYAN);
    display::draw_string(200, 150, "Raspberry Pi 5", display::GREEN);
}

pub fn show_menu() {
    uart::println("Ana Menü:");
    uart::println("  1. Snake Oyunu");
    uart::println("  2. Pong Oyunu");
    uart::println("  3. Space Shooter");
    uart::println("  4. Ayarlar");
    uart::println("  5. Sistem Bilgisi");
    uart::println("");
    uart::println("Joystick ile seçim yapın, buton ile onaylayın.");
    
    // Ekrana menü çiz
    display::draw_rect(50, 200, 700, 250, display::rgb(20, 20, 40));
    display::draw_string(100, 220, "1. Snake Oyunu", display::WHITE);
    display::draw_string(100, 240, "2. Pong Oyunu", display::WHITE);
    display::draw_string(100, 260, "3. Space Shooter", display::WHITE);
    display::draw_string(100, 280, "4. Ayarlar", display::WHITE);
    display::draw_string(100, 300, "5. Sistem Bilgisi", display::WHITE);
}

pub fn handle_selection(selection: u8) {
    match selection {
        1 => {
            uart::println("Snake oyunu başlatılıyor...");
            display::clear_screen(display::BLACK);
            display::draw_string(300, 200, "Snake Oyunu", display::YELLOW);
            display::draw_string(250, 220, "Yakında gelecek!", display::WHITE);
            // TODO: Snake oyununu başlat
        }
        2 => {
            uart::println("Pong oyunu başlatılıyor...");
            display::clear_screen(display::BLACK);
            display::draw_string(300, 200, "Pong Oyunu", display::YELLOW);
            display::draw_string(250, 220, "Yakında gelecek!", display::WHITE);
            // TODO: Pong oyununu başlat
        }
        _ => {
            uart::println("Geçersiz seçim!");
        }
    }
}

pub fn show_system_info() {
    uart::println("");
    uart::println("Sistem Bilgileri:");
    uart::println("  CPU: ARM Cortex-A76 @ 2.4GHz");
    uart::println("  RAM: 8GB LPDDR4X");
    uart::println("  GPU: VideoCore VII");
    uart::println("  Ekran: 800x480 HDMI");
    uart::println("");
    
    display::clear_screen(display::BLACK);
    display::draw_string(100, 100, "Sistem Bilgileri", display::CYAN);
    display::draw_string(100, 130, "CPU: ARM Cortex-A76", display::WHITE);
    display::draw_string(100, 150, "RAM: 8GB LPDDR4X", display::WHITE);
    display::draw_string(100, 170, "GPU: VideoCore VII", display::WHITE);
}