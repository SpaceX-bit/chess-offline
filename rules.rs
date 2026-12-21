use chess_offline::board::{Board, Status};
use chess_offline::game::Game;
use chess_offline::openings;

// Эталонные числа позиций из шахматной литературы (perft).
#[test]
fn perft_start_position() {
    let b = Board::start();
    assert_eq!(b.perft(1), 20);
    assert_eq!(b.perft(2), 400);
    assert_eq!(b.perft(3), 8_902);
    assert_eq!(b.perft(4), 197_281);
}

#[test]
fn perft_kiwipete_castling_and_pins() {
    let b = Board::from_fen("r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1").unwrap();
    assert_eq!(b.perft(1), 48);
    assert_eq!(b.perft(2), 2_039);
    assert_eq!(b.perft(3), 97_862);
}

#[test]
fn perft_endgame_en_passant() {
    let b = Board::from_fen("8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - - 0 1").unwrap();
    assert_eq!(b.perft(1), 14);
    assert_eq!(b.perft(2), 191);
    assert_eq!(b.perft(3), 2_812);
    assert_eq!(b.perft(4), 43_238);
}

#[test]
fn perft_promotions() {
    let b = Board::from_fen("r3k2r/Pppp1ppp/1b3nbN/nP6/BBP1P3/q4N2/Pp1P2PP/R2Q1RK1 w kq - 0 1").unwrap();
    assert_eq!(b.perft(1), 6);
    assert_eq!(b.perft(2), 264);
    assert_eq!(b.perft(3), 9_467);
}

#[test]
fn perft_position_5() {
    let b = Board::from_fen("rnbq1k1r/pp1Pbppp/2p5/8/2B5/8/PPP1NnPP/RNBQK2R w KQ - 1 8").unwrap();
    assert_eq!(b.perft(1), 44);
    assert_eq!(b.perft(2), 1_486);
    assert_eq!(b.perft(3), 62_379);
}

#[test]
fn fen_round_trip() {
    let fen = "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1";
    assert_eq!(Board::from_fen(fen).unwrap().to_fen(), fen);
}

#[test]
fn fools_mate_is_checkmate() {
    let mut g = Game::new();
    for san in ["f3", "e5", "g4", "Qh4#"] {
        let m = g.board.parse_move(san).unwrap_or_else(|| panic!("нет хода {}", san));
        g.play(m).unwrap();
    }
    assert_eq!(g.status(), Status::Checkmate { winner: chess_offline::board::Color::Black });
}

#[test]
fn stalemate_detected() {
    let b = Board::from_fen("7k/5Q2/6K1/8/8/8/8/8 b - - 0 1").unwrap();
    assert_eq!(b.basic_status(), Status::Stalemate);
}

#[test]
fn insufficient_material_detected() {
    let b = Board::from_fen("8/8/4k3/8/8/3K4/8/6B1 w - - 0 1").unwrap();
    assert_eq!(b.basic_status(), Status::DrawInsufficientMaterial);
    let b = Board::from_fen("8/8/4k3/8/8/3K4/8/6R1 w - - 0 1").unwrap();
    assert_eq!(b.basic_status(), Status::Ongoing);
}

#[test]
fn threefold_repetition() {
    let mut g = Game::new();
    for _ in 0..2 {
        for san in ["Nf3", "Nf6", "Ng1", "Ng8"] {
            let m = g.board.parse_move(san).unwrap();
            g.play(m).unwrap();
        }
    }
    assert_eq!(g.status(), Status::DrawRepetition);
}

#[test]
fn undo_restores_position() {
    let mut g = Game::new();
    let start = g.board;
    let m = g.board.parse_move("e4").unwrap();
    g.play(m).unwrap();
    assert!(g.undo());
    assert_eq!(g.board, start);
    assert!(!g.undo());
}

#[test]
fn illegal_move_rejected() {
    let mut g = Game::new();
    let m = chess_offline::board::Move::from_uci("e2e5").unwrap();
    assert!(g.play(m).is_err());
}

#[test]
fn castling_en_passant_promotion_notation() {
    // Рокировка
    let b = Board::from_fen("r3k2r/8/8/8/8/8/8/R3K2R w KQkq - 0 1").unwrap();
    let m = b.parse_move("O-O").unwrap();
    assert_eq!(m.to_uci(), "e1g1");
    assert_eq!(b.make_move(m).to_fen(), "r3k2r/8/8/8/8/8/8/R4RK1 b kq - 1 1");
    let m = b.parse_move("O-O-O").unwrap();
    assert_eq!(m.to_uci(), "e1c1");
    // Взятие на проходе
    let b = Board::from_fen("8/8/8/3pP3/8/8/8/k6K w - d6 0 1").unwrap();
    let m = b.parse_move("exd6").unwrap();
    assert_eq!(b.make_move(m).to_fen(), "8/8/3P4/8/8/8/8/k6K b - - 0 1");
    // Превращение
    let b = Board::from_fen("8/P6k/8/8/8/8/8/K7 w - - 0 1").unwrap();
    assert_eq!(b.parse_move("a8=Q+").unwrap().to_uci(), "a7a8q");
    assert_eq!(b.parse_move("a7a8n").unwrap().to_uci(), "a7a8n");
}

#[test]
fn castling_not_allowed_through_check() {
    // Чёрная ладья держит поле f1: короткая рокировка запрещена, длинная разрешена.
    let b = Board::from_fen("5r1k/8/8/8/8/8/8/R3K2R w KQ - 0 1").unwrap();
    assert!(b.parse_move("O-O").is_none());
    assert!(b.parse_move("O-O-O").is_some());
}

#[test]
fn every_opening_line_is_legal() {
    for (name, line) in openings::OPENINGS {
        assert!(openings::parse_line(line).is_some(), "в линии «{}» есть недопустимый ход", name);
    }
}
