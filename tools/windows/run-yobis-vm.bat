@echo off
title YOBIS OS Purple - virtual machine
echo Preparing (first time installs QEMU, about 1-2 minutes)...
wsl -d Debian -u root -e bash -c "mkdir -p /mnt/e; mountpoint -q /mnt/e || mount -t drvfs E: /mnt/e; command -v qemu-system-x86_64 >/dev/null || (apt-get update -qq && DEBIAN_FRONTEND=noninteractive apt-get install -y -qq qemu-system-x86 qemu-system-gui ovmf); chmod 666 /dev/kvm 2>/dev/null; true"
echo Starting YOBIS in a new window. Close that window to stop it.
wsl -d Debian -e bash -c "ISO=$(ls -1t /mnt/e/YOBIS/RELEASES/*.iso | head -1); echo Booting $ISO; qemu-system-x86_64 -machine q35,accel=kvm:tcg -m 4096 -smp 4 -bios /usr/share/ovmf/OVMF.fd -cdrom $ISO -vga std -display gtk -audiodev pa,id=snd0 -device intel-hda -device hda-duplex,audiodev=snd0 -usb -device usb-tablet"
pause
