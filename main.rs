//! Chess Offline: консольный интерфейс. Работает без интернета.

use chess_offline::board::{square_name, Board, Color, Move, Status};
use chess_offline::celebrate;
use chess_offline::game::Game;
use chess_offline::pieces;
use chess_offline::review::{self, Quality};
use chess_offline::trainer::{Level, Trainer};
use std::io::{self, BufRead, Write};
use std::time::Duration;

fn prompt(text: &str) -> Option<String> {
    print!("{}", text);
    io::stdout().flush().ok();
    let mut line = String::new();
    match io::stdin().lock().read_line(&mut line) {
        Ok(0) | Err(_) => None,
        Ok(_) => Some(line.trim().to_string()),
    }
}

fn print_board(board: &Board, from_side: Color, last: Option<Move>) {
    println!();
    let ranks: Vec<usize> = if from_side == Color::White { (0..8).rev().collect() } else { (0..8).collect() };
    let files: Vec<usize> = if from_side == Color::White { (0..8).collect() } else { (0..8).rev().collect() };
    for &r in &ranks {
        print!(" {} ", r + 1);
        for &f in &files {
            let s = (r * 8 + f) as u8;
            let mark = last.is_some_and(|m| m.from == s || m.to == s);
            let cell = match board.squares[s as usize] {
                Some(p) => pieces::glyph(p),
                None => {
                    if (r + f) % 2 == 0 {
                        '·'
                    } else {
                        ' '
                    }
                }
            };
            if mark {
                print!("[{}]", cell);
            } else {
                print!(" {} ", cell);
            }
        }
        println!();
    }
    print!("   ");
    for &f in &files {
        print!(" {} ", (b'a' + f as u8) as char);
    }
    println!("\n");
}

fn help() {
    println!("Как ходить: e2e4 или e4, Nf3, O-O (рокировка), e8=Q (превращение).");
    println!("Команды:");
    println!("  подсказка  (или h)  тренер подскажет ход");
    println!("  назад      (или u)  взять ход обратно");
    println!("  оценка              кто лучше стоит сейчас");
    println!("  ходы                список сыгранных ходов");
    println!("  сдаюсь              сдаться");
    println!("  выход               закончить игру");
}

fn choose_level() -> Option<Level> {
    println!("Выбери уровень тренера:");
    for (i, l) in Level::ALL.iter().enumerate() {
        println!("  {}. {}", i + 1, l.name_ru());
    }
    loop {
        let t = prompt("Уровень (1-4): ")?;
        if let Some(l) = t.parse::<usize>().ok().and_then(Level::from_number) {
            return Some(l);
        }
        println!("Введи число от 1 до 4.");
    }
}

fn choose_color() -> Option<Color> {
    loop {
        let t = prompt("Чем играем? (б = белыми, ч = чёрными, с = случайно): ")?;
        match t.to_lowercase().as_str() {
            "б" | "b" | "w" | "белыми" => return Some(Color::White),
            "ч" | "чёрными" | "черными" => return Some(Color::Black),
            "с" | "случайно" | "r" | "" => {
                let mut rng = chess_offline::rng::Rng::from_entropy();
                return Some(if rng.below(2) == 0 { Color::White } else { Color::Black });
            }
            _ => println!("Не понял. Напиши б, ч или с."),
        }
    }
}

enum Outcome {
    Finished,
    Rematch,
    Quit,
}

fn show_review(game: &Game, me: Color) {
    println!("\nТренер разбирает партию, это займёт несколько секунд...");
    let r = review::review_game(game, 3, Duration::from_millis(500));
    println!();
    for (i, m) in r.moves.iter().enumerate() {
        let who = if m.color == Color::White { format!("{}.", i / 2 + 1) } else { format!("{}...", i / 2 + 1) };
        let tail = match m.quality {
            Quality::Best | Quality::Good => String::new(),
            _ => format!("  ({}, лучше {})", m.quality.name_ru(), m.best_san),
        };
        println!("{:>5} {}{}{}  {}", who, m.san, m.quality.mark(), tail, review::bar(m.eval_after));
    }
    let (mine, theirs) = if me == Color::White {
        (r.accuracy_white, r.accuracy_black)
    } else {
        (r.accuracy_black, r.accuracy_white)
    };
    println!("\nТвоя точность: {:.0}%   Точность тренера: {:.0}%", mine, theirs);
    let count = |q: Quality| r.moves.iter().filter(|m| m.color == me && m.quality == q).count();
    println!(
        "Твои ходы: лучших {}, неточностей {}, ошибок {}, зевков {}\n",
        count(Quality::Best),
        count(Quality::Inaccuracy),
        count(Quality::Mistake),
        count(Quality::Blunder)
    );
}

