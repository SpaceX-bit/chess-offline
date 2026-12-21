//! Собственные фигуры Chess Offline. SVG вшиты прямо в программу,
//! поэтому для отрисовки не нужны ни интернет, ни внешние файлы.

use crate::board::{Color, Kind, Piece};

/// SVG-картинка фигуры (100x100).
pub fn svg(piece: Piece) -> &'static str {
    match (piece.color, piece.kind) {
        (Color::White, Kind::Pawn) => include_str!("../assets/pieces/wP.svg"),
        (Color::White, Kind::Knight) => include_str!("../assets/pieces/wN.svg"),
        (Color::White, Kind::Bishop) => include_str!("../assets/pieces/wB.svg"),
        (Color::White, Kind::Rook) => include_str!("../assets/pieces/wR.svg"),
        (Color::White, Kind::Queen) => include_str!("../assets/pieces/wQ.svg"),
        (Color::White, Kind::King) => include_str!("../assets/pieces/wK.svg"),
        (Color::Black, Kind::Pawn) => include_str!("../assets/pieces/bP.svg"),
        (Color::Black, Kind::Knight) => include_str!("../assets/pieces/bN.svg"),
        (Color::Black, Kind::Bishop) => include_str!("../assets/pieces/bB.svg"),
        (Color::Black, Kind::Rook) => include_str!("../assets/pieces/bR.svg"),
        (Color::Black, Kind::Queen) => include_str!("../assets/pieces/bQ.svg"),
        (Color::Black, Kind::King) => include_str!("../assets/pieces/bK.svg"),
    }
}

/// Символ для консоли.
pub fn glyph(piece: Piece) -> char {
    match (piece.color, piece.kind) {
        (Color::White, Kind::King) => '♔',
        (Color::White, Kind::Queen) => '♕',
        (Color::White, Kind::Rook) => '♖',
        (Color::White, Kind::Bishop) => '♗',
        (Color::White, Kind::Knight) => '♘',
        (Color::White, Kind::Pawn) => '♙',
        (Color::Black, Kind::King) => '♚',
        (Color::Black, Kind::Queen) => '♛',
        (Color::Black, Kind::Rook) => '♜',
        (Color::Black, Kind::Bishop) => '♝',
        (Color::Black, Kind::Knight) => '♞',
        (Color::Black, Kind::Pawn) => '♟',
    }
}
