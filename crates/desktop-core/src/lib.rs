#![no_std]

//! Small allocation-free framebuffer renderer for the first KolibriX Desktop.
//! It draws a responsive desktop shell; input and window management are added
//! by later kernel milestones.

const BLUE: u32 = 0x003C86D6;
const BLUE_DARK: u32 = 0x002B65AA;
const TEXT: u32 = 0x001D2A3A;
const MUTED: u32 = 0x006B7B8F;
const WHITE: u32 = 0x00FFFFFF;
const GREEN: u32 = 0x0045B98B;
const ORANGE: u32 = 0x00E7A64B;

/// Theme colors are loaded from the KolibriX asset manifest.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Theme {
    pub wallpaper_top: u32, pub wallpaper_upper: u32, pub wallpaper_middle: u32,
    pub wallpaper_lower: u32, pub wallpaper_glow: u32, pub wallpaper_glow_secondary: u32,
    pub system_bar: u32, pub system_bar_border: u32, pub taskbar: u32, pub taskbar_border: u32,
    pub accent: u32, pub accent_secondary: u32, pub text: u32, pub muted_text: u32,
    pub panel: u32, pub panel_header: u32, pub panel_sidebar: u32, pub selection: u32,
    pub success: u32, pub warning: u32,
}

pub const BUILTIN_THEME: Theme = Theme {
    wallpaper_top: 0x000B1428, wallpaper_upper: 0x00101D37, wallpaper_middle: 0x00152A4A,
    wallpaper_lower: 0x000B1428, wallpaper_glow: 0x001B4160, wallpaper_glow_secondary: 0x001D5361,
    system_bar: 0x0010192B, system_bar_border: 0x00344A67, taskbar: 0x0010192B,
    taskbar_border: 0x004A617E, accent: 0x003B82D6, accent_secondary: 0x008FD5FF,
    text: 0x00F1F5FB, muted_text: 0x00B9C8DA, panel: 0x00F4F6FA, panel_header: 0x00E4E9F0,
    panel_sidebar: 0x00E9EDF3, selection: 0x00D6E5F8, success: 0x0045B98B, warning: 0x00E7A64B,
};

struct Canvas<'a> {
    pixels: &'a mut [u32],
    width: usize,
    height: usize,
    stride: usize,
}

impl Canvas<'_> {
    fn rect(&mut self, x: usize, y: usize, width: usize, height: usize, color: u32) {
        let x_end = x.saturating_add(width).min(self.width);
        let y_end = y.saturating_add(height).min(self.height);
        if x >= x_end || y >= y_end {
            return;
        }
        for row in y..y_end {
            let start = row * self.stride + x;
            let end = row * self.stride + x_end;
            self.pixels[start..end].fill(color);
        }
    }

    fn text(&mut self, x: usize, y: usize, value: &str, scale: usize, color: u32) {
        let mut cursor = x;
        for character in value.bytes() {
            if character == b' ' {
                cursor = cursor.saturating_add(4 * scale);
                continue;
            }
            let rows = glyph(character.to_ascii_uppercase());
            for (row, bits) in rows.iter().enumerate() {
                for column in 0..5 {
                    if bits & (1 << (4 - column)) != 0 {
                        self.rect(
                            cursor + column * scale,
                            y + row * scale,
                            scale,
                            scale,
                            color,
                        );
                    }
                }
            }
            cursor = cursor.saturating_add(6 * scale);
            if cursor >= self.width {
                break;
            }
        }
    }


    fn circle(&mut self, center_x: usize, center_y: usize, radius: usize, color: u32) {
        // Scanline spans avoid a per-pixel circle test and reduce boot-time drawing work.
        let r = radius as isize;
        let cx = center_x as isize;
        let cy = center_y as isize;
        for oy in -r..=r {
            let remaining = r * r - oy * oy;
            let mut half_width = 0_isize;
            while (half_width + 1) * (half_width + 1) <= remaining {
                half_width += 1;
            }
            let y = cy + oy;
            let left = cx - half_width;
            if y >= 0 && left >= 0 {
                self.rect(left as usize, y as usize, (half_width * 2 + 1) as usize, 1, color);
            } else if y >= 0 {
                let right = cx + half_width;
                if right >= 0 {
                    self.rect(0, y as usize, (right + 1) as usize, 1, color);
                }
            }
        }
    }

    fn round_rect(&mut self, x: usize, y: usize, width: usize, height: usize, radius: usize, color: u32) {
        if width == 0 || height == 0 {
            return;
        }
        let r = radius.min(width / 2).min(height / 2);
        self.rect(x + r, y, width.saturating_sub(r * 2), height, color);
        self.rect(x, y + r, width, height.saturating_sub(r * 2), color);
        self.circle(x + r, y + r, r, color);
        self.circle(x + width - r - 1, y + r, r, color);
        self.circle(x + r, y + height - r - 1, r, color);
        self.circle(x + width - r - 1, y + height - r - 1, r, color);
    }

    fn glass_rect(&mut self, x: usize, y: usize, width: usize, height: usize, tint: u32, alpha: u32) {
        let x_end = x.saturating_add(width).min(self.width);
        let y_end = y.saturating_add(height).min(self.height);
        if x >= x_end || y >= y_end { return; }
        for row in y..y_end {
            for col in x..x_end {
                let at = row * self.stride + col;
                let dst = self.pixels[at];
                let inv = 255 - alpha;
                let r = (((tint >> 16) & 255) * alpha + ((dst >> 16) & 255) * inv) / 255;
                let g = (((tint >> 8) & 255) * alpha + ((dst >> 8) & 255) * inv) / 255;
                let b = ((tint & 255) * alpha + (dst & 255) * inv) / 255;
                self.pixels[at] = (r << 16) | (g << 8) | b;
            }
        }
    }

    fn icon(&mut self, x: usize, y: usize, color: u32, mark: u8) {
        self.rect(x, y, 38, 38, color);
        match mark {
            0 => {
                self.rect(x + 9, y + 8, 20, 14, WHITE);
                self.rect(x + 9, y + 24, 20, 5, WHITE);
            }
            1 => {
                self.rect(x + 8, y + 8, 22, 22, WHITE);
                self.rect(x + 12, y + 12, 14, 3, color);
                self.rect(x + 12, y + 19, 14, 3, color);
            }
            _ => {
                self.rect(x + 9, y + 9, 20, 20, WHITE);
                self.rect(x + 13, y + 13, 12, 12, color);
            }
        }
    }
}

