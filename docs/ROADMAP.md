# YOBIS OS Purple — Vision and Roadmap

## Vision

A **private-by-default operating system**:

- **Hard to track:** no Google or big-tech services built in, no telemetry, trackers blocked system-wide.
- **Hard to hack:** apps are sandboxed, nothing runs with more permission than it needs, and the user stays in control of network, microphone and camera.
- **Open:** users can install apps from a browser or store, and build and share their own apps in a coding playground.
- **Familiar:** a Windows-style taskbar and hotkeys, and it runs from a USB stick on almost any laptop.

No OS is unhackable or untraceable. YOBIS aims to make tracking and hacking *much harder*, and says so honestly.

## Two tracks

| Track | What | Where |
|---|---|---|
| **A — Learning kernel** | Our own Rust kernel on Limine: memory map, physical page allocator, serial diagnostics, framebuffer splash | `kernel/` |
| **B — Product** | Usable OS built on Debian 13 with the YOBIS privacy layer, desktop and store | `distro/` |

Track B is what people can use now. Track A builds the deep OS and security skills, and may later become a small, isolated Rust microkernel.

## Track B — milestones

1. **Bootable live USB** ✅ *v0.1.0 released 19 December 2026; v0.1.1 fixes are in the code, not yet released*
   - Boot modes: YOBIS / Ghost (RAM only) / Saved (persistent) / Safe graphics
   - Windows-familiar hotkeys + YOBIS privacy keys (kill switch, mic, camera, panic)
   - Adaptive Start menu that learns apps by usage and time of day, on-device only
   - Encrypted DNS + tracker blocklist, firewall, OpenSnitch per-app prompts, random MAC, hardened Firefox
   - Flathub store with big-tech apps blocked (Flatpak filter + apt pins)
2. **Privacy dashboard app**: graphical version of `yobis status`, with per-app network history.
3. **YOBIS Store**: graphical store with permission labels, plus YOBIS web/WASM apps.
4. **Playground**: built-in code editor with templates, test and one-click publish to the community store (signed, scanned, sandboxed).
5. **Own desktop shell**: turn `web-preview/` into the real shell (Tauri/Rust).
6. **Phone edition**: AOSP-based, needs a build server.

## Track A — next kernel steps

1. Fix early serial output: call `serial::init()` first, use `"\r\n"` (not `"\\r\\n"`), and add a hex printer for addresses.
2. GDT + IDT so CPU exceptions are handled instead of silently halting.
3. Paging and a kernel heap (`alloc`).
4. Keyboard input and a simple shell.
5. Timer interrupts, then basic multitasking.
