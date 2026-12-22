# YOBIS OS Purple

A privacy-first operating system: no Google, no telemetry, trackers blocked, and you control network, mic and camera. It has Windows-familiar hotkeys and runs from a USB stick.

**New here? Read the [User Guide](docs/USER-GUIDE.md)**: boot modes, every `yobis` command, hotkeys and troubleshooting. **Setting up a new laptop?** [Set up from zero](docs/SETUP-FROM-ZERO.md) covers Debian, all the tools and their commands. [How YOBIS works](docs/HOW-IT-WORKS.md) explains the theory, and [docs/ROADMAP.md](docs/ROADMAP.md) has the vision and plan.

## Repository layout

| Folder | What it is |
|---|---|
| `distro/` | **YOBIS OS Purple live USB** (Debian 13 base, privacy layer, adaptive Start menu, hotkeys). Build guide: [distro/README.md](distro/README.md) |
| `kernel/` | The YOBIS Rust kernel, booted by Limine (memory map, page allocator, serial diagnostics, framebuffer splash) |
| `assets/` | Boot logo and boot animation data |
| `web-preview/` | Desktop design as a web page: open `index.html` in a browser |
| `tools/` | Build and virtual machine helper scripts |
| `docs/` | Guides, theory and roadmap |

## Install YOBIS (no building needed)

**Download page: https://github.com/Raunak-cyber/yobis-os-purple/releases**

The ISO is split into two parts because of GitHub's 2 GB file limit:
[ISO part 1](https://github.com/Raunak-cyber/yobis-os-purple/releases/download/v0.1.0/yobis-os-purple-20261219.iso.part00) ·
[ISO part 2](https://github.com/Raunak-cyber/yobis-os-purple/releases/download/v0.1.0/yobis-os-purple-20261219.iso.part01) ·
[SHA256SUMS](https://github.com/Raunak-cyber/yobis-os-purple/releases/download/v0.1.0/SHA256SUMS).
Join them on Windows with `cmd /c copy /b yobis-os-purple-20261219.iso.part00+yobis-os-purple-20261219.iso.part01 yobis-os-purple-20261219.iso`, or on Linux with `cat yobis-os-purple-20261219.iso.part* > yobis-os-purple-20261219.iso`. Live login: `yobis` / `live`. These one-liners download the files, join the split parts and verify the checksum. Read a script before you run it.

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
make run          # build ISO and boot it in QEMU (UEFI)
make run-bios     # same, with BIOS firmware
```

`KARCH` selects the architecture (default `x86_64`; also `aarch64`, `riscv64`, `loongarch64` once they're enabled in `kernel/rust-toolchain.toml`).

The kernel started from [limine-rust-template](https://github.com/jasondyoungberg/limine-rust-template) (see `LICENSE`).
