#![no_std]
#![no_main]

//! 最小用户态演示：字符方块左右移动，计数持续变化。
//! A/D 移动，Q 退出。无需回车；无输入时 read 返回 -2，不会阻塞计数。

#[macro_use]
extern crate user_lib;

use user_lib::{get_time, print, read, sched_yield};

const W: usize = 24;

fn frame(x: usize, counter: u64) {
    let mut row = [b' '; W];
    row[x] = b'#';
    let block = core::str::from_utf8(&row).unwrap();
    print!("\x1b[H");
    print!("+------------------------+\r\n");
    print!("|                        |\r\n");
    print!("|{}|\r\n", block);
    print!("|                        |\r\n");
    print!("+------------------------+\r\n");
    print!("counter={:<8} pos={:<3}\r\n", counter, x);
    print!("[A] left  [D] right  [Q] quit\r\n");
}

#[unsafe(no_mangle)]
extern "C" fn main() -> i32 {
    let mut x = W / 2;
    let mut counter: u64 = 0;
    let mut last = get_time();

    print!("\x1b[2J");
    frame(x, counter);

    loop {
        let mut buf = [0u8; 1];
        if read(0, &mut buf) == 1 {
            match buf[0] {
                b'a' | b'A' => {
                    if x > 0 {
                        x -= 1;
                    }
                }
                b'd' | b'D' => {
                    if x + 1 < W {
                        x += 1;
                    }
                }
                b'q' | b'Q' => {
                    print!("\x1b[2J\x1b[H");
                    break;
                }
                _ => {}
            }
        }
        counter += 1;
        let now = get_time();
        if now - last >= 100 {
            last = now;
            frame(x, counter);
        }
        sched_yield();
    }
    0
}
