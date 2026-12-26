//! Nastavenia aplikácie. Údaje o dani patria do projektu a sú v kroku Kontrola.

use crate::app::{App, Next, UpdateState, open_in_system};
use crate::jobs::Task;
use crate::theme::{GAP, accent_color, bold, colors, text};
use crate::widgets::{
    Icon, Kind, Tone, banner, button, button_enabled, combo, field_label, help, icon_button, label,
    paint_icon, segmented, switch, switch_enabled, titled_card, two_columns,
};
use crate::words::{tr, trf};
use eframe::egui::{self, Rect, Sense, Stroke, Ui, Vec2, vec2};
use taxmath_core::diag;
use taxmath_core::prefs::{Accent, AppPrefs, Language, SCALE_RANGE, ThemeChoice};
use taxmath_core::update;

impl App {
    pub fn settings_page(&mut self, ui: &mut Ui) {
        two_columns(ui, |ui, column| {
            if column == 0 {
                self.appearance_card(ui);
                ui.add_space(GAP);
                self.language_card(ui);
                ui.add_space(GAP);
                self.update_card(ui);
            } else {
                self.system_card(ui);
                ui.add_space(GAP);
                self.diagnostics_card(ui);
                ui.add_space(GAP);
                self.about_card(ui);
            }
        });
    }

    fn appearance_card(&mut self, ui: &mut Ui) {
        titled_card(ui, tr("Vzhľad", "Appearance"), |ui| {
            field_label(ui, tr("Téma", "Theme"));
            let options = [
                (ThemeChoice::System, tr("Podľa systému", "System")),
                (ThemeChoice::Light, tr("Svetlá", "Light")),
                (ThemeChoice::Dark, tr("Tmavá", "Dark")),
            ];
            segmented(ui, &mut self.prefs.theme, &options);
            ui.add_space(GAP / 2.0);
            field_label(ui, tr("Farba", "Colour"));
            ui.horizontal_wrapped(|ui| {
                for accent in Accent::ALL {
                    if swatch(ui, accent, self.prefs.accent == accent) {
                        self.prefs.accent = accent;
                    }
                }
            });
            ui.add_space(GAP / 2.0);
            field_label(ui, tr("Veľkosť textu a ovládania", "Size of text and controls"));
            ui.horizontal(|ui| {
                let mut value = (self.prefs.scale * 100.0).round();
                if icon_button(ui, Icon::Minus, tr("Zmenšiť", "Smaller")).clicked() {
                    value -= 10.0;
                }
                ui.add_sized([52.0, 20.0], egui::Label::new(bold(format!("{value:.0}\u{a0}%"), 14.0)));
                if icon_button(ui, Icon::Plus, tr("Zväčšiť", "Larger")).clicked() {
                    value += 10.0;
                }
                self.prefs.scale = (value / 100.0).clamp(*SCALE_RANGE.start(), *SCALE_RANGE.end());
            });
            ui.add_space(GAP / 2.0);
            switch(
                ui,
                &mut self.prefs.reduced_motion,
                tr("Obmedziť pohyb", "Reduce motion"),
                tr("Vypne prechody a animácie.", "Turns off transitions and animations."),
            );
        });
    }

    fn language_card(&mut self, ui: &mut Ui) {
        titled_card(ui, tr("Jazyk", "Language"), |ui| {
            let options = [
                (Language::System, tr("Podľa systému", "System")),
                (Language::Slovak, "Slovenčina"),
                (Language::English, "English"),
            ];
            segmented(ui, &mut self.prefs.language, &options);
            help(
                ui,
                tr(
                    "Platí aj pre Excel. Poznámky zo skôr pridaných výpisov ostanú v pôvodnom jazyku.",
                    "Also applies to Excel. Notes from statements added earlier stay in their original language.",
                ),
            );
        });
    }

