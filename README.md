# KolibriX

KolibriX is a native, Rust-led x86_64 operating system inspired by KolibriOS.
Its primary goal is a compact native system, not a Linux distribution with a
customized desktop.

## Editions and installation model

- **KolibriX CLI (Nano)** — a live, portable command-line edition. Boot it
  from a USB drive or other bootable media and use it without installing it
  onto the PC's SSD/HDD. Target image budget: 100 MB.
- **KolibriX Desktop** — a graphical edition distributed with a dedicated
  installer. It is installed onto an SSD/HDD; it is not the no-install live
  edition. Target image budget: at most 1 GB.

These are engineering targets, not current artifact-size claims. CI must
measure and enforce the budgets. The CLI live image and Desktop installer are
separate deliverables.

The Desktop installer must let the user choose the target disk and review the
planned changes. It must not format, repartition, or overwrite a disk until
the user explicitly confirms the exact operation. Windows and existing data
must not be silently removed. BIOS and UEFI boot support will be tested
separately.

## KolibriX USB (32-bit x86)

A separate **KolibriX USB** live edition is being developed for i686/PAE
computers. It uses a Debian-based 32-bit live system, boots from removable
media, and is configured for LUKS-encrypted persistence so files and live
system changes can survive restarts. Its BIOS ISO build and QEMU smoke test
run in the **KolibriX USB 32-bit** GitHub Actions workflow. This is separate
from the native Rust x86_64 kernel track; see [usb-live32/README.md](usb-live32/README.md)
for the current target and limitations.

## Development tracks

- kolibrix-rust — native Rust kernel and system.
- kolibrix-hybrid — separate Lubuntu/Ubuntu-based experiment, retained for
  reference; it is not the base of CLI or Desktop.
- kolibrix-dev — original KolibriOS/FASM prototype.

## Lubuntu command-line reference

Only the command-line experience is used as a reference: familiar terminal
workflow, shell conventions and command names. KolibriX will implement native
commands and a native shell. It does not bundle the Lubuntu desktop, Ubuntu
root filesystem, APT/dpkg, systemd, Linux kernel, LXQt, Plank or Picom.

Linux executables cannot run directly on a native Rust kernel without Linux
system-call compatibility. Such compatibility is optional future work and is
not required by the CLI edition.

## Current Rust milestone

- A no_std x86_64 kernel using the Limine boot protocol.
- COM1 serial diagnostics and a Limine memory-map request.
- A higher-half kernel linker script.
- An allocation-free native shell command parser (kolibrix-shell-core).
- A separate `desktop` kernel feature backed by `kolibrix-desktop-core`, which draws a macOS-inspired native framebuffer shell with a top menu bar, traffic-light window controls, desktop shortcuts and a centered Dock.
- Limine autoboot is configured with a zero-second timeout, so the default entry starts without the previous three-second menu delay; quiet/terse boot settings reduce boot-screen noise.

The CLI kernel has an initial interactive serial console with help, clear,
echo, uname and version. It is a bring-up console, not yet a normal keyboard-
driven PC terminal. The Desktop boot entry requests a 1920×1080×32 framebuffer,
and the native Desktop renderer requires at least Full HD (1920×1080). A VM or
display that cannot provide this mode falls back instead of starting the
graphical shell. The desktop supports PS/2 mouse polling; click desktop icons,
Start, or pinned taskbar apps to launch programs, and click the red window
control to close an app. Keyboard input is currently used only to type inside
KX CLI. The Browser contains offline Home, About, Help and Network Status
pages; Ethernet/Wi-Fi drivers, TCP/IP, DNS, HTTP and HTTPS are not implemented,
so public websites cannot be opened yet. File Explorer opens virtual root
folders (BOOT, SYSTEM, APPS, USERS and TMP); folder navigation is available,
but real file access awaits VFS and storage drivers. KX CLI provides help,
echo, clear, ls, pwd, whoami, uname and version commands; ls currently reports
virtual folders only. VFS, storage drivers and the installer are not
implemented yet.

### VirtualBox test settings

- Create an x86_64 VM and attach the **KolibriX Desktop ISO**.
- Set RAM to at least 2 GB and video memory to 128 MB.
- In **Display**, try the **VBoxSVGA** graphics controller; 3D acceleration
  is not required for the current 2D framebuffer desktop.
- Keep the VM display scale at 100%. The Limine desktop boot entry requests
  1920×1080×32; the virtual graphics adapter must expose that mode.
- If the Full HD framebuffer is unavailable, the kernel prints a diagnostic
  and does not launch the graphical desktop. This is intentional rather than
  silently stretching a smaller framebuffer.

## Build locally

Install the nightly Rust toolchain with the rust-src component, then run:

```sh
cargo fmt --all -- --check
cargo test --target x86_64-unknown-linux-gnu --workspace --exclude kolibrix-kernel --all-targets
cargo build --release -p kolibrix-kernel
```

GitHub Actions builds the kernel and tests its boot path in QEMU. Check the
Actions run for actual results and artifacts; a successful compile alone is
not proof of a successful boot.

## Roadmap

1. Stable BIOS/UEFI boot and serial/framebuffer diagnostics.
2. Physical memory manager, interrupts and timer.
3. Keyboard, pointer and storage drivers.
4. Interactive keyboard-driven desktop, window manager and native terminal.
5. VFS, filesystem commands, scheduler and processes.
6. Storage stack and safe Desktop installer with disk selection and explicit confirmation.
7. Optional isolated MENUET01/KEX and Linux compatibility layers.

## Architecture

See docs/KOLIBRIX-NATIVE-ARCHITECTURE.md.

## Upstream and licensing

- KolibriOS inspiration: https://github.com/KolibriOS/kolibrios
- Limine boot protocol: https://github.com/limine-bootloader/limine
- Preserve upstream copyright notices and GPL-2.0 terms when modifying or
  redistributing KolibriOS-derived components.
