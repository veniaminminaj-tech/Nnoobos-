# KolibriX Hybrid PC

KolibriX Hybrid is the PC-focused evolution of KolibriX. This branch keeps the existing `kolibrix-dev` work intact and develops the Linux-based PC edition separately.

## Direction

The PC edition uses a real Linux kernel and Ubuntu/Lubuntu userspace for hardware support and Linux application compatibility. The KolibriX desktop, branding, settings, and curated application experience sit on top.

The existing KolibriOS/FASM bootable prototype remains preserved in the parent branch. It is not treated as a Linux kernel and will not be modified into one.

## Planned components

- **Base system:** Ubuntu/Lubuntu packages and Linux kernel.
- **Boot:** GRUB 2, with a future optional KolibriOS legacy entry where technically compatible.
- **Desktop:** KolibriX shell and desktop components.
- **Terminal:** real Bash and standard Linux command-line tools.
- **Packages:** APT for system packages.
- **Rust:** rustc, Cargo, rustfmt, and Clippy from a supported Rust toolchain source.
- **Installer:** reproducible live/install image, added after the desktop foundation is testable.

## Development principles

1. Keep all PC hybrid work on this branch.
2. Do not overwrite or delete the existing KolibriOS/FASM prototype.
3. Prefer reproducible scripts and pinned build inputs.
4. Test boot images in QEMU before describing them as bootable.
5. Never run destructive disk-install commands automatically. Installation must require an explicit user choice.

## Current status

This is the architecture and project scaffold. It is **not yet a bootable ISO**. The next milestone is a reproducible Lubuntu-based root filesystem and QEMU boot test, followed by Rust tooling and the KolibriX desktop shell.

## Build host

The first build scripts will target Ubuntu/Lubuntu on x86_64. A Windows host can build through WSL2 or a Linux virtual machine, but image testing should use QEMU.
