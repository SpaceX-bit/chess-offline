//! Доска, правила шахмат и генерация легальных ходов.

use std::fmt;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Color {
    White,
    Black,
}

impl Color {
    pub fn opposite(self) -> Color {
        match self {
            Color::White => Color::Black,
            Color::Black => Color::White,
        }
    }

    pub fn name_ru(self) -> &'static str {
        match self {
            Color::White => "белыми",
            Color::Black => "чёрными",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Kind {
    Pawn,
    Knight,
    Bishop,
    Rook,
    Queen,
    King,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub struct Piece {
    pub color: Color,
    pub kind: Kind,
}

impl Piece {
    pub fn new(color: Color, kind: Kind) -> Piece {
        Piece { color, kind }
    }

    /// Буква как в FEN: заглавная у белых, строчная у чёрных.
    pub fn to_char(self) -> char {
        let c = match self.kind {
            Kind::Pawn => 'p',
            Kind::Knight => 'n',
            Kind::Bishop => 'b',
            Kind::Rook => 'r',
            Kind::Queen => 'q',
            Kind::King => 'k',
        };
        if self.color == Color::White {
            c.to_ascii_uppercase()
        } else {
            c
        }
    }

    pub fn from_char(c: char) -> Option<Piece> {
        let color = if c.is_ascii_uppercase() { Color::White } else { Color::Black };
        let kind = match c.to_ascii_lowercase() {
            'p' => Kind::Pawn,
            'n' => Kind::Knight,
            'b' => Kind::Bishop,
            'r' => Kind::Rook,
            'q' => Kind::Queen,
            'k' => Kind::King,
            _ => return None,
        };
        Some(Piece { color, kind })
    }
}

/// Номер поля: a1 = 0, b1 = 1, ..., h1 = 7, a2 = 8, ..., h8 = 63.
pub type Square = u8;

pub fn file_of(s: Square) -> u8 {
    s % 8
}

pub fn rank_of(s: Square) -> u8 {
    s / 8
}

pub fn square_name(s: Square) -> String {
    format!("{}{}", (b'a' + file_of(s)) as char, rank_of(s) + 1)
}

pub fn parse_square(t: &str) -> Option<Square> {
    let b = t.as_bytes();
    if b.len() != 2 {
        return None;
    }
    let f = b[0].wrapping_sub(b'a');
    let r = b[1].wrapping_sub(b'1');
    if f < 8 && r < 8 {
        Some(r * 8 + f)
    } else {
        None
    }
}

fn on_board(f: i8, r: i8) -> Option<Square> {
    if (0..8).contains(&f) && (0..8).contains(&r) {
        Some((r * 8 + f) as u8)
    } else {
        None
    }
}

fn promo_char(k: Kind) -> char {
    match k {
        Kind::Knight => 'n',
        Kind::Bishop => 'b',
        Kind::Rook => 'r',
        _ => 'q',
    }
}

fn promo_kind(c: char) -> Option<Kind> {
    match c.to_ascii_lowercase() {
        'n' => Some(Kind::Knight),
        'b' => Some(Kind::Bishop),
        'r' => Some(Kind::Rook),
        'q' => Some(Kind::Queen),
        _ => None,
    }
}

/// Ход. Рокировка записывается как ход короля на две клетки,
/// взятие на проходе: пешка ходит по диагонали на пустое поле.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub struct Move {
    pub from: Square,
    pub to: Square,
    pub promo: Option<Kind>,
}

impl Move {
    pub fn new(from: Square, to: Square) -> Move {
        Move { from, to, promo: None }
    }

    pub fn to_uci(&self) -> String {
        let mut s = format!("{}{}", square_name(self.from), square_name(self.to));
        if let Some(k) = self.promo {
            s.push(promo_char(k));
        }
        s
    }

    /// Разбирает запись вида "e2e4" или "e7e8q" (без проверки легальности).
    pub fn from_uci(t: &str) -> Option<Move> {
        if !t.is_ascii() || (t.len() != 4 && t.len() != 5) {
            return None;
        }
        let from = parse_square(&t[0..2])?;
        let to = parse_square(&t[2..4])?;
        let promo = if t.len() == 5 {
            Some(promo_kind(t.as_bytes()[4] as char)?)
        } else {
            None
        };
        Some(Move { from, to, promo })
    }
}

pub const CASTLE_WK: u8 = 1;
pub const CASTLE_WQ: u8 = 2;
pub const CASTLE_BK: u8 = 4;
pub const CASTLE_BQ: u8 = 8;

pub const START_FEN: &str = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";

const KNIGHT_OFFSETS: [(i8, i8); 8] =
    [(1, 2), (2, 1), (2, -1), (1, -2), (-1, -2), (-2, -1), (-2, 1), (-1, 2)];
const KING_OFFSETS: [(i8, i8); 8] =
    [(1, 0), (1, 1), (0, 1), (-1, 1), (-1, 0), (-1, -1), (0, -1), (1, -1)];
const ROOK_DIRS: [(i8, i8); 4] = [(1, 0), (-1, 0), (0, 1), (0, -1)];
const BISHOP_DIRS: [(i8, i8); 4] = [(1, 1), (1, -1), (-1, 1), (-1, -1)];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Status {
    Ongoing,
    Checkmate { winner: Color },
    Stalemate,
    DrawFiftyMoves,
    DrawInsufficientMaterial,
    DrawRepetition,
}

impl Status {
    pub fn is_over(self) -> bool {
        self != Status::Ongoing
    }

    pub fn describe_ru(self) -> String {
        match self {
            Status::Ongoing => "Партия продолжается".to_string(),
            Status::Checkmate { winner } => format!(
                "Мат! Победили {}.",
                if winner == Color::White { "белые" } else { "чёрные" }
            ),
            Status::Stalemate => "Пат. Ничья.".to_string(),
            Status::DrawFiftyMoves => "Ничья по правилу 50 ходов.".to_string(),
            Status::DrawInsufficientMaterial => "Ничья: не хватает фигур для мата.".to_string(),
            Status::DrawRepetition => "Ничья: трёхкратное повторение позиции.".to_string(),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Board {
    pub squares: [Option<Piece>; 64],
    pub side: Color,
    pub castling: u8,
    pub ep: Option<Square>,
    pub halfmove: u32,
    pub fullmove: u32,
}

impl Board {
    pub fn start() -> Board {
        Board::from_fen(START_FEN).expect("стартовая позиция корректна")
    }

    pub fn from_fen(fen: &str) -> Result<Board, String> {
        let parts: Vec<&str> = fen.split_whitespace().collect();
        if parts.len() < 4 {
            return Err("В FEN должно быть минимум 4 поля".to_string());
        }
        let rows: Vec<&str> = parts[0].split('/').collect();
        if rows.len() != 8 {
            return Err("В FEN должно быть 8 горизонталей".to_string());
        }
        let mut squares = [None; 64];
        for (i, row) in rows.iter().enumerate() {
            let rank = 7 - i as u32;
            let mut file: u32 = 0;
            for c in row.chars() {
                if let Some(d) = c.to_digit(10) {
                    if d == 0 || d > 8 {
                        return Err(format!("Неверная цифра в FEN: {}", c));
                    }
                    file += d;
                } else {
                    let p = Piece::from_char(c).ok_or_else(|| format!("Неизвестная фигура в FEN: {}", c))?;
                    if file >= 8 {
                        return Err("Слишком длинная горизонталь в FEN".to_string());
                    }
                    squares[(rank * 8 + file) as usize] = Some(p);
                    file += 1;
                }
            }
            if file != 8 {
                return Err("Горизонталь в FEN должна занимать 8 полей".to_string());
            }
        }
        let side = match parts[1] {
            "w" => Color::White,
            "b" => Color::Black,
            _ => return Err("Очередь хода в FEN должна быть w или b".to_string()),
        };
        let mut castling = 0;
        for c in parts[2].chars() {
            match c {
                'K' => castling |= CASTLE_WK,
                'Q' => castling |= CASTLE_WQ,
                'k' => castling |= CASTLE_BK,
                'q' => castling |= CASTLE_BQ,
                '-' => {}
                _ => return Err(format!("Неверное право рокировки: {}", c)),
            }
        }
        let ep = if parts[3] == "-" {
            None
        } else {
            Some(parse_square(parts[3]).ok_or("Неверное поле для взятия на проходе")?)
        };
        let halfmove = parts.get(4).and_then(|s| s.parse().ok()).unwrap_or(0);
        let fullmove = parts.get(5).and_then(|s| s.parse().ok()).unwrap_or(1);
        let board = Board { squares, side, castling, ep, halfmove, fullmove };
        for color in [Color::White, Color::Black] {
            let kings = board
                .squares
                .iter()
                .filter(|p| **p == Some(Piece::new(color, Kind::King)))
                .count();
            if kings != 1 {
                return Err("У каждой стороны должен быть ровно один король".to_string());
            }
        }
        Ok(board)
    }

    pub fn to_fen(&self) -> String {
        let mut out = String::new();
        for rank in (0..8).rev() {
            let mut empty = 0;
            for file in 0..8 {
                match self.squares[rank * 8 + file] {
                    None => empty += 1,
                    Some(p) => {
                        if empty > 0 {
                            out.push_str(&empty.to_string());
                            empty = 0;
                        }
                        out.push(p.to_char());
                    }
                }
            }
            if empty > 0 {
                out.push_str(&empty.to_string());
            }
            if rank > 0 {
                out.push('/');
            }
        }
        out.push(' ');
        out.push(if self.side == Color::White { 'w' } else { 'b' });
        out.push(' ');
        if self.castling == 0 {
            out.push('-');
        } else {
            if self.castling & CASTLE_WK != 0 {
                out.push('K');
            }
            if self.castling & CASTLE_WQ != 0 {
                out.push('Q');
            }
            if self.castling & CASTLE_BK != 0 {
                out.push('k');
            }
            if self.castling & CASTLE_BQ != 0 {
                out.push('q');
            }
        }
        out.push(' ');
        match self.ep {
            Some(e) => out.push_str(&square_name(e)),
            None => out.push('-'),
        }
        out.push_str(&format!(" {} {}", self.halfmove, self.fullmove));
        out
    }

    pub fn piece_at(&self, s: Square) -> Option<Piece> {
        self.squares[s as usize]
    }

    pub fn king_square(&self, color: Color) -> Option<Square> {
        (0..64u8).find(|&s| self.squares[s as usize] == Some(Piece::new(color, Kind::King)))
    }

    /// Бьёт ли сторона `by` по полю `target`.
    pub fn is_attacked(&self, target: Square, by: Color) -> bool {
        let tf = file_of(target) as i8;
        let tr = rank_of(target) as i8;

        // Пешки: белая пешка бьёт вверх по диагонали, значит стоит ниже цели.
        let pawn_rank = if by == Color::White { tr - 1 } else { tr + 1 };
        for df in [-1i8, 1] {
            if let Some(s) = on_board(tf + df, pawn_rank) {
                if self.squares[s as usize] == Some(Piece::new(by, Kind::Pawn)) {
                    return true;
                }
            }
        }
        for &(df, dr) in &KNIGHT_OFFSETS {
            if let Some(s) = on_board(tf + df, tr + dr) {
                if self.squares[s as usize] == Some(Piece::new(by, Kind::Knight)) {
                    return true;
                }
            }
        }
        for &(df, dr) in &KING_OFFSETS {
            if let Some(s) = on_board(tf + df, tr + dr) {
                if self.squares[s as usize] == Some(Piece::new(by, Kind::King)) {
                    return true;
                }
            }
        }
        for &(df, dr) in &ROOK_DIRS {
            let (mut f, mut r) = (tf + df, tr + dr);
            while let Some(s) = on_board(f, r) {
                if let Some(p) = self.squares[s as usize] {
                    if p.color == by && (p.kind == Kind::Rook || p.kind == Kind::Queen) {
                        return true;
                    }
                    break;
                }
                f += df;
                r += dr;
            }
        }
        for &(df, dr) in &BISHOP_DIRS {
            let (mut f, mut r) = (tf + df, tr + dr);
            while let Some(s) = on_board(f, r) {
                if let Some(p) = self.squares[s as usize] {
                    if p.color == by && (p.kind == Kind::Bishop || p.kind == Kind::Queen) {
                        return true;
                    }
                    break;
                }
                f += df;
                r += dr;
            }
        }
        false
    }

    pub fn king_attacked(&self, color: Color) -> bool {
        match self.king_square(color) {
            Some(k) => self.is_attacked(k, color.opposite()),
            None => false,
        }
    }

    /// Стоит ли шах стороне, которая ходит.
    pub fn in_check(&self) -> bool {
        self.king_attacked(self.side)
    }

    fn push_pawn_move(out: &mut Vec<Move>, from: Square, to: Square, promo_rank: i8) {
        if rank_of(to) as i8 == promo_rank {
            for k in [Kind::Queen, Kind::Rook, Kind::Bishop, Kind::Knight] {
                out.push(Move { from, to, promo: Some(k) });
            }
        } else {
            out.push(Move { from, to, promo: None });
        }
    }

    /// Ходы без проверки, не оставляет ли ход короля под шахом.
    pub fn pseudo_legal_moves(&self, out: &mut Vec<Move>) {
        let us = self.side;
        for s in 0..64u8 {
            let piece = match self.squares[s as usize] {
                Some(p) if p.color == us => p,
                _ => continue,
            };
            let f = file_of(s) as i8;
            let r = rank_of(s) as i8;
            match piece.kind {
                Kind::Pawn => {
                    let dir: i8 = if us == Color::White { 1 } else { -1 };
                    let start_rank: i8 = if us == Color::White { 1 } else { 6 };
                    let promo_rank: i8 = if us == Color::White { 7 } else { 0 };
                    if let Some(t) = on_board(f, r + dir) {
                        if self.squares[t as usize].is_none() {
                            Board::push_pawn_move(out, s, t, promo_rank);
                            if r == start_rank {
                                if let Some(t2) = on_board(f, r + 2 * dir) {
                                    if self.squares[t2 as usize].is_none() {
                                        out.push(Move { from: s, to: t2, promo: None });
                                    }
                                }
                            }
                        }
                    }
                    for df in [-1i8, 1] {
                        if let Some(t) = on_board(f + df, r + dir) {
                            match self.squares[t as usize] {
                                Some(q) if q.color != us => {
                                    Board::push_pawn_move(out, s, t, promo_rank)
                                }
                                None if Some(t) == self.ep => {
                                    out.push(Move { from: s, to: t, promo: None })
                                }
                                _ => {}
                            }
                        }
                    }
                }
                Kind::Knight => {
                    for &(df, dr) in &KNIGHT_OFFSETS {
                        if let Some(t) = on_board(f + df, r + dr) {
                            match self.squares[t as usize] {
                                Some(q) if q.color == us => {}
                                _ => out.push(Move { from: s, to: t, promo: None }),
                            }
                        }
                    }
                }
                Kind::King => {
                    for &(df, dr) in &KING_OFFSETS {
                        if let Some(t) = on_board(f + df, r + dr) {
                            match self.squares[t as usize] {
                                Some(q) if q.color == us => {}
                                _ => out.push(Move { from: s, to: t, promo: None }),
                            }
                        }
                    }
                    self.castling_moves(s, out);
                }
                Kind::Bishop | Kind::Rook | Kind::Queen => {
                    let dirs: &[(i8, i8)] = match piece.kind {
                        Kind::Bishop => &BISHOP_DIRS,
                        Kind::Rook => &ROOK_DIRS,
                        _ => &KING_OFFSETS,
                    };
                    for &(df, dr) in dirs {
                        let (mut nf, mut nr) = (f + df, r + dr);
                        while let Some(t) = on_board(nf, nr) {
                            match self.squares[t as usize] {
                                None => out.push(Move { from: s, to: t, promo: None }),
                                Some(q) => {
                                    if q.color != us {
                                        out.push(Move { from: s, to: t, promo: None });
                                    }
                                    break;
                                }
                            }
                            nf += df;
                            nr += dr;
                        }
                    }
                }
            }
        }
    }

    fn castling_moves(&self, s: Square, out: &mut Vec<Move>) {
        let us = self.side;
        let (home, k_flag, q_flag, enemy) = if us == Color::White {
            (4u8, CASTLE_WK, CASTLE_WQ, Color::Black)
        } else {
            (60u8, CASTLE_BK, CASTLE_BQ, Color::White)
        };
        if s != home {
            return;
        }
        let rook = Some(Piece::new(us, Kind::Rook));
        let sq = |d: i8| (home as i8 + d) as usize;
        if self.castling & k_flag != 0
            && self.squares[sq(1)].is_none()
            && self.squares[sq(2)].is_none()
            && self.squares[sq(3)] == rook
            && !self.is_attacked(home, enemy)
            && !self.is_attacked(home + 1, enemy)
            && !self.is_attacked(home + 2, enemy)
        {
            out.push(Move { from: home, to: home + 2, promo: None });
        }
        if self.castling & q_flag != 0
            && self.squares[sq(-1)].is_none()
            && self.squares[sq(-2)].is_none()
            && self.squares[sq(-3)].is_none()
            && self.squares[sq(-4)] == rook
            && !self.is_attacked(home, enemy)
            && !self.is_attacked(home - 1, enemy)
            && !self.is_attacked(home - 2, enemy)
        {
            out.push(Move { from: home, to: home - 2, promo: None });
        }
    }

    /// Делает ход и возвращает новую позицию (текущая не меняется).
    pub fn make_move(&self, m: Move) -> Board {
        let mut b = *self;
        let us = self.side;
        let piece = b.squares[m.from as usize].expect("на поле откуда ходят должна стоять фигура");
        let captured = b.squares[m.to as usize];

        b.squares[m.from as usize] = None;

        // Взятие на проходе: пешка ушла по диагонали на пустое поле.
        if piece.kind == Kind::Pawn && captured.is_none() && file_of(m.from) != file_of(m.to) {
            let victim = rank_of(m.from) * 8 + file_of(m.to);
            b.squares[victim as usize] = None;
        }

        b.squares[m.to as usize] = Some(match m.promo {
            Some(k) => Piece::new(us, k),
            None => piece,
        });

        // Рокировка: король прошёл две клетки, переставляем ладью.
        if piece.kind == Kind::King && (m.to as i8 - m.from as i8).abs() == 2 {
            let (rook_from, rook_to) = if m.to > m.from {
                (m.from + 3, m.from + 1)
            } else {
                (m.from - 4, m.from - 1)
            };
            b.squares[rook_to as usize] = b.squares[rook_from as usize];
            b.squares[rook_from as usize] = None;
        }

        if piece.kind == Kind::King {
            b.castling &= if us == Color::White {
                !(CASTLE_WK | CASTLE_WQ)
            } else {
                !(CASTLE_BK | CASTLE_BQ)
            };
        }
        for s in [m.from, m.to] {
            match s {
                0 => b.castling &= !CASTLE_WQ,
                7 => b.castling &= !CASTLE_WK,
                56 => b.castling &= !CASTLE_BQ,
                63 => b.castling &= !CASTLE_BK,
                _ => {}
            }
        }

        b.ep = if piece.kind == Kind::Pawn && (m.to as i8 - m.from as i8).abs() == 16 {
            Some((m.from + m.to) / 2)
        } else {
            None
        };

        if piece.kind == Kind::Pawn || captured.is_some() {
            b.halfmove = 0;
        } else {
            b.halfmove += 1;
        }
        if us == Color::Black {
            b.fullmove += 1;
        }
        b.side = us.opposite();
        b
    }

    /// Все легальные ходы для стороны, которая ходит.
    pub fn legal_moves(&self) -> Vec<Move> {
        let mut pseudo = Vec::with_capacity(48);
        self.pseudo_legal_moves(&mut pseudo);
        let us = self.side;
        pseudo
            .into_iter()
            .filter(|&m| !self.make_move(m).king_attacked(us))
            .collect()
    }

    /// Разбирает запись UCI ("e2e4") и возвращает ход, только если он легален.
    pub fn parse_uci(&self, text: &str) -> Option<Move> {
        let m = Move::from_uci(text.trim())?;
        self.legal_moves().into_iter().find(|&l| l == m)
    }

    /// Принимает и UCI ("g1f3"), и обычную запись ("Nf3", "O-O", "exd5", "e8=Q").
    pub fn parse_move(&self, text: &str) -> Option<Move> {
        let text = text.trim();
        if let Some(m) = self.parse_uci(text) {
            return Some(m);
        }
        let clean = |s: &str| -> String {
            s.trim_end_matches(|c| c == '+' || c == '#' || c == '!' || c == '?')
                .replace('0', "O")
                .replace('=', "")
                .to_string()
        };
        let want = clean(text);
        if want.is_empty() {
            return None;
        }
        self.legal_moves()
            .into_iter()
            .find(|&m| clean(&self.to_san(m)).replace('=', "") == want)
    }

    /// Запись хода в обычной шахматной нотации (SAN), например "Nf3" или "exd5+".
    pub fn to_san(&self, m: Move) -> String {
        let piece = match self.squares[m.from as usize] {
            Some(p) => p,
            None => return m.to_uci(),
        };
        let mut s = String::new();
        let is_castle =
            piece.kind == Kind::King && (file_of(m.from) as i8 - file_of(m.to) as i8).abs() == 2;
        if is_castle {
            s.push_str(if m.to > m.from { "O-O" } else { "O-O-O" });
        } else {
            let capture = self.squares[m.to as usize].is_some()
                || (piece.kind == Kind::Pawn && file_of(m.from) != file_of(m.to));
            if piece.kind == Kind::Pawn {
                if capture {
                    s.push((b'a' + file_of(m.from)) as char);
                }
            } else {
                s.push(match piece.kind {
                    Kind::Knight => 'N',
                    Kind::Bishop => 'B',
                    Kind::Rook => 'R',
                    Kind::Queen => 'Q',
                    _ => 'K',
                });
                let others: Vec<Move> = self
                    .legal_moves()
                    .into_iter()
                    .filter(|o| {
                        o.to == m.to
                            && o.from != m.from
                            && self.squares[o.from as usize].map(|p| p.kind) == Some(piece.kind)
                    })
                    .collect();
                if !others.is_empty() {
                    let same_file = others.iter().any(|o| file_of(o.from) == file_of(m.from));
                    let same_rank = others.iter().any(|o| rank_of(o.from) == rank_of(m.from));
                    if !same_file {
                        s.push((b'a' + file_of(m.from)) as char);
                    } else if !same_rank {
                        s.push((b'1' + rank_of(m.from)) as char);
                    } else {
                        s.push_str(&square_name(m.from));
                    }
                }
            }
            if capture {
                s.push('x');
            }
            s.push_str(&square_name(m.to));
            if let Some(k) = m.promo {
                s.push('=');
                s.push(promo_char(k).to_ascii_uppercase());
            }
        }
        let after = self.make_move(m);
        if after.in_check() {
            s.push(if after.legal_moves().is_empty() { '#' } else { '+' });
        }
        s
    }

    /// Не хватает ли фигур, чтобы поставить мат.
    pub fn insufficient_material(&self) -> bool {
        let mut minors: Vec<(Kind, Square)> = Vec::new();
        for s in 0..64u8 {
            if let Some(p) = self.squares[s as usize] {
                match p.kind {
                    Kind::Pawn | Kind::Rook | Kind::Queen => return false,
                    Kind::Knight | Kind::Bishop => minors.push((p.kind, s)),
                    Kind::King => {}
                }
            }
        }
        if minors.len() <= 1 {
            return true;
        }
        // Только слоны одного цвета полей: мат невозможен.
        let square_color = |s: Square| (file_of(s) + rank_of(s)) % 2;
        minors.iter().all(|(k, _)| *k == Kind::Bishop)
            && minors.iter().all(|(_, s)| square_color(*s) == square_color(minors[0].1))
    }

    /// Состояние партии без учёта повторений (их считает `Game`).
    pub fn basic_status(&self) -> Status {
        if self.legal_moves().is_empty() {
            return if self.in_check() {
                Status::Checkmate { winner: self.side.opposite() }
            } else {
                Status::Stalemate
            };
        }
        if self.halfmove >= 100 {
            return Status::DrawFiftyMoves;
        }
        if self.insufficient_material() {
            return Status::DrawInsufficientMaterial;
        }
        Status::Ongoing
    }

    fn ep_capturable(&self, e: Square) -> bool {
        let f = file_of(e) as i8;
        let r = rank_of(e) as i8;
        let pawn_rank = if self.side == Color::White { r - 1 } else { r + 1 };
        [-1i8, 1].iter().any(|&df| {
            on_board(f + df, pawn_rank)
                .map_or(false, |s| self.squares[s as usize] == Some(Piece::new(self.side, Kind::Pawn)))
        })
    }

    /// Хэш позиции для поиска повторений.
    pub fn position_key(&self) -> u64 {
        let mut h: u64 = 0xcbf2_9ce4_8422_2325;
        let mut feed = |v: u64| {
            h ^= v;
            h = h.wrapping_mul(0x0000_0100_0000_01b3);
        };
        for s in 0..64 {
            let v = match self.squares[s] {
                None => 0,
                Some(p) => 1 + p.color as u64 * 6 + p.kind as u64,
            };
            feed(v);
        }
        feed(self.side as u64 + 100);
        feed(self.castling as u64 + 200);
        let ep = self
            .ep
            .filter(|&e| self.ep_capturable(e))
            .map(|e| e as u64 + 1)
            .unwrap_or(0);
        feed(ep + 300);
        h
    }

    /// Число позиций на заданной глубине: так проверяют правильность генератора ходов.
    pub fn perft(&self, depth: u32) -> u64 {
        if depth == 0 {
            return 1;
        }
        let moves = self.legal_moves();
        if depth == 1 {
            return moves.len() as u64;
        }
        moves.iter().map(|&m| self.make_move(m).perft(depth - 1)).sum()
    }
}

impl fmt::Display for Board {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for rank in (0..8).rev() {
            write!(f, "{} ", rank + 1)?;
            for file in 0..8 {
                let c = self.squares[rank * 8 + file].map(|p| p.to_char()).unwrap_or('.');
                write!(f, "{} ", c)?;
            }
            writeln!(f)?;
        }
        writeln!(f, "  a b c d e f g h")
    }
}