/// Draw the macOS-inspired KolibriX Desktop shell into an RGBX framebuffer.
/// The stride is measured in pixels. Returns false for invalid dimensions.
pub fn draw_desktop(pixels: &mut [u32], width: usize, height: usize, stride: usize) -> bool {
    draw_desktop_with_theme(pixels, width, height, stride, &BUILTIN_THEME)
}

/// Draw the desktop using values supplied by the selected theme.
pub fn draw_desktop_with_theme(
    pixels: &mut [u32], width: usize, height: usize, stride: usize, theme: &Theme,
) -> bool {
    draw_desktop_with_wallpaper(pixels, width, height, stride, theme, &[], 0, 0)
}

/// Draw the desktop with an optional RGB565 wallpaper decoded at build time.
// The framebuffer and wallpaper dimensions are intentionally explicit at this low-level API.
#[allow(clippy::too_many_arguments)]
pub fn draw_desktop_with_wallpaper(
    pixels: &mut [u32], width: usize, height: usize, stride: usize, theme: &Theme,
    wallpaper: &[u8], wallpaper_width: usize, wallpaper_height: usize,
) -> bool {
    if width < 1920 || height < 1080 || stride < width {
        return false;
    }
    let Some(required) = stride.checked_mul(height) else {
        return false;
    };
    if pixels.len() < required {
        return false;
    }

    let mut canvas = Canvas { pixels, width, height, stride };

    // Use the actual KolibriX Aurora image when the build pipeline supplied it.
    // RGB565 keeps the embedded wallpaper compact and requires no runtime decoder.
    let expected_wallpaper = wallpaper_width.saturating_mul(wallpaper_height).saturating_mul(2);
    if wallpaper_width > 0 && wallpaper_height > 0 && wallpaper.len() >= expected_wallpaper {
        for y in 0..height {
            let source_y = y * wallpaper_height / height;
            for x in 0..width {
                let source_x = x * wallpaper_width / width;
                let offset = (source_y * wallpaper_width + source_x) * 2;
                let packed = u16::from_le_bytes([wallpaper[offset], wallpaper[offset + 1]]);
                let red = ((packed >> 11) & 0x1F) as u32 * 255 / 31;
                let green = ((packed >> 5) & 0x3F) as u32 * 255 / 63;
                let blue = (packed & 0x1F) as u32 * 255 / 31;
                canvas.pixels[y * stride + x] = (red << 16) | (green << 8) | blue;
            }
        }
    } else {
        // No generated wallpaper: the supplied image is mandatory.
        return false;
    }

    // KolibriX dark system bar.
    canvas.rect(0, 0, width, 42, theme.system_bar);
    canvas.rect(0, 41, width, 1, theme.system_bar_border);
    canvas.round_rect(18, 9, 25, 25, 7, theme.accent);
    canvas.rect(24, 15, 6, 6, WHITE);
    canvas.rect(32, 15, 6, 6, WHITE);
    canvas.rect(24, 23, 6, 6, WHITE);
    canvas.rect(32, 23, 6, 6, WHITE);
    canvas.text(54, 18, "KOLIBRIX", 1, theme.text);

    // Center welcome window with traffic-light controls and a sidebar.
    let window_width = width.saturating_sub(120).min(760);
    let window_height = height.saturating_sub(150).min(430);
    let window_x = (width - window_width) / 2;
    let window_y = (height - window_height) / 2;
    canvas.round_rect(window_x + 6, window_y + 8, window_width, window_height, 12, 0x00405068);
    canvas.round_rect(window_x, window_y, window_width, window_height, 12, 0x00F4F6FA);
    canvas.round_rect(window_x, window_y, window_width, 40, 12, 0x00E4E9F0);
    canvas.rect(window_x, window_y + 24, window_width, 16, 0x00E4E9F0);
    canvas.circle(window_x + 20, window_y + 19, 5, 0x00F26A63);
    canvas.circle(window_x + 38, window_y + 19, 5, 0x00F5C451);
    canvas.circle(window_x + 56, window_y + 19, 5, 0x0057C66B);
    canvas.text(window_x + 78, window_y + 17, "WELCOME TO KOLIBRIX", 1, TEXT);

    let rail_width = 148.min(window_width / 3);
    canvas.rect(window_x, window_y + 40, rail_width, window_height.saturating_sub(40), 0x00E9EDF3);
    canvas.round_rect(window_x + 12, window_y + 58, rail_width.saturating_sub(24), 30, 7, 0x00D6E5F8);
    canvas.text(window_x + 24, window_y + 70, "OVERVIEW", 1, BLUE_DARK);
    canvas.text(window_x + 24, window_y + 112, "FILES", 1, TEXT);
    canvas.text(window_x + 24, window_y + 148, "SYSTEM", 1, TEXT);
    canvas.text(window_x + 24, window_y + 184, "ABOUT", 1, TEXT);

    let content_x = window_x + rail_width + 24;
    let content_y = window_y + 72;
    if window_height >= 280 && window_width.saturating_sub(rail_width + 58) >= 240 {
        canvas.text(content_x, content_y, "A FRESH DESKTOP", 2, TEXT);
        canvas.text(content_x, content_y + 30, "A lightweight Rust operating system.", 1, MUTED);
        canvas.rect(content_x, content_y + 56, window_width.saturating_sub(rail_width + 48), 1, 0x00D8DEE7);

        let tile_width = window_width.saturating_sub(rail_width + 58) / 3;
        let tile_y = content_y + 76;
        for (index, (label, color, mark)) in [
            ("FILE EXPLORER", BLUE, 0),
            ("KX CLI", GREEN, 1),
            ("SETTINGS", ORANGE, 2),
        ].iter().enumerate() {
            let tile_x = content_x + index * (tile_width + 8);
            canvas.round_rect(tile_x, tile_y, tile_width, 104, 9, WHITE);
            canvas.round_rect(tile_x, tile_y, tile_width, 4, 2, *color);
            canvas.round_rect(tile_x + 12, tile_y + 12, 38, 38, 8, *color);
            canvas.icon(tile_x + 12, tile_y + 12, *color, *mark);
            canvas.text(tile_x + 12, tile_y + 62, label, 1, TEXT);
            canvas.text(tile_x + 12, tile_y + 80, "OPEN FROM DESKTOP", 1, MUTED);
        }
    } else {
        canvas.text(content_x, content_y, "DESKTOP READY", 1, TEXT);
        canvas.text(content_x, content_y + 26, "FILES  TERMINAL", 1, BLUE_DARK);
        canvas.text(content_x, content_y + 46, "SETTINGS  ABOUT", 1, MUTED);
    }

    // Vertical application dock anchored to the right edge.
    draw_taskbar(&mut canvas, None, theme);

    true
}

