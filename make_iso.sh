mkdir -p isodir/boot/grub
cp kernel.elf isodir/boot/kernel.elf

cat > isodir/boot/grub/grub.cfg << EOF
set timeout=0
set default=0

menuentry "Rust OS" {
    multiboot2 /boot/kernel.elf
}
EOF

grub-mkrescue -o rustos.iso isodir
