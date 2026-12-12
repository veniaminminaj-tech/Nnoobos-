#![no_std]
#![no_main]
#![allow(unsafe_code)]

mod crt;

use core::{arch::{asm, global_asm}, panic::PanicInfo};
use kolibrix_shell_core::{parse, ParseError};

global_asm!(
    ".global _start",
    ".type _start,@function",
    "_start:",
    "lea rsp, [rip + __stack_top]",
    "and rsp, -16",
    "xor rbp, rbp",
    "mov dx, 0x3F9",
    "xor al, al",
    "out dx, al",
    "mov dx, 0x3FB",
    "mov al, 0x80",
    "out dx, al",
    "mov dx, 0x3F8",
    "mov al, 0x01",
    "out dx, al",
    "mov dx, 0x3F9",
    "xor al, al",
    "out dx, al",
    "mov dx, 0x3FB",
    "mov al, 0x03",
    "out dx, al",
    "mov dx, 0x3FA",
    "mov al, 0xC7",
    "out dx, al",
    "mov dx, 0x3FC",
    "mov al, 0x0B",
    "out dx, al",
    "mov dx, 0x3F8",
    "mov al, 0x4B",
    "out dx, al",
    "mov dx, 0xE9",
    "out dx, al",
    "mov al, 0x58",
    "mov dx, 0x3F8",
    "out dx, al",
    "mov dx, 0xE9",
    "out dx, al",
    "call kernel_main",
    "1:",
    "cli",
    "hlt",
    "jmp 1b",
);

use limine::{
    BaseRevision, RequestsEndMarker, RequestsStartMarker,
    framebuffer::FRAMEBUFFER_RGB,
    request::{FramebufferRequest, MemmapRequest},
};

#[used]
#[unsafe(link_section = ".requests_start")]
static REQUESTS_START: RequestsStartMarker = RequestsStartMarker::new();
#[used]
#[unsafe(link_section = ".requests")]
static BASE_REVISION: BaseRevision = BaseRevision::with_revision(3);
#[used]
#[unsafe(link_section = ".requests")]
static FRAMEBUFFER_REQUEST: FramebufferRequest = FramebufferRequest::new();
#[used]
#[unsafe(link_section = ".requests")]
static MEMMAP_REQUEST: MemmapRequest = MemmapRequest::new();
#[used]
#[unsafe(link_section = ".requests_end")]
static REQUESTS_END: RequestsEndMarker = RequestsEndMarker::new();

const COM1: u16 = 0x3F8;
const INPUT_CAPACITY: usize = 256;

unsafe fn outb(port: u16, value: u8) {
    unsafe {
        asm!(
            "out dx, al",
            in("dx") port,
            in("al") value,
            options(nomem, nostack, preserves_flags)
        );
    }
}

unsafe fn inb(port: u16) -> u8 {
    let value: u8;
    unsafe {
        asm!(
            "in al, dx",
            in("dx") port,
            out("al") value,
            options(nomem, nostack, preserves_flags)
        );
    }
    value
}

fn serial_init() {
    unsafe {
        outb(COM1 + 1, 0x00);
        outb(COM1 + 3, 0x80);
        outb(COM1, 0x01);
        outb(COM1 + 1, 0x00);
        outb(COM1 + 3, 0x03);
        outb(COM1 + 2, 0xC7);
        outb(COM1 + 4, 0x0B);
    }
}

fn serial_byte(byte: u8) {
    unsafe {
        while inb(COM1 + 5) & 0x20 == 0 {}
        outb(COM1, byte);
        outb(0xE9, byte);
    }
}

fn serial_write(text: &str) {
    for byte in text.bytes() {
        if byte == b'\n' {
            serial_byte(b'\r');
        }
        serial_byte(byte);
    }
}

fn serial_read_byte() -> u8 {
    loop {
        let status = unsafe { inb(COM1 + 5) };
        if status & 0x01 != 0 {
            return unsafe { inb(COM1) };
        }
        core::hint::spin_loop();
    }
}

fn halt() -> ! {
    loop {
        unsafe { asm!("hlt", options(nomem, nostack)); }
    }
}

fn fill_rect(
    pixels: *mut u32,
    pitch_pixels: usize,
    width: usize,
    height: usize,
    x: usize,
    y: usize,
    rect_width: usize,
    rect_height: usize,
    color: u32,
) {
    let x_end = x.saturating_add(rect_width).min(width);
    let y_end = y.saturating_add(rect_height).min(height);
    if x >= x_end || y >= y_end {
        return;
    }
    for row in y..y_end {
        for col in x..x_end {
            unsafe {
                pixels.add(row * pitch_pixels + col).write_volatile(color);
            }
        }
    }
}

fn boot_glyph(ch: u8) -> [u8; 7] {
    match ch {
        b'A' => [14,17,17,31,17,17,17], b'B' => [30,17,17,30,17,17,30],
        b'C' => [14,17,16,16,16,17,14], b'D' => [30,17,17,17,17,17,30],
        b'E' => [31,16,16,30,16,16,31], b'F' => [31,16,16,30,16,16,16], b'H' => [17,17,17,31,17,17,17], b'W' => [17,17,17,21,21,21,10], b'M' => [17,27,21,21,17,17,17], b'G' => [14,17,16,23,17,17,15],
        b'I' => [31,4,4,4,4,4,31], b'K' => [17,18,20,24,20,18,17],
        b'L' => [16,16,16,16,16,16,31], b'N' => [17,25,21,19,17,17,17],
        b'O' => [14,17,17,17,17,17,14], b'P' => [30,17,17,30,16,16,16],
        b'R' => [30,17,17,30,20,18,17], b'S' => [15,16,16,14,1,1,30],
        b'T' => [31,4,4,4,4,4,4], b'U' => [17,17,17,17,17,17,14],
        b'X' => [17,17,10,4,10,17,17], b'.' => [0,0,0,0,0,12,12],
        b':' => [0,12,12,0,12,12,0], b' ' => [0; 7],
        _ => [31,17,1,2,4,0,4],
    }
}

