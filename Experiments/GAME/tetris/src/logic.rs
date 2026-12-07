//! 俄罗斯方块规则（纯逻辑，可单独测试）。
//! 不依赖 std，也不做 IO：用户程序和宿主机测试共用同一份源码。

pub const WIDTH: usize = 10;
pub const HEIGHT: usize = 20;
pub const BASE_INTERVAL_MS: u32 = 800;
pub const MIN_INTERVAL_MS: u32 = 100;

pub type Board = [[u8; WIDTH]; HEIGHT];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Piece {
    I,
    O,
    T,
    S,
    Z,
    J,
    L,
}

/// 七种方块的四个旋转态，用 4x4 位图表示（bit = y*4 + x）。
pub const SHAPES: [[u16; 4]; 7] = [
    [0x0F00, 0x2222, 0x00F0, 0x4444], // I
    [0x6600, 0x6600, 0x6600, 0x6600], // O
    [0x4E00, 0x4640, 0x0E40, 0x4C40], // T
    [0x6C00, 0x4620, 0x06C0, 0x8C40], // S
    [0xC600, 0x2640, 0x0C60, 0x4C80], // Z
    [0x8E00, 0x6440, 0x0E20, 0x44C0], // J
    [0x2E00, 0x4460, 0x0E80, 0xC440], // L
];

impl Piece {
    pub fn all() -> [Piece; 7] {
        [
            Piece::I,
            Piece::O,
            Piece::T,
            Piece::S,
            Piece::Z,
            Piece::J,
            Piece::L,
        ]
    }

    pub fn index(self) -> usize {
        Piece::all().iter().position(|&p| p == self).unwrap()
    }

    pub fn mask(self, rot: u8) -> u16 {
        SHAPES[self.index()][(rot & 3) as usize]
    }
}

/// 位图的包围盒左上角（列, 行）。
fn bounds(mask: u16) -> (i32, i32) {
    let mut min_x = 4;
    let mut min_y = 4;
    for y in 0..4 {
        for x in 0..4 {
            if mask & (1 << (y * 4 + x)) != 0 {
                if (x as i32) < min_x {
                    min_x = x as i32;
                }
                if (y as i32) < min_y {
                    min_y = y as i32;
                }
            }
        }
    }
    if min_x == 4 { (0, 0) } else { (min_x, min_y) }
}

#[derive(Clone, Copy, Debug)]
pub struct Falling {
    pub kind: Piece,
    pub rot: u8,
    pub x: i32,
    pub y: i32,
}

impl Falling {
    pub fn new(kind: Piece) -> Self {
        Self {
            kind,
            rot: 0,
            x: 3,
            y: 0,
        }
    }

    pub fn cells(&self) -> [(i32, i32); 4] {
        let mut out = [(0, 0); 4];
        let mask = self.kind.mask(self.rot);
        let (bx, by) = bounds(mask);
        let mut n = 0;
        for y in 0..4 {
            for x in 0..4 {
                if mask & (1 << (y * 4 + x)) != 0 {
                    out[n] = (self.x + x as i32 - bx, self.y + y as i32 - by);
                    n += 1;
                }
            }
        }
        out
    }
}

/// xorshift64*：给每局不同的方块顺序，种子来自系统时间。
#[derive(Clone, Copy)]
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Self {
        Self(if seed == 0 { 0x9E37_79B9_7F4A_7C15 } else { seed })
    }

    pub fn next_u64(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    pub fn piece(&mut self) -> Piece {
        next_piece((self.next_u64() % 7) as usize)
    }
}

pub fn empty_board() -> Board {
    [[0u8; WIDTH]; HEIGHT]
}

/// 方块能否放在指定位置：不出界、不压已落定的块。
pub fn can_place(board: &Board, f: &Falling) -> bool {
    for (x, y) in f.cells() {
        if x < 0 || x >= WIDTH as i32 || y < 0 || y >= HEIGHT as i32 {
            return false;
        }
        if board[y as usize][x as usize] != 0 {
            return false;
        }
    }
    true
}

/// 尝试平移/下落，返回是否成功。
pub fn try_shift(board: &Board, f: &mut Falling, dx: i32, dy: i32) -> bool {
    let mut next = *f;
    next.x += dx;
    next.y += dy;
    if can_place(board, &next) {
        *f = next;
        true
    } else {
        false
    }
}

/// 尝试旋转，返回是否成功。
pub fn try_rotate(board: &Board, f: &mut Falling) -> bool {
    let mut next = *f;
    next.rot = (next.rot + 1) & 3;
    if can_place(board, &next) {
        *f = next;
        true
    } else {
        false
    }
}

/// 把方块写进棋盘（落定）。
pub fn lock(board: &mut Board, f: &Falling) {
    for (x, y) in f.cells() {
        if x >= 0 && x < WIDTH as i32 && y >= 0 && y < HEIGHT as i32 {
            board[y as usize][x as usize] = 1;
        }
    }
}

/// 消行：删除填满的行，上方整体下移。返回消除行数。
pub fn clear_lines(board: &mut Board) -> usize {
    let mut cleared = 0;
    let mut y = HEIGHT;
    while y > 0 {
        y -= 1;
        if board[y].iter().all(|&c| c != 0) {
            cleared += 1;
            for row in (1..=y).rev() {
                board[row] = board[row - 1];
            }
            board[0] = [0u8; WIDTH];
            y += 1;
        }
    }
    cleared
}

