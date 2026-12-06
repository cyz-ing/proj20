#![no_main]
#![no_std]

use user_lib::{fork, mmap, munmap, println, set_priority, spawn, waitpid};

const PAGE: usize = 4096;
const START: usize = 0x1000_0000;
const NAME: &[u8] = b"ch5_exit0";

fn spawn_raw(path: usize, len: usize) -> isize {
    let result: isize;
    // SAFETY: invoke the teaching kernel's spawn ABI to check rejected user inputs.
    unsafe {
        core::arch::asm!("ecall", inlateout("a0") path => result, in("a1") len, in("a7") 400);
    }
    result
}

#[unsafe(no_mangle)]
extern "C" fn main() -> i32 {
    assert_eq!(10, set_priority(10));
    assert_eq!(isize::MAX, set_priority(isize::MAX));
    for invalid in [-10, 0, 1] {
        assert_eq!(-1, set_priority(invalid));
    }
    assert_eq!(16, set_priority(16));

    assert_eq!(-1, spawn("missing"));
    assert_eq!(-1, spawn_raw(usize::MAX, NAME.len()));
    assert_eq!(0, mmap(START, 2 * PAGE, 3));
    let name_ptr = (START + PAGE - 4) as *mut u8;
    // SAFETY: both newly mapped pages are writable, and the name spans the page boundary.
    unsafe { core::ptr::copy_nonoverlapping(NAME.as_ptr(), name_ptr, NAME.len()) };
    let mut status = 0;
    let pid = spawn_raw(name_ptr as usize, NAME.len());
    assert!(pid > 0);
    assert_eq!(pid, waitpid(pid, &mut status));
    assert_eq!(66778, status);
    assert_eq!(-1, spawn_raw(name_ptr as usize | (1 << 50), NAME.len()));
    assert_eq!(0, munmap(START + PAGE, PAGE));
    assert_eq!(-1, spawn_raw(name_ptr as usize, NAME.len()));
    assert_eq!(0, mmap(START + PAGE, PAGE, 3));
    // SAFETY: the page was just remapped and both addresses are valid user memory.
    unsafe {
        assert_eq!(0, ((START + PAGE) as *const u8).read_volatile());
        (START as *mut u8).write_volatile(0xff);
    }
    assert_eq!(-1, spawn_raw(START, NAME.len()));

    let child = fork();
    assert!(child >= 0);
    if child == 0 {
        // SAFETY: fork copied the mapped page and this child owns its mapping.
        unsafe { (START as *mut u8).write_volatile(42) };
        assert_eq!(0, munmap(START, PAGE));
        return 7;
    }
    assert_eq!(child, waitpid(child, &mut status));
    assert_eq!(7, status);
    // SAFETY: the parent still owns its original mapped page.
    assert_eq!(0xff, unsafe { (START as *const u8).read_volatile() });
    assert_eq!(0, munmap(START, 2 * PAGE));
    println!("CH5 spawn path, fork isolation and unmap passed");
    println!("Test set_priority OK!");
    0
}