fn draw_boot_text(
    pixels: *mut u32, pitch: usize, width: usize, height: usize,
    x: usize, y: usize, text: &[u8], scale: usize, color: u32,
) {
    let mut cursor_x = x;
    for &ch in text {
        let glyph = boot_glyph(ch);
        for (row, bits) in glyph.iter().enumerate() {
            for col in 0..5 {
                if bits & (1 << (4 - col)) != 0 {
                    fill_rect(pixels, pitch, width, height,
                        cursor_x + col * scale, y + row * scale,
                        scale, scale, color);
                }
            }
        }
        cursor_x = cursor_x.saturating_add(6 * scale);
    }
}

fn draw_boot_line(
    pixels: *mut u32, pitch: usize, width: usize, height: usize,
    mut x0: isize, mut y0: isize, x1: isize, y1: isize, color: u32,
) {
    let dx = (x1 - x0).abs();
    let sx = if x0 < x1 { 1 } else { -1 };
    let dy = -(y1 - y0).abs();
    let sy = if y0 < y1 { 1 } else { -1 };
    let mut error = dx + dy;
    loop {
        if x0 >= 0 && y0 >= 0 {
            fill_rect(pixels, pitch, width, height, x0 as usize, y0 as usize, 3, 3, color);
        }
        if x0 == x1 && y0 == y1 { break; }
        let twice = 2 * error;
        if twice >= dy { error += dy; x0 += sx; }
        if twice <= dx { error += dx; y0 += sy; }
    }
}

fn draw_boot_console() -> bool {
    let Some(response) = FRAMEBUFFER_REQUEST.response() else { return false; };
    let Some(framebuffer) = response.framebuffers().first() else { return false; };
    if framebuffer.memory_model != FRAMEBUFFER_RGB || framebuffer.bpp != 32 { return false; }

    let width = framebuffer.width as usize;
    let height = framebuffer.height as usize;
    let pitch = framebuffer.pitch as usize / core::mem::size_of::<u32>();
    if width < 640 || height < 400 || pitch < width { return false; }

    let pixels = framebuffer.address() as *mut u32;
    fill_rect(pixels, pitch, width, height, 0, 0, width, height, 0x00000000);

    let green = 0x0000FF45;
    let dim_green = 0x00009B38;
    let cx = (width / 2) as isize;
    // A large, pixel-built hummingbird and its sweeping flight ring.
    let top = (height / 24) as isize;
    draw_boot_line(pixels, pitch, width, height, cx - 235, top + 92, cx + 205, top + 175, dim_green);
    draw_boot_line(pixels, pitch, width, height, cx + 205, top + 175, cx + 285, top + 112, green);
    draw_boot_line(pixels, pitch, width, height, cx + 285, top + 112, cx + 220, top + 55, dim_green);
    draw_boot_line(pixels, pitch, width, height, cx + 220, top + 55, cx + 105, top + 62, green);
    // Wings, body, head and long beak.
    draw_boot_line(pixels, pitch, width, height, cx - 8, top + 118, cx - 155, top - 8, green);
    draw_boot_line(pixels, pitch, width, height, cx - 155, top - 8, cx - 65, top + 142, green);
    draw_boot_line(pixels, pitch, width, height, cx - 65, top + 142, cx + 8, top + 174, green);
    draw_boot_line(pixels, pitch, width, height, cx - 5, top + 115, cx + 58, top + 42, green);
    draw_boot_line(pixels, pitch, width, height, cx + 58, top + 42, cx + 125, top + 50, green);
    draw_boot_line(pixels, pitch, width, height, cx + 125, top + 50, cx + 68, top + 78, green);
    draw_boot_line(pixels, pitch, width, height, cx + 68, top + 78, cx + 44, top + 143, green);
    draw_boot_line(pixels, pitch, width, height, cx + 44, top + 143, cx - 35, top + 180, green);
    draw_boot_line(pixels, pitch, width, height, cx + 118, top + 50, cx + 218, top + 55, green);
    draw_boot_line(pixels, pitch, width, height, cx - 40, top + 142, cx - 108, top + 205, dim_green);
    draw_boot_line(pixels, pitch, width, height, cx - 10, top + 146, cx - 65, top + 218, dim_green);

    let title_y = height * 43 / 100;
    let title_scale = (width / 230).clamp(3, 8);
    let title_width = 8 * 6 * title_scale;
    draw_boot_text(pixels, pitch, width, height,
        width.saturating_sub(title_width) / 2, title_y,
        b"KOLIBRIX", title_scale, green);
    let tagline_scale = (width / 1000).clamp(1, 2);
    let tagline_width = 23 * 6 * tagline_scale;
    draw_boot_text(pixels, pitch, width, height,
        width.saturating_sub(tagline_width) / 2, title_y + 62,
        b"LIGHTWEIGHT FAST MODERN", tagline_scale, dim_green);

    let status_x = 42;
    let status_y = height * 68 / 100;
    draw_boot_text(pixels, pitch, width, height, status_x, status_y,
        b"KOLIBRIX BIOS/UEFI BOOT", 2, green);
    draw_boot_text(pixels, pitch, width, height, status_x, status_y + 42,
        b"BOOTING UP...", 3, green);
    draw_boot_text(pixels, pitch, width, height, status_x, status_y + 100,
        b"INITIALIZING KERNEL", 1, dim_green);
    draw_boot_text(pixels, pitch, width, height, status_x, status_y + 124,
        b"CHECKING MEMORY MAP", 1, dim_green);
    draw_boot_text(pixels, pitch, width, height, status_x, status_y + 148,
        b"STARTING SYSTEM", 1, dim_green);
    let bar_y = (height - 34).max(status_y + 174);
    fill_rect(pixels, pitch, width, height, status_x, bar_y, width.saturating_sub(84), 3, dim_green);
    fill_rect(pixels, pitch, width, height, status_x, bar_y, width.saturating_sub(84) / 3, 3, green);
    true
}

