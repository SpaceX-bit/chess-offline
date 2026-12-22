//! Графический интерфейс Chess Offline (Android и компьютер). Вся логика партии живёт в
//! крейте `chess-offline` (`session.rs`) и покрыта тестами; здесь только связка со Slint.

use chess_offline::board::Color;
use chess_offline::rng::Rng;
use chess_offline::session::{Job, Session};
use chess_offline::trainer::Level;
use slint::{ComponentHandle, Image, ModelRc, Rgb8Pixel, SharedPixelBuffer, Timer, TimerMode, VecModel, Weak};
use std::cell::RefCell;
use std::sync::{Arc, Mutex};
use std::time::Duration;

slint::include_modules!();

/// Кадры анимации мата, вшитые в программу (делает tools/make_frames.py).
static MATE_FRAMES: &[u8] = include_bytes!("../assets/mate_frames.bin");

thread_local! {
    static MATE_TIMER: RefCell<Option<Timer>> = const { RefCell::new(None) };
}

fn parse_frames(data: &'static [u8]) -> Vec<&'static [u8]> {
    let mut out = Vec::new();
    let read_u32 = |at: usize| -> Option<usize> {
        let b = data.get(at..at + 4)?;
        Some(u32::from_le_bytes([b[0], b[1], b[2], b[3]]) as usize)
    };
    let count = match read_u32(0) {
        Some(c) => c,
        None => return out,
    };
    let mut at = 4;
    for _ in 0..count {
        let len = match read_u32(at) {
            Some(l) => l,
            None => break,
        };
        at += 4;
        match data.get(at..at + len) {
            Some(frame) => out.push(frame),
            None => break,
        }
        at += len;
    }
    out
}

fn decode_frame(jpeg: &[u8]) -> Option<Image> {
    let rgb = image::load_from_memory_with_format(jpeg, image::ImageFormat::Jpeg).ok()?.to_rgb8();
    let (w, h) = rgb.dimensions();
    let buf = SharedPixelBuffer::<Rgb8Pixel>::clone_from_slice(rgb.as_raw(), w, h);
    Some(Image::from_rgb8(buf))
}

/// Показывает поверх доски анимацию из кадров видео и крутит её, пока окно открыто.
fn start_mate_animation(ui: &MainWindow) {
    let frames = parse_frames(MATE_FRAMES);
    if frames.is_empty() {
        return;
    }
    ui.set_show_mate(true);
    let weak = ui.as_weak();
    let mut idx = 0usize;
    let timer = Timer::default();
    timer.start(TimerMode::Repeated, Duration::from_millis(100), move || {
        let ui = match weak.upgrade() {
            Some(ui) => ui,
            None => return,
        };
        if !ui.get_show_mate() {
            // Окно закрыли: останавливаем таймер, чтобы не тратить батарею.
            MATE_TIMER.with(|t| {
                if let Some(t) = t.borrow().as_ref() {
                    t.stop();
                }
            });
            return;
        }
        if let Some(img) = decode_frame(frames[idx]) {
            ui.set_mate_frame(img);
        }
        idx = (idx + 1) % frames.len();
    });
    MATE_TIMER.with(|t| *t.borrow_mut() = Some(timer));
}

fn refresh(ui: &MainWindow, s: &Session) {
    let cells: Vec<CellData> = s
        .view_cells()
        .into_iter()
        .map(|c| CellData {
            col: c.col,
            row: c.row,
            piece: c.piece.into(),
            light: c.light,
            selected: c.selected,
            target: c.target,
            last: c.last,
        })
        .collect();
    ui.set_cells(ModelRc::new(VecModel::from(cells)));
    ui.set_status(s.status_text().into());
    ui.set_coach(s.coach_text().into());
    ui.set_level_name(format!("Уровень: {}", s.level().name_ru()).into());
    ui.set_busy(s.is_busy());
}

/// Считает тяжёлую задачу (ход тренера, подсказку, разбор) в отдельном потоке,
/// чтобы интерфейс не зависал, и возвращает результат в поток интерфейса.
fn spawn_job(ui: Weak<MainWindow>, session: Arc<Mutex<Session>>, job: Job) {
    std::thread::spawn(move || {
        let outcome = job.run();
        let _ = ui.upgrade_in_event_loop(move |ui| {
            let mut s = session.lock().unwrap();
            if !s.apply(outcome) {
                return; // результат устарел: партию успели сбросить или откатить
            }
            refresh(&ui, &s);
            if let Some(text) = s.take_review() {
                ui.set_review_text(text.into());
                ui.set_show_review(true);
            }
        });
    });
}

/// Выполняет действие над сессией, обновляет экран и при необходимости запускает фоновую задачу.
fn act(ui_weak: &Weak<MainWindow>, session: &Arc<Mutex<Session>>, f: impl FnOnce(&mut Session) -> Option<Job>) {
    let ui = match ui_weak.upgrade() {
        Some(ui) => ui,
        None => return,
    };
    let (job, mated) = {
        let mut s = session.lock().unwrap();
        let before = s.game().moves.len();
        let job = f(&mut s);
        let mated = s.game().moves.len() > before && s.player_checkmated_trainer();
        refresh(&ui, &s);
        (job, mated)
    };
    if mated {
        start_mate_animation(&ui);
    }
    if let Some(job) = job {
        spawn_job(ui_weak.clone(), session.clone(), job);
    }
}

pub fn run() {
    let ui = MainWindow::new().expect("не удалось создать окно");
    let (session, first_job) = Session::new(Level::Beginner, Color::White);
    let session = Arc::new(Mutex::new(session));
    refresh(&ui, &session.lock().unwrap());
    if let Some(job) = first_job {
        spawn_job(ui.as_weak(), session.clone(), job);
    }

    {
        let (w, s) = (ui.as_weak(), session.clone());
        ui.on_cell_clicked(move |i| act(&w, &s, |s| s.click(i as usize)));
    }
    {
        let (w, s) = (ui.as_weak(), session.clone());
        ui.on_undo(move || act(&w, &s, |s| s.undo()));
    }
    {
        let (w, s) = (ui.as_weak(), session.clone());
        ui.on_hint(move || act(&w, &s, |s| s.hint()));
    }
    {
        let (w, s) = (ui.as_weak(), session.clone());
        ui.on_review(move || act(&w, &s, |s| s.review()));
    }
    {
        let (w, s) = (ui.as_weak(), session.clone());
        ui.on_rematch(move || {
            if let Some(ui) = w.upgrade() {
                ui.set_show_mate(false);
                ui.set_show_review(false);
            }
            act(&w, &s, |s| s.rematch());
        });
    }
    {
        let (w, s) = (ui.as_weak(), session.clone());
        ui.on_new_game(move || {
            if let Some(ui) = w.upgrade() {
                ui.set_show_mate(false);
                ui.set_show_review(false);
            }
            act(&w, &s, |s| {
                let color = if Rng::from_entropy().below(2) == 0 { Color::White } else { Color::Black };
                let level = s.level();
                s.new_game(level, color)
            });
        });
    }
    {
        let (w, s) = (ui.as_weak(), session.clone());
        ui.on_cycle_level(move || {
            act(&w, &s, |s| {
                s.cycle_level();
                None
            })
        });
    }

    ui.run().expect("ошибка основного цикла");
}

#[cfg(target_os = "android")]
#[no_mangle]
fn android_main(app: slint::android::AndroidApp) {
    slint::android::init(app).expect("не удалось запустить Android-окно");
    run();
}
