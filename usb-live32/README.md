# KolibriX USB (32-bit x86)

KolibriX USB is the portable live edition for legacy 32-bit x86 PCs. It boots
from removable media and runs without installing to the computer's internal
disk. The live root filesystem is read-only; a separate LUKS-encrypted
persistence partition stores user files and supported system changes across
reboots.

## Current target

- Debian 12 (Bookworm) i386 userspace and the 686-PAE Linux kernel.
- GRUB2 hybrid ISO, BIOS boot first; IA32 UEFI support is experimental.
- Lightweight LXQt desktop, PCManFM-Qt and QTerminal.
- NetworkManager and common wired/wireless firmware packages.
- LUKS encrypted persistence, unlocked by a passphrase during boot.
- No automatic installation to an internal disk.

This is a 32-bit x86 target, not an x86_64 image. A CPU must support the
Pentium Pro/i686 instruction set and PAE. Very old 80386/80486/Pentium-class
machines are not in the initial support target. A 32-bit OS also cannot use
all RAM above the 4 GiB address space without additional PAE-aware support.

## Build

The GitHub Actions workflow **KolibriX USB 32-bit** builds and smoke-tests the
BIOS ISO. It uses Debian live-build and publishes
`KolibriX-USB-i386.iso` as an Actions artifact.

## USB layout and persistence

1. Write the ISO to the USB drive using a trusted image-writing utility.
2. On the remaining unallocated space, create a separate Linux partition.
   Do not resize or format the ISO partition.
3. On a Linux computer, run
   `sudo bash ./tools/create-encrypted-persistence.sh /dev/DEVICE_PARTITION`
   from this directory, replacing the argument with the exact new partition
   (for example, a partition path, not the whole USB disk).
4. The helper asks for an explicit erase confirmation, creates a LUKS2
   container, formats its inner filesystem as ext4, and writes
   `persistence.conf`. Choose a strong passphrase and keep it safe.
5. Boot KolibriX USB and enter the LUKS passphrase when requested.

**Warning:** preparing persistence erases the selected partition completely.
The helper refuses the whole-disk device and requires the exact
`ERASE /dev/...` confirmation. Double-check the device name with `lsblk`.
Never select your computer's system disk or a partition containing files you
need. Losing the passphrase means the encrypted data cannot be recovered.

The live system is configured with `persistence` and
`persistence-encryption=luks`; live-boot asks for the passphrase and mounts
the encrypted volume. The persistent volume stores the live overlay (the
whole live filesystem changes) using `/ union`.

## Important limitations

- This first milestone is a Debian-based live system, not the native Rust
  kernel edition.
- BIOS boot on i686/PAE-compatible hardware is the initial test target.
- Hardware support depends on Linux kernel drivers and available firmware.
- Persistence has not yet been validated on physical USB hardware; CI checks
  ISO construction and QEMU boot, not every USB controller or LUKS device.
- "Runs on any computer" is not guaranteed: 32-bit CPU, RAM, graphics,
  firmware and device compatibility still matter.
