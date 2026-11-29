use core::arch::asm;

const COM1: u16 = 0x3F8;

pub fn init() {
    unsafe {
        out(COM1 + 1, 0x00);
        out(COM1 + 3, 0x80);
        out(COM1, 0x03);
        out(COM1 + 1, 0x00);
        out(COM1 + 3, 0x03);
        out(COM1 + 2, 0xC7);
        out(COM1 + 4, 0x0B);
    }
}

unsafe fn out(port: u16, value: u8) {
    asm!(
        "out dx, al",
        in("dx") port,
        in("al") value,
        options(nomem, nostack, preserves_flags)
    );
}

pub fn write_byte(value: u8) {
    unsafe {
        while {
            let status: u8;
            asm!(
                "in al, dx",
                in("dx") (COM1 + 5),
                out("al") status,
                options(nomem, nostack, preserves_flags)
            );
            status & 0x20 == 0
        } {}
        out(COM1, value);
    }
}

pub fn write_str(text: &str) {
    for byte in text.bytes() {
        write_byte(byte);
    }
}

pub fn write_u64(mut value: u64) {
    let mut buffer = [0u8; 20];
    let mut index = buffer.len();

    if value == 0 {
        write_byte(b'0');
        return;
    }

    while value > 0 {
        index -= 1;
        buffer[index] = b'0' + (value % 10) as u8;
        value /= 10;
    }

    for byte in &buffer[index..] {
        write_byte(*byte);
    }
}
