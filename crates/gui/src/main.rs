#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod jobs;
mod lang;
mod views;
mod widgets;

use eframe::egui;
use std::path::PathBuf;

fn main() -> eframe::Result {
    taxmath_core::diag::init(taxmath_core::diag::Level::Debug, None, cfg!(debug_assertions));
    taxmath_core::diag::install_panic_hook();
    let project = std::env::args_os().nth(1).map(PathBuf::from);
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("TaxMath")
            .with_inner_size([1180.0, 780.0])
            .with_min_inner_size([860.0, 560.0]),
        ..Default::default()
    };
    eframe::run_native(
        "taxmath",
        options,
        Box::new(move |context| {
            widgets::apply_style(&context.egui_ctx);
            Ok(Box::new(app::App::new(project)))
        }),
    )
}
