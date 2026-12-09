# KolibriX visual assets

Copied from [veniaminminaj-tech/kollibrix-assets](https://github.com/veniaminminaj-tech/kollibrix-assets).

## Included files

- `wallpapers/kolibrix-aurora.jpg` — Aurora night-sky desktop wallpaper.
- `icons/terminal.jpg` — terminal app icon.
- `icons/browser.jpg` — browser app icon.
- `icons/file-manager.jpg` — file manager app icon.
- `cursors/petal-aurora-cursor-set.zip` — original Petal Aurora cursor pack.
- `themes/kolibrix-aurora.toml` — theme manifest with repository-relative asset paths.

## Runtime status

The files are now versioned with the native KolibriX source. The current no_std
framebuffer renderer still draws its wallpaper and app symbols with primitives;
it does not yet decode JPEG files or load Windows cursor-pack formats. The next
visual-runtime step is a small native image decoder and a KolibriX cursor format
or converter, then wiring these resources into the desktop renderer. This
manifest deliberately does not claim those runtime loaders are already done.