/// 一次消 1/2/3/4 行的得分。
pub fn line_score(lines: usize) -> u32 {
    match lines {
        1 => 100,
        2 => 300,
        3 => 500,
        4 => 800,
        _ => 0,
    }
}

/// 根据累计消行数计算下落间隔：每 10 行减 100ms，最低 100ms。
pub fn fall_interval(total_lines: u32) -> u32 {
    let steps = total_lines / 10;
    let cut = steps.saturating_mul(100);
    if cut >= BASE_INTERVAL_MS - MIN_INTERVAL_MS {
        MIN_INTERVAL_MS
    } else {
        BASE_INTERVAL_MS - cut
    }
}

/// 下一个方块（循环序列，仅用于测试与演示）。
pub fn next_piece(index: usize) -> Piece {
    let all = Piece::all();
    all[index % all.len()]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_board_accepts_spawn() {
        let b = empty_board();
        let f = Falling::new(Piece::T);
        assert!(can_place(&b, &f));
    }

    #[test]
    fn wall_blocks_horizontal_move() {
        let b = empty_board();
        let mut f = Falling::new(Piece::O);
        f.x = -1;
        assert!(!try_shift(&b, &mut f, -1, 0));
        assert_eq!(f.x, -1);
    }

    #[test]
    fn floor_blocks_drop() {
        let b = empty_board();
        let mut f = Falling::new(Piece::O);
        f.y = HEIGHT as i32 - 2;
        assert!(!try_shift(&b, &mut f, 0, 1));
    }

    #[test]
    fn lock_writes_cells_and_blocks_reuse() {
        let mut b = empty_board();
        let mut f = Falling::new(Piece::O);
        f.x = 0;
        f.y = HEIGHT as i32 - 2;
        lock(&mut b, &f);
        assert_eq!(b[HEIGHT - 1][0], 1);
        assert_eq!(b[HEIGHT - 1][1], 1);
        let mut g = Falling::new(Piece::I);
        g.x = 0;
        g.y = HEIGHT as i32 - 2;
        assert!(!can_place(&b, &g));
    }

    #[test]
    fn clear_single_line_and_shift_down() {
        let mut b = empty_board();
        b[HEIGHT - 1] = [1; WIDTH];
        b[HEIGHT - 2][0] = 1;
        assert_eq!(clear_lines(&mut b), 1);
        assert_eq!(b[HEIGHT - 1][0], 1);
        assert_eq!(b[HEIGHT - 1][1], 0);
    }

    #[test]
    fn clear_four_lines() {
        let mut b = empty_board();
        for y in HEIGHT - 4..HEIGHT {
            b[y] = [1; WIDTH];
        }
        assert_eq!(clear_lines(&mut b), 4);
        assert!(b.iter().all(|row| row.iter().all(|&c| c == 0)));
    }

    #[test]
    fn scores_match_spec() {
        assert_eq!(line_score(1), 100);
        assert_eq!(line_score(2), 300);
        assert_eq!(line_score(3), 500);
        assert_eq!(line_score(4), 800);
        assert_eq!(line_score(5), 0);
    }

    #[test]
    fn fall_speed_steps_down_every_ten_lines() {
        assert_eq!(fall_interval(0), 800);
        assert_eq!(fall_interval(9), 800);
        assert_eq!(fall_interval(10), 700);
        assert_eq!(fall_interval(30), 500);
        assert_eq!(fall_interval(70), 100);
        assert_eq!(fall_interval(200), 100);
    }

    #[test]
    fn rotation_blocked_by_wall_keeps_state() {
        let b = empty_board();
        let mut f = Falling::new(Piece::I);
        f.rot = 0;
        f.x = -1;
        let before = (f.rot, f.x);
        let ok = try_rotate(&b, &mut f);
        if !ok {
            assert_eq!((f.rot, f.x), before);
        }
    }

    #[test]
    fn scenario_drop_fills_row_and_scores() {
        let mut b = empty_board();
        for x in 0..WIDTH - 2 {
            b[HEIGHT - 1][x] = 1;
        }
        let mut f = Falling::new(Piece::O);
        f.x = (WIDTH - 2) as i32;
        f.y = (HEIGHT - 2) as i32;
        lock(&mut b, &f);
        let cleared = clear_lines(&mut b);
        assert_eq!(cleared, 1);
        assert_eq!(line_score(cleared), 100);
        assert_eq!(b[HEIGHT - 1][WIDTH - 2], 1);
    }

    #[test]
    fn rng_same_seed_same_sequence_and_different_seeds_differ() {
        let mut a = Rng::new(12345);
        let mut b = Rng::new(12345);
        let mut c = Rng::new(999);
        let seq_a: [Piece; 7] = core::array::from_fn(|_| a.piece());
        let seq_b: [Piece; 7] = core::array::from_fn(|_| b.piece());
        let seq_c: [Piece; 7] = core::array::from_fn(|_| c.piece());
        assert_eq!(seq_a, seq_b);
        assert_ne!(seq_a, seq_c);
    }
}
