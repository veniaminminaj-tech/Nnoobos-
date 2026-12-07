# KolibriX

KolibriX is a Rust-led operating-system rewrite inspired by KolibriOS. The goal is a compact native desktop with a hybrid compatibility path for legacy MENUET01/KEX applications.

## Development tracks

- `kolibrix-rust` — Rust kernel rewrite.
- `kolibrix-hybrid` — separate Linux-based live ISO experiment.
- `kolibrix-dev` — original KolibriOS/FASM prototype.

## Current Rust milestone

- A `no_std` x86_64 kernel using the Limine boot protocol.
- COM1 serial diagnostics and a Limine memory-map request.
- A basic 32-bit RGB framebuffer boot splash.
- A linker script for the high-half x86_64 kernel.
- A hybrid BIOS/UEFI ISO build and QEMU boot smoke test in GitHub Actions.
- Architecture-independent kernel primitives and a bounds-checked MENUET01 header parser.
- `kx-tool inspect-kex <file.KEX>` for inspecting legacy executable headers.

The KEX parser inspects metadata only; it does not execute legacy binaries. Compatibility execution will be implemented only after process isolation and syscall translation exist.

## Build locally

Install the nightly Rust toolchain with the `rust-src` component, then run:

```sh
cargo fmt --all -- --check
cargo test --target x86_64-unknown-linux-gnu --workspace --exclude kolibrix-kernel --all-targets
cargo build --release -p kolibrix-kernel
```

GitHub Actions assembles a bootable ISO, tests it in QEMU, and uploads the ISO and kernel ELF as workflow artifacts. Check the Actions run for the artifact after the QEMU smoke test passes.

## Roadmap

1. Bootable x86_64 kernel and serial/framebuffer output.
2. Physical memory manager and interrupt handling.
3. Keyboard, mouse, storage, and timer drivers.
4. Scheduler, processes, system calls, and VFS.
5. Native KolibriOS-inspired desktop and shell.
6. Isolated MENUET01/KEX compatibility runtime.
7. More complete BIOS/UEFI support and release images.

## Upstream and licensing

- KolibriOS inspiration: https://github.com/KolibriOS/kolibrios
- Limine boot protocol: https://github.com/limine-bootloader/limine
- Preserve upstream copyright notices and GPL-2.0 terms when modifying or redistributing KolibriOS-derived components.
