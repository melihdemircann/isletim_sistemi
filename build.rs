fn main() {
    use std::process::Command;

    Command::new("nasm")
        .args(&["-f", "elf32", "boot.asm", "-o", "boot.o"])
        .status()
        .unwrap();
}
