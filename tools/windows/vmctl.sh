#!/bin/bash
# YOBIS VM with a remote-control channel (keys + screenshots via files on E:)
D=/mnt/e/YOBIS/RELEASES/vmctl; MON=/tmp/yobis-mon
mkdir -p "$D"; rm -f "$D"/cmd.txt "$D"/done.txt
pkill -f qemu-system-x86_64 2>/dev/null; sleep 2
ISO=$(ls -1t /mnt/e/YOBIS/RELEASES/*.iso | head -1)
qemu-system-x86_64 -machine q35,accel=kvm:tcg -m 4096 -smp 4 -bios /usr/share/ovmf/OVMF.fd \
  -cdrom "$ISO" -vga std -display gtk -audiodev pa,id=snd0 -device intel-hda -device hda-duplex,audiodev=snd0 -usb -device usb-tablet -monitor unix:$MON,server,nowait &
QP=$!
mon() { echo "$1" | socat -t 1 - UNIX-CONNECT:$MON >/dev/null 2>&1; }
key() { case "$1" in
  ' ') echo spc;; '-') echo minus;; '.') echo dot;; '/') echo slash;; '&') echo shift-7;;
  '_') echo shift-minus;; ':') echo shift-semicolon;; '=') echo equal;; [A-Z]) echo "shift-${1,,}";; *) echo "$1";; esac; }
n=0; last=""
while kill -0 $QP 2>/dev/null; do
  if [ -f "$D/cmd.txt" ]; then
    m=$(stat -c %Y "$D/cmd.txt")
    if [ "$m" != "$last" ]; then last=$m; n=$((n+1))
      while IFS= read -r line || [ -n "$line" ]; do line=${line%$'\r'}
        case "$line" in
          shot) mon "screendump /tmp/ys.ppm"; sleep 1; pnmtopng /tmp/ys.ppm > "$D/shot.png" 2>/dev/null ;;
          wait\ *) sleep "${line#wait }" ;;
          type\ *) t=${line#type }; for ((i=0;i<${#t};i++)); do mon "sendkey $(key "${t:i:1}")"; done ;;
          *) mon "$line" ;;
        esac
      done < "$D/cmd.txt"
      echo "$n" > "$D/done.txt"
    fi
  fi
  sleep 1
done
