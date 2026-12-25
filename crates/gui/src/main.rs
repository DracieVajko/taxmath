#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod jobs;
mod lang;
mod views;
mod widgets;

use eframe::egui;
use std::path::PathBuf;

fn print_integration_status() {
    use taxmath_core::integration;
    let prefs = integration::load_prefs();
    let status = integration::status();
    println!("TaxMath — systémová integrácia ({})", status.os_label);
    println!("exe: {}", status.exe.display());
    match &status.search_entry {
        Some(path) => println!(
            "vyhľadávanie: {} ({})",
            if status.search_registered { "registrované" } else { "neregistrované" },
            path.display()
        ),
        None => println!("vyhľadávanie: na tomto systéme sa nepodporuje"),
    }
    match &status.autostart_entry {
        Some(path) => println!(
            "spustenie pri prihlásení: {} ({})",
            if status.autostart_registered { "zapnuté" } else { "vypnuté" },
            path.display()
        ),
        None => println!("spustenie pri prihlásení: na tomto systéme sa nepodporuje"),
    }
    println!("voľby: hľadať={}, prihlásenie={}", prefs.show_in_search, prefs.start_at_login);
}

/// Príkazy bez okna: registrácia do vyhľadávania systému a autostart.
/// Vracia kód ukončenia, ak bol zadaný niektorý z príkazov.
fn headless_integration(args: &[String]) -> Option<i32> {
    use taxmath_core::integration;
    if args.iter().any(|arg| arg == "--integration-status") {
        print_integration_status();
        return Some(0);
    }
    if args.iter().any(|arg| arg == "--install-integration") {
        let mut ok = true;
        match integration::ensure_search_entry() {
            Ok(path) => println!("vyhľadávanie: {}", path.display()),
            Err(error) => {
                eprintln!("vyhľadávanie: zlyhalo: {error}");
                ok = false;
            }
        }
        let mut prefs = integration::load_prefs();
        prefs.show_in_search = true;
        if args.iter().any(|arg| arg == "--start-at-login") {
            match integration::set_autostart(true) {
                Ok(path) => {
                    prefs.start_at_login = true;
                    println!("spustenie pri prihlásení: {}", path.display());
                }
                Err(error) => {
                    eprintln!("spustenie pri prihlásení: zlyhalo: {error}");
                    ok = false;
                }
            }
        }
        if let Err(error) = integration::save_prefs(&prefs) {
            eprintln!("voľby sa neuložili: {error}");
            ok = false;
        }
        print_integration_status();
        return Some(if ok { 0 } else { 1 });
    }
    if args.iter().any(|arg| arg == "--remove-integration") {
        let mut ok = true;
        match integration::remove_search_entry() {
            Ok(_) => println!("vyhľadávanie: odstránené"),
            Err(error) => {
                eprintln!("vyhľadávanie: {error}");
                ok = false;
            }
        }
        match integration::set_autostart(false) {
            Ok(_) => println!("spustenie pri prihlásení: vypnuté"),
            Err(error) => {
                eprintln!("spustenie pri prihlásení: {error}");
                ok = false;
            }
        }
        let mut prefs = integration::load_prefs();
        prefs.show_in_search = false;
        prefs.start_at_login = false;
        let _ = integration::save_prefs(&prefs);
        print_integration_status();
        return Some(if ok { 0 } else { 1 });
    }
    None
}

fn main() -> eframe::Result {
    taxmath_core::diag::init(taxmath_core::diag::Level::Debug, None, cfg!(debug_assertions));
    taxmath_core::diag::install_panic_hook();
    let cli_args: Vec<String> =
        std::env::args_os().skip(1).map(|arg| arg.to_string_lossy().into_owned()).collect();
    if let Some(code) = headless_integration(&cli_args) {
        std::process::exit(code);
    }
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
