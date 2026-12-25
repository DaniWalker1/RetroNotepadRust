//! Retro Notepad en Rust — Copia fiel del Bloc de notas de Windows 10.
//! Compilación estricta 100% libre de `unsafe`.

#![forbid(unsafe_code)]
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod dialogs;
mod encoding;
mod fonts;
mod icon;
mod search;
mod theme;
mod undo;

use std::path::PathBuf;

use eframe::egui;

use crate::app::NotepadApp;
use crate::icon::load_embedded_icon;

fn main() -> eframe::Result<()> {
    let initial_file = std::env::args_os()
        .nth(1)
        .filter(|arg| !arg.is_empty())
        .map(PathBuf::from);

    let decoded_icon = load_embedded_icon();
    let icon_data = decoded_icon.to_egui_icon_data();

    let viewport = egui::ViewportBuilder::default()
        .with_title("Sin título: Bloc de notas")
        .with_inner_size([800.0, 520.0])
        .with_min_inner_size([320.0, 200.0])
        .with_icon(icon_data);

    let native_options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };

    eframe::run_native(
        "Bloc de notas",
        native_options,
        Box::new(move |cc| Ok(Box::new(NotepadApp::new(cc, initial_file, decoded_icon)))),
    )
}
