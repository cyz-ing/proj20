#![no_std]
#![no_main]

use user_lib::{OpenFlags, Stat, close, fstat, link, mmap, munmap, open, println, read, unlink, write};

const PAGE: usize = 4096;
const START: usize = 0x1000_0000;
const SOURCE: &str = "probe-source\0";
const ALIAS: &str = "probe-alias\0";

fn fstat_raw(fd: usize, buffer: usize) -> isize {
    let result: isize;
    // SAFETY: invokes the teaching kernel's fstat ABI with a raw user address.
    unsafe {
        core::arch::asm!("ecall", inlateout("a0") fd => result, in("a1") buffer, in("a7") 80);
    }
    result
}

#[unsafe(no_mangle)]
extern "C" fn main() -> i32 {
    let source = open(SOURCE, OpenFlags::CREATE | OpenFlags::RDWR);
    assert!(source >= 0);
    let source = source as usize;
    assert_eq!(4, write(source, b"data"));
    assert_eq!(-1, link(SOURCE, SOURCE));
    assert_eq!(-1, link("absent\0", ALIAS));

    assert_eq!(0, mmap(START, 2 * PAGE, 3));
    let name = (START + PAGE - 4) as *mut u8;
    // SAFETY: both pages are writable and the copied bytes form the complete UTF-8 C string.
    let alias = unsafe {
        core::ptr::copy_nonoverlapping(ALIAS.as_ptr(), name, ALIAS.len());
        core::str::from_utf8_unchecked(core::slice::from_raw_parts(name, ALIAS.len()))
    };
    assert_eq!(0, link(SOURCE, alias));
    let path_fd = open(alias, OpenFlags::RDONLY);
    assert!(path_fd >= 0);
    let path_fd = path_fd as usize;

    let st = START + PAGE - 16;
    assert_eq!(0, fstat_raw(path_fd, st));
    // SAFETY: fstat initialized the structure across the two mapped pages.
    let initial = unsafe { (st as *const Stat).read_unaligned() };
    let mut status = Stat::new();
    assert_eq!(0, fstat(source, &mut status));
    assert_eq!(status.ino, initial.ino);
    assert_eq!(2, initial.nlink);

    assert_eq!(0, unlink(SOURCE));
    assert_eq!(0, unlink(ALIAS));
    assert_eq!(-1, open(ALIAS, OpenFlags::RDONLY));
    assert_eq!(0, fstat(path_fd, &mut status));
    assert_eq!(0, status.nlink);
    assert_eq!(-1, fstat(usize::MAX, &mut status));
    let mut bytes = [0u8; 4];
    assert_eq!(4, read(path_fd, &mut bytes));
    assert_eq!(&bytes, b"data");

    assert_eq!(0, munmap(START + PAGE, PAGE));
    // SAFETY: the first page is still mapped and writable.
    unsafe { (st as *mut u8).write_volatile(77) };
    assert_eq!(-1, fstat_raw(path_fd, st));
    assert_eq!(77, unsafe { (st as *const u8).read_volatile() });
    assert_eq!(0, close(path_fd));
    assert_eq!(0, close(source));
    assert_eq!(0, munmap(START, PAGE));
    println!("CH6 cross-page paths and unlinked handles passed");
    println!("Test link OK!");
    0
}
