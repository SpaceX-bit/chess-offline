//! Шахматный движок: оценка позиции и поиск (negamax + альфа-бета).
//! Работает полностью локально, без интернета.

use crate::board::{file_of, rank_of, Board, Color, Kind, Move, Piece, Square};
use std::time::{Duration, Instant};

pub const MATE: i32 = 100_000;

pub fn piece_value(k: Kind) -> i32 {
    match k {
        Kind::Pawn => 100,
        Kind::Knight => 320,
        Kind::Bishop => 330,
        Kind::Rook => 500,
        Kind::Queen => 900,
        Kind::King => 0,
    }
}

// Таблицы с точки зрения белых, индекс 0 = a8 (верхний левый угол при взгляде на доску).
#[rustfmt::skip]
const PAWN_PST: [i32; 64] = [
     0,  0,  0,  0,  0,  0,  0,  0,
    50, 50, 50, 50, 50, 50, 50, 50,
    10, 10, 20, 30, 30, 20, 10, 10,
     5,  5, 10, 25, 25, 10,  5,  5,
     0,  0,  0, 20, 20,  0,  0,  0,
     5, -5,-10,  0,  0,-10, -5,  5,
     5, 10, 10,-20,-20, 10, 10,  5,
     0,  0,  0,  0,  0,  0,  0,  0,
];
#[rustfmt::skip]
const KNIGHT_PST: [i32; 64] = [
   -50,-40,-30,-30,-30,-30,-40,-50,
   -40,-20,  0,  0,  0,  0,-20,-40,
   -30,  0, 10, 15, 15, 10,  0,-30,
   -30,  5, 15, 20, 20, 15,  5,-30,
   -30,  0, 15, 20, 20, 15,  0,-30,
   -30,  5, 10, 15, 15, 10,  5,-30,
   -40,-20,  0,  5,  5,  0,-20,-40,
   -50,-40,-30,-30,-30,-30,-40,-50,
];
#[rustfmt::skip]
const BISHOP_PST: [i32; 64] = [
   -20,-10,-10,-10,-10,-10,-10,-20,
   -10,  0,  0,  0,  0,  0,  0,-10,
   -10,  0,  5, 10, 10,  5,  0,-10,
   -10,  5,  5, 10, 10,  5,  5,-10,
   -10,  0, 10, 10, 10, 10,  0,-10,
   -10, 10, 10, 10, 10, 10, 10,-10,
   -10,  5,  0,  0,  0,  0,  5,-10,
   -20,-10,-10,-10,-10,-10,-10,-20,
];
#[rustfmt::skip]
const ROOK_PST: [i32; 64] = [
     0,  0,  0,  0,  0,  0,  0,  0,
     5, 10, 10, 10, 10, 10, 10,  5,
    -5,  0,  0,  0,  0,  0,  0, -5,
    -5,  0,  0,  0,  0,  0,  0, -5,
    -5,  0,  0,  0,  0,  0,  0, -5,
    -5,  0,  0,  0,  0,  0,  0, -5,
    -5,  0,  0,  0,  0,  0,  0, -5,
     0,  0,  0,  5,  5,  0,  0,  0,
];
#[rustfmt::skip]
const QUEEN_PST: [i32; 64] = [
   -20,-10,-10, -5, -5,-10,-10,-20,
   -10,  0,  0,  0,  0,  0,  0,-10,
   -10,  0,  5,  5,  5,  5,  0,-10,
    -5,  0,  5,  5,  5,  5,  0, -5,
     0,  0,  5,  5,  5,  5,  0, -5,
   -10,  5,  5,  5,  5,  5,  0,-10,
   -10,  0,  5,  0,  0,  0,  0,-10,
   -20,-10,-10, -5, -5,-10,-10,-20,
];
#[rustfmt::skip]
const KING_MID_PST: [i32; 64] = [
   -30,-40,-40,-50,-50,-40,-40,-30,
   -30,-40,-40,-50,-50,-40,-40,-30,
   -30,-40,-40,-50,-50,-40,-40,-30,
   -30,-40,-40,-50,-50,-40,-40,-30,
   -20,-30,-30,-40,-40,-30,-30,-20,
   -10,-20,-20,-20,-20,-20,-20,-10,
    20, 20,  0,  0,  0,  0, 20, 20,
    20, 30, 10,  0,  0, 10, 30, 20,
];
#[rustfmt::skip]
const KING_END_PST: [i32; 64] = [
   -50,-40,-30,-20,-20,-30,-40,-50,
   -30,-20,-10,  0,  0,-10,-20,-30,
   -30,-10, 20, 30, 30, 20,-10,-30,
   -30,-10, 30, 40, 40, 30,-10,-30,
   -30,-10, 30, 40, 40, 30,-10,-30,
   -30,-10, 20, 30, 30, 20,-10,-30,
   -30,-30,  0,  0,  0,  0,-30,-30,
   -50,-30,-30,-30,-30,-30,-30,-50,
];

