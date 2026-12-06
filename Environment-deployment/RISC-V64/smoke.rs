#![no_std]
#![no_main]

use core::arch::{asm, global_asm};
use core::panic::PanicInfo;

global_asm!(
    ".section .text.entry, \"ax\"",
    ".global _start",
    "_start:",
    "la sp, __stack_top",
    "tail rust_main",
);

#[no_mangle]
extern "C" fn rust_main() -> ! {
    let uart_data = 0x1000_0000 as *mut u8;
    let uart_line_status = 0x1000_0005 as *const u8;

    // QEMU virt exposes a 16550 UART at these MMIO addresses.
    for byte in b"RISC-V64 smoke OK\r\n" {
        unsafe {
            while uart_line_status.read_volatile() & (1 << 5) == 0 {
                core::hint::spin_loop();
            }
            uart_data.write_volatile(*byte);
        }
    }

    // OpenSBI system reset extension: shut down with no error.
    unsafe {
        asm!(
            "ecall",
            inlateout("a0") 0usize => _,
            inlateout("a1") 0usize => _,
            in("a6") 0usize,
            in("a7") 0x5352_5354usize,
            options(nostack),
        );
    }
    halt();
}

#[panic_handler]
fn panic(_: &PanicInfo<'_>) -> ! {
    halt();
}

fn halt() -> ! {
    loop {
        core::hint::spin_loop();
    }
}
