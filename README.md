# YOBIS OS Purple

A privacy-first operating system: no Google, no telemetry, trackers blocked, and you control network, mic and camera. It has Windows-familiar hotkeys and runs from a USB stick.

See **[docs/ROADMAP.md](docs/ROADMAP.md)** for the vision and plan.

## Repository layout

| Folder | What it is |
|---|---|
| `distro/` | **YOBIS OS Purple live USB** (Debian 13 base, privacy layer, adaptive Start menu, hotkeys). Build guide: [distro/README.md](distro/README.md) |
| `kernel/` | The YOBIS Rust kernel, booted by Limine (memory map, page allocator, serial diagnostics, framebuffer splash) |
| `assets/` | Boot logo data |
| `docs/` | Roadmap and design notes |

## Install YOBIS (no building needed)

Download it from [Releases](https://github.com/Raunak-cyber/yobis-os-purple/releases). These one-liners download the files, join the split parts and verify the checksum. Read a script before you run it.

| You have | Command |
|---|---|
| **Windows**, try it inside WSL | `irm https://raw.githubusercontent.com/Raunak-cyber/yobis-os-purple/trunk/get-yobis.ps1 \| iex` |
| **Windows**, get the ISO for a USB stick | `$env:YOBIS_TYPE='iso'; irm https://raw.githubusercontent.com/Raunak-cyber/yobis-os-purple/trunk/get-yobis.ps1 \| iex` |
| **Linux** | `curl -fsSL https://raw.githubusercontent.com/Raunak-cyber/yobis-os-purple/trunk/get-yobis.sh \| bash` |

The ISO boots from USB (Rufus on Windows), installs alongside Windows, or runs in VirtualBox/VMware. Full privacy features only work when YOBIS boots directly; inside WSL, Windows controls the network. Intel/AMD (x86-64) only for now.

Brave and Opera GX come pre-installed next to Firefox and Tor Browser.

## Build the live USB yourself (quick start)

In Windows PowerShell, install Debian on a drive with 20 GB+ free (not a full C:): `wsl --install -d Debian --location E:\WSL\Debian`. Then, in Debian:

```
git clone https://github.com/Raunak-cyber/yobis-os-purple.git
sudo bash yobis-os-purple/distro/build.sh
```

Write the ISO from `RELEASES/` to a USB stick with Rufus. Full steps and the hotkey list are in [distro/README.md](distro/README.md).

## Build and run the Rust kernel

Needs Rust nightly, `make`, `xorriso` and `qemu`.

```
make run          # build ISO and boot it in QEMU (BIOS)
make run-uefi     # same, with UEFI firmware
make all-hdd      # raw image for a USB stick or disk
```

`KARCH` selects the architecture (default `x86_64`; also `aarch64`, `riscv64`, `loongarch64` once they're enabled in `kernel/rust-toolchain.toml`).

The kernel started from [limine-rust-template](https://github.com/jasondyoungberg/limine-rust-template) (see `LICENSE`).
