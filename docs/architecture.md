# KolibriX Rust architecture

## Direction

KolibriX is a Rust-led rewrite inspired by KolibriOS. The compact desktop direction and the legacy application ecosystem are retained as design goals, while core components are replaced incrementally.

The existing `kolibrix-hybrid` branch remains a separate Linux-based live-environment experiment. This branch, `kolibrix-rust`, is the independent Rust rewrite track.

## Current boot milestone

The first x86_64 kernel uses the Limine boot protocol and targets `x86_64-unknown-none`.

- `crates/kernel`: `no_std` kernel entry, COM1 serial diagnostics, Limine base-revision check, memory-map request, and a basic 32-bit RGB framebuffer splash.
- `crates/kernel/linker.ld`: high-half kernel ELF layout and retained Limine request sections.
- `crates/kernel/limine.conf`: boot menu entry.
- `.cargo/config.toml`: bare-metal target, kernel code model, linker script, and `core` build-std configuration.
- `.github/workflows/kolibrix-rust.yml`: host tests, kernel build, hybrid BIOS/UEFI ISO assembly, and QEMU serial boot smoke test.

A successful QEMU boot prints `KOLIBRIX_BOOT_OK` to the serial console. The initial framebuffer screen is only a boot splash, not yet the interactive desktop.

## Workspace

- `crates/kernel-core`: architecture-independent `no_std` primitives and safe MENUET01 header validation.
- `crates/kx-tool`: host-side KEX inspection utility.
- `crates/kernel`: first bootable x86_64 kernel.

## Compatibility boundary

The MENUET01 parser validates the legacy header only. It does not map or execute old binaries. A later compatibility runtime must provide isolated address spaces, memory limits, syscall translation, and safe failure handling. Windows PE compatibility is a separate project.

## Build

The repository toolchain is nightly Rust with `rust-src`. On a host with Rust installed:

```sh
cargo fmt --all -- --check
cargo test --target x86_64-unknown-linux-gnu --workspace --exclude kolibrix-kernel --all-targets
cargo build --release -p kolibrix-kernel
```

The CI workflow builds a BIOS/UEFI ISO, runs a QEMU boot smoke test, and publishes the ISO and ELF as workflow artifacts. The ISO is not published as a release until the QEMU check passes.
