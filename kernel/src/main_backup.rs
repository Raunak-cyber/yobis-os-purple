#![no_std]
#![no_main]

use core::arch::asm;

use limine::BaseRevision;
use limine::request::{
    FramebufferRequest,
    RequestsEndMarker,
    RequestsStartMarker,
};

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

#[unsafe(no_mangle)]
unsafe extern "C" fn kmain() -> ! {
    assert!(BASE_REVISION.is_supported());

    if let Some(response) = FRAMEBUFFER_REQUEST.get_response() {
        if let Some(framebuffer) = response.framebuffers().next() {
            let width = framebuffer.width() as usize;
            let height = framebuffer.height() as usize;
            let pitch = framebuffer.pitch() as usize;

            let buffer = framebuffer.addr();

            for y in 0..height {
                for x in 0..width {
                    let offset = y * pitch + x * 4;

                    let color: u32 = if
                        (x / 40 + y / 40) % 2 == 0
                    {
                        0xFF16002B
                    } else {
                        0xFF250044
                    };

                    unsafe {
                        buffer.add(offset)
                            .cast::<u32>()
                            .write_volatile(color);
                    }
                }
            }
        }
    }

    loop {
        unsafe {
            asm!("hlt");
        }
    }
}

#[panic_handler]
fn rust_panic(_: &core::panic::PanicInfo) -> ! {
    loop {
        unsafe {
            asm!("hlt");
        }
    }
}