fn boot_screen_delay() {
    // Brief visual pause so the boot message is visible before the desktop/CLI appears.
    for _ in 0..8_000_000 {
        core::hint::spin_loop();
    }
}

fn draw_boot_desktop() -> bool {
    let Some(response) = FRAMEBUFFER_REQUEST.response() else { return false; };
    let Some(framebuffer) = response.framebuffers().first() else { return false; };
    if framebuffer.memory_model != FRAMEBUFFER_RGB || framebuffer.bpp != 32 { return false; }

    let width = framebuffer.width as usize;
    let height = framebuffer.height as usize;
    let pitch = framebuffer.pitch as usize / core::mem::size_of::<u32>();
    if width < 640 || height < 400 || pitch < width { return false; }

    let pixels = framebuffer.address() as *mut u32;
    fill_rect(pixels, pitch, width, height, 0, 0, width, height, 0x000B1424);
    // Subtle centered accent lines create a branded, uncluttered boot screen.
    fill_rect(pixels, pitch, width, height, 0, 0, width, 5, 0x003B82C4);

    let panel_width = 620.min(width.saturating_sub(48));
    let panel_height = 330.min(height.saturating_sub(48));
    let px = (width - panel_width) / 2;
    let py = (height - panel_height) / 2;
    fill_rect(pixels, pitch, width, height, px, py, panel_width, panel_height, 0x00152236);
    fill_rect(pixels, pitch, width, height, px, py, panel_width, 2, 0x003B82C4);

    // Simple square KolibriX mark.
    let mark_x = width / 2 - 30;
    let mark_y = py + 48;
    fill_rect(pixels, pitch, width, height, mark_x, mark_y, 60, 60, 0x003B82C4);
    fill_rect(pixels, pitch, width, height, mark_x + 12, mark_y + 12, 36, 36, 0x00152236);
    fill_rect(pixels, pitch, width, height, mark_x + 21, mark_y + 21, 18, 18, 0x0076D7A8);

    draw_boot_text(pixels, pitch, width, height, width / 2 - 108, py + 128,
        b"KOLIBRIX", 3, 0x00F1F5FB);
    draw_boot_text(pixels, pitch, width, height, width / 2 - 114, py + 174,
        b"STARTING KOLIBRIX...", 2, 0x00AFC2DA);
    draw_boot_text(pixels, pitch, width, height, width / 2 - 84, py + 222,
        b"INITIALIZING SYSTEM", 1, 0x007F96B3);

    // A segmented activity indicator (not a percentage-based progress claim).
    let bar_x = width / 2 - 110;
    let bar_y = py + 264;
    for segment in 0..10 {
        let color = if segment < 3 { 0x003B82C4 } else { 0x0030445E };
        fill_rect(pixels, pitch, width, height, bar_x + segment * 23, bar_y, 17, 7, color);
    }
    draw_boot_text(pixels, pitch, width, height, width / 2 - 42, py + 288,
        b"PLEASE WAIT", 1, 0x007F96B3);
    true
}

#[cfg(feature = "desktop")]
include!(concat!(env!("OUT_DIR"), "/default_theme.rs"));

#[cfg(feature = "desktop")]
fn render_desktop(menu_open: bool, active_app: u8, browser_page: u8, explorer_folder: u8, terminal_input: &str, terminal_output: &str, window_x_offset: isize, window_y_offset: isize) -> bool {
    let Some(response) = FRAMEBUFFER_REQUEST.response() else {
        return false;
    };
    let Some(framebuffer) = response.framebuffers().first() else {
        return false;
    };
    if framebuffer.memory_model != FRAMEBUFFER_RGB || framebuffer.bpp != 32 {
        return false;
    }

    let width = framebuffer.width as usize;
    let height = framebuffer.height as usize;
    let stride = framebuffer.pitch as usize / core::mem::size_of::<u32>();
    let Some(pixel_count) = stride.checked_mul(height) else {
        return false;
    };
    if width < 1920 || height < 1080 || stride < width || pixel_count == 0 {
        return false;
    }

    let pixels = framebuffer.address() as *mut u32;
    // Limine provides a mapped framebuffer region whose size is pitch * height.
    let buffer = unsafe { core::slice::from_raw_parts_mut(pixels, pixel_count) };
    let wallpaper = include_bytes!(concat!(env!("OUT_DIR"), "/wallpaper.rgb565"));
    if !kolibrix_desktop_core::draw_desktop_with_wallpaper(
        buffer, width, height, stride, &ASSET_THEME, wallpaper, 1920, 1080,
    ) {
        return false;
    }
    draw_dock_app_icons(buffer, width, height, stride);
    if menu_open {
        kolibrix_desktop_core::draw_start_menu(buffer, width, height, stride);
    }
    match active_app {
        1 => { kolibrix_desktop_core::draw_file_explorer_window(buffer, width, height, stride, explorer_folder, window_x_offset, window_y_offset); }
        2 => { kolibrix_desktop_core::draw_terminal_window(buffer, width, height, stride, terminal_input, terminal_output, window_x_offset, window_y_offset); }
        4 => { kolibrix_desktop_core::draw_browser_window(buffer, width, height, stride, browser_page, window_x_offset, window_y_offset); }
        3 => { kolibrix_desktop_core::draw_app_window(buffer, width, height, stride, active_app, window_x_offset, window_y_offset); }
        _ => {}
    }
    true
}