/// Redraw the right-side vertical dock with icon magnification around the pointer.
pub fn draw_taskbar_with_hover(pixels: &mut [u32], width: usize, height: usize, stride: usize, pointer_y: usize) -> bool {
    draw_taskbar_with_hover_and_theme(pixels, width, height, stride, pointer_y, &BUILTIN_THEME)
}

/// Redraw the taskbar using the selected asset theme.
pub fn draw_taskbar_with_hover_and_theme(
    pixels: &mut [u32], width: usize, height: usize, stride: usize,
    pointer_x: usize, theme: &Theme,
) -> bool {
    if !valid_buffer(pixels.len(), width, height, stride) { return false; }
    let mut canvas = Canvas { pixels, width, height, stride };
    draw_taskbar(&mut canvas, Some(pointer_x), theme);
    true
}

fn draw_taskbar(canvas: &mut Canvas<'_>, hover_x: Option<usize>, theme: &Theme) {
    let width = canvas.width;
    let height = canvas.height;
    // Wide floating glass dock, matching the KolibriX Aurora desktop concept.
    let dock_width = 650.min(width.saturating_sub(32));
    let dock_height = 88.min(height.saturating_sub(24));
    let dock_x = (width - dock_width) / 2;
    let dock_y = height - dock_height - 12;
    canvas.round_rect(dock_x + 2, dock_y + 4, dock_width - 4, dock_height, 22, 0x00303F67);
    canvas.glass_rect(dock_x, dock_y, dock_width, dock_height, 0x001B5BC0, 112);
    canvas.round_rect(dock_x, dock_y, dock_width, 2, 1, 0x008FD5FF);
    canvas.round_rect(dock_x + 12, dock_y + 10, 64, 64, 14, 0x00316BC4);
    let sx = dock_x + 25;
    let sy = dock_y + 23;
    for (dx, dy) in [(0,0),(17,0),(0,17),(17,17)] {
        canvas.round_rect(sx + dx, sy + dy, 14, 14, 4, 0x00F4FAFF);
    }
    canvas.rect(dock_x + 94, dock_y + 14, 1, dock_height - 28, 0x007FA6D7);

    let centers = [dock_x + 190, dock_x + 280, dock_x + 370, dock_x + 460];
    let colors = [theme.accent_secondary, 0x002D477D, 0x002D8DDB, 0x007B9ED8];
    for (index, center_x) in centers.iter().enumerate() {
        let distance = hover_x.map_or(usize::MAX, |pointer| pointer.abs_diff(*center_x));
        let growth = if distance < 72 { 12 * (72 - distance) / 72 } else { 0 };
        let size = 42 + growth;
        let x = center_x.saturating_sub(size / 2);
        let y = dock_y + (dock_height - size) / 2;
        canvas.round_rect(x + 1, y + 3, size, size, 11, 0x00303D5C);
        canvas.round_rect(x, y, size, size, 11, colors[index]);
        canvas.round_rect(x + 3, y + 3, size - 6, size / 3, 7, 0x0068BFFF);
        match index {
            0 => { // folder
                canvas.round_rect(x + 8, y + 15, size - 16, size - 23, 5, 0x00D8F4FF);
                canvas.round_rect(x + 8, y + 11, size / 2, 9, 4, 0x00A9E5FF);
            }
            1 => { // terminal
                canvas.text(x + 10, y + 12, ">_", 2, WHITE);
            }
            2 => { // browser globe
                canvas.circle(*center_x, y + size / 2, size / 3, 0x00DDF6FF);
                canvas.circle(*center_x, y + size / 2, size / 4, 0x002A91D8);
            }
            _ => { // settings
                canvas.circle(*center_x, y + size / 2, size / 3, 0x00EAF5FF);
                canvas.circle(*center_x, y + size / 2, size / 5, 0x004B79B9);
            }
        }
        canvas.round_rect(*center_x - 18, dock_y + dock_height - 5, 36, 2, 1, theme.accent_secondary);
    }

    // System status area.
    let status_x = dock_x + dock_width.saturating_sub(152);
    canvas.rect(status_x - 18, dock_y + 14, 1, dock_height - 28, 0x007FA6D7);
    canvas.circle(status_x + 8, dock_y + 42, 7, 0x00EAF5FF);
    canvas.circle(status_x + 8, dock_y + 42, 4, 0x003D8BD8);
    canvas.text(status_x + 27, dock_y + 34, "WIFI", 1, WHITE);
    canvas.text(status_x + 27, dock_y + 49, "KX", 1, 0x00C8E8FF);
}
fn shifted_position(center: usize, delta: isize, maximum: usize) -> usize {
    (center as isize + delta).clamp(0, maximum as isize) as usize
}