fn play_game(level: Level, me: Color) -> Outcome {
    let mut trainer = Trainer::new(level);
    let mut game = Game::new();
    println!(
        "\nТы играешь {}. Тренер: {}, характер {}.",
        me.name_ru(),
        level.name_ru().to_lowercase(),
        trainer.style.name_ru()
    );
    println!("Напиши «помощь», чтобы увидеть команды.");
    let mut last: Option<Move> = None;
    let mut resigned = false;

    loop {
        print_board(&game.board, me, last);
        let status = game.status();
        if status.is_over() {
            println!("{}", status.describe_ru());
            break;
        }
        if game.board.in_check() {
            println!("Шах!");
        }

        if game.side() != me {
            println!("Тренер думает...");
            match trainer.choose_move(&game) {
                Some(m) => {
                    let san = game.play(m).expect("тренер ходит легально");
                    println!("Тренер сыграл {}", san);
                    last = Some(m);
                }
                None => break,
            }
            continue;
        }

        let input = match prompt("Твой ход: ") {
            Some(t) => t,
            None => return Outcome::Quit,
        };
        match input.to_lowercase().as_str() {
            "" => continue,
            "помощь" | "?" | "help" => help(),
            "выход" | "q" | "quit" => return Outcome::Quit,
            "сдаюсь" => {
                resigned = true;
                println!("Ты сдался. Победа тренера.");
                break;
            }
            "назад" | "u" | "undo" => {
                // Откатываем ход тренера и свой, чтобы снова ходить самому.
                let mut undone = 0;
                while undone < 2 && game.undo() {
                    undone += 1;
                    if game.side() == me {
                        break;
                    }
                }
                last = game.moves.last().copied();
                println!("Ход взят обратно.");
            }
            "ходы" => println!("{}", if game.san.is_empty() { "Пока ходов нет.".to_string() } else { game.pgn_moves() }),
            "оценка" => {
                let e = chess_offline::engine::eval_for_white(&game.board, 3, Duration::from_millis(600));
                println!("{} {:+.1}  (плюс: лучше белые, минус: лучше чёрные)", review::bar(e), e as f64 / 100.0);
            }
            "подсказка" | "h" | "hint" => {
                match chess_offline::engine::best_move(&game.board, 4, Duration::from_millis(1500)) {
                    Some((m, _)) => println!("Тренер советует: {}", game.board.to_san(m)),
                    None => println!("Подсказать нечего."),
                }
            }
            _ => match game.board.parse_move(&input) {
                Some(m) => {
                    let before = game.board;
                    let san = game.play(m).expect("ход проверен");
                    last = Some(m);
                    println!("Ты сыграл {} ({}→{})", san, square_name(m.from), square_name(m.to));
                    let (loss, best) = review::rate_move(&before, m, 3, Duration::from_millis(400));
                    let q = Quality::from_loss(loss);
                    let mr = review::MoveReview {
                        ply: 0,
                        color: me,
                        san,
                        best_san: best,
                        loss,
                        quality: q,
                        eval_after: 0,
                    };
                    if let Some(c) = review::coach_comment(&mr) {
                        println!("Тренер: {}", c);
                    }
                }
                None => println!("Такого хода нет. Напиши, например, e2e4 или Nf3. Команды: «помощь»."),
            },
        }
    }

    // Итог партии.
    if !game.moves.is_empty() {
        let won = resigned
            || matches!(game.status(), Status::Checkmate { winner } if winner != me);
        if won {
            println!("В этот раз победил тренер. Реванш?");
        } else if matches!(game.status(), Status::Checkmate { winner } if winner == me) {
            println!("Мат! Поздравляю, ты выиграл!");
            if let Err(e) = celebrate::play() {
                println!("(видео не запустилось: {})", e);
            }
        }
        loop {
            let t = match prompt("Что дальше? (р = реванш, о = разбор партии, н = новая игра, в = выход): ") {
                Some(t) => t,
                None => return Outcome::Quit,
            };
            match t.to_lowercase().as_str() {
                "р" | "реванш" | "r" => return Outcome::Rematch,
                "о" | "разбор" => show_review(&game, me),
                "видео" => {
                    if let Err(e) = celebrate::play() {
                        println!("(видео не запустилось: {})", e);
                    }
                }
                "н" | "новая" => return Outcome::Finished,
                "в" | "выход" | "q" => return Outcome::Quit,
                _ => println!("Выбери: р, о, н или в."),
            }
        }
    }
    Outcome::Finished
}

fn main() {
    println!("=== Chess Offline ===");
    println!("Шахматы с тренером. Интернет не нужен.\n");
    let mut level = match choose_level() {
        Some(l) => l,
        None => return,
    };
    let mut color = match choose_color() {
        Some(c) => c,
        None => return,
    };
    loop {
        match play_game(level, color) {
            Outcome::Quit => break,
            Outcome::Rematch => {
                // Реванш: цвета меняются местами, тренер каждый раз новый, партия другая.
                color = color.opposite();
                println!("\nРеванш! Теперь ты играешь {}.", color.name_ru());
            }
            Outcome::Finished => {
                level = match choose_level() {
                    Some(l) => l,
                    None => break,
                };
                color = match choose_color() {
                    Some(c) => c,
                    None => break,
                };
            }
        }
    }
    println!("До встречи!");
}