#[cfg(feature = "desktop")]
fn draw_dock_app_icons(pixels: &mut [u32], width: usize, height: usize, stride: usize) {
    let dock_width = width.saturating_sub(28);
    let dock_x = 14;
    let dock_y = height.saturating_sub(108);
    for (center_x, asset) in [
        (dock_x + dock_width * 38 / 100, include_bytes!(concat!(env!("OUT_DIR"), "/icon-file-manager.rgba"))),
        (dock_x + dock_width * 47 / 100, include_bytes!(concat!(env!("OUT_DIR"), "/icon-terminal.rgba"))),
        (dock_x + dock_width * 56 / 100, include_bytes!(concat!(env!("OUT_DIR"), "/icon-browser.rgba"))),
    ] {
        kolibrix_desktop_core::draw_mouse_pointer_rgba(
            pixels, width, height, stride, center_x.saturating_sub(16), dock_y + 32,
            asset, 32, 32,
        );
    }
}
#[cfg(feature = "desktop")]
fn draw_native_desktop() -> bool {
    render_desktop(false, 0, 0, 0, "", "TYPE HELP TO LIST COMMANDS", 0, 0)
}

#[cfg(feature = "desktop")]
fn read_keyboard_scancode() -> Option<u8> {
    let status = unsafe { inb(0x64) };
    if status & 0x01 != 0 && status & 0x20 == 0 {
        Some(unsafe { inb(0x60) })
    } else {
        None
    }
}

#[cfg(feature = "desktop")]
fn keyboard_ascii(scancode: u8) -> Option<u8> {
    Some(match scancode {
        0x02 => b'1', 0x03 => b'2', 0x04 => b'3', 0x05 => b'4', 0x06 => b'5',
        0x07 => b'6', 0x08 => b'7', 0x09 => b'8', 0x0A => b'9', 0x0B => b'0',
        0x0C => b'-', 0x10 => b'q', 0x11 => b'w', 0x12 => b'e', 0x13 => b'r',
        0x14 => b't', 0x15 => b'y', 0x16 => b'u', 0x17 => b'i', 0x18 => b'o',
        0x19 => b'p', 0x1E => b'a', 0x1F => b's', 0x20 => b'd', 0x21 => b'f',
        0x22 => b'g', 0x23 => b'h', 0x24 => b'j', 0x25 => b'k', 0x26 => b'l',
        0x2C => b'z', 0x2D => b'x', 0x2E => b'c', 0x2F => b'v', 0x30 => b'b',
        0x31 => b'n', 0x32 => b'm', 0x33 => b',', 0x34 => b'.', 0x35 => b'/',
        0x39 => b' ',
        _ => return None,
    })
}

#[cfg(feature = "desktop")]
fn set_terminal_output(output: &mut [u8; 96], message: &str) {
    output.fill(0);
    let length = message.len().min(output.len());
    output[..length].copy_from_slice(&message.as_bytes()[..length]);
}

#[cfg(feature = "desktop")]
fn execute_desktop_command(input: &str, output: &mut [u8; 96]) {
    output.fill(0);
    let Ok(line) = parse(input) else {
        return;
    };
    let mut length = 0_usize;
    let message = match line.command().unwrap_or("") {
        "help" => Some("help echo clear ls pwd whoami uname version"),
        "ls" => Some("boot/  system/  apps/  users/  tmp/  (virtual)"),
        "pwd" => Some("/"),
        "whoami" => Some("user"),
        "uname" => Some("KolibriX x86_64 native-rust"),
        "version" => Some("KolibriX 0.1.0 desktop"),
        "clear" => Some(""),
        "echo" => {
            for index in 0..line.argument_count() {
                if index > 0 && length < output.len() {
                    output[length] = b' ';
                    length += 1;
                }
                if let Some(argument) = line.argument(index) {
                    let count = argument.len().min(output.len().saturating_sub(length));
                    output[length..length + count].copy_from_slice(&argument.as_bytes()[..count]);
                    length += count;
                }
            }
            None
        }
        _ => Some("command not found (type help)"),
    };
    if let Some(message) = message {
        let count = message.len().min(output.len());
        output[..count].copy_from_slice(&message.as_bytes()[..count]);
    }
}

#[cfg(feature = "desktop")]
#[cfg(feature = "desktop")]
fn mouse_wait_write() {
    for _ in 0..100_000 {
        if unsafe { inb(0x64) } & 0x02 == 0 { return; }
        core::hint::spin_loop();
    }
}

#[cfg(feature = "desktop")]
fn mouse_send(value: u8) {
    mouse_wait_write();
    unsafe { outb(0x64, 0xD4); }
    mouse_wait_write();
    unsafe { outb(0x60, value); }
}

#[cfg(feature = "desktop")]
fn mouse_init() {
    mouse_wait_write();
    unsafe { outb(0x64, 0xA8); } // Enable the PS/2 auxiliary device.
    mouse_send(0xF4); // Enable mouse data reporting.
    serial_write("Desktop input: PS/2 mouse polling enabled.\n");
}

#[cfg(feature = "desktop")]
fn mouse_read_byte() -> Option<u8> {
    let status = unsafe { inb(0x64) };
    if status & 0x21 == 0x21 { Some(unsafe { inb(0x60) }) } else { None }
}

#[cfg(feature = "desktop")]
fn render_desktop_with_pointer(
    menu_open: bool, active_app: u8, browser_page: u8, explorer_folder: u8,
    terminal_input: &str, terminal_output: &str, mouse_x: usize, mouse_y: usize, window_x_offset: isize, window_y_offset: isize,
) -> bool {
    if !render_desktop(menu_open, active_app, browser_page, explorer_folder, terminal_input, terminal_output, window_x_offset, window_y_offset) {
        return false;
    }
    let Some(response) = FRAMEBUFFER_REQUEST.response() else { return false; };
    let Some(framebuffer) = response.framebuffers().first() else { return false; };
    let width = framebuffer.width as usize;
    let height = framebuffer.height as usize;
    let stride = framebuffer.pitch as usize / core::mem::size_of::<u32>();
    let count = match stride.checked_mul(height) { Some(v) => v, None => return false };
    let pixels = unsafe { core::slice::from_raw_parts_mut(framebuffer.address() as *mut u32, count) };
    // Repaint the dock's app artwork after hover magnification redraws its background.
    kolibrix_desktop_core::draw_taskbar_with_hover_and_theme(pixels, width, height, stride, mouse_x, &ASSET_THEME);
    draw_dock_app_icons(pixels, width, height, stride);
    kolibrix_desktop_core::draw_mouse_pointer_rgba(pixels, width, height, stride, mouse_x, mouse_y, cursor_frame(0), 32, 32)
}