fn valid_buffer(pixels_len: usize, width: usize, height: usize, stride: usize) -> bool {
    if width < 1920 || height < 1080 || stride < width {
        return false;
    }
    stride.checked_mul(height).is_some_and(|required| pixels_len >= required)
}

/// Draw the launcher menu over an existing desktop frame.
pub fn draw_start_menu(pixels: &mut [u32], width: usize, height: usize, stride: usize) -> bool {
    if !valid_buffer(pixels.len(), width, height, stride) {
        return false;
    }
    let mut canvas = Canvas { pixels, width, height, stride };
    let menu_width = 260.min(width.saturating_sub(24));
    let menu_height = 236.min(height.saturating_sub(72));
    let x = (width - menu_width) / 2;
    let y = height - 68 - menu_height;
    canvas.round_rect(x + 4, y + 6, menu_width, menu_height, 14, 0x00405068);
    canvas.round_rect(x, y, menu_width, menu_height, 14, 0x00F2F5F9);
    canvas.text(x + 18, y + 22, "KOLIBRIX", 2, TEXT);
    canvas.text(x + 18, y + 48, "QUICK ACCESS", 1, MUTED);
    for (index, label) in ["FILES", "TERMINAL", "SETTINGS", "BROWSER", "POWER"].iter().enumerate() {
        let row_y = y + 68 + index * 36;
        canvas.round_rect(x + 10, row_y, menu_width - 20, 30, 7, WHITE);
        canvas.text(x + 24, row_y + 11, label, 1, TEXT);
    }
    true
}

/// Draw a simple native app window for the selected launcher shortcut.
pub fn draw_app_window(pixels: &mut [u32], width: usize, height: usize, stride: usize, app: u8, offset_x: isize, offset_y: isize) -> bool {
    if app == 0 || !valid_buffer(pixels.len(), width, height, stride) {
        return false;
    }
    let mut canvas = Canvas { pixels, width, height, stride };
    let panel_width = 440.min(width.saturating_sub(60));
    let panel_height = 250.min(height.saturating_sub(80));
    let x = shifted_position((width - panel_width) / 2, offset_x, width - panel_width);
    let y = shifted_position((height - panel_height) / 2, offset_y, height - panel_height);
    let title = match app {
        1 => "FILES",
        2 => "TERMINAL",
        3 => "SETTINGS",
        _ => "KOLIBRIX APP",
    };
    canvas.round_rect(x + 5, y + 7, panel_width, panel_height, 12, 0x00405068);
    canvas.round_rect(x, y, panel_width, panel_height, 12, 0x00F4F6FA);
    canvas.round_rect(x, y, panel_width, 40, 12, 0x00E4E9F0);
    canvas.rect(x, y + 24, panel_width, 16, 0x00E4E9F0);
    canvas.text(x + 24, y + 17, title, 1, TEXT);
    // Window controls are grouped at the top-right, not the macOS left side.
    canvas.circle(x + panel_width - 62, y + 19, 5, 0x00F5C451);
    canvas.circle(x + panel_width - 42, y + 19, 5, 0x0057C66B);
    canvas.circle(x + panel_width - 22, y + 19, 5, 0x00F26A63);
    canvas.text(x + 24, y + 82, "APP PLACEHOLDER", 2, TEXT);
    canvas.text(x + 24, y + 116, "NATIVE SERVICES ARE IN DEVELOPMENT", 1, MUTED);
    canvas.text(x + 24, y + 146, "PRESS ESC TO CLOSE", 1, BLUE_DARK);
    true
}


