@echo off
title YOBIS VM (remote control) - keep this open
wsl -d Debian -u root -e bash -c "mkdir -p /mnt/e; mountpoint -q /mnt/e || mount -t drvfs E: /mnt/e; command -v socat >/dev/null && command -v pnmtopng >/dev/null || (apt-get update -qq && DEBIAN_FRONTEND=noninteractive apt-get install -y -qq socat netpbm); true"
wsl -d Debian -e bash -c "tr -d '\r' < /mnt/e/YOBIS/DISTRO/vmctl.sh > /tmp/vmctl.sh; bash /tmp/vmctl.sh"
pause
