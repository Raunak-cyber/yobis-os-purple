# Set up YOBIS again from zero

For a Windows 11 laptop with nothing installed: which tools to install, the commands to use them, and how to remove everything again.

**Just want to use YOBIS?** Do [part 1](#1-use-the-ready-made-yobis-easiest) only. Debian, Rust and QEMU are only needed to *build or change* YOBIS.

| I want to | Install | Free space needed |
|---|---|---|
| Boot YOBIS from a pendrive | Rufus | About 8 GB, plus a 16 GB+ pendrive |
| Try YOBIS inside Windows | VirtualBox, or WSL | 15 GB |
| Build the ISO myself | WSL + Debian | 20 GB+ |
| Work on the Rust kernel | WSL + Debian + Rust + QEMU | 5 GB+ |

Examples use drive `E:`. If your laptop has no `E:`, replace it with a drive that has space, such as `D:`.

---

## 1. Use the ready-made YOBIS (easiest)

### Download it
Open **PowerShell** and run:
```powershell
$env:YOBIS_TYPE='iso'; irm https://raw.githubusercontent.com/Raunak-cyber/yobis-os-purple/trunk/get-yobis.ps1 | iex
```
It picks the drive with the most free space, downloads both parts, joins them and checks the file. The ISO is saved in a folder called `YOBIS-download` on that drive.

### Put it on a pendrive
```powershell
winget install Rufus.Rufus
```
1. Open Rufus and select the pendrive. **Everything on it is erased**, so check you picked the right one.
2. Select the YOBIS ISO.
3. To keep files between restarts, set **Persistent partition size** to 8 GB or so.
4. Click **Start** and choose **ISO image mode** if asked.

### Start it
1. Restart and press the boot-menu key: **F8 or Esc** (ASUS), F12 (Dell/Lenovo), F9 (HP). Choose the pendrive.
2. Choose a mode: **Y** normal, **G** Ghost, **S** Saved, **F** safe graphics.
3. Log in with user `yobis`, password `live`.

> **v0.1.0 boot menu:** Y, G, S and F look for the kernel under a fixed file name and may stop with "file not found". If so, choose **Live system (amd64)** (press **L**); it starts normal YOBIS. The fix is in this repository but not yet in a released ISO.

If the pendrive won't boot, turn off **Secure Boot** in the BIOS.

### Or try it in a virtual machine
```powershell
winget install Oracle.VirtualBox
```
New VM → *Debian 64-bit* → 4 GB RAM → enable **EFI** → attach the ISO as the optical drive → Start.

Everyday use (hotkeys, the `yobis` command, troubleshooting) is in the [User Guide](USER-GUIDE.md).

---

## 2. Install Debian on Windows (WSL)

WSL runs Linux inside Windows. YOBIS must be built in **Debian**; Ubuntu's build tools are too old.

In **PowerShell**:
```powershell
wsl --update
wsl --install -d Debian --location E:\WSL\Debian
```
Without `--location`, Debian goes on `C:` and the build can fill it. Restart Windows if it asks. Then open Debian and create a username and password (nothing shows while you type the password; that's normal).

| Command (PowerShell) | What it does |
|---|---|
| `wsl -d Debian` | Open Debian |
| `wsl -l -v` | List installed Linux systems |
| `wsl --shutdown` | Stop all of them and free the RAM |
| `wsl --export Debian E:\debian-backup.tar` | Back Debian up to one file |
| `wsl --import Debian E:\WSL\Debian E:\debian-backup.tar` | Restore that backup |

| Command (inside Debian) | What it does |
|---|---|
| `sudo apt update && sudo apt upgrade` | Update Debian |
| `sudo apt install <name>` / `sudo apt remove <name>` | Install / remove a tool |
| `cd /mnt/e` | Go to the Windows `E:` drive |
| `explorer.exe .` | Open the current folder in Windows |
| `exit` | Leave Debian |

---

## 3. Build the YOBIS ISO

Inside **Debian**:
```bash
sudo apt update && sudo apt install -y git
cd ~
git clone https://github.com/Raunak-cyber/yobis-os-purple.git
sudo YOBIS_OUT=/mnt/e/YOBIS/RELEASES bash yobis-os-purple/distro/build.sh
```
- It takes 30–90 minutes and downloads about 2 GB. The script installs its other build tools itself.
- The ISO appears in `E:\YOBIS\RELEASES`.
- If it stops with a "still mounted" error, run `wsl --shutdown` in PowerShell and try again.
- To get newer code later: `cd ~/yobis-os-purple && git pull`

### Test the ISO without a pendrive
Inside **Debian**:
```bash
sudo apt install -y qemu-system-x86 qemu-system-gui ovmf
ISO=$(ls -1t /mnt/e/YOBIS/RELEASES/*.iso | head -1)
sudo qemu-system-x86_64 -machine q35,accel=kvm:tcg -m 4096 -smp 4 \
  -bios /usr/share/ovmf/OVMF.fd -cdrom "$ISO" -vga std -display gtk -usb -device usb-tablet
```

`tools/windows/` has the original double-click helpers for this. They expect the old layout (`E:\YOBIS\DISTRO`, `E:\YOBIS\RELEASES`), and `run-build.bat` also expects a Debian user called `raunak`, so edit the paths if yours differ.

### Build on GitHub instead (no space needed on your laptop)
On GitHub: **Actions → Build YOBIS OS Purple → Run workflow** checks that the build works, but doesn't publish an ISO. Pushing a version tag builds *and publishes* a release:
```bash
git tag v0.1.1
git push origin v0.1.1
```

---

## 4. Build and run the Rust kernel

Inside **Debian**, install the tools once:
```bash
sudo apt install -y git curl build-essential xorriso qemu-system-x86 qemu-system-gui rustup
rustup toolchain install nightly --target x86_64-unknown-none
```
Then:
```bash
cd ~/yobis-os-purple
make            # build the kernel ISO (template-x86_64.iso)
make run        # build it and start it in QEMU (UEFI)
make run-bios   # same, with old-style BIOS
make clean      # delete the build files
```
To see the kernel's diagnostic messages in the terminal: `make run QEMUFLAGS="-m 2G -serial stdio"`

`make all-hdd` doesn't work yet: it looks for the kernel in `kernel/bin-x86_64/`, but the build puts it at `kernel/kernel`.

---

## 5. See the desktop design

`web-preview/` is the YOBIS desktop design as a web page. Download the repository and open `web-preview/index.html` in any browser. Nothing to install.

`assets/yobis_boot_animation_320x320_rgb24.bin` holds the boot animation as raw frames, 320×320 pixels, 24-bit RGB (66 frames).

---

## 6. Useful Windows tools

```powershell
winget install Git.Git
winget install Microsoft.VisualStudioCode
```

---

## 7. Remove everything and free the space

**Copy out anything you want to keep first.** `--unregister` permanently erases that Linux system and every file in it, without asking.

In **PowerShell**:
```powershell
wsl -l -v                    # see the exact names
wsl --shutdown
wsl --unregister Debian      # erases Debian and its disk file
```
If you installed the YOBIS WSL version, remove it with `wsl --unregister YOBIS`. Then:
```powershell
winget uninstall Rufus.Rufus
winget uninstall Oracle.VirtualBox
```
Finally delete the leftover folders in File Explorer (`E:\YOBIS`, `E:\WSL`, `YOBIS-download`) and **empty the Recycle Bin**, or the space isn't freed.

Don't delete an `ext4.vhdx` file by hand while its Linux system is still listed in `wsl -l -v`. Unregister it instead.