/// Draw the native File Explorer. Folder IDs are virtual until VFS/storage exist.
pub fn draw_file_explorer_window(
    pixels: &mut [u32], width: usize, height: usize, stride: usize, folder: u8, offset_x: isize, offset_y: isize,
) -> bool {
    if !valid_buffer(pixels.len(), width, height, stride) {
        return false;
    }
    let mut canvas = Canvas { pixels, width, height, stride };
    let panel_width = 680.min(width.saturating_sub(40));
    let panel_height = 420.min(height.saturating_sub(90));
    let x = shifted_position((width - panel_width) / 2, offset_x, width - panel_width);
    let y = shifted_position((height - panel_height) / 2, offset_y, height - panel_height);
    canvas.round_rect(x + 5, y + 7, panel_width, panel_height, 12, 0x00405068);
    canvas.round_rect(x, y, panel_width, panel_height, 12, 0x00F8FAFD);
    canvas.round_rect(x, y, panel_width, 42, 12, 0x00E4EAF2);
    canvas.rect(x, y + 24, panel_width, 18, 0x00E4EAF2);
    canvas.text(x + 24, y + 18, "FILE EXPLORER", 1, TEXT);
    canvas.circle(x + panel_width - 62, y + 20, 5, 0x00F5C451);
    canvas.circle(x + panel_width - 42, y + 20, 5, 0x0057C66B);
    canvas.circle(x + panel_width - 22, y + 20, 5, 0x00F26A63);

    let folder_names = ["ROOT /", "BOOT", "SYSTEM", "APPS", "USERS", "TMP"];
    let folder_index = (folder as usize).min(folder_names.len() - 1);
    canvas.round_rect(x + 16, y + 54, panel_width - 32, 32, 7, WHITE);
    canvas.text(x + 30, y + 66, folder_names[folder_index], 1, BLUE_DARK);
    canvas.rect(x + 1, y + 98, panel_width - 2, 1, 0x00D8DEE7);

    canvas.round_rect(x + 16, y + 112, 150, panel_height - 130, 8, 0x00E9EDF3);
    canvas.text(x + 28, y + 128, "LOCATIONS", 1, MUTED);
    for (index, label) in ["ROOT", "BOOT", "SYSTEM", "APPS", "USERS", "TMP"].iter().enumerate() {
        let row_y = y + 154 + index * 30;
        if index == folder_index {
            canvas.round_rect(x + 22, row_y - 5, 138, 25, 5, 0x00D6E5F8);
        }
        canvas.text(x + 32, row_y + 2, label, 1, TEXT);
    }

    let content_x = x + 188;
    canvas.text(content_x, y + 128, "THIS PC", 2, TEXT);
    if folder_index == 0 {
        for (index, label) in ["1 BOOT", "2 SYSTEM", "3 APPS", "4 USERS", "5 TMP"].iter().enumerate() {
            let row_y = y + 176 + index * 34;
            canvas.round_rect(content_x, row_y - 8, panel_width - 220, 28, 5, WHITE);
            canvas.text(content_x + 12, row_y + 2, label, 1, BLUE_DARK);
            canvas.text(x + panel_width - 105, row_y + 2, "FOLDER", 1, MUTED);
        }
    } else {
        canvas.text(content_x, y + 184, "DIRECTORY SELECTED", 1, GREEN);
        canvas.text(content_x, y + 218, "VFS NOT MOUNTED YET", 1, ORANGE);
        canvas.text(content_x, y + 246, "FILE LIST WILL APPEAR", 1, MUTED);
        canvas.text(content_x, y + 266, "WHEN STORAGE IS READY.", 1, MUTED);
    }
    canvas.text(x + 24, y + panel_height - 28, "CLICK A FOLDER TO OPEN", 1, MUTED);
    true
}

