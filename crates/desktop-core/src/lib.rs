#![no_std]

//! Small allocation-free framebuffer renderer for the first KolibriX Desktop.
//! It draws a responsive desktop shell; input and window management are added
//! by later kernel milestones.

const BACKGROUND: u32 = 0x00132135;
const BACKGROUND_LIGHT: u32 = 0x001A2B43;
const PANEL: u32 = 0x00F2F5FA;
const PANEL_DARK: u32 = 0x00DDE5EF;
const BLUE: u32 = 0x003C86D6;
const BLUE_DARK: u32 = 0x002B65AA;
const TEXT: u32 = 0x001D2A3A;
const MUTED: u32 = 0x006B7B8F;
const WHITE: u32 = 0x00FFFFFF;
const GREEN: u32 = 0x0045B98B;
const ORANGE: u32 = 0x00E7A64B;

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

/// Draw the first KolibriX Desktop shell into an RGBX framebuffer.
///
/// The stride is measured in pixels, not bytes. The supplied slice must cover
/// stride multiplied by height pixels. Returns false for invalid dimensions.
pub fn draw_desktop(pixels: &mut [u32], width: usize, height: usize, stride: usize) -> bool {
    if width < 480 || height < 320 || stride < width {
        return false;
    }
    let Some(required) = stride.checked_mul(height) else {
        return false;
    };
    if pixels.len() < required {
        return false;
    }

    let mut canvas = Canvas { pixels, width, height, stride };

    canvas.rect(0, 0, width, height, BACKGROUND);
    canvas.rect(width / 2, 42, width / 2, height.saturating_sub(82), BACKGROUND_LIGHT);
    canvas.rect(width / 2 + 32, 42, 2, height.saturating_sub(82), 0x00243A57);
    canvas.rect(width / 2 + 64, 42, 2, height.saturating_sub(82), 0x00243A57);

    canvas.rect(0, 0, width, 34, 0x00101B2A);
    canvas.text(18, 12, "KOLIBRIX", 1, WHITE);
    canvas.text(width.saturating_sub(154), 12, "DESKTOP 0.1", 1, 0x00D8E4F2);

    let icon_x = 26;
    let mut icon_y = 66;
    canvas.icon(icon_x, icon_y, BLUE, 0);
    canvas.text(icon_x, icon_y + 45, "FILES", 1, WHITE);
    icon_y += 92;
    canvas.icon(icon_x, icon_y, GREEN, 1);
    canvas.text(icon_x - 2, icon_y + 45, "TERMINAL", 1, WHITE);
    icon_y += 92;
    canvas.icon(icon_x, icon_y, ORANGE, 2);
    canvas.text(icon_x - 2, icon_y + 45, "SETTINGS", 1, WHITE);

    let window_width = width.saturating_sub(180).min(760);
    let window_height = height.saturating_sub(150).min(440);
    let window_x = (width - window_width) / 2;
    let window_y = (height - window_height) / 2;
    canvas.rect(window_x + 5, window_y + 7, window_width, window_height, 0x00607186);
    canvas.rect(window_x, window_y, window_width, window_height, PANEL);
    canvas.rect(window_x, window_y, window_width, 38, BLUE);
    canvas.text(window_x + 16, window_y + 14, "WELCOME TO KOLIBRIX", 2, WHITE);

    let rail_width = 154.min(window_width / 3);
    canvas.rect(window_x, window_y + 38, rail_width, window_height - 38, PANEL_DARK);
    canvas.text(window_x + 18, window_y + 64, "HOME", 2, BLUE_DARK);
    canvas.text(window_x + 18, window_y + 100, "FILES", 2, TEXT);
    canvas.text(window_x + 18, window_y + 136, "SYSTEM", 2, TEXT);
    canvas.text(window_x + 18, window_y + 172, "ABOUT", 2, TEXT);

    let content_x = window_x + rail_width + 26;
    let content_y = window_y + 72;
    canvas.text(content_x, content_y, "YOUR DESKTOP IS READY", 2, TEXT);
    canvas.text(content_x, content_y + 28, "A NATIVE RUST OPERATING SYSTEM", 1, MUTED);
    canvas.rect(content_x, content_y + 58, window_width.saturating_sub(rail_width + 54), 1, PANEL_DARK);

    let tile_width = window_width.saturating_sub(rail_width + 66) / 3;
    let tile_y = content_y + 82;
    for (index, (label, color, mark)) in [
        ("FILES", BLUE, 0),
        ("TERMINAL", GREEN, 1),
        ("SETTINGS", ORANGE, 2),
    ].iter().enumerate() {
        let tile_x = content_x + index * (tile_width + 8);
        canvas.rect(tile_x, tile_y, tile_width, 112, WHITE);
        canvas.rect(tile_x, tile_y, tile_width, 3, *color);
        canvas.icon(tile_x + 12, tile_y + 14, *color, *mark);
        canvas.text(tile_x + 12, tile_y + 66, label, 1, TEXT);
        canvas.text(tile_x + 12, tile_y + 84, "COMING SOON", 1, MUTED);
    }

    let footer_y = window_y + window_height.saturating_sub(54);
    canvas.rect(content_x, footer_y - 12, window_width.saturating_sub(rail_width + 54), 1, PANEL_DARK);
    canvas.text(content_x, footer_y + 6, "EARLY DEVELOPMENT BUILD", 1, MUTED);
    let button_width = 126.min(window_width / 3);
    let button_x = window_x + window_width.saturating_sub(button_width + 22);
    canvas.rect(button_x, footer_y - 2, button_width, 30, BLUE);
    canvas.text(button_x + 20, footer_y + 9, "GET STARTED", 1, WHITE);

    let taskbar_y = height - 42;
    canvas.rect(0, taskbar_y, width, 42, 0x00101B2A);
    canvas.rect(12, taskbar_y + 7, 30, 28, BLUE);
    canvas.rect(19, taskbar_y + 13, 16, 3, WHITE);
    canvas.rect(19, taskbar_y + 19, 16, 3, WHITE);
    canvas.rect(19, taskbar_y + 25, 16, 3, WHITE);
    canvas.text(56, taskbar_y + 18, "START", 1, WHITE);
    canvas.rect(122, taskbar_y + 9, 1, 24, 0x00405268);
    canvas.rect(140, taskbar_y + 9, 30, 24, 0x00243A52);
    canvas.rect(180, taskbar_y + 9, 30, 24, 0x00243A52);
    canvas.text(width.saturating_sub(104), taskbar_y + 18, "KOLIBRIX", 1, 0x00D8E4F2);

    true
}

