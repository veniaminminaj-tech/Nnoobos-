# KolibriX Hybrid Live ISO

This directory contains the first experimental Ubuntu-based live image definition.

## Included in the image

- Ubuntu 24.04 LTS (Noble) package repositories and userspace
- Linux kernel and live-boot environment
- LXQt desktop, PCManFM-Qt and QTerminal
- Bash and APT
- Rust compiler, Cargo, rustfmt and Clippy
- Basic development and diagnostic tools

## Build

The GitHub Actions workflow `.github/workflows/kolibrix-hybrid-iso.yml` builds the ISO on an Ubuntu 24.04 runner.

1. Open the repository's **Actions** tab.
2. Select **KolibriX Hybrid ISO**.
3. Choose **Run workflow** on branch `kolibrix-hybrid`.
4. Wait for the build and QEMU boot smoke test.
5. Download the `KolibriX-Hybrid-test-amd64` artifact from the completed run.

The workflow is experimental. The ISO is not considered bootable until the QEMU check succeeds.

## Safety

- The workflow only creates a live ISO artifact.
- It does not partition, format, or write to a physical disk.
- Test the ISO in QEMU before considering installation to a PC.
- No automatic disk installer is included in this milestone.