#[cfg(feature = "desktop")]
fn power_off() -> ! {
    serial_write("KolibriX: powering off.\n");
    // ACPI power-off ports supported by QEMU/Bochs-compatible PC firmware.
    unsafe {
        asm!("out dx, ax", in("dx") 0x0604_u16, in("ax") 0x2000_u16, options(nomem, nostack, preserves_flags));
        asm!("out dx, ax", in("dx") 0xB004_u16, in("ax") 0x2000_u16, options(nomem, nostack, preserves_flags));
    }
    halt()
}

#[cfg(feature = "desktop")]
fn launch_from_desktop(x: usize, y: usize, width: usize, height: usize, menu_open: &mut bool, active_app: &mut u8, browser_page: &mut u8, explorer_folder: &mut u8, terminal_input: &mut [u8; 64], terminal_input_len: &mut usize) {
    let dock_width = width.saturating_sub(28);
    let dock_x = 14;
    let dock_y = height.saturating_sub(112);
    if y >= dock_y && x >= dock_x && x < dock_x + dock_width {
        if x < dock_x + 82 {
            *menu_open = !*menu_open;
            return;
        }
        let centers = [dock_x + dock_width * 38 / 100, dock_x + dock_width * 47 / 100, dock_x + dock_width * 56 / 100, dock_x + dock_width * 65 / 100];
        for (index, center) in centers.iter().enumerate() {
            if x.abs_diff(*center) <= 28 {
                *active_app = match index { 0 => 1, 1 => 2, 2 => 4, _ => 3 };
                *menu_open = false;
                if *active_app == 1 { *explorer_folder = 0; }
                if *active_app == 2 { terminal_input.fill(0); *terminal_input_len = 0; }
                if *active_app == 4 { *browser_page = 0; }
                return;
            }
        }
        return;
    }
    // Desktop shortcuts on the left.
    if x >= 28 && x <= 100 {
        let app = match y { 48..=145 => 1, 166..=263 => 1, 284..=381 => 1, 402..=499 => 2, 520..=617 => 4, _ => 0 };
        if app != 0 {
            *active_app = app;
            *menu_open = false;
            if app == 1 { *explorer_folder = 0; }
            if app == 2 { terminal_input.fill(0); *terminal_input_len = 0; }
            if app == 4 { *browser_page = 0; }
            return;
        }
    }
    // Start menu app rows.
    if *menu_open {
        let menu_width = 260.min(width.saturating_sub(24));
        let menu_height = 236.min(height.saturating_sub(72));
        let menu_x = (width - menu_width) / 2;
        let menu_y = height - 68 - menu_height;
        if x >= menu_x && x < menu_x + menu_width && y >= menu_y + 68 && y < menu_y + 68 + 5 * 36 {
            let row = (y - menu_y - 68) / 36;
            if row == 4 {
                *menu_open = false;
                power_off();
            }
            *active_app = match row { 0 => 1, 1 => 2, 2 => 3, 3 => 4, _ => 0 };
            *menu_open = false;
            if *active_app == 1 { *explorer_folder = 0; }
            if *active_app == 2 { terminal_input.fill(0); *terminal_input_len = 0; }
            if *active_app == 4 { *browser_page = 0; }
        } else {
            *menu_open = false;
        }
    }
}

#[cfg(feature = "desktop")]
const POINTER_W: usize = 32;
#[cfg(feature = "desktop")]
const POINTER_H: usize = 32;

#[cfg(feature = "desktop")]
fn cursor_frame(index: usize) -> &'static [u8] {
    let pack = include_bytes!(concat!(env!("OUT_DIR"), "/cursor.kxan"));
    let fallback = include_bytes!(concat!(env!("OUT_DIR"), "/cursor.rgba"));
    if pack.len() < 6 || &pack[..4] != b"KXAN" { return fallback; }
    let count = u16::from_le_bytes([pack[4], pack[5]]) as usize;
    if count == 0 { return fallback; }
    let frame_size = 2 + POINTER_W * POINTER_H * 4;
    let offset = 6 + (index % count) * frame_size;
    if offset + frame_size > pack.len() { return fallback; }
    &pack[offset + 2..offset + frame_size]
}

#[cfg(feature = "desktop")]
fn cursor_frame_duration(index: usize) -> u64 {
    let pack = include_bytes!(concat!(env!("OUT_DIR"), "/cursor.kxan"));
    if pack.len() < 6 || &pack[..4] != b"KXAN" { return 100; }
    let count = u16::from_le_bytes([pack[4], pack[5]]) as usize;
    if count == 0 { return 100; }
    let frame_size = 2 + POINTER_W * POINTER_H * 4;
    let offset = 6 + (index % count) * frame_size;
    if offset + 2 > pack.len() { return 100; }
    u16::from_le_bytes([pack[offset], pack[offset + 1]]).clamp(16, 1000) as u64
}

#[cfg(feature = "desktop")]
fn cursor_frame_count() -> usize {
    let pack = include_bytes!(concat!(env!("OUT_DIR"), "/cursor.kxan"));
    if pack.len() < 6 || &pack[..4] != b"KXAN" { return 1; }
    let count = u16::from_le_bytes([pack[4], pack[5]]) as usize;
    let frame_size = 2 + POINTER_W * POINTER_H * 4;
    if count == 0 || 6usize.saturating_add(count.saturating_mul(frame_size)) > pack.len() { 1 } else { count }
}

#[cfg(feature = "desktop")]
fn read_timestamp_counter() -> u64 {
    let low: u32;
    let high: u32;
    unsafe { asm!("rdtsc", out("eax") low, out("edx") high, options(nomem, nostack, preserves_flags)); }
    ((high as u64) << 32) | low as u64
}

