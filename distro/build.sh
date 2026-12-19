#!/bin/bash
# Build the YOBIS OS Purple ISO.
# Run inside WSL "Debian" (Debian 13) as root, from wherever this folder is:
#     sudo bash /mnt/e/YOBIS/DISTRO/build.sh        (E:\YOBIS copy)
#     sudo bash ~/yobis-os-purple/distro/build.sh   (git clone)
# The finished ISO is copied to ../RELEASES next to this folder (or $YOBIS_OUT).
set -euo pipefail

SRC="$(cd "$(dirname "$0")" && pwd)"
WORK=/root/yobis-build          # build on Linux disk, never on E: (NTFS breaks the build)
OUT="${YOBIS_OUT:-$SRC/../RELEASES}"   # override: YOBIS_OUT=/some/dir

say() { printf '\n\e[38;5;135m==> %s\e[0m\n' "$*"; }
die() { printf '\n\e[31mERROR: %s\e[0m\n' "$*" >&2; exit 1; }

[ "$(id -u)" -eq 0 ] || die "run with sudo:  sudo bash $0"
. /etc/os-release
[ "${ID:-}" = debian ] || die "build inside WSL Debian (PowerShell: wsl --install -d Debian). Ubuntu's live-build is too old."
[ "$(df --output=avail -k /root | tail -1)" -gt $((15*1024*1024)) ] || die "need at least 15 GB free inside WSL"
# WSL's own free space is the virtual disk's maximum size, not the real Windows drive.
# Warn if the Windows C: drive (where WSL lives by default) is low.
if [ -d /mnt/c ]; then
	cfree=$(df --output=avail -k /mnt/c 2>/dev/null | tail -1 || echo 0)
	if [ "${cfree:-0}" -lt $((20*1024*1024)) ]; then
		printf '\n\e[33mWARNING: Windows C: has only %s GB free.\e[0m\n' "$((cfree/1024/1024))"
		echo "If this Debian lives on C: (the default), the build will fill it and fail with read-only/IO errors."
		echo "Move Debian to a bigger drive first (PowerShell: wsl --manage Debian --move E:\WSL\Debian)."
		if [ "${YOBIS_ASSUME_YES:-0}" = 1 ]; then ans=y; echo "YOBIS_ASSUME_YES=1: continuing (Debian is on another drive)"
		else read -r -t 30 -p "Continue anyway? [y/N] " ans || ans=n; fi
		[ "$ans" = y ] || die "stopped to protect your C: drive"
	fi
fi

say "Installing build tools"
apt-get update -qq
apt-get install -y -qq live-build debootstrap squashfs-tools xorriso mtools dosfstools \
	grub-efi-amd64-bin grub-pc-bin isolinux syslinux-common pigz >/dev/null

say "Checking that every YOBIS package exists in Debian 13"
LISTS=$(mktemp -d)
chmod 755 "$LISTS"
echo "deb http://deb.debian.org/debian trixie main contrib non-free non-free-firmware" > "$LISTS/sources.list"
APTOPT=(-o Dir::Etc::SourceList="$LISTS/sources.list" -o Dir::Etc::SourceParts=/dev/null
        -o Dir::State::Lists="$LISTS/lists/" -o Dir::Cache="$LISTS/cache/"
        -o APT::Sandbox::User=root -o APT::Architecture=amd64)
