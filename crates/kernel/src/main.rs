#![no_std]
#![no_main]
#![allow(unsafe_code)]

mod crt;

use core::{arch::{asm, global_asm}, panic::PanicInfo};

global_asm!(
    ".global _start",
    ".type _start,@function",
    "_start:",
    // Do not rely on the bootloader's temporary stack. Establish our own
    // aligned stack before entering Rust code.
    "lea rsp, [rip + __stack_top]",
    "and rsp, -16",
    "xor rbp, rbp",
    // Emit an early marker to both the QEMU debug port and COM1 so the
    // boot path can be diagnosed before Rust initializes the UART.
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
// Limine v9 supports base revision 3; keep the kernel on this stable
// compatibility level instead of requesting revision 6 from limine 0.6.x.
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
        outb(COM1, byte);
        // QEMU debugcon (I/O port 0xE9) gives a second early-boot trace.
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

    if draw_boot_desktop() {
        serial_write("Framebuffer: 32-bit RGB desktop drawn\n");
    } else {
        serial_write("Framebuffer: unavailable or unsupported; serial console active\n");
    }

    serial_write("KOLIBRIX_BOOT_OK\n");
    serial_write("KolibriX Rust kernel is running.\n");
    halt()
}

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    serial_write("KOLIBRIX_KERNEL_PANIC\n");
    halt()
}
