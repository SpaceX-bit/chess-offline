//! Небольшая встроенная дебютная книга. Тренер каждый раз выбирает из неё
//! случайную линию, поэтому партии начинаются по-разному.

use crate::board::{Board, Move};

/// (название, ходы в обычной нотации)
pub const OPENINGS: &[(&str, &str)] = &[
    ("Итальянская партия", "e4 e5 Nf3 Nc6 Bc4 Bc5 c3 Nf6 d4 exd4 cxd4 Bb4+"),
    ("Испанская партия", "e4 e5 Nf3 Nc6 Bb5 a6 Ba4 Nf6 O-O Be7 Re1 b5 Bb3 d6 c3 O-O"),
    ("Шотландская партия", "e4 e5 Nf3 Nc6 d4 exd4 Nxd4 Nf6 Nxc6 bxc6 e5 Qe7"),
    ("Русская партия", "e4 e5 Nf3 Nf6 Nxe5 d6 Nf3 Nxe4 d4 d5 Bd3 Nc6"),
    ("Защита Филидора", "e4 e5 Nf3 d6 d4 Nf6 Nc3 Nbd7 Bc4 Be7"),
    ("Сицилианская, Найдорф", "e4 c5 Nf3 d6 d4 cxd4 Nxd4 Nf6 Nc3 a6 Be2 e5"),
    ("Сицилианская, Дракон", "e4 c5 Nf3 d6 d4 cxd4 Nxd4 Nf6 Nc3 g6 Be3 Bg7 f3 O-O"),
    ("Сицилианская, Свешников", "e4 c5 Nf3 Nc6 d4 cxd4 Nxd4 Nf6 Nc3 e5 Ndb5 d6"),
    ("Французская защита", "e4 e6 d4 d5 Nc3 Nf6 Bg5 Be7 e5 Nfd7 Bxe7 Qxe7"),
    ("Французская, Тарраш", "e4 e6 d4 d5 Nd2 Nf6 e5 Nfd7 Bd3 c5 c3 Nc6"),
    ("Защита Каро-Канн", "e4 c6 d4 d5 Nc3 dxe4 Nxe4 Bf5 Ng3 Bg6 h4 h6"),
    ("Скандинавская защита", "e4 d5 exd5 Qxd5 Nc3 Qa5 d4 Nf6 Nf3 c6"),
    ("Защита Пирца", "e4 d6 d4 Nf6 Nc3 g6 Nf3 Bg7 Be2 O-O"),
    ("Ферзевый гамбит принятый", "d4 d5 c4 dxc4 Nf3 Nf6 e3 e6 Bxc4 c5 O-O a6"),
    ("Ферзевый гамбит отказанный", "d4 d5 c4 e6 Nc3 Nf6 Bg5 Be7 e3 O-O Nf3 h6 Bh4 b6"),
    ("Славянская защита", "d4 d5 c4 c6 Nf3 Nf6 Nc3 dxc4 a4 Bf5 e3 e6 Bxc4 Bb4"),
    ("Староиндийская защита", "d4 Nf6 c4 g6 Nc3 Bg7 e4 d6 Nf3 O-O Be2 e5 O-O Nc6"),
    ("Нимцо-индийская защита", "d4 Nf6 c4 e6 Nc3 Bb4 e3 O-O Bd3 d5 Nf3 c5 O-O Nc6"),
    ("Ферзевый индийский", "d4 Nf6 c4 e6 Nf3 b6 g3 Bb7 Bg2 Be7 O-O O-O"),
    ("Система Лондон", "d4 d5 Bf4 Nf6 e3 c5 c3 Nc6 Nd2 e6 Ngf3 Bd6"),
    ("Английское начало", "c4 e5 Nc3 Nf6 Nf3 Nc6 g3 d5 cxd5 Nxd5 Bg2 Nb6"),
    ("Начало Рети", "Nf3 d5 g3 Nf6 Bg2 c6 O-O Bg4 d3 Nbd7"),
    ("Венский гамбит", "e4 e5 Nc3 Nf6 f4 d5 fxe5 Nxe4 Nf3 Be7"),
    ("Защита Алехина", "e4 Nf6 e5 Nd5 d4 d6 Nf3 Bg4 Be2 e6 O-O Be7"),
    ("Голландская защита", "d4 f5 g3 Nf6 Bg2 e6 Nf3 Be7 O-O O-O c4 d6"),
];

/// Разбирает линию и возвращает последовательность ходов.
/// Возвращает None, если в записи ошибка (это ловят тесты).
pub fn parse_line(line: &str) -> Option<Vec<Move>> {
    let mut board = Board::start();
    let mut out = Vec::new();
    for token in line.split_whitespace() {
        let m = board.parse_move(token)?;
        out.push(m);
        board = board.make_move(m);
    }
    Some(out)
}

/// Все линии книги, которые начинаются с уже сыгранных ходов
/// и ещё не закончились. Возвращает (название, следующий ход).
pub fn next_book_moves(played: &[Move]) -> Vec<(&'static str, Move)> {
    let mut found = Vec::new();
    for (name, text) in OPENINGS {
        if let Some(line) = parse_line(text) {
            if line.len() > played.len() && line[..played.len()] == *played {
                found.push((*name, line[played.len()]));
            }
        }
    }
    found
}
