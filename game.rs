//! Партия: история ходов, отмена хода, повторения, результат.

use crate::board::{Board, Color, Move, Status};

#[derive(Clone, Debug)]
pub struct Game {
    pub board: Board,
    /// Позиции до каждого сделанного хода.
    pub history: Vec<Board>,
    pub moves: Vec<Move>,
    pub san: Vec<String>,
    keys: Vec<u64>,
}

impl Game {
    pub fn new() -> Game {
        Game::from_board(Board::start())
    }

    pub fn from_board(board: Board) -> Game {
        Game { keys: vec![board.position_key()], board, history: Vec::new(), moves: Vec::new(), san: Vec::new() }
    }

    pub fn side(&self) -> Color {
        self.board.side
    }

    /// Делает ход, если он легален. Возвращает запись хода в SAN.
    pub fn play(&mut self, m: Move) -> Result<String, String> {
        if self.status().is_over() {
            return Err("Партия уже закончена".to_string());
        }
        if !self.board.legal_moves().contains(&m) {
            return Err(format!("Ход {} невозможен", m.to_uci()));
        }
        let san = self.board.to_san(m);
        self.history.push(self.board);
        self.board = self.board.make_move(m);
        self.keys.push(self.board.position_key());
        self.moves.push(m);
        self.san.push(san.clone());
        Ok(san)
    }

    /// Берёт ход обратно. Возвращает false, если откатывать нечего.
    pub fn undo(&mut self) -> bool {
        match self.history.pop() {
            Some(prev) => {
                self.board = prev;
                self.keys.pop();
                self.moves.pop();
                self.san.pop();
                true
            }
            None => false,
        }
    }

    pub fn repetitions(&self) -> usize {
        let last = *self.keys.last().expect("ключ стартовой позиции всегда есть");
        self.keys.iter().filter(|&&k| k == last).count()
    }

    pub fn status(&self) -> Status {
        let s = self.board.basic_status();
        if s != Status::Ongoing {
            return s;
        }
        if self.repetitions() >= 3 {
            return Status::DrawRepetition;
        }
        Status::Ongoing
    }

    /// Партия в виде строки "1. e4 e5 2. Nf3 ..." для показа и сохранения.
    pub fn pgn_moves(&self) -> String {
        let mut out = String::new();
        for (i, san) in self.san.iter().enumerate() {
            if i % 2 == 0 {
                if !out.is_empty() {
                    out.push(' ');
                }
                out.push_str(&format!("{}.", i / 2 + 1));
            }
            out.push(' ');
            out.push_str(san);
        }
        out
    }
}

impl Default for Game {
    fn default() -> Self {
        Game::new()
    }
}
