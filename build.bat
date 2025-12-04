@echo off
echo Building kernel...
cargo build --target aarch64-unknown-none

if %ERRORLEVEL% NEQ 0 (
    echo Build failed!
    pause
    exit /b 1
)

echo Converting to raw binary...
rust-objcopy -O binary target\aarch64-unknown-none\debug\kernel8 target\aarch64-unknown-none\debug\kernel8.img

echo Checking binary size...
dir target\aarch64-unknown-none\debug\kernel8.img | findstr kernel8.img

echo.
echo Running in QEMU...
echo Press Ctrl+A then X to exit QEMU
echo.
qemu-system-aarch64 -M raspi3b -nographic -serial mon:stdio -kernel target\aarch64-unknown-none\debug\kernel8.img