fn valid_buffer(pixels_len: usize, width: usize, height: usize, stride: usize) -> bool {
    if width < 480 || height < 320 || stride < width {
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
    let menu_width = 236.min(width.saturating_sub(24));
    let menu_height = 224.min(height.saturating_sub(58));
    let x = 12;
    let y = height - 48 - menu_height;
    canvas.rect(x + 4, y + 5, menu_width, menu_height, 0x00607186);
    canvas.rect(x, y, menu_width, menu_height, PANEL);
    canvas.rect(x, y, menu_width, 38, BLUE);
    canvas.text(x + 14, y + 14, "KOLIBRIX MENU", 1, WHITE);
    for (index, label) in ["FILES", "TERMINAL", "SETTINGS", "POWER"] .iter().enumerate() {
        let row_y = y + 52 + index * 40;
        canvas.rect(x + 10, row_y - 6, menu_width - 20, 32, WHITE);
        canvas.text(x + 22, row_y + 5, label, 1, TEXT);
    }
    canvas.text(x + 14, y + menu_height - 14, "SPACE TO CLOSE", 1, MUTED);
    true
}

/// Draw a simple native app window for the selected launcher shortcut.
pub fn draw_app_window(pixels: &mut [u32], width: usize, height: usize, stride: usize, app: u8) -> bool {
    if app == 0 || !valid_buffer(pixels.len(), width, height, stride) {
        return false;
    }
    let mut canvas = Canvas { pixels, width, height, stride };
    let panel_width = 420.min(width.saturating_sub(80));
    let panel_height = 220.min(height.saturating_sub(100));
    let x = (width - panel_width) / 2;
    let y = (height - panel_height) / 2;
    let title = match app {
        1 => "FILES",
        2 => "TERMINAL",
        3 => "SETTINGS",
        _ => "KOLIBRIX APP",
    };
    canvas.rect(x + 4, y + 5, panel_width, panel_height, 0x00607186);
    canvas.rect(x, y, panel_width, panel_height, PANEL);
    canvas.rect(x, y, panel_width, 36, BLUE);
    canvas.text(x + 14, y + 13, title, 2, WHITE);
    canvas.rect(x + panel_width - 28, y + 10, 16, 16, 0x00C94E58);
    canvas.text(x + 24, y + 72, "APP PLACEHOLDER", 2, TEXT);
    canvas.text(x + 24, y + 106, "NATIVE SERVICES ARE IN DEVELOPMENT", 1, MUTED);
    canvas.text(x + 24, y + 132, "PRESS ESC TO CLOSE", 1, BLUE_DARK);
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

    #[test]
    fn draws_a_desktop_into_valid_framebuffer() {
        let mut pixels = vec![0; 800 * 600];
        assert!(draw_desktop(&mut pixels, 800, 600, 800));
        assert_eq!(pixels[50 * 800 + 10], BACKGROUND);
        assert!(pixels.iter().any(|pixel| *pixel == BLUE));
        assert!(pixels.iter().any(|pixel| *pixel == PANEL));
    }

    #[test]
    fn rejects_small_or_invalid_framebuffers() {
        let mut pixels = vec![0; 100];
        assert!(!draw_desktop(&mut pixels, 320, 200, 320));
        assert!(!draw_desktop(&mut pixels, 800, 600, 800));
        assert!(!draw_desktop(&mut pixels, 800, 600, 799));
    }

    #[test]
    fn respects_framebuffer_stride() {
        let mut pixels = vec![0; 804 * 600];
        assert!(draw_desktop(&mut pixels, 800, 600, 804));
        assert_eq!(pixels[800], 0);
    }

    #[test]
    fn draws_launcher_menu_overlay() {
        let mut pixels = vec![0; 800 * 600];
        assert!(draw_desktop(&mut pixels, 800, 600, 800));
        assert!(draw_start_menu(&mut pixels, 800, 600, 800));
        assert!(pixels.iter().any(|pixel| *pixel == PANEL));
    }

    #[test]
    fn draws_app_window_overlay() {
        let mut pixels = vec![0; 800 * 600];
        assert!(draw_desktop(&mut pixels, 800, 600, 800));
        assert!(draw_app_window(&mut pixels, 800, 600, 800, 2));
        assert!(!draw_app_window(&mut pixels, 800, 600, 800, 0));
    }
}
