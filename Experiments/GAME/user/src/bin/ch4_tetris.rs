#![no_std]
#![no_main]

//! ch4 用户态俄罗斯方块：三批功能 + 每局随机顺序 + 演示模式。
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

fn draw(board: &Board, f: &Falling, score: u32, lines: u32, level: u32, over: bool, demo: bool) {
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
        "score={:<5} lines={:<4} level={:<3} drop={}ms{}\r\n",
        score,
        lines,
        level,
        fall_interval(lines),
        if demo { "  [DEMO]" } else { "" }
    );
    if over {
        let _ = write!(s, "*** GAME OVER ***  [R]restart [Q]quit\r\n");
    } else {
        let _ = write!(s, "[A]left [D]right [W]rotate [S]down [R]restart [T]demo [Q]quit\r\n");
    }
    write(1, s.as_bytes());
}

fn new_piece(rng: &mut Rng) -> Falling {
    let mut f = Falling::new(rng.piece());
    f.x = SPAWN_X;
    f
}

/// 演示场景：先给一个“差一格”的 4 行，再堆到顶上。
fn setup_demo(board: &mut Board, piece: &mut Falling) {
    *board = empty_board();
    for y in HEIGHT - 4..HEIGHT {
        for x in 0..WIDTH {
            if x != 3 {
                board[y][x] = 1;
            }
        }
    }
    *piece = Falling::new(Piece::I);
    piece.rot = 1;
    piece.x = 3;
    piece.y = 0;
}

fn fill_to_top(board: &mut Board, piece: &mut Falling) {
    *board = empty_board();
    for y in 0..3 {
        for x in 0..WIDTH {
            if x != 3 {
                board[y][x] = 1;
            }
        }
    }
    *piece = Falling::new(Piece::I);
    piece.rot = 1;
    piece.x = 3;
    piece.y = 0;
}

#[unsafe(no_mangle)]
extern "C" fn main() -> i32 {
    let mut rng = Rng::new(get_time() as u64 ^ 0x5DEE_CE66_D1CE);
    let mut board = empty_board();
    let mut piece = new_piece(&mut rng);
    let mut score: u32 = 0;
    let mut lines: u32 = 0;
    let mut level: u32 = 1;
    let mut over = false;
    let mut demo = false;
    let mut demo_stage = 0u8;
    let mut next_drop = get_time() as u64 + fall_interval(lines) as u64;

    write(1, b"\x1b[2J\x1b[?25l");
    draw(&board, &piece, score, lines, level, over, demo);

    loop {
        let mut buf = [0u8; 1];
        while read(0, &mut buf) == 1 {
            match buf[0] {
                b'q' | b'Q' => {
                    write(1, b"\x1b[2J\x1b[H\x1b[?25h");
                    return 0;
                }
                b't' | b'T' => {
                    demo = true;
                    demo_stage = 1;
                    score = 0;
                    lines = 90;
                    level = 10;
                    over = false;
                    setup_demo(&mut board, &mut piece);
                    next_drop = get_time() as u64 + fall_interval(lines) as u64;
                }
                b'r' | b'R' => {
                    rng = Rng::new(get_time() as u64 ^ 0x5DEE_CE66_D1CE);
                    board = empty_board();
                    score = 0;
                    lines = 0;
                    level = 1;
                    over = false;
                    demo = false;
                    demo_stage = 0;
                    piece = new_piece(&mut rng);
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
                        lock(&mut board, &piece);
                        let cleared = clear_lines(&mut board);
                        score += line_score(cleared);
                        lines += cleared as u32;
                        level = 1 + lines / 10;
                        if demo && demo_stage == 1 && cleared == 4 {
                            demo_stage = 2;
                            fill_to_top(&mut board, &mut piece);
                        } else {
                            piece = new_piece(&mut rng);
                            if !can_place(&board, &piece) || board[0].iter().any(|&c| c != 0) {
                                over = true;
                            }
                        }
                    }
                }
                _ => {}
            }
            draw(&board, &piece, score, lines, level, over, demo);
        }

        if !over {
            let now = get_time() as u64;
            if now >= next_drop {
                if !try_shift(&board, &mut piece, 0, 1) {
                    lock(&mut board, &piece);
                    let cleared = clear_lines(&mut board);
                    score += line_score(cleared);
                    lines += cleared as u32;
                    level = 1 + lines / 10;
                    if demo && demo_stage == 1 && cleared == 4 {
                        demo_stage = 2;
                        fill_to_top(&mut board, &mut piece);
                    } else {
                        piece = new_piece(&mut rng);
                        if !can_place(&board, &piece) || board[0].iter().any(|&c| c != 0) {
                            over = true;
                        }
                    }
                }
                next_drop = now + fall_interval(lines) as u64;
                draw(&board, &piece, score, lines, level, over, demo);
            }
        }

        sched_yield();
    }
}
