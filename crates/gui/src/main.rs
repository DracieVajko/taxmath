#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod jobs;
mod pages;
#[cfg(test)]
mod screens;
mod shell;
mod theme;
mod widgets;
mod words;

use eframe::egui;
use std::path::PathBuf;
use taxmath_core::integration::{self, Command};
use taxmath_core::prefs::AppPrefs;

const ICON: &[u8] = include_bytes!("../../../packaging/taxmath.png");

/// Príkazy bez okna: registrácia do vyhľadávania systému a spustenie pri prihlásení.
fn headless(args: &[String]) -> Option<i32> {
    let has = |name: &str| args.iter().any(|arg| arg == name);
    let command = if has("--integration-status") {
        Command::Status
    } else if has("--install-integration") {
        Command::Install { start_at_login: has("--start-at-login") }
    } else if has("--remove-integration") {
        Command::Remove
    } else {
        return None;
    };
    taxmath_core::i18n::set_english(AppPrefs::load().language.is_english());
    match integration::run_command(command) {
        Ok(text) => {
            println!("{text}");
            Some(0)
        }
        Err(error) => {
            eprintln!("{error}");
            Some(1)
        }
    }
}

fn main() -> eframe::Result {
    taxmath_core::diag::init(taxmath_core::diag::Level::Info, None, cfg!(debug_assertions));
    taxmath_core::diag::install_panic_hook();
    let args: Vec<String> =
        std::env::args_os().skip(1).map(|arg| arg.to_string_lossy().into_owned()).collect();
    if let Some(code) = headless(&args) {
        std::process::exit(code);
    }
    let project = std::env::args_os().nth(1).map(PathBuf::from);
    // Zoznam naposledy otvorených musí platiť aj po spustení z iného priečinka.
    let project = project.map(|path| std::path::absolute(&path).unwrap_or(path));
    let prefs = AppPrefs::load();
    let mut viewport = egui::ViewportBuilder::default()
        .with_title("TaxMath")
        .with_app_id("taxmath")
        .with_inner_size(prefs.window.unwrap_or([1180.0, 780.0]))
        .with_min_inner_size([420.0, 520.0]);
    if let Ok(icon) = eframe::icon_data::from_png_bytes(ICON) {
        viewport = viewport.with_icon(icon);
    }
    let options = eframe::NativeOptions { viewport, ..Default::default() };
    eframe::run_native(
        "taxmath",
        options,
        Box::new(move |context| {
            theme::install_fonts(&context.egui_ctx);
            Ok(Box::new(app::App::new(project)))
        }),
    )
}
