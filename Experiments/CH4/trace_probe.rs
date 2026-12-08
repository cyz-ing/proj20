#![no_std]
#![no_main]

use user_lib::{count_syscall, println, trace};

const TRACE: usize = 410;
const KERNEL_PAGE: usize = 0x8020_0000;
const EXECUTE_ONLY_PAGE: usize = 0x1000_0000;
const UNMAPPED_PAGE: usize = 0x1000_1000;
const KERNEL_ONLY_PAGE: usize = 0x1000_2000;

// Take the address of actual ELF read-only data instead of allowing an immediate.
static READ_ONLY: u8 = 47;

#[unsafe(no_mangle)]
extern "C" fn main() -> i32 {
    assert_eq!(1, count_syscall(TRACE));
    assert_eq!(-1, trace(3, usize::MAX, usize::MAX));
    assert_eq!(0, count_syscall(usize::MAX));
    assert_eq!(4, count_syscall(TRACE));

    let mut bytes = [11u8, 23];
    let address = bytes.as_mut_ptr() as usize;
    assert_eq!(11, trace(0, address, usize::MAX));
    assert_eq!(0, trace(1, address, 0x1ff));
    assert_eq!(255, trace(0, address, 0));
    assert_eq!(23, trace(0, address + 1, 0));

    let read_only = core::ptr::addr_of!(READ_ONLY) as usize;
    assert_eq!(47, trace(0, read_only, 0));
    assert_eq!(-1, trace(1, read_only, 0));
    for denied in [
        KERNEL_PAGE,
        EXECUTE_ONLY_PAGE,
        UNMAPPED_PAGE,
        KERNEL_ONLY_PAGE,
        address | (1 << 50),
    ] {
        assert_eq!(-1, trace(0, denied, 0));
        assert_eq!(-1, trace(1, denied, 0));
    }

    println!("CH4-A trace permissions and counters passed");
    0
}
