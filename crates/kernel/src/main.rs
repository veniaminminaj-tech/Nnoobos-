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

fn draw_boot_desktop() -> bool {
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
    let pitch_pixels = framebuffer.pitch as usize / core::mem::size_of::<u32>();
    if width == 0 || height == 0 || pitch_pixels < width {
        return false;
    }

    let pixels = framebuffer.address() as *mut u32;
    fill_rect(pixels, pitch_pixels, width, height, 0, 0, width, height, 0x001A2638);
    fill_rect(pixels, pitch_pixels, width, height, 0, 0, width, 42, 0x002B3E55);

    let panel_width = width.min(560);
    let panel_height = height.min(300);
    let panel_x = width.saturating_sub(panel_width) / 2;
    let panel_y = height.saturating_sub(panel_height) / 2;
    fill_rect(pixels, pitch_pixels, width, height, panel_x, panel_y, panel_width, panel_height, 0x00E7EDF5);
    fill_rect(pixels, pitch_pixels, width, height, panel_x, panel_y, panel_width, 38, 0x003B82C4);
    fill_rect(pixels, pitch_pixels, width, height, panel_x + 24, panel_y + 68, panel_width.saturating_sub(48), 8, 0x00AAB8C8);
    fill_rect(pixels, pitch_pixels, width, height, panel_x + 24, panel_y + 92, panel_width.saturating_sub(96), 8, 0x00AAB8C8);
    fill_rect(pixels, pitch_pixels, width, height, panel_x + 24, panel_y + 132, 150, 42, 0x003B82C4);
    fill_rect(pixels, pitch_pixels, width, height, 0, height.saturating_sub(36), width, 36, 0x00121C2A);
    true
}

#[cfg(feature = "desktop")]
fn render_desktop(menu_open: bool, active_app: u8, browser_page: u8, explorer_folder: u8, terminal_input: &str, terminal_output: &str) -> bool {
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
    if width < 480 || height < 320 || stride < width || pixel_count == 0 {
        return false;
    }

    let pixels = framebuffer.address() as *mut u32;
    // Limine provides a mapped framebuffer region whose size is pitch * height.
    let buffer = unsafe { core::slice::from_raw_parts_mut(pixels, pixel_count) };
    if !kolibrix_desktop_core::draw_desktop(buffer, width, height, stride) {
        return false;
    }
    if menu_open {
        kolibrix_desktop_core::draw_start_menu(buffer, width, height, stride);
    }
    match active_app {
        1 => { kolibrix_desktop_core::draw_file_explorer_window(buffer, width, height, stride, explorer_folder); }
        2 => { kolibrix_desktop_core::draw_terminal_window(buffer, width, height, stride, terminal_input, terminal_output); }
        4 => { kolibrix_desktop_core::draw_browser_window(buffer, width, height, stride, browser_page); }
        3 => { kolibrix_desktop_core::draw_app_window(buffer, width, height, stride, active_app); }
        _ => {}
    }
    true
}

#[cfg(feature = "desktop")]
fn draw_native_desktop() -> bool {
    render_desktop(false, 0, 0, 0, "", "TYPE HELP TO LIST COMMANDS")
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
fn run_desktop_loop() -> ! {
    let mut menu_open = false;
    let mut active_app = 0_u8;
    let mut browser_page = 0_u8;
    let mut explorer_folder = 0_u8;
    let mut terminal_input = [0_u8; 64];
    let mut terminal_input_len = 0_usize;
    let mut terminal_output = [0_u8; 96];
    set_terminal_output(&mut terminal_output, "TYPE HELP TO LIST COMMANDS");
    serial_write("Desktop keyboard: PS/2 polling enabled; SPACE opens launcher.\n");
    loop {
        if let Some(scancode) = read_keyboard_scancode() {
            if scancode & 0x80 != 0 {
                continue;
            }

            if active_app == 2 {
                match scancode {
                    0x01 => {
                        active_app = 0;
                        terminal_input.fill(0);
                        terminal_input_len = 0;
                        serial_write("Desktop input: closed CLI\\n");
                    }
                    0x1C => {
                        if let Ok(command) = core::str::from_utf8(&terminal_input[..terminal_input_len]) {
                            execute_desktop_command(command, &mut terminal_output);
                        }
                        terminal_input.fill(0);
                        terminal_input_len = 0;
                    }
                    0x0E => {
                        if terminal_input_len > 0 {
                            terminal_input_len -= 1;
                            terminal_input[terminal_input_len] = 0;
                        }
                    }
                    _ => {
                        if let Some(byte) = keyboard_ascii(scancode) {
                            if terminal_input_len < terminal_input.len() {
                                terminal_input[terminal_input_len] = byte;
                                terminal_input_len += 1;
                            }
                        }
                    }
                }
            } else {
                match scancode {
                    0x01 => {
                        active_app = 0;
                        menu_open = false;
                        serial_write("Desktop input: closed active window\n");
                    }
                    0x39 | 0x1C => {
                        if active_app != 0 {
                            active_app = 0;
                        } else {
                            menu_open = !menu_open;
                        }
                        serial_write("Desktop input: launcher toggled\n");
                    }
                    0x21 => {
                        active_app = 1;
                        explorer_folder = 0;
                        menu_open = false;
                        serial_write("Desktop input: file explorer opened\n");
                    }
                    0x14 => {
                        active_app = 2;
                        terminal_input.fill(0);
                        terminal_input_len = 0;
                        menu_open = false;
                        serial_write("Desktop input: native CLI opened\n");
                    }
                    0x1F => {
                        active_app = 3;
                        menu_open = false;
                        serial_write("Desktop input: settings opened\n");
                    }
                    0x30 => {
                        active_app = 4;
                        browser_page = 0;
                        menu_open = false;
                        serial_write("Desktop input: browser opened\n");
                    }
                    0x02..=0x06 if active_app == 1 => {
                        explorer_folder = scancode - 0x01;
                    }
                    0x0E if active_app == 1 => {
                        explorer_folder = 0;
                    }
                    0x02..=0x05 if active_app == 4 => {
                        browser_page = scancode - 0x02;
                        serial_write("Browser: offline page changed\n");
                    }
                    _ => {}
                }
            }

            let input = core::str::from_utf8(&terminal_input[..terminal_input_len]).unwrap_or("");
            let output = core::str::from_utf8(&terminal_output)
                .unwrap_or("")
                .trim_end_matches('\0');
            render_desktop(menu_open, active_app, browser_page, explorer_folder, input, output);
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
        if draw_native_desktop() {
            serial_write("Desktop: native framebuffer shell drawn\\n");
            serial_write("KOLIBRIX_DESKTOP_READY\\n");
        } else {
            serial_write("Desktop: framebuffer unavailable or unsupported\\n");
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
