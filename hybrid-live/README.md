# KolibriX Hybrid Live ISO

This directory defines the Linux-based hybrid PC build of KolibriX. It is the usable desktop track while the separate Rust kernel is being developed.

## Desktop section

- LXQt desktop session, panel, application launcher and settings
- PCManFM-Qt file manager
- FeatherPad text editor and LXImage-Qt image viewer
- QPS process viewer and Pavucontrol audio settings
- Breeze and Papirus icon themes, Noto and Ubuntu fonts
- NetworkManager, removable-storage support and GVFS

## CLI section

- QTerminal with Bash, Zsh and Fish shells
- Nano, Vim-tiny, less, man-db and bash-completion
- Git, curl, wget, SSH client, rsync and common network diagnostics
- Python 3, Node.js/npm, Rust/Cargo, CMake and Ninja

The desktop and CLI are separate ways to work: graphical apps are launched from the LXQt menu, while terminal tools are used in QTerminal.

## GRUB and packages

The image includes GRUB BIOS/UEFI utilities and a KolibriX GRUB defaults file for systems where GRUB is installed. The current `iso-hybrid` live image still uses the bootloader selected by live-build for hybrid ISO media; the GRUB defaults are for the installed-system boot configuration, not a claim that the ISO boot menu has already been replaced.

Packages are listed in `config/package-lists/kolibrix.list.chroot` and installed into the live image during the workflow.

## Build and test

The GitHub Actions workflow builds the image on Ubuntu 24.04, checks that the ISO is present and below the 5 GiB project limit, and performs a QEMU BIOS boot smoke test.

1. Open the repository's **Actions** tab.
2. Select **KolibriX Hybrid ISO**.
3. Run the workflow on branch `kolibrix-rust` or `kolibrix-hybrid`.
4. Download the `KolibriX-Hybrid-test-amd64` artifact after a successful run.

The image is experimental. Test it in QEMU/VirtualBox before considering installation to a PC. No automatic disk installer is included, and the workflow does not partition or format a physical drive.