fn pst_index(s: Square, color: Color) -> usize {
    let f = file_of(s) as usize;
    let r = rank_of(s) as usize;
    // Для белых горизонталь 8 это строка 0 таблицы, для чёрных зеркально.
    let row = if color == Color::White { 7 - r } else { r };
    row * 8 + f
}

fn pst_value(p: Piece, s: Square, endgame: bool) -> i32 {
    let i = pst_index(s, p.color);
    match p.kind {
        Kind::Pawn => PAWN_PST[i],
        Kind::Knight => KNIGHT_PST[i],
        Kind::Bishop => BISHOP_PST[i],
        Kind::Rook => ROOK_PST[i],
        Kind::Queen => QUEEN_PST[i],
        Kind::King => {
            if endgame {
                KING_END_PST[i]
            } else {
                KING_MID_PST[i]
            }
        }
    }
}

/// Оценка в сотых пешки с точки зрения белых.
pub fn evaluate_white(board: &Board) -> i32 {
    let mut non_pawn_material = 0;
    for p in board.squares.iter().flatten() {
        if p.kind != Kind::Pawn && p.kind != Kind::King {
            non_pawn_material += piece_value(p.kind);
        }
    }
    let endgame = non_pawn_material <= 2600;
    let mut score = 0;
    for s in 0..64u8 {
        if let Some(p) = board.squares[s as usize] {
            let v = piece_value(p.kind) + pst_value(p, s, endgame);
            if p.color == Color::White {
                score += v;
            } else {
                score -= v;
            }
        }
    }
    score
}

fn evaluate_side(board: &Board) -> i32 {
    let w = evaluate_white(board);
    if board.side == Color::White {
        w
    } else {
        -w
    }
}

fn move_order_score(board: &Board, m: Move) -> i32 {
    let mut score = 0;
    if let Some(victim) = board.squares[m.to as usize] {
        let attacker = board.squares[m.from as usize].map(|p| piece_value(p.kind)).unwrap_or(0);
        score += 10 * piece_value(victim.kind) - attacker + 10_000;
    }
    if let Some(k) = m.promo {
        score += piece_value(k) + 9_000;
    }
    score
}

pub struct Searcher {
    pub nodes: u64,
    deadline: Option<Instant>,
    stopped: bool,
}

impl Searcher {
    pub fn new(time_limit: Option<Duration>) -> Searcher {
        Searcher { nodes: 0, deadline: time_limit.map(|d| Instant::now() + d), stopped: false }
    }

    fn check_time(&mut self) {
        if self.nodes & 2047 == 0 {
            if let Some(d) = self.deadline {
                if Instant::now() >= d {
                    self.stopped = true;
                }
            }
        }
    }