    fn update_card(&mut self, ui: &mut Ui) {
        titled_card(ui, tr("Aktualizácie", "Updates"), |ui| {
            let version = update::current_version();
            help(ui, &trf!("Máš verziu {version}.", "You have version {version}."));
            let ctx = ui.ctx().clone();
            let installable = update::install_root().is_some();
            let mut install = None;
            let mut restart = false;
            match &self.update {
                UpdateState::Unknown => {}
                UpdateState::Current => {
                    banner(
                        ui,
                        Tone::Good,
                        "",
                        tr("Máš najnovšiu verziu.", "You have the latest version."),
                        None,
                    );
                }
                UpdateState::Failed(error) => {
                    let title = tr("Aktualizácia sa nepodarila", "The update did not succeed");
                    banner(ui, Tone::Bad, title, error, None);
                }
                UpdateState::Installed => {
                    restart = banner(
                        ui,
                        Tone::Good,
                        tr("Nová verzia je pripravená", "The new version is ready"),
                        tr(
                            "Začne platiť po reštarte aplikácie.",
                            "It takes effect after restarting the app.",
                        ),
                        Some(tr("Reštartovať", "Restart")),
                    );
                }
                UpdateState::Available(release) => {
                    let title = trf!("Je dostupná verzia {}", "Version {} is available", release.version);
                    let running = self.jobs.runs(Task::UpdateInstall);
                    let (body, action) = if installable {
                        (
                            tr(
                                "Súbor sa pred výmenou overí. Tvoje projekty ostanú na mieste.",
                                "The file is verified before the swap. Your projects stay in place.",
                            ),
                            if running {
                                tr("Inštalujem…", "Installing…")
                            } else {
                                tr("Nainštalovať", "Install")
                            },
                        )
                    } else {
                        (
                            tr(
                                "Táto kópia je zostavená zo zdrojového kódu, nahraď ju sám.",
                                "This copy was built from source; replace it yourself.",
                            ),
                            tr("Otvoriť stránku", "Open the page"),
                        )
                    };
                    if banner(ui, Tone::Info, &title, body, Some(action)) && !running {
                        install = Some(release.clone());
                    }
                }
            }
            if let Some(release) = install {
                if installable {
                    self.jobs.install_update(&ctx, release);
                } else {
                    open_in_system(update::RELEASES_PAGE.as_ref());
                }
            }
            if restart {
                self.request(&ctx, Next::Restart);
            }
            ui.horizontal(|ui| {
                let running = self.jobs.runs(Task::UpdateCheck);
                let title = tr("Skontrolovať teraz", "Check now");
                if button_enabled(ui, !running, title, Kind::Secondary).clicked() {
                    self.jobs.check_update(&ctx, true);
                }
                if running {
                    ui.spinner();
                }
            });
            switch(
                ui,
                &mut self.prefs.daily_update_check,
                tr("Kontrolovať raz denne", "Check once a day"),
                tr(
                    "Pri spustení sa spýta GitHubu na číslo verzie. Nič neinštaluje bez tvojho súhlasu.",
                    "Asks GitHub for the version number at start. Nothing is installed without your consent.",
                ),
            );
        });
    }

    fn system_card(&mut self, ui: &mut Ui) {
        titled_card(ui, tr("Systém a spustenie", "System and startup"), |ui| {
            let status = self.integration_status.clone();
            let mut visible = status.search_registered || status.inside_app_bundle;
            let place = if cfg!(target_os = "macos") {
                tr("Nájdeš ju cez Spotlight.", "You can find it with Spotlight.")
            } else if cfg!(windows) {
                tr("Nájdeš ju v ponuke Štart.", "You can find it in the Start menu.")
            } else {
                tr("Nájdeš ju v ponuke aplikácií.", "You can find it in the application menu.")
            };
            let title = tr("Ukázať medzi aplikáciami", "Show among applications");
            if switch_enabled(
                ui,
                status.search_removable && !status.inside_app_bundle,
                &mut visible,
                title,
                place,
            ) {
                self.set_search_visible(visible);
            }
            let mut starts = status.autostart_registered && !status.autostart_blocked;
            let note = if status.autostart_blocked {
                tr("Vypnuté v Správcovi úloh.", "Turned off in Task Manager.")
            } else {
                tr(
                    "Aplikácia sa otvorí po prihlásení do počítača.",
                    "The app opens after you sign in to the computer.",
                )
            };
            if switch(ui, &mut starts, tr("Spustiť pri prihlásení", "Start at sign-in"), note) {
                self.set_start_at_login(starts);
            }
            switch(
                ui,
                &mut self.prefs.reopen_last,
                tr("Otvoriť posledný projekt", "Open the last project"),
                tr(
                    "Pri spustení pokračuješ tam, kde si skončil.",
                    "On start you continue where you left off.",
                ),
            );
        });
    }

