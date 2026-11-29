
#![no_std]
#![no_main]

use core::arch::asm;
use core::ptr;

use limine::BaseRevision;
use limine::request::{
    FramebufferRequest,
    RequestsEndMarker,
    RequestsStartMarker,
};

// YOBIS logo: 1280 x 720 RGB24
const LOGO: &[u8] = include_bytes!("../../assets/yobis_boot.rgb");

const LOGO_WIDTH: usize = 1280;
const LOGO_HEIGHT: usize = 720;

#[used]
#[unsafe(link_section = ".requests")]
static BASE_REVISION: BaseRevision = BaseRevision::new();

#[used]
#[unsafe(link_section = ".requests")]
static FRAMEBUFFER_REQUEST: FramebufferRequest =
    FramebufferRequest::new();

#[used]
#[unsafe(link_section = ".requests_start_marker")]
static START_MARKER: RequestsStartMarker =
    RequestsStartMarker::new();

#[used]
#[unsafe(link_section = ".requests_end_marker")]
static END_MARKER: RequestsEndMarker =
    RequestsEndMarker::new();

fn scale_channel(value: u8, size: u8, shift: u8) -> u32 {
    if size == 0 {
        return 0;
    }

    let max = (1u32 << size) - 1;

    (((value as u32 * max + 127) / 255) << shift)
}

unsafe fn write_pixel(
    buffer: *mut u8,
    offset: usize,
    bytes_per_pixel: usize,
    r: u8,
    g: u8,
    b: u8,
    red_size: u8,
    red_shift: u8,
    green_size: u8,
    green_shift: u8,
    blue_size: u8,
    blue_shift: u8,
) {
    let pixel =
        scale_channel(r, red_size, red_shift)
        | scale_channel(g, green_size, green_shift)
        | scale_channel(b, blue_size, blue_shift);

    for i in 0..bytes_per_pixel {
        ptr::write_volatile(
            buffer.add(offset + i),
            (pixel >> (i * 8)) as u8,
        );
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn kmain() -> ! {
    assert!(BASE_REVISION.is_supported());

    let Some(response) = FRAMEBUFFER_REQUEST.get_response() else {
        hcf();
    };

    let Some(fb) = response.framebuffers().next() else {
        hcf();
    };

    let width = fb.width() as usize;
    let height = fb.height() as usize;
    let pitch = fb.pitch() as usize;
    let bpp = fb.bpp() as usize;

    let bytes_per_pixel = (bpp + 7) / 8;

    if bytes_per_pixel < 3 || bytes_per_pixel > 4 {
        hcf();
    }

    let buffer = fb.addr();

    let rs = fb.red_mask_size();
    let rshift = fb.red_mask_shift();

    let gs = fb.green_mask_size();
    let gshift = fb.green_mask_shift();

    let bs = fb.blue_mask_size();
    let bshift = fb.blue_mask_shift();

    // Calculate dimensions while preserving logo aspect ratio.
    let (draw_width, draw_height) =
        if (width as u64) * 720 <= (height as u64) * 1280 {
            (
                width as u64,
                (width as u64) * 720 / 1280,
            )
        } else {
            (
                (height as u64) * 1280 / 720,
                height as u64,
            )
        };

    if draw_width == 0 || draw_height == 0 {
        hcf();
    }

    let start_x = (width as u64 - draw_width) / 2;
    let start_y = (height as u64 - draw_height) / 2;

    // Paint the background.
    for y in 0..height {
        for x in 0..width {
            let offset = y * pitch + x * bytes_per_pixel;

            unsafe {
                write_pixel(
                    buffer, offset, bytes_per_pixel,
                    8, 0, 20,
                    rs, rshift, gs, gshift, bs, bshift,
                );
            }
        }
    }

    // Render YOBIS logo.
    for y in 0..draw_height {
        for x in 0..draw_width {
            let sx = (x * LOGO_WIDTH as u64 / draw_width) as usize;
            let sy = (y * LOGO_HEIGHT as u64 / draw_height) as usize;

            let source = (sy * LOGO_WIDTH + sx) * 3;

            let r = LOGO[source];
            let g = LOGO[source + 1];
            let b = LOGO[source + 2];

            let dx = (start_x + x) as usize;
            let dy = (start_y + y) as usize;

            let offset = dy * pitch + dx * bytes_per_pixel;

            unsafe {
                write_pixel(
                    buffer, offset, bytes_per_pixel,
                    r, g, b,
                    rs, rshift, gs, gshift, bs, bshift,
                );
            }
        }
    }

    hcf();
}

fn hcf() -> ! {
    loop {
        unsafe {
            asm!("hlt");
        }
    }
}

#[panic_handler]
fn rust_panic(_: &core::panic::PanicInfo) -> ! {
    hcf();
}
