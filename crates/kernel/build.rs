use std::{collections::BTreeMap, env, fs, path::PathBuf};

fn main() {
    println!("cargo:rerun-if-changed=default-theme.toml");
    let mut values = BTreeMap::<String, String>::new();
    if let Ok(source) = fs::read_to_string("default-theme.toml") {
        let mut section = String::new();
        for raw in source.lines() {
            let line = raw.split('#').next().unwrap_or("").trim();
            if line.is_empty() { continue; }
            if line.starts_with('[') && line.ends_with(']') {
                section = line[1..line.len()-1].to_owned();
            } else if let Some((key, value)) = line.split_once('=') {
                values.insert(format!("{}.{}", section, key.trim()), value.trim().to_owned());
            }
        }
    }
    let fields = [
        ("wallpaper.top", "wallpaper_top", "0x000B1428"),
        ("wallpaper.upper", "wallpaper_upper", "0x00101D37"),
        ("wallpaper.middle", "wallpaper_middle", "0x00152A4A"),
        ("wallpaper.lower", "wallpaper_lower", "0x000B1428"),
        ("wallpaper.glow", "wallpaper_glow", "0x001B4160"),
        ("wallpaper.glow_secondary", "wallpaper_glow_secondary", "0x001D5361"),
        ("desktop.system_bar", "system_bar", "0x0010192B"),
        ("desktop.system_bar_border", "system_bar_border", "0x00344A67"),
        ("desktop.taskbar", "taskbar", "0x0010192B"),
        ("desktop.taskbar_border", "taskbar_border", "0x004A617E"),
        ("desktop.accent", "accent", "0x003B82D6"),
        ("desktop.accent_secondary", "accent_secondary", "0x008FD5FF"),
        ("desktop.text", "text", "0x00F1F5FB"),
        ("desktop.muted_text", "muted_text", "0x00B9C8DA"),
        ("desktop.panel", "panel", "0x00F4F6FA"),
        ("desktop.panel_header", "panel_header", "0x00E4E9F0"),
        ("desktop.panel_sidebar", "panel_sidebar", "0x00E9EDF3"),
        ("desktop.selection", "selection", "0x00D6E5F8"),
        ("desktop.success", "success", "0x0045B98B"),
        ("desktop.warning", "warning", "0x00E7A64B"),
    ];
    let mut output = String::from("pub const ASSET_THEME: kolibrix_desktop_core::Theme = kolibrix_desktop_core::Theme {\n");
    for (key, field, fallback) in fields {
        let value = values.get(key).map(String::as_str).unwrap_or(fallback);
        let value = value.trim_matches('"');
        output.push_str(&format!("    {}: {},\n", field, value));
    }
    output.push_str("};\n");
    let path = PathBuf::from(env::var_os("OUT_DIR").expect("OUT_DIR")).join("default_theme.rs");
    fs::write(path, output).expect("write generated asset theme");

    // CI converts the source JPEG to compact RGB565 before the desktop build.
    let wallpaper_source = PathBuf::from("wallpaper.rgb565");
    println!("cargo:rerun-if-changed={}", wallpaper_source.display());
    let wallpaper_output = PathBuf::from(env::var_os("OUT_DIR").expect("OUT_DIR")).join("wallpaper.rgb565");
    if wallpaper_source.exists() {
        fs::copy(&wallpaper_source, &wallpaper_output).expect("copy KolibriX wallpaper");
        println!("cargo:rustc-env=KOLIBRIX_WALLPAPER_WIDTH=1920");
        println!("cargo:rustc-env=KOLIBRIX_WALLPAPER_HEIGHT=1080");
    } else if env::var_os("CARGO_FEATURE_DESKTOP").is_some() {
        panic!("Desktop build requires the supplied images.jpg wallpaper; generated fallbacks are disabled");
    } else {
        fs::write(&wallpaper_output, []).expect("write empty CLI wallpaper placeholder");
        println!("cargo:rustc-env=KOLIBRIX_WALLPAPER_WIDTH=0");
        println!("cargo:rustc-env=KOLIBRIX_WALLPAPER_HEIGHT=0");
    }

    // App icons are converted by CI from the three supplied JPEGs into 32x32 RGBA.
    for name in ["icon-file-manager.rgba", "icon-terminal.rgba", "icon-browser.rgba"] {
        let source = PathBuf::from(name);
        println!("cargo:rerun-if-changed={}", source.display());
        let output = PathBuf::from(env::var_os("OUT_DIR").expect("OUT_DIR")).join(name);
        if source.exists() {
            fs::copy(&source, &output).expect("copy supplied app icon");
        } else if env::var_os("CARGO_FEATURE_DESKTOP").is_some() {
            panic!("Desktop build requires supplied app icon: {}", name);
        } else {
            fs::write(&output, []).expect("write empty CLI icon placeholder");
        }
    }

    let cursor_source = PathBuf::from("cursor.rgba");
    println!("cargo:rerun-if-changed={}", cursor_source.display());
    let cursor_output = PathBuf::from(env::var_os("OUT_DIR").expect("OUT_DIR")).join("cursor.rgba");
    if cursor_source.exists() {
        fs::copy(&cursor_source, &cursor_output).expect("copy supplied cursor bitmap");
    } else if env::var_os("CARGO_FEATURE_DESKTOP").is_some() {
        panic!("Desktop build requires cursor.rgba extracted from the supplied cursor pack");
    } else {
        fs::write(&cursor_output, []).expect("write empty CLI cursor placeholder");
    }

    // Optional KXAN animation pack. An absent/invalid pack safely falls back
    // to the supplied static RGBA cursor at runtime.
    let animation_source = PathBuf::from("cursor.kxan");
    println!("cargo:rerun-if-changed={}", animation_source.display());
    let animation_output = PathBuf::from(env::var_os("OUT_DIR").expect("OUT_DIR")).join("cursor.kxan");
    if animation_source.exists() {
        fs::copy(&animation_source, &animation_output).expect("copy animated cursor frame pack");
    } else {
        fs::write(&animation_output, b"KXAN\0\0").expect("write empty cursor animation placeholder");
    }
}