#[cfg(feature = "desktop")]
fn save_pointer_background(
    pixels: &[u32], stride: usize, width: usize, height: usize,
    x: usize, y: usize, saved: &mut [u32; POINTER_W * POINTER_H],
) {
    saved.fill(0);
    for row in 0..POINTER_H {
        for col in 0..POINTER_W {
            let sx = x + col;
            let sy = y + row;
            if sx < width && sy < height {
                saved[row * POINTER_W + col] = unsafe { pixels.as_ptr().add(sy * stride + sx).read_volatile() };
            }
        }
    }
}

#[cfg(feature = "desktop")]
fn restore_pointer_background(
    pixels: &mut [u32], stride: usize, width: usize, height: usize,
    x: usize, y: usize, saved: &[u32; POINTER_W * POINTER_H],
) {
    for row in 0..POINTER_H {
        for col in 0..POINTER_W {
            let dx = x + col;
            let dy = y + row;
            if dx < width && dy < height {
                unsafe { pixels.as_mut_ptr().add(dy * stride + dx).write_volatile(saved[row * POINTER_W + col]); }
            }
        }
    }
}

#[cfg(feature = "desktop")]
fn update_pointer_only(
    x: usize, y: usize, old_x: usize, old_y: usize,
    saved: &mut [u32; POINTER_W * POINTER_H], cursor: &[u8],
) {
    let Some(framebuffer) = FRAMEBUFFER_REQUEST.response().and_then(|r| r.framebuffers().first()) else { return; };
    let width = framebuffer.width as usize;
    let height = framebuffer.height as usize;
    let stride = framebuffer.pitch as usize / core::mem::size_of::<u32>();
    let count = match stride.checked_mul(height) { Some(v) if stride >= width => v, _ => return };
    let pixels = unsafe { core::slice::from_raw_parts_mut(framebuffer.address() as *mut u32, count) };

    // Only touch the old and new cursor rectangles. In particular, never repaint
    // the taskbar or desktop while the pointer is moving.
    restore_pointer_background(pixels, stride, width, height, old_x, old_y, saved);
    save_pointer_background(pixels, stride, width, height, x, y, saved);
    // Draw the exact RGBA bitmap extracted from the user's cursor pack.
    for cy in 0..POINTER_H {
        for cx in 0..POINTER_W {
            let dx = x.saturating_add(cx);
            let dy = y.saturating_add(cy);
            if dx >= width || dy >= height { continue; }
            let at = (cy * POINTER_W + cx) * 4;
            let alpha = cursor[at + 3] as u32;
            if alpha == 0 { continue; }
            let dst = unsafe { pixels.as_ptr().add(dy * stride + dx).read_volatile() };
            let inv = 255 - alpha;
            let r = (cursor[at] as u32 * alpha + ((dst >> 16) & 255) * inv) / 255;
            let g = (cursor[at + 1] as u32 * alpha + ((dst >> 8) & 255) * inv) / 255;
            let b = (cursor[at + 2] as u32 * alpha + (dst & 255) * inv) / 255;
            let color = (r << 16) | (g << 8) | b;
            unsafe { pixels.as_mut_ptr().add(dy * stride + dx).write_volatile(color); }
        }
    }
}

#[cfg(feature = "desktop")]
fn wait_for_vertical_retrace() {
    // Synchronize full-frame updates with the VGA vertical blank interval.
    // Bound both waits: some framebuffer devices do not expose VGA retrace.
    for _ in 0..100_000 {
        if unsafe { inb(0x3DA) } & 0x08 == 0 { break; }
        core::hint::spin_loop();
    }
    for _ in 0..100_000 {
        if unsafe { inb(0x3DA) } & 0x08 != 0 { break; }
        core::hint::spin_loop();
    }
}

