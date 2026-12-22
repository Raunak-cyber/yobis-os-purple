# YOBIS OS Purple — User Guide

Everything you need to start YOBIS, choose a mode, use the `yobis` command and fix common problems.

- [1. Get YOBIS](#1-get-yobis)
- [2. Start it: USB, virtual machine or install](#2-start-it)
- [3. Boot modes: what each one saves](#3-boot-modes)
- [4. Logging in](#4-logging-in)
- [5. Hotkeys](#5-hotkeys)
- [6. The yobis command, with examples](#6-the-yobis-command)
- [7. Firewall pop-ups (OpenSnitch)](#7-firewall-pop-ups)
- [8. Apps and browsers](#8-apps-and-browsers)
- [9. Troubleshooting](#9-troubleshooting)

---

## 1. Get YOBIS

Download page: **https://github.com/Raunak-cyber/yobis-os-purple/releases**

> The current download is **v0.1.0**. Fixes marked "v0.1.1" below are in the source code but not in a released ISO yet.

The ISO is split into two parts (GitHub allows files up to 2 GB). The easiest way is a script that downloads, joins and verifies everything:

| You use | Run this |
|---|---|
| Windows (PowerShell), ISO for USB/VM | `$env:YOBIS_TYPE='iso'; irm https://raw.githubusercontent.com/Raunak-cyber/yobis-os-purple/trunk/get-yobis.ps1 \| iex` |
| Windows, try it inside WSL | `irm https://raw.githubusercontent.com/Raunak-cyber/yobis-os-purple/trunk/get-yobis.ps1 \| iex` |
| Linux | `curl -fsSL https://raw.githubusercontent.com/Raunak-cyber/yobis-os-purple/trunk/get-yobis.sh \| bash` |

To join the parts by hand instead:
- Windows: `cmd /c copy /b yobis-os-purple-20261219.iso.part00+yobis-os-purple-20261219.iso.part01 yobis-os-purple-20261219.iso`
- Linux/macOS: `cat yobis-os-purple-20261219.iso.part* > yobis-os-purple-20261219.iso`

Read any script before you run it.

---

## 2. Start it

### A. From a USB stick (real privacy, full speed)
1. Use a **separate** USB stick, 16 GB or more. **Everything on it is erased.**
2. Open **Rufus** (rufus.ie), select the stick and the ISO.
3. To keep your work between boots, set **Persistent partition size** (e.g. 8 GB).
4. Click **Start** and choose **ISO image mode** if asked.
5. Restart the laptop and press the boot-menu key: **F8 or Esc** (ASUS), F12 (Dell/Lenovo), F9 (HP). Pick the USB stick.
6. If it won't boot, turn off **Secure Boot** in the BIOS.

### B. In a virtual machine (try it inside Windows/Mac/Linux)
- **VirtualBox** (free): New VM → type *Linux / Debian 64-bit* → 4 GB RAM or more → enable **EFI** → attach the ISO as the optical drive → Start.
- **QEMU** (Linux or WSL):
  ```
  qemu-system-x86_64 -machine q35,accel=kvm:tcg -m 4096 -smp 4 -bios /usr/share/ovmf/OVMF.fd \
    -cdrom yobis-os-purple-20261219.iso -vga std -display gtk \
    -audiodev pa,id=snd0 -device intel-hda -device hda-duplex,audiodev=snd0 -usb -device usb-tablet
  ```
- A VM uses your computer's internet automatically, so you don't need to set up Wi-Fi.
- Inside a VM, the host system can see everything. For real privacy, boot from USB.

### C. Install on a disk (keep it permanently)
Start YOBIS, then open **Install YOBIS OS Purple** (called **Install Debian** in v0.1.0) on the desktop or in the Start menu. Back up first. If Windows uses BitLocker, have your recovery key ready. The installer needs at least **15 GB** of free disk space.

---

## 3. Boot modes

At the boot menu, press a letter. If you press nothing, **Y** starts after 5 seconds.

| Key | Mode | Is your work saved? | Use it for |
|---|---|---|---|
| **Y** | YOBIS OS Purple | No, everything resets at shutdown | Trying YOBIS, everyday private browsing |
| **G** | **Ghost** | No, deliberately. Runs from RAM; strict privacy and camera off from the start | Maximum privacy: leaves no trace on the laptop or USB |
| **S** | **Saved** | **Yes**: files, apps, settings, logins, email setup | Daily use from a USB stick (needs the Rufus persistent partition) |
| **F** | Safe graphics | No | When the screen stays black |

Notes:
- **v0.1.0:** if Y, G, S or F stops with "file not found", choose **Live system (amd64)** (press **L**) instead. It starts normal YOBIS.
- **Ghost needs about 8 GB of RAM**, because the whole system is copied into memory.
- You **choose a mode at start-up**; you can't switch modes while YOBIS runs. To get Ghost-like protection in a running session, use `yobis strict on` and `yobis cam off`.
- An **installed** YOBIS always saves your work, like any normal OS.

---

## 4. Logging in

- Live USB and VM: user **`yobis`**, password **`live`**.
- After a while without use, the screen may lock (in older versions). Type `live` to unlock.
- On an installed YOBIS, you create your own username and password during installation.

---

## 5. Hotkeys

"Win" is the Windows key. **In a virtual machine, Windows often catches the Win key**: click the **Y** Start button instead, or set your VM to pass the Windows key through.

**Familiar from Windows**

| Keys | Action |
|---|---|
| Win (tap) or Win+S | Start menu (learns your apps) |
| Win+E | Files |
| Win+D | Show desktop |
| Win+L | Lock |
| Win+R | Run |
| Win+I | Settings |
| Win+V | Clipboard history |
| Win+← / → / ↑ / ↓ | Snap left / right / maximize / minimize |
| Ctrl+Win+← / → | Switch desktop |
| Alt+Tab, Alt+F4 | Switch / close window |
| Ctrl+Shift+Esc | Task Manager |
| PrtSc, Win+Shift+S | Screenshot (full / area) |
| Ctrl+Alt+T, Win+Enter | Terminal |

**YOBIS privacy keys**

| Keys | Action |
|---|---|
| Win+Shift+P | Privacy status |
| Win+Shift+K | Internet kill switch (on/off) |
| Win+Shift+M | Microphone off/on |
| Win+Shift+C | Camera off/on |
| Win+Shift+X | **Panic**: cut network, mic and camera, then lock (in Ghost mode: power off) |
| Win+Shift+A | YOBIS Store |

---

## 6. The yobis command

Open a terminal (**Ctrl+Alt+T**) and type `yobis help` for the list. Every command:

| Command | What it does | Example / when to use it |
|---|---|---|
| `yobis status` | Shows every privacy setting at a glance | Check that DNS, firewall, camera and mic are as you expect |
| `yobis store` | Opens the YOBIS Store (search and install apps) | Same as Win+Shift+A |
| `yobis search <name>` | Searches apps in the terminal | `yobis search signal` |
| `yobis install <app-id>` | Installs an app (big-tech apps are refused) | `yobis install org.signal.Signal` |
| `yobis remove <app-id>` | Removes an app | `yobis remove org.signal.Signal` |
| `yobis apps` | Lists installed apps | |
| `yobis blocked` | Shows the no-tracking list (apps that can't be installed) | |
| `yobis net on` / `off` / `toggle` | Internet kill switch | `yobis net off` before opening a sensitive file |
| `yobis mic on` / `off` | Microphone switch | `yobis mic off` |
| `yobis cam on` / `off` | Camera switch (unloads the camera driver) | `yobis cam off` |
| `yobis dns on` / `off` | Encrypted DNS + tracker blocking | `yobis dns off` to log in to hotel/airport/college Wi-Fi, then `yobis dns on` |
| `yobis strict on` / `off` | Also block Google, Meta and Microsoft websites completely (YouTube, Gmail, Instagram stop working) | `yobis strict on` for Ghost-like privacy in any mode |
| `yobis panic` | Network, mic and camera off, then lock (Ghost mode: power off) | Same as Win+Shift+X |
| `yobis update` | Updates the system and apps | Needs Saved mode or an install to keep updates |
| `yobis forget` | Erases what the Start menu has learned | |

---

## 7. Firewall pop-ups

YOBIS's app firewall (**OpenSnitch**) asks before a program connects to the internet for the first time.

- **Allow** programs you trust and use: Firefox, Brave, Opera GX, Thunderbird, `dnscrypt-proxy` (YOBIS's encrypted DNS). Choose **"from this executable"** + **"forever"** so it doesn't ask again.
- **Deny** anything you don't recognise.
- If you don't answer within about 10 seconds, it **denies** automatically.
- From v0.1.1, YOBIS's own services (encrypted DNS, updates, the app store, clock sync) are allowed automatically.

---

## 8. Apps and browsers

- **Browsers:** Firefox (hardened: DuckDuckGo search, uBlock Origin, tracking protection), **Brave**, **Opera GX**, and **Tor Browser** for maximum anonymity.
- **Built in:** LibreOffice, Thunderbird (email), VLC, KeePassXC (passwords), mat2 (removes hidden data from photos and documents), Geany (code editor).
- **More apps:** the YOBIS Store (Flathub). Big-tech apps such as Chrome, Edge, Teams, Zoom and Discord are blocked by design.
- **Email and accounts:** in Y and Ghost mode they're forgotten at shutdown. Use **Saved** mode or an install to keep them.

---

## 9. Troubleshooting

| Problem | Fix |
|---|---|
| **"Server Not Found"** in the browser | A firewall pop-up was probably denied. Open a terminal and run `sudo systemctl restart opensnitch` (clears temporary denials), then allow the browser and `dnscrypt-proxy` when asked. Fixed in v0.1.1. |
| Websites still don't load | `yobis dns off`, reload the page, then `yobis dns on` later |
| Hotel/airport Wi-Fi login page doesn't open | `yobis dns off`, log in, then `yobis dns on` |
| **No sound in a VM** | The VM needs a sound card (see the QEMU command above; in VirtualBox enable Audio). Check the speaker icon in the tray. |
| **Installer says "not enough drive space / no partitions"** | You're in a VM without a virtual disk, or the disk is too small. Add a disk of 15 GB or more, or just use the live session. |
| Screen locked | Password: `live` |
| Black screen at start | Restart and choose **F** (safe graphics) |
| USB won't boot | Turn off Secure Boot in the BIOS; recreate the USB in Rufus with ISO mode |
| Ghost mode won't start | It needs about 8 GB of RAM; use **Y** with `yobis strict on` instead |
| Work disappeared after shutdown | Expected in Y and Ghost mode; use **S** (Saved) with a Rufus persistent partition |

Report other problems at https://github.com/Raunak-cyber/yobis-os-purple/issues