    fn quiesce(&mut self, board: &Board, mut alpha: i32, beta: i32) -> i32 {
        self.nodes += 1;
        self.check_time();
        if self.stopped {
            return 0;
        }
        let stand = evaluate_side(board);
        if stand >= beta {
            return beta;
        }
        if stand > alpha {
            alpha = stand;
        }
        let mut moves: Vec<Move> = board
            .legal_moves()
            .into_iter()
            .filter(|m| board.squares[m.to as usize].is_some() || m.promo.is_some())
            .collect();
        moves.sort_by_key(|&m| -move_order_score(board, m));
        for m in moves {
            let score = -self.quiesce(&board.make_move(m), -beta, -alpha);
            if self.stopped {
                return 0;
            }
            if score >= beta {
                return beta;
            }
            if score > alpha {
                alpha = score;
            }
        }
        alpha
    }

    fn negamax(&mut self, board: &Board, depth: u32, ply: i32, mut alpha: i32, beta: i32) -> i32 {
        self.nodes += 1;
        self.check_time();
        if self.stopped {
            return 0;
        }
        if board.halfmove >= 100 || board.insufficient_material() {
            return 0;
        }
        let mut moves = board.legal_moves();
        if moves.is_empty() {
            return if board.in_check() { -MATE + ply } else { 0 };
        }
        if depth == 0 {
            return self.quiesce(board, alpha, beta);
        }
        moves.sort_by_key(|&m| -move_order_score(board, m));
        let mut best = -MATE;
        for m in moves {
            let score = -self.negamax(&board.make_move(m), depth - 1, ply + 1, -beta, -alpha);
            if self.stopped {
                return 0;
            }
            if score > best {
                best = score;
            }
            if score > alpha {
                alpha = score;
            }
            if alpha >= beta {
                break;
            }
        }
        best
    }

    /// Оценивает каждый легальный ход на заданной глубине.
    /// Оценки с точки зрения стороны, которая ходит. Отсортировано от лучшего к худшему.
    /// Возвращает None, если время вышло раньше, чем удалось всё посчитать.
    pub fn score_moves(&mut self, board: &Board, depth: u32) -> Option<Vec<(Move, i32)>> {
        let mut moves = board.legal_moves();
        moves.sort_by_key(|&m| -move_order_score(board, m));
        let mut out = Vec::with_capacity(moves.len());
        for m in moves {
            // Окно полное: нужны точные оценки всех ходов, а не только лучшего.
            let score = -self.negamax(&board.make_move(m), depth.saturating_sub(1), 1, -MATE, MATE);
            if self.stopped {
                return None;
            }
            out.push((m, score));
        }
        out.sort_by_key(|&(_, s)| -s);
        Some(out)
    }
}

/// Оценки всех ходов с постепенным углублением: если время вышло,
/// возвращается результат последней полностью посчитанной глубины.
pub fn analyze(board: &Board, max_depth: u32, time_limit: Duration) -> Vec<(Move, i32)> {
    let start = Instant::now();
    let mut best: Vec<(Move, i32)> = Vec::new();
    for depth in 1..=max_depth.max(1) {
        let left = time_limit.saturating_sub(start.elapsed());
        if depth > 1 && left.is_zero() {
            break;
        }
        // Первая глубина считается всегда без ограничения, чтобы был хоть какой-то ответ.
        let limit = if depth == 1 { None } else { Some(left) };
        let mut searcher = Searcher::new(limit);
        match searcher.score_moves(board, depth) {
            Some(scores) => best = scores,
            None => break,
        }
    }
    best
}

pub fn best_move(board: &Board, depth: u32, time_limit: Duration) -> Option<(Move, i32)> {
    analyze(board, depth, time_limit).into_iter().next()
}

/// Оценка позиции в пешках с точки зрения белых (для разбора партии).
pub fn eval_for_white(board: &Board, depth: u32, time_limit: Duration) -> i32 {
    let moves = board.legal_moves();
    if moves.is_empty() {
        return if board.in_check() {
            if board.side == Color::White {
                -MATE
            } else {
                MATE
            }
        } else {
            0
        };
    }
    match best_move(board, depth, time_limit) {
        Some((_, s)) => {
            if board.side == Color::White {
                s
            } else {
                -s
            }
        }
        None => 0,
    }
}