/// Draw the native keyboard-driven CLI terminal window.
// The rendering API receives the framebuffer, terminal content, and window position separately.
#[allow(clippy::too_many_arguments)]
pub fn draw_terminal_window(
    pixels: &mut [u32], width: usize, height: usize, stride: usize,
    input: &str, output: &str, offset_x: isize, offset_y: isize,
) -> bool {
    if !valid_buffer(pixels.len(), width, height, stride) {
        return false;
    }
    let mut canvas = Canvas { pixels, width, height, stride };
    let panel_width = 700.min(width.saturating_sub(40));
    let panel_height = 420.min(height.saturating_sub(90));
    let x = shifted_position((width - panel_width) / 2, offset_x, width - panel_width);
    let y = shifted_position((height - panel_height) / 2, offset_y, height - panel_height);
    canvas.round_rect(x + 5, y + 7, panel_width, panel_height, 12, 0x00405068);
    canvas.round_rect(x, y, panel_width, panel_height, 12, 0x00151D29);
    canvas.round_rect(x, y, panel_width, 42, 12, 0x00263343);
    canvas.rect(x, y + 24, panel_width, 18, 0x00263343);
    canvas.text(x + 24, y + 18, "KOLIBRIX CLI", 1, WHITE);
    canvas.circle(x + panel_width - 62, y + 20, 5, 0x00F5C451);
    canvas.circle(x + panel_width - 42, y + 20, 5, 0x0057C66B);
    canvas.circle(x + panel_width - 22, y + 20, 5, 0x00F26A63);
    canvas.text(x + 24, y + 76, "NATIVE COMMAND LINE", 1, 0x0088B8E8);
    canvas.text(x + 24, y + 110, "HELP  LS  PWD  WHOAMI  UNAME  VERSION  ECHO  CLEAR", 1, 0x00C2CEDB);
    canvas.text(x + 24, y + 170, "OUTPUT:", 1, 0x0088B8E8);
    canvas.text(x + 24, y + 194, output, 1, WHITE);
    canvas.rect(x + 20, y + panel_height - 70, panel_width - 40, 1, 0x00445467);
    canvas.text(x + 24, y + panel_height - 48, "KX> ", 1, 0x0057C99A);
    canvas.text(x + 54, y + panel_height - 48, input, 1, WHITE);
    canvas.text(x + 24, y + panel_height - 24, "TYPE A COMMAND AND PRESS ENTER", 1, 0x008A9AAD);
    true
}


/// Draw a simple high-contrast desktop mouse pointer.
// Pointer bitmap dimensions and screen coordinates are independent inputs.
#[allow(clippy::too_many_arguments)]
pub fn draw_mouse_pointer_rgba(pixels: &mut [u32], width: usize, height: usize, stride: usize, x: usize, y: usize, rgba: &[u8], cw: usize, ch: usize) -> bool {
    if !valid_buffer(pixels.len(), width, height, stride) { return false; }
    let Some(required) = cw.checked_mul(ch).and_then(|v| v.checked_mul(4)) else { return false; };
    if cw == 0 || ch == 0 || rgba.len() < required { return false; }
    for cy in 0..ch { for cx in 0..cw {
        let dx=x.saturating_add(cx); let dy=y.saturating_add(cy);
        if dx>=width || dy>=height { continue; }
        let at=(cy*cw+cx)*4; let alpha=rgba[at+3] as u32;
        if alpha==0 { continue; }
        let dst=pixels[dy*stride+dx]; let inv=255-alpha;
        let r=(rgba[at] as u32*alpha+((dst>>16)&255)*inv)/255;
        let g=(rgba[at+1] as u32*alpha+((dst>>8)&255)*inv)/255;
        let b=(rgba[at+2] as u32*alpha+(dst&255)*inv)/255;
        pixels[dy*stride+dx]=(r<<16)|(g<<8)|b;
    }}
    true
}

