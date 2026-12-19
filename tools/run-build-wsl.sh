#!/bin/bash
# Automated YOBIS build, started by E:\YOBIS\DISTRO\run-build.bat (runs as root in WSL Debian).
set -u
OUT=/mnt/e/YOBIS/RELEASES
LOG=$OUT/build-live.log
mkdir -p "$OUT"
exec > >(tee "$LOG") 2>&1
echo "== YOBIS automated build started $(date)"

if touch /root/.yobis-disk-test && rm /root/.yobis-disk-test; then echo "disk OK"
else echo "== FAILED: Debian disk is not writable"; exit 1; fi

# remove only the damaged pieces of the crashed build (keeps downloaded packages)
mounts=$(findmnt -rn -o TARGET | grep -F /root/yobis-build/ || true)
[ -n "$mounts" ] && while read -r m; do umount -l "$m" || true; done <<<"$(sort -r <<<"$mounts")"
if findmnt -rn -o TARGET | grep -qF /root/yobis-build/; then echo "== FAILED: build folder still mounted"; exit 1; fi
rm -rf /root/yobis-build/chroot /root/yobis-build/cache/bootstrap
echo "cleaned damaged build pieces"

REPO=/home/raunak/yobis-os-purple
sudo -u raunak git -C "$REPO" pull --ff-only || { echo "== FAILED: git pull"; exit 1; }

YOBIS_ASSUME_YES=1 YOBIS_OUT="$OUT" bash "$REPO/distro/build.sh"
rc=$?
echo "== YOBIS automated build finished $(date) with exit code $rc"
exit $rc
