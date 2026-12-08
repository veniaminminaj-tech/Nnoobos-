# KolibriX Native Architecture

## Product direction

KolibriX is a native, Rust-led x86_64 operating system. The Linux-based
kolibrix-hybrid experiment remains a separate legacy branch and is not the
base of either native edition.

## Editions and installation model

| Edition | Delivery | Installation requirement | Image target |
|---|---|---|---:|
| KolibriX CLI (Nano) | Live bootable USB/ISO | No installation to the PC's internal drive | 100 MB |
| KolibriX Desktop | Dedicated installer ISO | Installed to a selected SSD/HDD | 1 GB maximum |

The CLI edition is portable: boot it from USB or other bootable media and
start the command-line environment without installing it to the computer.
The Desktop edition is a separate graphical product and is installed onto
internal storage through its installer. These are separate deliverables,
not two modes that silently install themselves.

The size figures are engineering budgets, not claims about current build
sizes. CI must measure each published artifact and fail if it exceeds its
edition's budget.

### Desktop installer safety requirements

- Show available disks and their sizes/models; require the user to select a
  target disk.
- Clearly explain which partitions and data will be affected before writing.
- Never format, repartition, or overwrite storage without an explicit final
  confirmation of the selected operation.
- Do not silently remove Windows or existing user data. A future dual-boot
  option must be explicit and tested.
- Support and test UEFI and legacy BIOS boot paths independently.
- Provide a recovery/abort path before destructive disk operations begin.
- Never run automated installation or partitioning against the developer's
  host machine in CI.

## Lubuntu command-line reference

Lubuntu is used only as a command-line usability reference:
- familiar terminal workflow and shell conventions;
- familiar command names and argument patterns where practical;
- a Linux-like command-line experience.

KolibriX does not copy the LXQt desktop, Ubuntu root filesystem, APT/dpkg,
systemd, Linux kernel, Plank, Picom, or Lubuntu package set into native images.

A familiar command name does not mean the Linux executable itself can run on
the native kernel. Linux ELF programs require Linux system calls and runtime
conventions. Native commands will be implemented as small built-ins or native
programs. Linux compatibility is optional future work and must not be a
dependency of the CLI edition.

## Current Desktop milestone

The workspace includes `kolibrix-desktop-core`, a no_std, allocation-free
framebuffer renderer. The current shell uses a macOS-inspired visual language:
layered blue wallpaper, light top menu bar, traffic-light window controls,
desktop shortcuts, a centered Dock, a welcome panel and launcher overlays. The
layout has a compact mode for smaller framebuffers. This is an original
KolibriX design, not a copy of macOS assets or branding. The Limine config now
uses `timeout: 0` so the default entry boots immediately instead of waiting
three seconds at the boot menu; quiet/terse settings suppress bootloader noise.
This removes the menu delay but does not yet establish a measured full-system
boot-time improvement.

The CI workflow builds a separate Desktop kernel and ISO, boots it in QEMU,
and requires both `KOLIBRIX_DESKTOP_READY` and `KOLIBRIX_BOOT_OK` markers.
This is a graphical bring-up image, not yet a complete installable operating
system. Initial PS/2 keyboard polling supports Space/Enter to toggle the
launcher, F/T/S to show Files/Terminal/Settings placeholder windows, and Esc
to close. Mouse input, movable/resizable windows, real applications,
storage/VFS, persistent settings and the disk installer remain unimplemented.
The Desktop ISO is a bootable development preview, not yet an installer.

## Native architecture

1. BIOS/UEFI boot through Limine.
2. Rust x86_64 kernel (no_std).
3. Physical memory manager, interrupts, timers and scheduler.
4. Native framebuffer, keyboard, pointer and storage drivers.
5. Virtual filesystem and a small native userspace ABI.
6. Native command interpreter and built-in commands.
7. Native framebuffer desktop renderer (first static shell now implemented).
8. Mouse input, movable/resizable windows, compositor and native applications.
9. Desktop installer and disk/partition management, added only after stable
   storage drivers and filesystem support.
9. Optional Linux compatibility layer only after the native system is stable.

## Command-line milestones

- kolibrix-shell-core: allocation-free parser with quoted arguments.
- First kernel shell milestone: interactive UART/COM1 prompt using the parser.
- Current serial built-ins: help, clear, echo, uname and version.
- Next console milestone: keyboard input and framebuffer text rendering so a
  normal PC can use the live CLI without a serial terminal.
- VFS-backed commands (pwd, ls, cd, mkdir, cat) become functional only after
  the VFS exists.
- External executable launching comes after process isolation and executable
  loading exist.

The parser crate itself does not execute commands or provide a filesystem.
The kernel currently dispatches only the small built-in command set listed
above through its serial console. Do not describe VFS, external programs or a
keyboard-driven graphical console as implemented until their services and
tests exist.

## Reliability rules

- Keep the CLI edition independent of Linux, APT, desktop environments and
  network access.
- Do not add a package merely because it is convenient; document its size and
  runtime dependencies.
- Keep kernel and host-tool tests separate.
- Test each boot image in QEMU before publishing it.
- Check BIOS and UEFI independently; a running QEMU process alone is not proof
  that the kernel reached its success marker.
- Report artifact size, boot marker and test results from actual CI output.
- Installer testing must use disposable virtual disks in QEMU, never the
  developer's real system disk.
