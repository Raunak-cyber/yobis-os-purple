# YOBIS OS Purple — Live USB

> Using YOBIS rather than building it? See the **[User Guide](../docs/USER-GUIDE.md)**.

A privacy-first OS that runs from a USB stick on almost any laptop. It's based on Debian 13 with a light XFCE desktop and a Windows-style taskbar and hotkeys. No Google services, no telemetry, and big-tech apps are blocked.

## 1. Build the ISO (one time, about 30–90 min)

1. In **PowerShell**, install WSL Debian **on the drive with the most free space**. Without `--location`, Windows puts it on C:, and the build writes about 15 GB there. Ubuntu's build tools are too old, so use Debian:
   ```
   wsl --update
   wsl --install -d Debian --location E:\WSL\Debian
   ```
   Check free space first with `Get-PSDrive C,E`. The drive you pick needs **20 GB+ free**.
2. Open **Debian** from the Start menu and create a user. Then run:
   ```
   sudo bash /mnt/e/YOBIS/DISTRO/build.sh          # from your E:\YOBIS copy
   # or, from a git clone:
   sudo bash ~/yobis-os-purple/distro/build.sh
   ```
3. The ISO is saved to `RELEASES/yobis-os-purple-YYYYMMDD.iso` next to the build folder (`E:\YOBIS\RELEASES` for the E: copy). Set `YOBIS_OUT=/path` to change it.

The script first checks that every package exists in Debian 13, so a mistake stops it in the first minute, not after an hour.

## 2. Put it on a USB stick (16 GB+, USB 3)

1. Download **Rufus** (rufus.ie) on Windows and select the ISO.
2. To keep your files between boots, drag the **Persistent partition size** slider (e.g. 8 GB).
3. Click Start. If asked, choose **ISO image mode**. This **erases the USB**.

## 3. Boot it on any laptop

1. Plug in the USB and restart. Press the boot menu key while the laptop starts: **F8 or Esc on ASUS**, F12 on Dell/Lenovo, F9 on HP.
2. Choose the USB. The YOBIS boot menu appears, and you press one letter:

| Key | Mode | What it does |
|---|---|---|
| **Y** | YOBIS OS Purple | Normal start |
| **G** | Ghost | Runs fully in RAM, nothing saved, strict privacy, camera off. Power off = everything gone. Needs 8 GB+ RAM |
| **S** | Saved | Keeps your files and apps on the USB (needs the Rufus persistent partition) |
| **F** | Safe graphics | Use this if the screen stays black |

The live user is `yobis` and the password is `live`. If the laptop refuses to boot the USB, turn off **Secure Boot** in BIOS.

To install YOBIS permanently, use **Install Debian** (Calamares) from the Start menu.

## Hotkeys (Win = Windows key)

**Familiar from Windows**

| Keys | Action |
|---|---|
| Win (tap) / Win+S | Start menu (learns your apps) |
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
| Win+Shift+P | Privacy status dashboard |
| Win+Shift+K | Internet kill switch (on/off) |
| Win+Shift+M | Microphone off/on |
| Win+Shift+C | Camera off/on |
| Win+Shift+X | **Panic**: cut network, mic and camera, then lock (Ghost mode: power off) |
| Win+Shift+A | YOBIS Store |

## The `yobis` command

```
yobis status          privacy dashboard
yobis store           install apps (Flathub, big-tech blocked)
yobis install <id>    yobis remove <id>    yobis apps
yobis net|mic|cam on|off
yobis dns off         use this to log in to hotel/airport Wi-Fi, then: yobis dns on
yobis strict on       also block Google, Meta and Microsoft websites
yobis panic           yobis update         yobis forget
```

## What protects you

- **Adaptive Start menu**: ranks apps by how often you use them and at what time of day. The history is stored only in `~/.local/share/yobis/`; `yobis forget` erases it.
- **Encrypted DNS** (dnscrypt-proxy) with a built-in **tracker blocklist** (Google/Meta/Microsoft ads and analytics). **Strict mode** blocks those companies completely.
- **Firewall**: all incoming connections are blocked. **OpenSnitch** asks before any app connects out.
- **Random MAC address** on every network, so Wi-Fi networks can't follow you between places.
- **No big-tech apps**: blocked in both Flatpak (`/etc/yobis/blocked-apps.txt`, enforced by Flatpak itself) and apt.
- **Browsers**: Brave and Opera GX pre-installed; **hardened Firefox**: no telemetry, strict tracking protection, HTTPS-only, uBlock Origin, DuckDuckGo search. Tor Browser is included.
- KeePassXC (passwords), mat2 (removes hidden metadata from photos and documents), AppArmor and firejail sandboxing.

## Honest limits

No OS is unhackable or untraceable. Your SIM or network provider, website fingerprinting, laptop firmware, and phishing can still expose you. YOBIS makes tracking and hacking much harder; it can't make them impossible.

## Folder layout

```
build.sh                        one-command ISO build
auto/                           live-build settings (Debian 13, amd64, UEFI + BIOS)
config/package-lists/           every app and driver in the OS
config/hooks/normal/            final setup (firewall, services, Flathub filter, branding)
config/includes.chroot/         files copied into the OS (yobis command, menu, privacy configs, hotkeys, theme)
config/includes.binary/         YOBIS boot menu
config/yobis-assets/            boot splash image
```