/// Draw KolibriX Browser with built-in offline pages.
/// Page IDs: 0 home, 1 about, 2 help, 3 network status.
pub fn draw_browser_window(
    pixels: &mut [u32], width: usize, height: usize, stride: usize, page: u8, offset_x: isize, offset_y: isize,
) -> bool {
    if !valid_buffer(pixels.len(), width, height, stride) {
        return false;
    }
    let mut canvas = Canvas { pixels, width, height, stride };
    let panel_width = 760.min(width.saturating_sub(40));
    let panel_height = 470.min(height.saturating_sub(90));
    let x = shifted_position((width - panel_width) / 2, offset_x, width - panel_width);
    let y = shifted_position((height - panel_height) / 2, offset_y, height - panel_height);
    canvas.round_rect(x + 5, y + 7, panel_width, panel_height, 12, 0x00405068);
    canvas.round_rect(x, y, panel_width, panel_height, 12, 0x00F8FAFD);
    canvas.round_rect(x, y, panel_width, 42, 12, 0x00E4EAF2);
    canvas.rect(x, y + 24, panel_width, 18, 0x00E4EAF2);
    canvas.text(x + 24, y + 18, "KOLIBRIX BROWSER", 1, TEXT);
    canvas.circle(x + panel_width - 62, y + 20, 5, 0x00F5C451);
    canvas.circle(x + panel_width - 42, y + 20, 5, 0x0057C66B);
    canvas.circle(x + panel_width - 22, y + 20, 5, 0x00F26A63);

    // Browser navigation and address bar.
    canvas.round_rect(x + 16, y + 54, 34, 30, 7, WHITE);
    canvas.text(x + 28, y + 66, "<", 1, MUTED);
    canvas.round_rect(x + 56, y + 54, 34, 30, 7, WHITE);
    canvas.text(x + 68, y + 66, ">", 1, MUTED);
    canvas.round_rect(x + 98, y + 54, panel_width.saturating_sub(116), 30, 8, WHITE);
    let address = match page.min(3) {
        0 => "KOLIBRI://HOME",
        1 => "KOLIBRI://ABOUT",
        2 => "KOLIBRI://HELP",
        _ => "KOLIBRI://NETWORK",
    };
    canvas.text(x + 112, y + 66, address, 1, BLUE_DARK);

    canvas.rect(x + 1, y + 96, panel_width.saturating_sub(2), 1, 0x00D8DEE7);
    let content_x = x + 28;
    let content_y = y + 122;
    match page.min(3) {
        0 => {
            canvas.text(content_x, content_y, "WELCOME TO KOLIBRIX BROWSER", 2, TEXT);
            canvas.text(content_x, content_y + 38, "YOUR NATIVE START PAGE", 1, MUTED);
            canvas.round_rect(content_x, content_y + 76, panel_width.saturating_sub(56), 64, 10, WHITE);
            canvas.text(content_x + 18, content_y + 94, "QUICK LINKS", 1, BLUE_DARK);
            canvas.text(content_x + 18, content_y + 116, "1 HOME   2 ABOUT   3 HELP   4 NETWORK", 1, TEXT);
            canvas.text(content_x, content_y + 174, "OFFLINE PAGES ARE READY TO USE.", 1, GREEN);
        }
        1 => {
            canvas.text(content_x, content_y, "ABOUT KOLIBRIX", 2, TEXT);
            canvas.text(content_x, content_y + 42, "A NATIVE RUST X86_64 OPERATING SYSTEM.", 1, MUTED);
            canvas.text(content_x, content_y + 78, "THIS PAGE IS STORED LOCALLY.", 1, TEXT);
            canvas.text(content_x, content_y + 112, "INTERNET SUPPORT IS NOT ENABLED YET.", 1, ORANGE);
        }
        2 => {
            canvas.text(content_x, content_y, "BROWSER HELP", 2, TEXT);
            canvas.text(content_x, content_y + 42, "PRESS 1 FOR HOME.", 1, TEXT);
            canvas.text(content_x, content_y + 68, "PRESS 2 FOR ABOUT.", 1, TEXT);
            canvas.text(content_x, content_y + 94, "PRESS 3 FOR HELP.", 1, TEXT);
            canvas.text(content_x, content_y + 120, "PRESS 4 FOR NETWORK STATUS.", 1, TEXT);
            canvas.text(content_x, content_y + 166, "PRESS ESC TO CLOSE THE BROWSER.", 1, BLUE_DARK);
        }
        _ => {
            canvas.text(content_x, content_y, "NETWORK STATUS", 2, TEXT);
            canvas.text(content_x, content_y + 44, "STATUS: NOT CONNECTED", 1, ORANGE);
            canvas.text(content_x, content_y + 78, "ETHERNET AND WIFI DRIVERS ARE", 1, MUTED);
            canvas.text(content_x, content_y + 98, "NOT IMPLEMENTED IN THIS BUILD.", 1, MUTED);
            canvas.text(content_x, content_y + 142, "HTTP, DNS AND HTTPS ARE NOT AVAILABLE.", 1, TEXT);
        }
    }
    canvas.text(content_x, y + panel_height.saturating_sub(28), "KOLIBRIX BROWSER  |  OFFLINE MODE", 1, MUTED);
    true
}

fn glyph(character: u8) -> [u8; 7] {
    match character {
        b'A' => [14, 17, 17, 31, 17, 17, 17],
        b'B' => [30, 17, 17, 30, 17, 17, 30],
        b'C' => [14, 17, 16, 16, 16, 17, 14],
        b'D' => [30, 17, 17, 17, 17, 17, 30],
        b'E' => [31, 16, 16, 30, 16, 16, 31],
        b'F' => [31, 16, 16, 30, 16, 16, 16],
        b'G' => [14, 17, 16, 23, 17, 17, 15],
        b'H' => [17, 17, 17, 31, 17, 17, 17],
        b'I' => [14, 4, 4, 4, 4, 4, 14],
        b'J' => [7, 2, 2, 2, 18, 18, 12],
        b'K' => [17, 18, 20, 24, 20, 18, 17],
        b'L' => [16, 16, 16, 16, 16, 16, 31],
        b'M' => [17, 27, 21, 21, 17, 17, 17],
        b'N' => [17, 25, 21, 19, 17, 17, 17],
        b'O' => [14, 17, 17, 17, 17, 17, 14],
        b'P' => [30, 17, 17, 30, 16, 16, 16],
        b'Q' => [14, 17, 17, 17, 21, 18, 13],
        b'R' => [30, 17, 17, 30, 20, 18, 17],
        b'S' => [15, 16, 16, 14, 1, 1, 30],
        b'T' => [31, 4, 4, 4, 4, 4, 4],
        b'U' => [17, 17, 17, 17, 17, 17, 14],
        b'V' => [17, 17, 17, 17, 17, 10, 4],
        b'W' => [17, 17, 17, 21, 21, 21, 10],
        b'X' => [17, 17, 10, 4, 10, 17, 17],
        b'Y' => [17, 17, 10, 4, 4, 4, 4],
        b'Z' => [31, 1, 2, 4, 8, 16, 31],
        b'0' => [14, 17, 19, 21, 25, 17, 14],
        b'1' => [4, 12, 4, 4, 4, 4, 14],
        b'2' => [14, 17, 1, 2, 4, 8, 31],
        b'3' => [30, 1, 1, 14, 1, 1, 30],
        b'4' => [2, 6, 10, 18, 31, 2, 2],
        b'5' => [31, 16, 16, 30, 1, 1, 30],
        b'6' => [14, 16, 16, 30, 17, 17, 14],
        b'7' => [31, 1, 2, 4, 8, 8, 8],
        b'8' => [14, 17, 17, 14, 17, 17, 14],
        b'9' => [14, 17, 17, 15, 1, 1, 14],
        b'.' => [0, 0, 0, 0, 0, 12, 12],
        b'/' => [1, 1, 2, 4, 8, 16, 16],
        b'<' => [2, 4, 8, 16, 8, 4, 2],
        b'>' => [8, 4, 2, 1, 2, 4, 8],
        b'-' => [0, 0, 0, 31, 0, 0, 0],
        b':' => [0, 12, 12, 0, 12, 12, 0],
        _ => [0; 7],
    }
}