#[cfg(feature = "desktop")]
fn run_desktop_loop() -> ! {
    let mut menu_open = false;
    let mut active_app = 0_u8;
    let mut browser_page = 0_u8;
    let mut explorer_folder = 0_u8;
    let mut terminal_input = [0_u8; 64];
    let mut terminal_input_len = 0_usize;
    let mut terminal_output = [0_u8; 96];
    let (screen_width, screen_height) = FRAMEBUFFER_REQUEST.response()
        .and_then(|r| r.framebuffers().first().map(|fb| (fb.width as usize, fb.height as usize)))
        .unwrap_or((1920, 1080));
    let mut mouse_x = screen_width / 2;
    let mut mouse_y = screen_height / 2;
    let mut packet = [0_u8; 3];
    let mut packet_len = 0_usize;
    let mut left_was_down = false;
    let mut dragging_window = false;
    let mut window_x_offset = 0_isize;
    let mut window_y_offset = 0_isize;
    // Render once at startup, then only after actual input/state changes.
    // Repainting the entire 1920x1080 framebuffer in the polling loop caused
    // unnecessary tearing/flicker and saturated the emulated CPU.
    let mut needs_redraw = true;
    let mut pointer_background = [0_u32; POINTER_W * POINTER_H];
    let mut cursor_frame_index = 0_usize;
    let mut cursor_frame_started = read_timestamp_counter();
    set_terminal_output(&mut terminal_output, "TYPE HELP TO LIST COMMANDS");
    mouse_init();
    serial_write("Desktop: click desktop icons or the right-side dock to launch apps.\n");
    loop {
        while let Some(byte) = mouse_read_byte() {
            if packet_len == 0 && byte & 0x08 == 0 { continue; }
            packet[packet_len] = byte;
            packet_len += 1;
            if packet_len == 3 {
                let flags = packet[0];
                // Discard packets with X/Y overflow instead of turning them into cursor jumps.
                if flags & 0xC0 != 0 {
                    packet_len = 0;
                    continue;
                }
                let dx = packet[1] as i8 as isize;
                let dy = packet[2] as i8 as isize;
                let old_mouse_x = mouse_x;
                let old_mouse_y = mouse_y;
                let max_x = FRAMEBUFFER_REQUEST.response()
                    .and_then(|r| r.framebuffers().first().map(|f| f.width.saturating_sub(1) as isize))
                    .unwrap_or(799);
                let max_y = FRAMEBUFFER_REQUEST.response()
                    .and_then(|r| r.framebuffers().first().map(|f| f.height.saturating_sub(1) as isize))
                    .unwrap_or(599);
                mouse_x = (mouse_x as isize + dx).clamp(0, max_x) as usize;
                mouse_y = (mouse_y as isize - dy).clamp(0, max_y) as usize;
                if mouse_x != old_mouse_x || mouse_y != old_mouse_y {
                    if dragging_window {
                        window_x_offset += mouse_x as isize - old_mouse_x as isize;
                        window_y_offset += mouse_y as isize - old_mouse_y as isize;
                        needs_redraw = true;
                    }
                    update_pointer_only(
                        mouse_x, mouse_y, old_mouse_x, old_mouse_y,
                        &mut pointer_background, cursor_frame(cursor_frame_index),
                    );
                }
                let left_down = flags & 1 != 0;
                if !left_down { dragging_window = false; }
                if left_down != left_was_down {
                    needs_redraw = true;
                }
                if left_down && !left_was_down {
                    let (w, h) = FRAMEBUFFER_REQUEST.response()
                        .and_then(|r| r.framebuffers().first().map(|f| (f.width as usize, f.height as usize)))
                        .unwrap_or((800, 600));
                    if active_app == 0 {
                        // All app launching is mouse-driven: desktop icons and the right-side dock.
                        launch_from_desktop(mouse_x, mouse_y, w, h, &mut menu_open, &mut active_app, &mut browser_page, &mut explorer_folder, &mut terminal_input, &mut terminal_input_len);
                    } else {
                        // Every app window uses the same centered title bar and macOS traffic-light controls.
                        let (panel_width, panel_height) = match active_app {
                            1 => (680_usize.min(w.saturating_sub(40)), 420_usize.min(h.saturating_sub(90))),
                            2 => (700_usize.min(w.saturating_sub(40)), 420_usize.min(h.saturating_sub(90))),
                            4 => (700_usize.min(w.saturating_sub(40)), 420_usize.min(h.saturating_sub(90))),
                            _ => (440_usize.min(w.saturating_sub(60)), 250_usize.min(h.saturating_sub(80))),
                        };
                        let wx = ((w - panel_width) / 2) as isize + window_x_offset;
                        let wy = ((h - panel_height) / 2) as isize + window_y_offset;
                        let local_x = mouse_x as isize - wx;
                        let local_y = mouse_y as isize - wy;
                        if local_y >= 0 && local_y <= 40 && local_x >= panel_width as isize - 72 && local_x <= panel_width as isize - 10 {
                            // The red control remains at the top-right.
                            active_app = 0;
                            menu_open = false;
                            window_x_offset = 0;
                            window_y_offset = 0;
                        } else if local_y >= 0 && local_y <= 42 && local_x >= 0 && local_x < panel_width as isize {
                            // Drag any app window by its title bar.
                            dragging_window = true;
                        } else if active_app == 1 {
                            // Click the Explorer sidebar to change folders; no number-key shortcuts.
                            if local_x >= 22 && local_x <= 160
                                && local_y >= 149 && local_y < 154 + 6 * 30 {
                                explorer_folder = ((local_y - 149) / 30).min(5) as u8;
                            } else if explorer_folder == 0
                                && local_x >= 188 && local_x < panel_width as isize - 16
                                && local_y >= 168 && local_y < 176 + 5 * 34 {
                                explorer_folder = (((local_y - 168) / 34) + 1).min(5) as u8;
                            }
                        }
                    }
                }
                left_was_down = left_down;
                packet_len = 0;
            }
        }

        if let Some(scancode) = read_keyboard_scancode() {
            if scancode & 0x80 == 0 {
                if scancode == 0x01 && active_app != 0 {
                    // Escape always closes the foreground window, including immediately after launch.
                    active_app = 0;
                    menu_open = false;
                    dragging_window = false;
                    window_x_offset = 0;
                    window_y_offset = 0;
                    needs_redraw = true;
                } else if active_app == 2 {
                    needs_redraw = true;
                    // Keyboard input is reserved for typing commands inside the Terminal.
                    match scancode {
                        0x1C => {
                            if let Ok(command) = core::str::from_utf8(&terminal_input[..terminal_input_len]) {
                                execute_desktop_command(command, &mut terminal_output);
                            }
                            terminal_input.fill(0); terminal_input_len = 0;
                        }
                        0x0E => if terminal_input_len > 0 { terminal_input_len -= 1; terminal_input[terminal_input_len] = 0; },
                        _ => if let Some(byte) = keyboard_ascii(scancode) {
                            if terminal_input_len < terminal_input.len() { terminal_input[terminal_input_len] = byte; terminal_input_len += 1; }
                        },
                    }
                }
            }
        }
        let input = core::str::from_utf8(&terminal_input[..terminal_input_len]).unwrap_or("");
        let output = core::str::from_utf8(&terminal_output).unwrap_or("").trim_end_matches('\0');
        if needs_redraw {
            // Avoid visible tearing when the full desktop or a window is repainted.
            wait_for_vertical_retrace();
            render_desktop(menu_open, active_app, browser_page, explorer_folder, input, output, window_x_offset, window_y_offset);
            let Some(framebuffer) = FRAMEBUFFER_REQUEST.response().and_then(|r| r.framebuffers().first()) else { halt(); };
            let width = framebuffer.width as usize;
            let height = framebuffer.height as usize;
            let stride = framebuffer.pitch as usize / core::mem::size_of::<u32>();
            let count = match stride.checked_mul(height) { Some(v) => v, None => halt() };
            let pixels = unsafe { core::slice::from_raw_parts_mut(framebuffer.address() as *mut u32, count) };
            // Keep the taskbar static between full UI redraws; cursor motion
            // is handled by the small dirty-rectangle path above.
            save_pointer_background(pixels, stride, width, height, mouse_x, mouse_y, &mut pointer_background);
            kolibrix_desktop_core::draw_mouse_pointer_rgba(pixels, width, height, stride, mouse_x, mouse_y, cursor_frame(cursor_frame_index), 32, 32);
            needs_redraw = false;
        }
        let frame_count = cursor_frame_count();
        if frame_count > 1 {
            let now = read_timestamp_counter();
            // TSC-based scheduling changes only the cursor dirty rectangle.
            let required = cursor_frame_duration(cursor_frame_index).saturating_mul(10_000_000) / 100;
            if now.wrapping_sub(cursor_frame_started) >= required.max(10_000_000) {
                cursor_frame_index = (cursor_frame_index + 1) % frame_count;
                cursor_frame_started = now;
                update_pointer_only(mouse_x, mouse_y, mouse_x, mouse_y,
                    &mut pointer_background, cursor_frame(cursor_frame_index));
            }
        }
        core::hint::spin_loop();
    }
}