mkdir -p "$LISTS/lists/partial" "$LISTS/cache/archives/partial"
apt-get "${APTOPT[@]}" update -qq || die "could not download Debian's package list - check the internet connection"
apt-cache "${APTOPT[@]}" show live-build >/dev/null 2>&1 || die "Debian's package list did not load - check the internet connection and run again"
missing=()
while read -r pkg; do
	pkg=${pkg%%#*}; pkg=${pkg//[[:space:]]/}
	[ -z "$pkg" ] && continue
	apt-cache "${APTOPT[@]}" show "$pkg" >/dev/null 2>&1 || missing+=("$pkg")
done < "$SRC/config/package-lists/yobis.list.chroot"
rm -rf "$LISTS"
[ ${#missing[@]} -eq 0 ] || die "not found in Debian 13: ${missing[*]}  (remove them from distro/config/package-lists/yobis.list.chroot)"
echo "all packages found"

say "Copying config to $WORK"
CACHE_KEEP=/root/yobis-cache
if [ -d "$WORK" ]; then
	# A crashed build can leave /proc, /sys or /dev mounted inside the chroot.
	# Unmount them before deleting anything, and never delete through a mount.
	if [ -d "$WORK/chroot" ]; then (cd "$WORK" && lb clean >/dev/null 2>&1) || true; fi
	mounts=$(findmnt -rn -o TARGET | grep -F "$WORK/" || true)
	if [ -n "$mounts" ]; then
		while read -r m; do umount -l "$m" 2>/dev/null || true; done <<<"$(sort -r <<<"$mounts")"
	fi
	if grep -qF "$WORK/" <<<"$(findmnt -rn -o TARGET)"; then
		die "something is still mounted inside $WORK - run: wsl --shutdown (in PowerShell), then try again"
	fi
	# keep downloaded packages so a re-run doesn't download 2 GB again
	if [ -d "$WORK/cache" ]; then rm -rf "$CACHE_KEEP"; mv "$WORK/cache" "$CACHE_KEEP"; fi
	rm -rf "$WORK"
fi
mkdir -p "$WORK"
if [ -d "$CACHE_KEEP" ]; then mv "$CACHE_KEEP" "$WORK/cache"; echo "re-using downloaded packages"; fi
cp -R "$SRC/auto" "$SRC/config" "$WORK/"
chmod 755 "$WORK"/auto/* "$WORK"/config/hooks/normal/*.hook.chroot
chmod 755 "$WORK"/config/includes.chroot/usr/local/bin/* "$WORK"/config/includes.chroot/usr/local/sbin/*
find "$WORK" -type f \( -name '*.sh' -o -path '*/bin/*' -o -path '*/sbin/*' -o -path '*/auto/*' -o -name '*.chroot' \) -exec sed -i 's/\r$//' {} +

say "Adding the YOBIS boot menu"
cp -R /usr/share/live/build/bootloaders "$WORK/config/"
GRUB="$WORK/config/bootloaders/grub-pc"
if [ -f "$GRUB/grub.cfg" ]; then
	cp "$WORK/config/yobis-assets/grub-splash.png" "$GRUB/splash.png"
	if grep -q 'config.cfg' "$GRUB/grub.cfg"; then
		sed -i '0,/config\.cfg/{/config\.cfg/a source /boot/grub/yobis.cfg
}' "$GRUB/grub.cfg"
	else
		sed -i '1i source /boot/grub/yobis.cfg' "$GRUB/grub.cfg"
	fi
	echo "boot menu: Y = YOBIS, G = Ghost, S = Saved, F = Safe graphics"
else
	echo "WARNING: grub template not found - ISO will use the standard Debian boot menu"
fi
rm -rf "$WORK/config/yobis-assets"

say "Building (30-90 minutes, downloads about 2 GB)"
cd "$WORK"
lb config
lb build

ISO=$(find "$WORK" -maxdepth 1 -name "*.iso" -print -quit)
[ -n "$ISO" ] || die "build failed - see $WORK/build.log"

mkdir -p "$OUT"
NAME="yobis-os-purple-$(date +%Y%m%d).iso"
cp "$ISO" "$OUT/$NAME"
( cd "$OUT" && sha256sum "$NAME" > "$NAME.sha256" )
say "Done: $OUT/$NAME  ($(du -h "$OUT/$NAME" | cut -f1))"

# ---------- Optional: Windows WSL package (YOBIS_WSL=1) ----------
if [ "${YOBIS_WSL:-0}" = 1 ]; then
	say "Making the WSL package (.wsl)"
	C="$WORK/chroot"
	for d in proc sys dev dev/pts; do mount --bind "/$d" "$C/$d"; done
	trap 'for d in dev/pts dev sys proc; do umount -l "$C/$d" 2>/dev/null || true; done' EXIT
	# live-USB parts don't belong in WSL; Windows owns the network there
	chroot "$C" env DEBIAN_FRONTEND=noninteractive apt-get purge -y -qq \
		live-boot live-config live-config-systemd calamares calamares-settings-debian || true
	for u in NetworkManager lightdm tlp ufw opensnitch dnscrypt-proxy.socket dnscrypt-proxy \
		yobis-mode bluetooth zramswap ModemManager wpa_supplicant; do
		chroot "$C" systemctl mask "$u" >/dev/null 2>&1 || true
	done
	chroot "$C" systemctl set-default multi-user.target >/dev/null 2>&1 || true
	for d in dev/pts dev sys proc; do umount -l "$C/$d"; done
	trap - EXIT
	install -D -m 644 "$SRC/wsl/wsl-distribution.conf" "$C/etc/wsl-distribution.conf"
	install -D -m 644 "$SRC/wsl/wsl.conf" "$C/etc/wsl.conf"
	install -D -m 755 "$SRC/wsl/wsl-oobe.sh" "$C/usr/lib/yobis/wsl-oobe.sh"
	install -D -m 644 "$SRC/wsl/yobis.ico" "$C/usr/lib/yobis/yobis.ico"
	sed -i 's/\r$//' "$C/usr/lib/yobis/wsl-oobe.sh" "$C/etc/wsl-distribution.conf" "$C/etc/wsl.conf"
	rm -f "$C/etc/resolv.conf" "$C/etc/hostname"
	WSLNAME="yobis-os-purple-$(date +%Y%m%d).wsl"
	tar --numeric-owner --xattrs --acls -C "$C" \
		--exclude='./proc/*' --exclude='./sys/*' --exclude='./dev/*' --exclude='./run/*' \
		--exclude='./tmp/*' --exclude='./var/cache/apt/archives/*.deb' -cf - . | pigz -6 > "$OUT/$WSLNAME"
	( cd "$OUT" && sha256sum "$WSLNAME" > "$WSLNAME.sha256" )
	say "WSL package: $OUT/$WSLNAME  ($(du -h "$OUT/$WSLNAME" | cut -f1))"
fi
echo "Write it to a USB stick with Rufus - see DISTRO/README.md"