#[cfg(test)]
extern crate std;

#[cfg(test)]
mod tests {
    use super::*;
    use std::vec;

    fn draw_test_desktop(pixels: &mut [u32], width: usize, height: usize, stride: usize) -> bool {
        // Tests provide a tiny valid RGB565 wallpaper; production still requires the real asset.
        draw_desktop_with_wallpaper(pixels, width, height, stride, &BUILTIN_THEME, &[0xA5, 0x08], 1, 1)
    }

    #[test]
    fn draws_a_desktop_into_valid_framebuffer() {
        let mut pixels = vec![0; 1920 * 1080];
        assert!(draw_test_desktop(&mut pixels, 1920, 1080, 1920));
        assert_ne!(pixels[50 * 1920 + 10], 0);
        assert!(pixels.contains(&BLUE));
        assert!(pixels.contains(&0x00F4F6FA));
        assert!(pixels.contains(&0x0010192B));
    }

    #[test]
    fn rejects_sub_full_hd_framebuffer() {
        let mut pixels = vec![0; 1919 * 1080];
        assert!(!draw_test_desktop(&mut pixels, 1919, 1080, 1919));
    }

    #[test]
    fn rejects_small_or_invalid_framebuffers() {
        let mut pixels = vec![0; 100];
        assert!(!draw_test_desktop(&mut pixels, 320, 200, 320));
        assert!(!draw_test_desktop(&mut pixels, 1920, 1080, 1920));
        assert!(!draw_test_desktop(&mut pixels, 800, 600, 799));
    }

    #[test]
    fn respects_framebuffer_stride() {
        let mut pixels = vec![0; 1924 * 1080];
        assert!(draw_test_desktop(&mut pixels, 1920, 1080, 1924));
        assert_eq!(pixels[1920], 0);
    }

    #[test]
    fn taskbar_hover_magnifies_icons_without_invalidating_framebuffer() {
        let mut pixels = vec![0; 1920 * 1080];
        assert!(draw_test_desktop(&mut pixels, 1920, 1080, 1920));
        let before = pixels.clone();
        assert!(draw_taskbar_with_hover(&mut pixels, 1920, 1080, 1920, 960));
        assert_ne!(pixels, before);
        assert!(!draw_taskbar_with_hover(&mut pixels, 320, 200, 320, 100));
    }

    #[test]
    fn draws_launcher_menu_overlay() {
        let mut pixels = vec![0; 1920 * 1080];
        assert!(draw_test_desktop(&mut pixels, 1920, 1080, 1920));
        assert!(draw_start_menu(&mut pixels, 1920, 1080, 1920));
        assert!(pixels.contains(&0x00F2F5F9));
    }

    #[test]
    fn draws_file_explorer_and_terminal_windows() {
        let mut pixels = vec![0; 1920 * 1080];
        assert!(draw_test_desktop(&mut pixels, 1920, 1080, 1920));
        assert!(draw_file_explorer_window(&mut pixels, 1920, 1080, 1920, 0, 0, 0));
        assert!(draw_file_explorer_window(&mut pixels, 1920, 1080, 1920, 3, 0, 0));
        assert!(draw_terminal_window(&mut pixels, 1920, 1080, 1920, "echo hello", "HELLO", 0, 0));
        assert!(!draw_file_explorer_window(&mut pixels, 320, 200, 320, 0, 0, 0));
    }

    #[test]
    fn draws_app_window_overlay() {
        let mut pixels = vec![0; 1920 * 1080];
        assert!(draw_test_desktop(&mut pixels, 1920, 1080, 1920));
        assert!(draw_app_window(&mut pixels, 1920, 1080, 1920, 2, 0, 0));
        assert!(!draw_app_window(&mut pixels, 1920, 1080, 1920, 0, 0, 0));
    }
}
