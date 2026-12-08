# KolibriX Native Architecture

## Product direction

KolibriX is a native, Rust-led x86_64 operating system. The Linux-based
kolibrix-hybrid experiment remains a separate legacy branch and is not the
base of Nano or Native Desktop.

## Lubuntu command-line scope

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
dependency of Nano.

## Editions and size budgets

| Edition | Image target | Scope |
|---|---:|---|
| KolibriX Nano | 100 MB | Kernel, boot files, native shell, essential drivers and utilities |
| KolibriX Desktop | 1 GB maximum | Nano plus native GUI, file manager, settings and a small app set |

These are engineering budgets, not claims about current build size. CI must
report the exact artifact size and fail if an edition exceeds its budget.
Optional development tools, including a full Rust toolchain, must be separate
downloads and must not be bundled into Nano by default.

## Native architecture

1. BIOS/UEFI boot through Limine.
2. Rust x86_64 kernel (no_std).
3. Physical memory manager, interrupts, timers and scheduler.
4. Native framebuffer, keyboard, pointer and storage drivers.
5. Virtual filesystem and a small native userspace ABI.
6. Native command interpreter and built-in commands.
7. Native graphical compositor/window manager for Desktop.
8. Optional Linux compatibility layer only after the native system is stable.

## Command-line milestones

- kolibrix-shell-core: allocation-free parser with quoted arguments.
- Kernel console: keyboard input, prompt, command history and serial fallback.
- Initial built-ins: help, clear, echo, pwd, ls, cd, mkdir, cat, uname and
  version.
- Filesystem-backed commands become functional only after the VFS exists.
- External executable launching comes after process isolation and executable
  loading exist.

The current parser crate does not execute commands or provide a filesystem.
Those features must not be described as implemented until their kernel
services and tests exist.

## Reliability rules

- Keep Nano independent of Linux, APT, desktop environments and network access.
- Do not add a package merely because it is convenient; document its size and
  runtime dependencies.
- Keep kernel and host-tool tests separate.
- Test each boot image in QEMU before publishing it.
- Check BIOS and UEFI independently; a running QEMU process alone is not proof
  that the kernel reached its success marker.
- Report artifact size, boot marker and test results from actual CI output.
- Never run automated installation or partitioning against the host machine.
