//! Testy celých obrazoviek na vymyslených údajoch.
//!
//! Obrázky pre dokumentáciu a kontrolu očami vzniknú príkazom
//! `TAXMATH_SHOTS=priečinok cargo test -p taxmath-gui -- --ignored render_screens`.

use crate::app::{App, CheckTab, Next, Page, UpdateState};
use crate::widgets::Tone;
use eframe::egui;
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use std::sync::{Mutex, MutexGuard, PoisonError};
use taxmath_core::integration;
use taxmath_core::prefs::{Accent, AppPrefs, Language, ThemeChoice};
use taxmath_core::sk::Severity;

/// Jazyk je spoločný pre celý proces, preto obrazovkové testy nebežia naraz.
static LANGUAGE: Mutex<()> = Mutex::new(());

fn alone() -> MutexGuard<'static, ()> {
    LANGUAGE.lock().unwrap_or_else(PoisonError::into_inner)
}

fn prefs(language: Language, theme: ThemeChoice) -> AppPrefs {
    AppPrefs { language, theme, reduced_motion: true, ..AppPrefs::default() }
}

fn system() -> integration::Status {
    integration::Status { search_removable: true, ..integration::Status::default() }
}

fn window(prefs: AppPrefs, size: [f32; 2], prepare: impl FnOnce(&mut App)) -> Harness<'static, App> {
    taxmath_core::i18n::set_english(prefs.language.is_english());
    let mut app = App::in_memory(prefs, system());
    prepare(&mut app);
    let mut fonts = false;
    let mut harness = Harness::builder().with_size(size).build_ui_state(
        move |ui, app: &mut App| {
            if !fonts {
                crate::theme::install_fonts(ui.ctx());
                fonts = true;
                return;
            }
            // Harness necháva okolo obsahu okraj, skutočné okno nie.
            let whole = ui.ctx().content_rect();
            let mut full = ui.new_child(egui::UiBuilder::new().max_rect(whole));
            full.set_clip_rect(whole);
            app.show(&mut full);
        },
        app,
    );
    harness.run_steps(6);
    harness
}

type Prepare = fn(&mut App);

/// Každá obrazovka v stave, v akom ju používateľ môže vidieť.
fn screens() -> Vec<(&'static str, Prepare)> {
    vec![
        ("01-vitajte", |_| {}),
        ("02-vypisy", App::open_demo),
        ("03-chybaju-kurzy", |app| {
            app.open_demo();
            app.demo = false;
            app.fx = Default::default();
            app.recalculate();
        }),
        ("04-kontrola", |app| {
            app.open_demo();
            app.go(Page::Check);
        }),
        ("05-udaje", |app| {
            app.open_demo();
            app.demo = false;
            app.check_tab = CheckTab::Details;
            app.go(Page::Check);
        }),
        ("06-nastroje", |app| {
            app.open_demo();
            app.demo = false;
            app.check_tab = CheckTab::Instruments;
            app.go(Page::Check);
        }),
        ("07-vysledok", |app| {
            app.open_demo();
            app.demo = false;
            app.go(Page::Result);
        }),
        ("08-podanie", |app| {
            app.open_demo();
            app.demo = false;
            app.go(Page::File);
        }),
        ("09-asistent", |app| app.go(Page::Assistant)),
        ("10-nastavenia", |app| app.go(Page::Settings)),
        ("11-ina-krajina", |app| {
            app.open_demo();
            app.project.settings.residency = "CZ".into();
            app.recalculate();
            app.check_tab = CheckTab::Details;
            app.go(Page::Check);
        }),
        ("12-oznamy", |app| {
            app.open_demo();
            app.demo = false;
            app.remove_statement(0);
            app.toast(Tone::Bad, "vypis.csv: chyba / error 12345", None);
        }),
        ("13-neulozene", |app| {
            app.open_demo();
            app.demo = false;
            app.dirty = true;
            app.pending = Some(Next::New);
        }),
        ("14-prazdny-vysledok", |app| app.go(Page::Result)),
        ("15-aktualizacia", |app| {
            app.update = UpdateState::Failed("HTTP 503".into());
            app.go(Page::Settings);
        }),
    ]
}

