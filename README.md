# KolibriX

KolibriX is a Rust-led operating-system rewrite inspired by KolibriOS. The project aims to retain the compact desktop experience and develop a hybrid compatibility path for legacy MENUET01/KEX applications.

## Development tracks

- `kolibrix-rust` — active Rust rewrite foundation.
- `kolibrix-hybrid` — earlier Linux-based live ISO experiment.
- `kolibrix-dev` — original KolibriOS/FASM bootable prototype.

The tracks are kept separate while the Rust architecture is developed and tested.

## Rust foundation status

The `kolibrix-rust` branch currently includes:

- A Cargo workspace with a `no_std` kernel-core crate.
- Shared memory-region primitives for future bootloader and memory-manager integration.
- A bounds-checked parser for the fixed MENUET01 executable header.
- The `kx-tool inspect-kex <file.KEX>` command for inspecting legacy executable headers.
- GitHub Actions checks for formatting, unit tests, and Clippy.

The KEX parser validates metadata only. It does not load or execute legacy binaries. A safe compatibility runtime requires a defined process/address-space model and syscall translation before execution is implemented.

## Build and test

Install stable Rust, then run:

```sh
cargo fmt --all -- --check
cargo test --workspace --all-targets
cargo clippy --workspace --all-targets -- -D warnings
cargo run -p kx-tool
```

GitHub Actions runs the same checks on pushes to `kolibrix-rust` and pull requests.

## Roadmap

1. Establish and test the Rust workspace and legacy KEX metadata parser.
2. Select a boot protocol and produce a minimal x86_64 Rust kernel image.
3. Add serial output, framebuffer, keyboard, and storage drivers.
4. Implement memory management, scheduling, system calls, and a VFS.
5. Build a native KolibriOS-inspired desktop and application launcher.
6. Implement an isolated MENUET01 compatibility runtime with syscall translation.
7. Produce BIOS/UEFI bootable ISO images and test them in QEMU.

The current Rust foundation is not yet a bootable standalone OS or ISO.

## Upstream and licensing

- Upstream inspiration: [KolibriOS/kolibrios](https://github.com/KolibriOS/kolibrios)
- Preserve upstream copyright notices and GPL-2.0 license terms when redistributing or modifying upstream components.
