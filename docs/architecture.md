# KolibriX Rust architecture

## Direction

KolibriX is a Rust-led rewrite inspired by KolibriOS. The goal is to preserve its compact, direct desktop experience and useful native application ecosystem while replacing core system components incrementally.

The existing `kolibrix-hybrid` branch remains the Linux-based live-environment experiment. This branch, `kolibrix-rust`, is the Rust rewrite track; it does not delete or silently replace the existing branch.

## Planned layers

1. **Boot protocol** — x86_64 UEFI and BIOS boot path, selected and documented before kernel entry code is added.
2. **Kernel** — `no_std` Rust core, physical memory management, interrupts, scheduler, and system calls.
3. **Hardware** — staged x86_64 drivers, beginning with serial output, framebuffer, keyboard, and storage.
4. **System services** — VFS, process model, executable loader, and IPC.
5. **Desktop** — native window manager and compact desktop inspired by KolibriOS.
6. **Compatibility** — separate MENUET01/KEX compatibility layer. Legacy files must be validated before any loader is implemented.

## Compatibility boundary

This milestone only parses and validates the MENUET01 header. It deliberately does not map or execute legacy code. A later runtime must define address-space isolation, syscall translation, memory limits, and failure handling before execution is enabled.

Windows PE compatibility is separate and is not implied by KEX support.

## Workspace

- `crates/kernel-core`: `no_std` primitives and KEX header validation.
- `crates/kx-tool`: host-side KEX inspection utility.
- `.github/workflows/kolibrix-rust.yml`: formatting, tests, and lint checks.

## Build locally

Install stable Rust, then run:

```sh
cargo fmt --all -- --check
cargo test --workspace --all-targets
cargo clippy --workspace --all-targets -- -D warnings
cargo run -p kx-tool
```

This milestone is a tested Rust foundation, not yet a bootable standalone kernel or ISO.
