//! Разбор партии и подсказки тренера: оценка каждого хода.

use crate::board::{Board, Color, Move};
use crate::engine::{self, MATE};
use crate::game::Game;
use std::time::Duration;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Quality {
    Best,
    Good,
    Inaccuracy,
    Mistake,
    Blunder,
}

impl Quality {
    pub fn from_loss(loss: i32) -> Quality {
        match loss {
            i32::MIN..=10 => Quality::Best,
            11..=50 => Quality::Good,
            51..=120 => Quality::Inaccuracy,
            121..=300 => Quality::Mistake,
            _ => Quality::Blunder,
        }
    }

    pub fn name_ru(self) -> &'static str {
        match self {
            Quality::Best => "лучший ход",
            Quality::Good => "хороший ход",
            Quality::Inaccuracy => "неточность",
            Quality::Mistake => "ошибка",
            Quality::Blunder => "зевок",
        }
    }

    pub fn mark(self) -> &'static str {
        match self {
            Quality::Best | Quality::Good => "",
            Quality::Inaccuracy => "?!",
            Quality::Mistake => "?",
            Quality::Blunder => "??",
        }
    }
}

#[derive(Clone, Debug)]
pub struct MoveReview {
    pub ply: usize,
    pub color: Color,
    pub san: String,
    pub best_san: String,
    pub loss: i32,
    pub quality: Quality,
    /// Оценка позиции после хода, в сотых пешки, с точки зрения белых.
    pub eval_after: i32,
}

#[derive(Clone, Debug)]
pub struct Review {
    pub moves: Vec<MoveReview>,
    pub accuracy_white: f64,
    pub accuracy_black: f64,
}

/// Оценка в «процентах точности»: чем больше потеря, тем ниже.
fn move_accuracy(loss: i32) -> f64 {
    let loss = loss.clamp(0, 1000) as f64;
    100.0 * (-loss / 250.0).exp()
}

/// Потеря хода относительно лучшего, ограниченная, чтобы мат не ломал среднее.
fn capped(score: i32) -> i32 {
    score.clamp(-1500, 1500)
}

/// Оценивает один ход в позиции: возвращает (потеря, лучший ход в SAN).
pub fn rate_move(board: &Board, played: Move, depth: u32, time: Duration) -> (i32, String) {
    let scores = engine::analyze(board, depth, time);
    if scores.is_empty() {
        return (0, String::new());
    }
    let best = scores[0];
    let played_score = scores.iter().find(|(m, _)| *m == played).map(|(_, s)| *s).unwrap_or(best.1);
    let loss = (capped(best.1) - capped(played_score)).max(0);
    (loss, board.to_san(best.0))
}

pub fn review_game(game: &Game, depth: u32, time_per_move: Duration) -> Review {
    let mut out = Vec::new();
    for (i, &m) in game.moves.iter().enumerate() {
        let before = &game.history[i];
        let color = before.side;
        let (loss, best_san) = rate_move(before, m, depth, time_per_move);
        let after = before.make_move(m);
        let eval_after = engine::eval_for_white(&after, depth.saturating_sub(1).max(1), time_per_move);
        out.push(MoveReview {
            ply: i,
            color,
            san: game.san[i].clone(),
            best_san,
            loss,
            quality: Quality::from_loss(loss),
            eval_after: eval_after.clamp(-MATE, MATE),
        });
    }
    let avg = |c: Color| -> f64 {
        let v: Vec<f64> = out.iter().filter(|r| r.color == c).map(|r| move_accuracy(r.loss)).collect();
        if v.is_empty() {
            100.0
        } else {
            v.iter().sum::<f64>() / v.len() as f64
        }
    };
    let accuracy_white = avg(Color::White);
    let accuracy_black = avg(Color::Black);
    Review { moves: out, accuracy_white, accuracy_black }
}

/// Короткая фраза тренера про ход игрока.
pub fn coach_comment(r: &MoveReview) -> Option<String> {
    match r.quality {
        // Хорошие ходы не комментируем: тренер подаёт голос, когда есть что исправить.
        Quality::Best | Quality::Good => None,
        Quality::Inaccuracy => Some(format!("Неточность. Лучше было {}.", r.best_san)),
        Quality::Mistake => Some(format!("Это ошибка. Сильнее было {}.", r.best_san)),
        Quality::Blunder => Some(format!(
            "Зевок! Нужно было сыграть {}. Можно взять ход обратно командой «назад».",
            r.best_san
        )),
    }
}

/// Строка-«график» преимущества для текстового вывода.
pub fn bar(eval_white: i32) -> String {
    let e = eval_white.clamp(-600, 600);
    let filled = ((e + 600) as f64 / 1200.0 * 20.0).round() as usize;
    let mut s = String::from("[");
    for i in 0..20 {
        s.push(if i < filled { '#' } else { '.' });
    }
    s.push(']');
    s
}
