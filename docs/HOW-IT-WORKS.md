# How YOBIS works

The theory behind YOBIS, from pressing the power button to the desktop. To use it, see the [User Guide](USER-GUIDE.md). To build it, see [Set up from zero](SETUP-FROM-ZERO.md).

## Two parts

- **YOBIS OS Purple (`distro/`)** is the system you can use. It is Debian 13 Linux with a YOBIS privacy layer, desktop and boot menu on top.
- **The YOBIS kernel (`kernel/`)** is a separate learning project: a small kernel written from scratch in Rust. The usable system runs on the Linux kernel, not on this one.

## From power button to desktop

1. **Firmware (UEFI/BIOS)** starts the laptop and finds the pendrive.
2. **GRUB**, the boot loader, shows the YOBIS menu. Each mode starts the same system with different options:

   | Mode | Option passed | Effect |
   |---|---|---|
   | Y | none | Normal live session |
   | G Ghost | `toram`, `yobis.mode=ghost` | Whole system copied into RAM, strict privacy |
   | S Saved | `persistence` | Changes are written to the pendrive |
   | F Safe graphics | `nomodeset` | Basic graphics driver |

3. **The Linux kernel** loads, with drivers for the screen, disk and Wi-Fi.
4. **live-boot** opens the compressed, read-only system image from the pendrive and puts a temporary writable layer in RAM on top. That's why changes vanish at shutdown, unless Saved mode is used.
5. **systemd** starts the services. `yobis-mode` runs before the network and checks for Ghost mode; if it's on, it turns the camera off and strict blocking on.
6. **LightDM and XFCE** show the login and desktop. `yobis-session` then sets the wallpaper and the Windows-key Start menu.

## The privacy layer

| Part | What it does |
|---|---|
| `dnscrypt-proxy` | Encrypts DNS (the lookup that turns site names into addresses) and refuses names on the tracker list |
| `ufw` | Blocks all incoming connections |
| `OpenSnitch` | Asks before a program connects out |
| NetworkManager setting | Uses a random hardware (MAC) address |
| Flatpak filter and apt rules | Refuse big-tech apps |
| Camera switch | Unloads the camera driver, so no app can use it |
| `yobis-root` | The only YOBIS script with administrator rights; accepts a short fixed list of actions |

## The commands and Start menu

- `yobis` is a script that puts all the privacy switches behind one command.
- `yobis-menu` is the Start menu. It ranks apps by how often and at what time you use them, and keeps that history only on the device.

## How the ISO is made

`distro/build.sh` uses Debian's **live-build**: it downloads the packages in `config/package-lists/`, copies in the files from `config/includes.chroot/`, runs the scripts in `config/hooks/`, then compresses it all into one ISO. GitHub Actions does the same when a version tag is pushed.

## How the Rust kernel starts

1. The **Limine** boot loader loads the kernel and gives it a memory map and a screen buffer.
2. The kernel sets up a page allocator (`memory.rs`), which hands out and takes back 4 KB blocks of memory.
3. It sends diagnostic text over the serial port (`serial.rs`).
4. It draws the YOBIS logo directly to the screen buffer.

Next steps are in the [Roadmap](ROADMAP.md).

## Limits

No system is unhackable or untraceable. Websites can still fingerprint you, your internet provider still sees that you're connected, and inside a virtual machine or WSL, Windows can see everything.
