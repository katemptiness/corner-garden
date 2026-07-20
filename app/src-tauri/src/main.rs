//! Окно сада — тонкая оболочка над движком `gardener`.
//!
//! Всё вычисляет движок; окно только просит SVG нужного времени суток,
//! слушает папку и оживляет то, что уже лежит в данных.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::path::PathBuf;
use std::sync::mpsc;
use std::time::Duration;

use notify::{RecursiveMode, Watcher};
use tauri::Emitter;

use gardener::dates::Date;
use gardener::describe::describe_garden;
use gardener::palette::{palette, Season, TimeOfDay};
use gardener::render::render_garden_svg;

/// Папка сада: переменная `GARDEN_CORNER` (для демо и проб) или Уголок.
fn corner_dir() -> PathBuf {
    std::env::var("GARDEN_CORNER")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from(gardener::DEFAULT_CORNER))
}

fn current_season() -> Season {
    Date::from_system_time(std::time::SystemTime::now())
        .map(Season::from_date)
        .unwrap_or(Season::Summer)
}

/// SVG сада: сезон — реальный, время суток присылает окно по своим часам.
#[tauri::command]
fn garden_svg(time: Option<String>) -> Result<String, String> {
    let garden = gardener::grow_garden(&corner_dir()).map_err(|e| e.to_string())?;
    let time = time
        .and_then(|t| TimeOfDay::parse(&t))
        .unwrap_or(TimeOfDay::Evening);
    Ok(render_garden_svg(&garden, &palette(current_season(), time)))
}

/// Текст записки для режима чтения. Только имя файла, без путей.
#[tauri::command]
fn read_note(file: String) -> Result<String, String> {
    if file.contains('/') || file.contains('\\') || file.starts_with('.') || file.contains("..") {
        return Err("нет такой записки".into());
    }
    let path = corner_dir().join(&file);
    std::fs::read(&path)
        .map(|b| String::from_utf8_lossy(&b).into_owned())
        .map_err(|e| format!("не прочитать записку: {e}"))
}

/// Ритуал снимка: сад.svg и сад.md ложатся в сам Уголок.
/// Вызывается только явным жестом человека — долгим нажатием на землю.
#[tauri::command]
fn snapshot() -> Result<String, String> {
    let corner = corner_dir();
    let garden = gardener::grow_garden(&corner).map_err(|e| e.to_string())?;
    let svg = render_garden_svg(&garden, &palette(current_season(), TimeOfDay::Evening));
    std::fs::write(corner.join("сад.svg"), svg).map_err(|e| e.to_string())?;
    std::fs::write(corner.join("сад.md"), describe_garden(&garden)).map_err(|e| e.to_string())?;
    Ok("сад.svg и сад.md легли в Уголок".into())
}

/// Наблюдатель за папкой: новый или изменённый файл → событие окну.
///
/// События фильтруются той же единой истиной исключений, что и сканер
/// ([`gardener::scan::is_garden_source`]): снимок, легший в папку
/// ритуалом, не заставляет сад пересобираться.
fn watch(handle: tauri::AppHandle) {
    let (tx, rx) = mpsc::channel();
    let Ok(mut watcher) = notify::recommended_watcher(move |res| {
        let _ = tx.send(res);
    }) else {
        return;
    };
    if watcher.watch(&corner_dir(), RecursiveMode::Recursive).is_err() {
        return;
    }
    while let Ok(first) = rx.recv() {
        let mut relevant = event_touches_garden(&first);
        // осадить дребезг: события одной записи собираются вместе
        while let Ok(more) = rx.recv_timeout(Duration::from_millis(400)) {
            relevant |= event_touches_garden(&more);
        }
        if relevant {
            let _ = handle.emit("garden-changed", ());
        }
    }
}

fn event_touches_garden(res: &Result<notify::Event, notify::Error>) -> bool {
    match res {
        Ok(event) => event.paths.iter().any(|p| {
            p.file_name()
                .map(|n| gardener::scan::is_garden_source(&n.to_string_lossy()))
                .unwrap_or(false)
        }),
        // не поняли, что случилось, — лучше лишний раз посмотреть на сад
        Err(_) => true,
    }
}

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![garden_svg, read_note, snapshot])
        .setup(|app| {
            let handle = app.handle().clone();
            std::thread::spawn(move || watch(handle));
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("окно сада не открылось");
}
