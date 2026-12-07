# KolibriX Hybrid PC — Architecture

## Product definition

KolibriX Hybrid PC is a Linux distribution with a KolibriX identity and desktop experience. It is not a direct merger of the KolibriOS kernel with the Linux kernel: those are separate operating-system kernels with different executable and driver models.

## Layer model

| Layer | Initial implementation | Purpose |
|---|---|---|
| Firmware boot | BIOS/UEFI via GRUB 2 | Start the PC system |
| Kernel | Ubuntu-supported Linux kernel | Drivers, processes, memory, networking |
| Base userspace | Lubuntu/Ubuntu packages | GNU/Linux tools and libraries |
| Terminal | Bash | Real Linux commands and shell scripts |
| Package management | APT/dpkg | Install and update system packages |
| Rust development | rustc + Cargo + rustfmt + Clippy | Native Rust development |
| Desktop | KolibriX shell, panels, launcher, settings | Product identity and user experience |
| Legacy compatibility | Existing KolibriOS image/source, separately booted | Preserve earlier KolibriX work where feasible |

## Why this design

KolibriOS cannot load the Linux kernel or run Linux binaries natively. A genuine Bash/APT environment requires Linux kernel services and a compatible userspace. Therefore the practical hybrid design is a Linux PC distribution with KolibriX desktop software, while preserving the existing KolibriOS project as a separate legacy environment.

A later release may offer a GRUB menu entry for a KolibriOS image, provided its licensing, image format, and boot requirements are respected. This is a separate boot choice, not simultaneous execution of both kernels.

## Milestones

### H0 — Repository foundation
- Separate branch from `kolibrix-dev`.
- Architecture and safety rules documented.
- No changes to the existing KolibriOS prototype.

### H1 — Linux build foundation
- Build a minimal Ubuntu/Lubuntu-based x86_64 root filesystem.
- Include GRUB configuration for BIOS and UEFI.
- Produce a test image and boot it in QEMU.
- Verify Bash, networking tools, and APT.

### H2 — Rust development environment
- Install a supported stable Rust toolchain.
- Verify `rustc --version`, `cargo --version`, formatting, and linting.
- Add a small hello-world build test.

### H3 — KolibriX desktop
- Desktop shell and panel.
- Application launcher and settings.
- File manager and terminal integration.
- Consistent KolibriX visual identity.

### H4 — Installer and release
- Live environment and installer.
- Explicit target-disk confirmation.
- Checksums and release notes.
- QEMU testing before publishing.

## Safety and reliability

- Build/test scripts must not format, partition, or overwrite host disks.
- Destructive installation is out of scope for automated CI.
- Pin or record base image and package versions for reproducibility.
- Preserve upstream copyright and license notices.
- A successful package build is not proof of a successful boot; QEMU boot tests are required.