fn execute_command(input: &str) {
    let line = match parse(input) {
        Ok(line) => line,
        Err(ParseError::Empty) => return,
        Err(ParseError::TooManyTokens) => {
            serial_write("kolibrix: too many arguments (maximum 8)\n");
            return;
        }
        Err(ParseError::TokenTooLong) => {
            serial_write("kolibrix: argument is too long (maximum 64 bytes)\n");
            return;
        }
        Err(ParseError::UnclosedQuote) => {
            serial_write("kolibrix: unclosed quote\n");
            return;
        }
    };

    match line.command().unwrap_or("") {
        "help" => serial_write(
            "KolibriX CLI commands:\n  help     Show this help\n  clear    Clear terminal\n  echo     Print text\n  uname    Show system name\n  version  Show version\n",
        ),
        "clear" => serial_write("\x1B[2J\x1B[H"),
        "echo" => {
            for index in 0..line.argument_count() {
                if index > 0 {
                    serial_byte(b' ');
                }
                if let Some(argument) = line.argument(index) {
                    serial_write(argument);
                }
            }
            serial_write("\n");
        }
        "uname" => serial_write("KolibriX x86_64 native-rust\n"),
        "version" => serial_write("KolibriX 0.1.0 (development CLI)\n"),
        command => {
            serial_write("kolibrix: command not found: ");
            serial_write(command);
            serial_write("\nType 'help' to see available commands.\n");
        }
    }
}

fn run_serial_shell() -> ! {
    let mut input = [0_u8; INPUT_CAPACITY];
    serial_write("\nKolibriX CLI ready. Type 'help' for commands.\n");
    loop {
        serial_write("kolibrix> ");
        let mut length = 0_usize;
        loop {
            let byte = serial_read_byte();
            match byte {
                b'\r' | b'\n' => {
                    serial_write("\n");
                    break;
                }
                0x08 | 0x7f => {
                    if length > 0 {
                        length -= 1;
                        serial_write("\x08 \x08");
                    }
                }
                0x20..=0x7e | 0x80..=0xff => {
                    if length < INPUT_CAPACITY {
                        input[length] = byte;
                        length += 1;
                        serial_byte(byte);
                    } else {
                        serial_write("\nInput line too long. Maximum is 256 bytes.\n");
                        length = 0;
                    }
                }
                _ => {}
            }
        }

        match core::str::from_utf8(&input[..length]) {
            Ok(command) => execute_command(command),
            Err(_) => serial_write("kolibrix: input must be valid UTF-8\n"),
        }
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn kernel_main() -> ! {
    serial_init();
    serial_write("\x1b[1;32m\nBOOTING UP...\x1b[0m\n");
    let _ = draw_boot_console();
    boot_screen_delay();
    serial_write("\nKolibriX Rust kernel starting...\n");

    if !BASE_REVISION.is_supported() {
        serial_write("ERROR: Limine base revision is not supported.\n");
        halt();
    }
    serial_write("Boot protocol: Limine OK\n");

    let memory_entries = MEMMAP_REQUEST
        .response()
        .map(|response| response.entries().len())
        .unwrap_or(0);
    serial_write(if memory_entries > 0 {
        "Memory map: received\n"
    } else {
        "Memory map: not available\n"
    });

    #[cfg(feature = "desktop")]
    {
        let full_hd_available = FRAMEBUFFER_REQUEST.response()
            .and_then(|response| response.framebuffers().first().map(|fb| fb.width >= 1920 && fb.height >= 1080 && fb.bpp == 32))
            .unwrap_or(false);
        if full_hd_available {
            serial_write("Framebuffer: Full HD 1920x1080x32 or higher\\n");
        } else {
            serial_write("Framebuffer: Full HD 1920x1080x32 unavailable\\n");
        }

        if draw_native_desktop() {
            serial_write("Desktop: native framebuffer shell drawn\\n");
            serial_write("KOLIBRIX_DESKTOP_READY\\n");
        } else {
            serial_write("Desktop: framebuffer unavailable or below Full HD\\n");
            serial_write("KOLIBRIX_DESKTOP_FALLBACK\\n");
        }
    }

    #[cfg(not(feature = "desktop"))]
    {
        if draw_boot_desktop() {
            serial_write("Framebuffer: 32-bit RGB boot screen drawn\\n");
        } else {
            serial_write("Framebuffer: unavailable; serial console active\\n");
        }
    }

    serial_write("KOLIBRIX_BOOT_OK\\n");
    #[cfg(feature = "desktop")]
    run_desktop_loop();
    #[cfg(not(feature = "desktop"))]
    run_serial_shell()
}

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    serial_write("KOLIBRIX_KERNEL_PANIC\n");
    halt()
}