    fn diagnostics_card(&mut self, ui: &mut Ui) {
        titled_card(ui, tr("Keď niečo nefunguje", "When something does not work"), |ui| {
            help(
                ui,
                tr(
                    "Záznam o behu ostáva v tomto počítači. Skopíruj ho, keď budeš hlásiť chybu, a pred odoslaním si ho prečítaj.",
                    "The activity log stays on this computer. Copy it when reporting a problem and read it before sending.",
                ),
            );
            ui.horizontal_wrapped(|ui| {
                if button(ui, tr("Kopírovať záznam", "Copy the log"), Kind::Secondary).clicked() {
                    ui.ctx().copy_text(diag::diagnostics());
                    self.ok(tr("Záznam je skopírovaný", "The log is copied"));
                }
                if button(ui, tr("Otvoriť priečinok", "Open folder"), Kind::Quiet).clicked()
                    && let Some(dir) = diag::path().and_then(|path| path.parent().map(ToOwned::to_owned))
                {
                    open_in_system(dir.as_os_str());
                }
            });
            field_label(ui, tr("Podrobnosť záznamu", "Log detail"));
            let mut level = diag::Level::parse(&self.prefs.log_level);
            let options = [
                (diag::Level::Error, tr("Iba chyby", "Errors only").to_owned()),
                (diag::Level::Info, tr("Bežná", "Normal").to_owned()),
                (diag::Level::Debug, tr("Podrobná", "Detailed").to_owned()),
            ];
            if combo(ui, "log-level", 200.0, &mut level, &options) {
                self.prefs.log_level = level.code().to_owned();
                diag::set_level(level);
            }
        });
    }

    fn about_card(&mut self, ui: &mut Ui) {
        titled_card(ui, tr("O aplikácii", "About"), |ui| {
            label(ui, text(format!("TaxMath {} · MIT", update::current_version()), 13.5));
            help(
                ui,
                tr(
                    "Experimentálny nástroj, nie daňové poradenstvo. Výsledok pred podaním skontroluj.",
                    "An experimental tool, not tax advice. Check the result before filing.",
                ),
            );
            help(
                ui,
                tr(
                    "Výpisy a projekty ostávajú v počítači. Na internet ide aplikácia iba po kurzy ECB, nové verzie a k asistentovi, ak ho použiješ.",
                    "Statements and projects stay on the computer. The app goes online only for ECB rates, new versions and the assistant, if you use it.",
                ),
            );
            let defaults = AppPrefs {
                recent: self.prefs.recent.clone(),
                window: self.prefs.window,
                last_update_check: self.prefs.last_update_check,
                ..AppPrefs::default()
            };
            let changed = self.prefs != defaults;
            let title = tr("Obnoviť predvolené nastavenia", "Restore default settings");
            if button_enabled(ui, changed, title, Kind::Secondary).clicked() {
                self.prefs = defaults;
            }
        });
    }
}

fn accent_name(accent: Accent) -> &'static str {
    match accent {
        Accent::Green => tr("Zelená", "Green"),
        Accent::Blue => tr("Modrá", "Blue"),
        Accent::Violet => tr("Fialová", "Violet"),
        Accent::Orange => tr("Oranžová", "Orange"),
        Accent::Pink => tr("Ružová", "Pink"),
        Accent::Graphite => tr("Sivá", "Grey"),
    }
}

fn swatch(ui: &mut Ui, accent: Accent, selected: bool) -> bool {
    let c = colors();
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(34.0), Sense::click());
    let name = accent_name(accent);
    response.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::RadioButton, true, selected, name));
    let color = accent_color(accent, c.dark);
    ui.painter().circle_filled(rect.center(), 12.0, color);
    if selected || response.hovered() || response.has_focus() {
        let ring = if selected { color } else { c.line_strong };
        ui.painter().circle_stroke(rect.center(), 15.5, Stroke::new(2.0_f32, ring));
    }
    if selected {
        paint_icon(
            ui.painter(),
            Icon::Check,
            Rect::from_center_size(rect.center(), vec2(12.0, 12.0)),
            c.on_accent,
        );
    }
    let keyboard = response.has_focus()
        && ui.input(|i| i.key_pressed(egui::Key::Enter) || i.key_pressed(egui::Key::Space));
    let clicked = response.clicked() || keyboard;
    response.on_hover_text(name).on_hover_cursor(egui::CursorIcon::PointingHand);
    clicked
}
