#![no_std]
#![no_main]

use user_lib::{mmap, munmap, println, trace_read, trace_write};

const PAGE: usize = 4096;
const START: usize = 0x1000_0000;
const READ_WRITE: usize = 3;

#[unsafe(no_mangle)]
extern "C" fn main() -> i32 {
    assert_eq!(0, mmap(START, 0, READ_WRITE));
    assert_eq!(0, munmap(START, 0));
    assert_eq!(None, trace_read(START as *const u8));
    assert_eq!(-1, mmap(START, usize::MAX, READ_WRITE));
    assert_eq!(-1, munmap(START, usize::MAX));
    assert_eq!(-1, mmap(START | (1 << 50), PAGE, READ_WRITE));

    assert_eq!(0, mmap(START, 2 * PAGE + 1, READ_WRITE));
    let middle = (START + PAGE) as *const u8;
    let last = (START + 2 * PAGE) as *const u8;
    assert_eq!(0, trace_write(middle, 42));
    assert_eq!(0, trace_write(last, 73));
    assert_eq!(-1, munmap(START, 4 * PAGE));
    assert_eq!(Some(42), trace_read(middle));
    assert_eq!(0, munmap(START + PAGE, 1));
    assert_eq!(None, trace_read(middle));
    assert_eq!(Some(73), trace_read(last));
    assert_eq!(-1, mmap(START + PAGE, 2 * PAGE, READ_WRITE));
    assert_eq!(None, trace_read(middle));
    assert_eq!(0, mmap(START + PAGE, PAGE, READ_WRITE));
    assert_eq!(Some(0), trace_read(middle));
    assert_eq!(0, munmap(START, 3 * PAGE));

    // 64 MiB exceeds the chapter's kernel heap. Failure must leave the range reusable.
    assert_eq!(-1, mmap(START, 64 << 20, READ_WRITE));
    assert_eq!(None, trace_read(START as *const u8));
    assert_eq!(0, mmap(START, PAGE, READ_WRITE));
    assert_eq!(0, munmap(START, PAGE));

    // Allocate more data than the heap can hold, across distinct leaf page tables.
    for index in 0..32 {
        let start = START + index * (2 << 20);
        assert_eq!(0, mmap(start, 1 << 20, READ_WRITE));
        assert_eq!(Some(0), trace_read(start as *const u8));
        assert_eq!(0, trace_write(start as *const u8, 51));
        assert_eq!(0, munmap(start, 1 << 20));
        assert_eq!(None, trace_read(start as *const u8));
    }

    println!("CH4-B release, rollback and remap passed");
    println!("Test 04_6 ummap2 OK!");
    0
}
