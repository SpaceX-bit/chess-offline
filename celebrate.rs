//! Видео при мате. Файл лежит в `assets/mate.mp4` и открывается обычным
//! видеоплеером системы, поэтому интернет не нужен.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

pub const VIDEO_FILE: &str = "mate.mp4";

/// Где искать видео: по порядку, первое найденное берётся.
fn candidates() -> Vec<PathBuf> {
    let mut v = Vec::new();
    if let Some(p) = std::env::var_os("CHESS_OFFLINE_VIDEO") {
        v.push(PathBuf::from(p));
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            v.push(dir.join("assets").join(VIDEO_FILE));
            v.push(dir.join(VIDEO_FILE));
            // cargo run: exe лежит в target/release, а assets в корне проекта.
            v.push(dir.join("..").join("..").join("assets").join(VIDEO_FILE));
        }
    }
    v.push(PathBuf::from("assets").join(VIDEO_FILE));
    v.push(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("assets").join(VIDEO_FILE));
    v
}

pub fn find_video() -> Option<PathBuf> {
    candidates().into_iter().find(|p| p.is_file())
}

/// Команда, которая открывает файл программой по умолчанию.
pub fn opener_command(path: &Path) -> Command {
    if cfg!(target_os = "windows") {
        let mut c = Command::new("cmd");
        c.args(["/C", "start", ""]).arg(path);
        c
    } else if cfg!(target_os = "macos") {
        let mut c = Command::new("open");
        c.arg(path);
        c
    } else {
        let mut c = Command::new("xdg-open");
        c.arg(path);
        c
    }
}

/// Запускает видео и сразу возвращает управление (игра не ждёт, пока видео закончится).
pub fn play() -> Result<(), String> {
    if std::env::var_os("CHESS_OFFLINE_NO_VIDEO").is_some() {
        return Ok(());
    }
    let path = find_video().ok_or_else(|| {
        format!("не нашёл видео {}. Положи его в папку assets рядом с игрой.", VIDEO_FILE)
    })?;
    opener_command(&path)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map(|_| ())
        .map_err(|e| format!("не получилось открыть видео: {}", e))
}
