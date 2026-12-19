#!/bin/bash
# First start of YOBIS on WSL: create the user account.
echo "Welcome to YOBIS OS Purple (WSL edition)"
echo "Note: inside WSL, Windows controls the network and hardware, so the kill switches"
echo "and network privacy features only fully work when YOBIS boots from USB or disk."
while true; do
	read -r -p "Create a username (lowercase letters/numbers, no spaces): " u
	[[ $u =~ ^[a-z][a-z0-9_-]{0,30}$ ]] || { echo "Please use lowercase letters and numbers only."; continue; }
	adduser --uid 1000 --gecos "" "$u" && usermod -aG sudo "$u" && break
done
printf '[user]\ndefault = %s\n' "$u" >> /etc/wsl.conf
