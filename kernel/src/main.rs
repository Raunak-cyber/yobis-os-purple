
#![no_std]
#![no_main]

mod memory;
mod serial;

use core::arch::asm;
use core::ptr;

use limine::BaseRevision;
use limine::request::{
    FramebufferRequest,
    MemoryMapRequest,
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
#[unsafe(link_section = ".requests")]
static MEMORY_MAP_REQUEST: MemoryMapRequest =
    MemoryMapRequest::new();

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

    // Obtain the physical memory map from Limine.
    let Some(memory_response) = MEMORY_MAP_REQUEST.get_response() else {
        hcf();
    };

    // Read and summarize the memory map.
    let memory_info =
        memory::inspect_memory_map(memory_response.entries());

    // Keep the summary available for the next memory-management stage.
    let _usable_ram_bytes = memory_info.usable_bytes;
    let _reserved_ram_bytes = memory_info.reserved_bytes;
    let _usable_regions = memory_info.usable_regions;

    // Physical page allocator test.
    let mut page_allocator =
        memory::PageAllocator::new(memory_response.entries());

    serial::write_str("\\r\\nPhysical page allocator test:\\r\\n");

    for page_number in 0..3u64 {
        match page_allocator.allocate_page() {
            Some(address) => {
                serial::write_str("Allocated page ");
                serial::write_u64(page_number + 1);
                serial::write_str(" at physical address: 0x");
                serial::write_u64(address);
                serial::write_str("\\r\\n");
            }
            None => {
                serial::write_str("No more usable pages available.\\r\\n");
                break;
            }
        }
    }

    serial::write_str("Physical allocator test complete.\\r\\n");


    // YOBIS serial diagnostics
    serial::init();
    serial::write_str("\r\n=== YOBIS OS PURPLE ===\r\n");
    serial::write_str("Memory map detected.\r\nUsable regions: ");
    serial::write_u64(memory_info.usable_regions as u64);
    serial::write_str("\r\nUsable RAM (MB): ");
    serial::write_u64(memory_info.usable_bytes / (1024 * 1024));
    serial::write_str("\r\nReserved RAM (MB): ");
    serial::write_u64(memory_info.reserved_bytes / (1024 * 1024));
    serial::write_str("\r\nMemory diagnostics complete.\r\n");


    // Obtain the framebuffer.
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

    // Preserve the YOBIS logo aspect ratio.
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

    // Paint the purple background.
    for y in 0..height {
        for x in 0..width {
            let offset =
                y * pitch + x * bytes_per_pixel;

            unsafe {
                write_pixel(
                    buffer,
                    offset,
                    bytes_per_pixel,
                    8, 0, 20,
                    rs, rshift,
                    gs, gshift,
                    bs, bshift,
                );
            }
        }
    }

    // Render the YOBIS logo.
    for y in 0..draw_height {
        for x in 0..draw_width {
            let sx =
                (x * LOGO_WIDTH as u64 / draw_width) as usize;

            let sy =
                (y * LOGO_HEIGHT as u64 / draw_height) as usize;

            let source = (sy * LOGO_WIDTH + sx) * 3;

            let r = LOGO[source];
            let g = LOGO[source + 1];
            let b = LOGO[source + 2];

            let dx = (start_x + x) as usize;
            let dy = (start_y + y) as usize;

            let offset =
                dy * pitch + dx * bytes_per_pixel;

            unsafe {
                write_pixel(
                    buffer,
                    offset,
                    bytes_per_pixel,
                    r, g, b,
                    rs, rshift,
                    gs, gshift,
                    bs, bshift,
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
