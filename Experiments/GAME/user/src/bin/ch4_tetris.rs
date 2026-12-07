#![no_std]
#![no_main]

//! ch4 用户态俄罗斯方块（第 3 批）：速度递增、游戏结束、R 重开、Q 退出。
//! 规则实现见 ../../../tetris/src/logic.rs，与宿主机单元测试共用。

extern crate alloc;

#[path = "../../../tetris/src/logic.rs"]
mod logic;

use alloc::string::String;
use core::fmt::Write as _;
use logic::*;
use user_lib::{get_time, read, sched_yield, write};

const SPAWN_X: i32 = 3;

fn occupied(board: &Board, f: &Falling, x: usize, y: usize) -> bool {
    for (cx, cy) in f.cells() {
        if cx == x as i32 && cy == y as i32 {
            return true;
        }
    }
    board[y][x] != 0
}

fn draw(board: &Board, f: &Falling, score: u32, lines: u32, level: u32, over: bool) {
    let mut s = String::with_capacity(1500);
    let _ = write!(s, "\x1b[H+");
    for _ in 0..WIDTH {
        let _ = write!(s, "--");
    }
    let _ = write!(s, "+\r\n");
    for y in 0..HEIGHT {
        let mut row = String::with_capacity(WIDTH * 2);
        if over && y == HEIGHT / 2 {
            let _ = write!(row, "{:^width$}", "GAME OVER", width = WIDTH * 2);
        } else if over && y == HEIGHT / 2 + 1 {
            let _ = write!(row, "{:^width$}", "PRESS R", width = WIDTH * 2);
        } else {
            for x in 0..WIDTH {
                let _ = write!(row, "{}", if occupied(board, f, x, y) { "[]" } else { "  " });
            }
        }
        let _ = write!(s, "|{}|\r\n", row);
    }
    let _ = write!(s, "+");
    for _ in 0..WIDTH {
        let _ = write!(s, "--");
    }
    let _ = write!(s, "+\r\n");
    let _ = write!(
        s,
        "score={:<5} lines={:<4} level={:<3} drop={}ms\r\n",
        score,
        lines,
        level,
        fall_interval(lines)
    );
    if over {
        let _ = write!(s, "*** GAME OVER ***  [R]restart [Q]quit\r\n");
    } else {
        let _ = write!(s, "[A]left [D]right [W]rotate [S]down [R]restart [Q]quit\r\n");
    }
    write(1, s.as_bytes());
}

fn new_piece(index: usize) -> Falling {
    let mut f = Falling::new(next_piece(index));
    f.x = SPAWN_X;
    f
}

fn lock_and_next(board: &mut Board, piece: &Falling, index: &mut usize) -> (u32, u32) {
    lock(board, piece);
    let cleared = clear_lines(board);
    *index += 1;
    (line_score(cleared), cleared as u32)
}

#[unsafe(no_mangle)]
extern "C" fn main() -> i32 {
    let mut board = empty_board();
    let mut piece_index = 0usize;
    let mut piece = new_piece(piece_index);
    let mut score: u32 = 0;
    let mut lines: u32 = 0;
    let mut level: u32 = 1;
    let mut over = false;
    let mut next_drop = get_time() as u64 + fall_interval(lines) as u64;

    write(1, b"\x1b[2J\x1b[?25l");
    draw(&board, &piece, score, lines, level, over);

    loop {
        let mut buf = [0u8; 1];
        while read(0, &mut buf) == 1 {
            match buf[0] {
                b'q' | b'Q' => {
                    write(1, b"\x1b[2J\x1b[H\x1b[?25h");
                    return 0;
                }
                b'r' | b'R' => {
                    board = empty_board();
                    score = 0;
                    lines = 0;
                    level = 1;
                    over = false;
                    piece_index = 0;
                    piece = new_piece(piece_index);
                    next_drop = get_time() as u64 + fall_interval(lines) as u64;
                }
                _ if over => {}
                b'a' | b'A' => {
                    try_shift(&board, &mut piece, -1, 0);
                }
                b'd' | b'D' => {
                    try_shift(&board, &mut piece, 1, 0);
                }
                b'w' | b'W' => {
                    try_rotate(&board, &mut piece);
                }
                b's' | b'S' => {
                    if !try_shift(&board, &mut piece, 0, 1) {
                        let (sc, ln) = lock_and_next(&mut board, &piece, &mut piece_index);
                        score += sc;
                        lines += ln;
                        level = 1 + lines / 10;
                        piece = new_piece(piece_index);
                        if !can_place(&board, &piece) || board[0].iter().any(|&c| c != 0) {
                            over = true;
                        }
                    }
                }
                _ => {}
            }
            draw(&board, &piece, score, lines, level, over);
        }

        if !over {
            let now = get_time() as u64;
            if now >= next_drop {
                if !try_shift(&board, &mut piece, 0, 1) {
                    let (sc, ln) = lock_and_next(&mut board, &piece, &mut piece_index);
                    score += sc;
                    lines += ln;
                    level = 1 + lines / 10;
                    piece = new_piece(piece_index);
                    if !can_place(&board, &piece) || board[0].iter().any(|&c| c != 0) {
                        over = true;
                    }
                }
                next_drop = now + fall_interval(lines) as u64;
                draw(&board, &piece, score, lines, level, over);
            }
        }

        sched_yield();
    }
}
