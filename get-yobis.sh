#!/bin/bash
# Download the latest YOBIS OS Purple release, join the parts and verify it.
#   curl -fsSL https://raw.githubusercontent.com/Raunak-cyber/yobis-os-purple/trunk/get-yobis.sh | bash
#   ... | bash -s wsl      (WSL package instead of the ISO)
set -euo pipefail
TYPE=${1:-iso}; [[ $TYPE == iso || $TYPE == wsl ]] || { echo "usage: get-yobis.sh [iso|wsl]"; exit 1; }
REPO=Raunak-cyber/yobis-os-purple
DEST=${YOBIS_DEST:-$HOME/YOBIS}
mkdir -p "$DEST" && cd "$DEST"
echo "Finding the latest YOBIS release..."
urls=$(curl -fsSL "https://api.github.com/repos/$REPO/releases?per_page=1" | grep -o '"browser_download_url": *"[^"]*"' | cut -d'"' -f4)
want=$(grep -E "(SHA256SUMS|\.$TYPE(\.part[0-9]+)?)$" <<<"$urls" || true)
[ -n "$want" ] || { echo "No $TYPE file in the latest release."; exit 1; }
free=$(df --output=avail -k . | tail -1)
[ "$free" -gt $((8*1024*1024)) ] || { echo "Need about 8 GB free in $DEST"; exit 1; }
for u in $want; do echo "Downloading $(basename "$u")"; curl -fL -C - -o "$(basename "$u")" "$u"; done
for first in *."$TYPE".part00; do
	[ -e "$first" ] || continue
	name=${first%.part00}; echo "Joining $name"; cat "$name".part?? > "$name" && rm "$name".part??
done
echo "Verifying checksum..."; sha256sum -c --ignore-missing SHA256SUMS
f=$(ls -1 ./*."$TYPE" | head -1)
echo; echo "Ready: $DEST/${f#./}"
[ "$TYPE" = iso ] && echo "Write it to a USB stick (all data on the stick is erased) with:  sudo dd if='$DEST/${f#./}' of=/dev/sdX bs=4M status=progress conv=fsync"
