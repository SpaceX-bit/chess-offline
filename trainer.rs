//! Тренер-соперник. Каждая партия отличается: случайная дебютная линия,
//! случайный выбор среди равноценных ходов и свой «характер» в каждой партии.

use crate::board::{Board, Kind, Move};
use crate::engine::{self, piece_value};
use crate::game::Game;
use crate::openings;
use crate::rng::Rng;
use std::time::Duration;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Level {
    Beginner,
    Amateur,
    Club,
    Strong,
}

impl Level {
    pub const ALL: [Level; 4] = [Level::Beginner, Level::Amateur, Level::Club, Level::Strong];

    pub fn name_ru(self) -> &'static str {
        match self {
            Level::Beginner => "Новичок",
            Level::Amateur => "Любитель",
            Level::Club => "Опытный",
            Level::Strong => "Сильный",
        }
    }

    pub fn from_number(n: usize) -> Option<Level> {
        Level::ALL.get(n.wrapping_sub(1)).copied()
    }

    fn depth(self) -> u32 {
        match self {
            Level::Beginner => 1,
            Level::Amateur => 2,
            Level::Club => 3,
            Level::Strong => 4,
        }
    }

    fn time(self) -> Duration {
        match self {
            Level::Beginner => Duration::from_millis(150),
            Level::Amateur => Duration::from_millis(400),
            Level::Club => Duration::from_millis(900),
            Level::Strong => Duration::from_millis(1800),
        }
    }

    /// Насколько хуже лучшего хода (в сотых пешки) тренеру разрешено ходить.
    fn margin(self) -> i32 {
        match self {
            Level::Beginner => 220,
            Level::Amateur => 90,
            Level::Club => 35,
            Level::Strong => 10,
        }
    }

    /// Шанс, что тренер придерживается дебютной книги, пока она есть.
    fn book_chance(self) -> usize {
        match self {
            Level::Beginner => 40,
            Level::Amateur => 65,
            Level::Club => 85,
            Level::Strong => 95,
        }
    }
}

/// Характер тренера в конкретной партии.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Style {
    Balanced,
    Attacker,
    Defender,
    Trader,
}

impl Style {
    pub fn name_ru(self) -> &'static str {
        match self {
            Style::Balanced => "ровный",
            Style::Attacker => "атакующий",
            Style::Defender => "осторожный",
            Style::Trader => "любит разменивать фигуры",
        }
    }
}

#[derive(Clone)]
pub struct Trainer {
    pub level: Level,
    pub style: Style,
    rng: Rng,
    pub opening_name: Option<&'static str>,
}

impl Trainer {
    /// Тренер со случайным зерном: каждая партия другая.
    pub fn new(level: Level) -> Trainer {
        Trainer::with_rng(level, Rng::from_entropy())
    }

    /// Тренер с заданным зерном (для тестов).
    pub fn with_seed(level: Level, seed: u64) -> Trainer {
        Trainer::with_rng(level, Rng::new(seed))
    }

    fn with_rng(level: Level, mut rng: Rng) -> Trainer {
        let style = match rng.below(4) {
            0 => Style::Balanced,
            1 => Style::Attacker,
            2 => Style::Defender,
            _ => Style::Trader,
        };
        Trainer { level, style, rng, opening_name: None }
    }

    /// Небольшая добавка к оценке хода в зависимости от характера.
    fn style_bonus(&self, board: &Board, m: Move) -> i32 {
        let after = board.make_move(m);
        let capture = board.squares[m.to as usize].is_some();
        let gives_check = after.in_check();
        match self.style {
            Style::Balanced => 0,
            Style::Attacker => {
                (if gives_check { 12 } else { 0 })
                    + (if capture { 6 } else { 0 })
                    + (if board.squares[m.from as usize].map(|p| p.kind) == Some(Kind::Pawn) { 3 } else { 0 })
            }
            Style::Defender => {
                // Осторожность: не вылезать ферзём и не отдавать лишние фигуры под бой.
                let queen_early = board.squares[m.from as usize].map(|p| p.kind) == Some(Kind::Queen)
                    && board.fullmove < 8;
                if queen_early {
                    -10
                } else {
                    0
                }
            }
            Style::Trader => {
                if let Some(v) = board.squares[m.to as usize] {
                    let mine = board.squares[m.from as usize].map(|p| piece_value(p.kind)).unwrap_or(0);
                    if (piece_value(v.kind) - mine).abs() <= 30 {
                        14
                    } else {
                        4
                    }
                } else {
                    0
                }
            }
        }
    }

    /// Выбирает ход для стороны, которая сейчас ходит в `game`.
    pub fn choose_move(&mut self, game: &Game) -> Option<Move> {
        let board = &game.board;
        let legal = board.legal_moves();
        if legal.is_empty() {
            return None;
        }

        // 1. Дебютная книга: случайная линия среди подходящих.
        if game.moves.len() < 16 {
            let book = openings::next_book_moves(&game.moves);
            if !book.is_empty() && self.rng.below(100) < self.level.book_chance() {
                let (name, m) = book[self.rng.below(book.len())];
                if legal.contains(&m) {
                    self.opening_name = Some(name);
                    return Some(m);
                }
            }
        }

        // 2. Поиск: берём все ходы, не хуже лучшего больше чем на «допуск», и выбираем случайно.
        let scores = engine::analyze(board, self.level.depth(), self.level.time());
        if scores.is_empty() {
            return Some(legal[self.rng.below(legal.len())]);
        }
        let best = scores[0].1;

        // Мат в один-два хода берём всегда, чтобы не затягивать выигранную партию.
        if best >= engine::MATE - 10 {
            return Some(scores[0].0);
        }

        let margin = self.level.margin();
        let mut candidates: Vec<(Move, i32)> = scores
            .iter()
            .filter(|&&(_, s)| s >= best - margin)
            .map(|&(m, s)| (m, s + self.style_bonus(board, m)))
            .collect();
        candidates.sort_by_key(|&(_, s)| -s);

        // Лучшие по оценке ходы выбираются чаще, но не всегда.
        let pool = candidates.len().min(4);
        let weights: Vec<usize> = (0..pool).map(|i| pool - i + 1).collect();
        let total: usize = weights.iter().sum();
        let mut roll = self.rng.below(total);
        for (i, w) in weights.iter().enumerate() {
            if roll < *w {
                return Some(candidates[i].0);
            }
            roll -= *w;
        }
        Some(candidates[0].0)
    }
}
