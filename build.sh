#!/bin/bash

set -e

echo "=== Rust OS Build Script ==="

# Build kernel
echo "[1/4] Kernel derleniyor..."
cargo +nightly build --release

KERNEL="target/x86_64-unknown-none/release/isletim_sistemi"
ISO_DIR="isodir"

if [ ! -f "$KERNEL" ]; then
    echo "Kernel bulunamadı: $KERNEL"
    exit 1
fi

# ISO directory hazırlığı
echo "[2/4] ISO klasörü hazırlanıyor..."
rm -rf isodir
mkdir -p isodir/boot/grub

cp boot/grub.cfg isodir/boot/grub/grub.cfg
cp "$KERNEL" isodir/boot/kernel.elf

# ISO oluşturma
echo "[3/4] ISO oluşturuluyor..."
grub-mkrescue -o rustos.iso isodir/

echo "[4/4] Tamamlandı!"
ls -lh rustos.iso
