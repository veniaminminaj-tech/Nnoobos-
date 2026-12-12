# KolibriX

KolibriX is an independent, native operating system project inspired by KolibriOS.
It is **not a Linux distribution**: the target system uses its own Rust kernel,
native drivers, storage stack, desktop, terminal and application runtime.

## Editions and architecture

- **KolibriX CLI (Nano)** — planned portable USB edition.
- **KolibriX Desktop** — native graphical edition with a dedicated installer.
- **Native kernel** — currently boots as an x86_64 `no_std` Rust kernel through
  Limine. A separate i686/32-bit x86 port is an engineering target, not yet a
  completed or boot-tested build.

These are development targets, not claims that every planned feature is ready.
The native kernel, desktop, drivers and storage are developed in this repository.
No Debian/Ubuntu root filesystem or Linux kernel is used as the base.

## USB boot and persistence

The goal is a native BIOS/USB boot path with persistent user data. The current
native kernel does not yet contain a complete USB mass-storage driver, disk
partition parser, filesystem, or encrypted persistence implementation. Those
must be built and tested as native KolibriX components before an encrypted
persistent USB image can be called ready. No disk is formatted or changed by
the current prototype.

## Current Rust milestone

- A `no_std` x86_64 kernel using the Limine boot protocol.
- COM1 serial diagnostics and a Limine memory-map request.
- A higher-half kernel linker script.
- An allocation-free native shell command parser (`kolibrix-shell-core`).
- A separate `desktop` kernel feature backed by
  `kolibrix-desktop-core`, drawing a macOS-inspired framebuffer shell.
- PS/2 mouse polling and clickable desktop controls.
- Offline Browser pages and virtual File Explorer folders; real networking
  and persistent file access are not implemented yet.
- Native visual resources are stored in `assets/`; see
  [assets/README.md](assets/README.md) for current runtime limitations.

The CLI console currently supports help, clear, echo, uname and version over
serial. The desktop renderer currently draws its wallpaper and icons with
framebuffer primitives; JPEG wallpaper/icon decoding and native cursor loading
are not wired into the renderer yet.

## Download and boot the combined ISO

GitHub Actions publishes one **kolibrix-combined-iso** artifact containing:
- `kolibrix.iso` — a hybrid legacy-BIOS + UEFI image with both editions.
- `SHA256SUMS` — checksum for download verification.
- `KOLIBRIX-ISO-README.txt` — boot notes and current limitations.

To download it, open the latest successful **KolibriX Rust kernel** workflow
on the `kolibrix-rust` branch, then download the `kolibrix-combined-iso`
artifact from the run's Artifacts section.

The Limine boot menu offers **KolibriX Desktop** and **KolibriX CLI**.

## VirtualBox test settings

- Create an x86_64 VM and attach `kolibrix.iso` from the combined artifact.
- Set RAM to at least 2 GB and video memory to 128 MB.
- Try the **VBoxSVGA** graphics controller; 3D acceleration is not required.
- The current desktop boot entry requests 1920×1080×32. A lower-resolution
  responsive renderer is still needed for older hardware.
- The ISO is an experimental development build; it is not an installer and
  does not currently provide real USB storage, networking, or persistent files.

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

1. Complete the native 32-bit x86/i686 boot path and QEMU smoke test.
2. Physical memory manager, interrupts and timer for the selected target.
3. Keyboard, pointer and USB/storage drivers.
4. Native image decoding, cursor support and interactive desktop input.
5. VFS, filesystem commands, scheduler and processes.
6. Native encrypted persistence with explicit passphrase handling.
7. Safe Desktop installer with disk selection and explicit confirmation.
8. Optional isolated MENUET01/KEX compatibility layer.

## Architecture

See `docs/KOLIBRIX-NATIVE-ARCHITECTURE.md`.

## Upstream and licensing

- KolibriOS inspiration: https://github.com/KolibriOS/kolibrios
- Limine boot protocol: https://github.com/limine-bootloader/limine
- Preserve upstream copyright notices and GPL-2.0 terms when modifying or
  redistributing KolibriOS-derived components.