#[test]
fn every_screen_fits_and_is_translated() {
    let _guard = alone();
    let mut problems = Vec::new();
    for language in [Language::Slovak, Language::English] {
        for size in [[1180.0, 760.0], [460.0, 760.0]] {
            for (name, prepare) in screens() {
                let harness = window(prefs(language, ThemeChoice::Light), size, prepare);
                let form_place = |text: &str| {
                    harness.state().report.iter().flat_map(|r| &r.lines).any(|line| line.place == text)
                };
                for node in harness.root().children_recursive() {
                    let access = node.accesskit_node();
                    let text = access.label().or_else(|| access.value()).unwrap_or_default();
                    if text.is_empty() {
                        continue;
                    }
                    let rect = node.rect();
                    if rect.left() < -1.0 || rect.right() > size[0] + 1.0 {
                        problems.push(format!("{name} {size:?}: „{text}“ presahuje okno: {rect:?}"));
                    }
                    if language == Language::English {
                        let slovak = text.contains(|c| "ľščťžýáíéôňďĺŕäúóĽŠČŤŽÝÁÍÉÔŇĎÚ".contains(c));
                        // Názov jazyka je vždy vo vlastnom jazyku; poznámky ku krajinám sú výslovne pôvodné
                        // a označenie riadka sa musí zhodovať so slovenským tlačivom.
                        if slovak && !(text == "Slovenčina" || name == "11-ina-krajina" || form_place(&text))
                        {
                            problems.push(format!("{name}: nepreložené „{text}“"));
                        }
                    }
                }
            }
        }
    }
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

#[test]
fn the_steps_lead_from_import_to_filing() {
    let _guard = alone();
    let mut harness = window(prefs(Language::English, ThemeChoice::Light), [1180.0, 760.0], |_| {});
    harness.get_by_label("Try the demo").click();
    harness.run_steps(4);
    assert!(harness.state().demo && harness.state().report.is_some());
    for (button, page) in
        [("Next: Check", Page::Check), ("Next: Result", Page::Result), ("Next: Filing", Page::File)]
    {
        harness.get_by_label(button).click();
        harness.run_steps(4);
        assert_eq!(harness.state().page, page);
    }
    harness.get_by_label("Back").click();
    harness.run_steps(4);
    assert_eq!(harness.state().page, Page::Result);
}

#[test]
fn next_is_blocked_without_statements() {
    let _guard = alone();
    let mut harness = window(prefs(Language::English, ThemeChoice::Light), [1180.0, 760.0], |_| {});
    harness.get_by_label("Next: Check").click();
    harness.run_steps(3);
    assert_eq!(harness.state().page, Page::Import);
}

#[test]
fn removed_statement_can_be_put_back() {
    let _guard = alone();
    let mut harness = window(prefs(Language::English, ThemeChoice::Light), [1180.0, 760.0], |app| {
        app.open_demo();
        app.remove_statement(0);
    });
    let removed = harness.state().project.statements.len();
    harness.get_by_label("Undo").click();
    harness.run_steps(3);
    assert_eq!(harness.state().project.statements.len(), removed + 1);
}

#[test]
fn unsaved_work_is_not_thrown_away_without_asking() {
    let _guard = alone();
    let mut harness = window(prefs(Language::English, ThemeChoice::Light), [1180.0, 760.0], |app| {
        app.open_demo();
        app.demo = false;
        app.changed();
        app.request(&egui::Context::default(), Next::New);
    });
    assert!(!harness.state().project.statements.is_empty());
    harness.get_by_label("Cancel").click();
    harness.run_steps(3);
    assert!(harness.state().pending.is_none() && !harness.state().project.statements.is_empty());
}

#[test]
fn non_resident_gets_no_number() {
    let _guard = alone();
    let harness = window(prefs(Language::English, ThemeChoice::Light), [1180.0, 760.0], |app| {
        app.open_demo();
        app.project.settings.residency = "DE".into();
        app.changed();
        app.go(Page::Result);
    });
    assert!(harness.state().report.is_none());
    assert!(harness.query_by_label("Only Slovak tax residents are supported").is_some());
}

#[test]
fn missing_rates_are_errors_not_zero() {
    let _guard = alone();
    let harness = window(prefs(Language::Slovak, ThemeChoice::Light), [1180.0, 760.0], |app| {
        app.open_demo();
        app.fx = Default::default();
        app.recalculate();
    });
    assert!(harness.state().rates_missing && harness.state().issue_count(Severity::Error) > 0);
}

#[test]
#[ignore = "kreslí obrázky na grafickej karte, spúšťa sa ručne"]
fn render_screens() {
    let _guard = alone();
    let dir = std::path::PathBuf::from(std::env::var_os("TAXMATH_SHOTS").expect("chýba TAXMATH_SHOTS"));
    let save = |name: String, prefs: AppPrefs, size: [f32; 2], prepare: Prepare| {
        let mut harness = window(prefs, size, prepare);
        harness.render().expect("vykreslenie").save(dir.join(format!("{name}.png"))).expect("uloženie");
    };
    for (name, prepare) in screens() {
        for (suffix, theme, size) in [
            ("light", ThemeChoice::Light, [1180.0, 760.0]),
            ("dark", ThemeChoice::Dark, [1180.0, 760.0]),
            ("narrow", ThemeChoice::Light, [460.0, 760.0]),
            ("tall", ThemeChoice::Light, [1180.0, 1900.0]),
        ] {
            save(format!("{name}-{suffix}"), prefs(Language::Slovak, theme), size, prepare);
        }
    }
    let mut menu = window(prefs(Language::Slovak, ThemeChoice::Light), [1180.0, 760.0], |app| {
        app.open_demo();
        app.demo = false;
        app.prefs.recent.push("dane-2025.json".into());
        app.go(Page::Result);
    });
    menu.get_by_label_contains("Projekt:").click();
    menu.run_steps(4);
    menu.render().expect("vykreslenie").save(dir.join("16-ponuka-light.png")).expect("uloženie");
    let violet = AppPrefs { accent: Accent::Violet, ..prefs(Language::English, ThemeChoice::Dark) };
    for (name, prepare) in screens() {
        save(format!("{name}-en"), violet.clone(), [900.0, 760.0], prepare);
    }
}
