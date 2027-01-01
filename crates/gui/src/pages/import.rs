//! Krok 1: výpisy a kurzy.

use crate::app::{App, Next};
use crate::jobs::Task;
use crate::theme::{GAP, bold, colors, text};
use crate::widgets::{
    Kind, Tone, banner, button, button_enabled, card, chip, drop_zone, heading, help, label, split_row,
    titled_card, two_columns,
};
use crate::words::{count, day, tr, trf};
use eframe::egui::{self, Align, Layout, Ui};
use taxmath_core::model::Statement;

impl App {
    pub fn import_page(&mut self, ui: &mut Ui) {
        if self.project.statements.is_empty() {
            return self.welcome(ui);
        }
        if self.rates_missing {
            let body = match self.fx.last_date() {
                Some(date) => trf!(
                    "Máš transakcie v inej mene a kurzy sú načítané iba do {}.",
                    "You have transactions in another currency and the rates end on {}.",
                    day(date)
                ),
                None => tr(
                    "Máš transakcie v inej mene ako euro. Bez kurzov sa nedajú prepočítať.",
                    "You have transactions in a currency other than the euro. They cannot be converted without rates.",
                )
                .to_owned(),
            };
            let loading = self.jobs.runs(Task::Rates);
            let action = if loading {
                tr("Sťahujem…", "Downloading…")
            } else {
                tr("Stiahnuť kurzy ECB", "Download ECB rates")
            };
            let title = tr("Chýbajú kurzy ECB", "ECB rates are missing");
            if banner(ui, Tone::Warn, title, &body, Some(action)) && !loading {
                self.jobs.download_rates(&ui.ctx().clone());
            }
            ui.add_space(GAP);
        }

        let mut remove = None;
        for (position, statement) in self.project.statements.iter().enumerate() {
            if statement_card(ui, statement) {
                remove = Some(position);
            }
        }
        if let Some(position) = remove {
            self.remove_statement(position);
        }
        let clicked = drop_zone(
            ui,
            tr("Pridať ďalšie výpisy", "Add more statements"),
            tr("Potiahni súbory sem alebo ich vyber", "Drag files here or choose them"),
            tr("Vybrať súbory", "Choose files"),
            true,
        );
        if clicked {
            self.choose_statements(&ui.ctx().clone());
        }
        ui.add_space(GAP);
        self.rates_card(ui);
    }

    fn welcome(&mut self, ui: &mut Ui) {
        let clicked = drop_zone(
            ui,
            tr("Pridaj výpis od brokera", "Add a broker statement"),
            tr(
                "Potiahni súbory sem alebo ich vyber. Zostanú v tomto počítači.",
                "Drag files here or choose them. They stay on this computer.",
            ),
            tr("Vybrať súbory", "Choose files"),
            false,
        );
        let ctx = ui.ctx().clone();
        if clicked {
            self.choose_statements(&ctx);
        }
        ui.add_space(GAP);
        two_columns(ui, |ui, column| {
            if column == 0 {
                titled_card(ui, tr("Čo sa dá načítať", "What can be loaded"), |ui| {
                    for (broker, formats) in [
                        ("Trading 212", "PDF, CSV"),
                        ("Revolut", tr("PDF Profit and Loss", "Profit and Loss PDF")),
                        ("eToro", "XLSX"),
                        ("XTB", "XLSX"),
                        ("Interactive Brokers", "CSV"),
                        (
                            tr("Iný broker", "Another broker"),
                            tr("vlastné CSV alebo XLSX", "custom CSV or XLSX"),
                        ),
                    ] {
                        crate::widgets::key_value(ui, broker, formats);
                    }
                    help(
                        ui,
                        tr(
                            "Riadok, ktorému aplikácia nerozumie, ukáže ako chybu. Nikdy ho ticho nevynechá.",
                            "A row the app does not understand is shown as an error. It is never silently skipped.",
                        ),
                    );
                });
            } else {
                titled_card(ui, tr("Ešte nemáš výpis?", "No statement yet?"), |ui| {
                    help(
                        ui,
                        tr(
                            "Pozri si celý postup na vymyslených údajoch alebo pokračuj v uloženej práci.",
                            "See the whole process on made-up data, or continue your saved work.",
                        ),
                    );
                    ui.add_space(GAP / 2.0);
                    ui.horizontal_wrapped(|ui| {
                        if button(ui, tr("Vyskúšať ukážku", "Try the demo"), Kind::Secondary).clicked() {
                            self.request(&ctx, Next::Demo);
                        }
                        if button(ui, tr("Otvoriť projekt", "Open a project"), Kind::Secondary).clicked() {
                            self.request(&ctx, Next::ChooseFile);
                        }
                    });
                    let recent: Vec<_> = self.prefs.recent.iter().take(3).cloned().collect();
                    for path in recent {
                        let name = path.file_stem().unwrap_or_default().to_string_lossy().into_owned();
                        if button(ui, &name, Kind::Quiet).clicked() {
                            self.request(&ctx, Next::Open(path));
                        }
                    }
                });
            }
        });
    }

    fn rates_card(&mut self, ui: &mut Ui) {
        card(ui, |ui| {
            heading(ui, tr("Kurzy ECB", "ECB rates"));
            let state = match self.fx.last_date() {
                Some(date) => trf!("Načítané do {}.", "Loaded up to {}.", day(date)),
                None => tr(
                    "Nie sú načítané. Treba ich iba pri transakciách v inej mene ako euro.",
                    "Not loaded. They are needed only for transactions in a currency other than the euro.",
                )
                .to_owned(),
            };
            help(ui, &state);
            ui.horizontal_wrapped(|ui| {
                let loading = self.jobs.runs(Task::Rates);
                let title = if self.fx.last_date().is_some() {
                    tr("Stiahnuť najnovšie", "Download the latest")
                } else {
                    tr("Stiahnuť z ECB", "Download from the ECB")
                };
                if button_enabled(ui, !loading, title, Kind::Secondary).clicked() {
                    self.jobs.download_rates(&ui.ctx().clone());
                }
                if button(ui, tr("Načítať zo súboru", "Load from a file"), Kind::Quiet).clicked()
                    && let Some(path) =
                        rfd::FileDialog::new().add_filter(tr("Kurzy", "Rates"), &["csv"]).pick_file()
                {
                    self.load_rates(path);
                }
                if loading {
                    ui.spinner();
                }
            });
            help(
                ui,
                tr(
                    "Z ECB sa iba sťahuje verejný súbor s kurzami. Tvoje údaje sa neposielajú.",
                    "Only the public rates file is downloaded from the ECB. Your data is not sent.",
                ),
            );
        });
    }
}

/// Vracia `true`, keď používateľ klikne na Odstrániť.
fn statement_card(ui: &mut Ui, statement: &Statement) -> bool {
    let unresolved = statement.skipped.iter().filter(|row| row.important).count();
    let mut remove = false;
    card(ui, |ui| {
        let wide = ui.available_width() > 520.0;
        split_row(
            ui,
            if wide { 270.0 } else { 96.0 },
            Layout::right_to_left(Align::Center),
            |ui| {
                ui.add(egui::Label::new(bold(&statement.source_file, 14.0)).truncate());
                let mut details = vec![
                    statement.broker.clone(),
                    count(statement.events.len(), ["záznam", "záznamy", "záznamov"], ["record", "records"]),
                ];
                let dates = || statement.events.iter().map(|event| event.time.date());
                if let (Some(first), Some(last)) = (dates().min(), dates().max()) {
                    details.push(format!("{} – {}", day(first), day(last)));
                }
                label(ui, text(details.join(" · "), 14.0).color(colors().muted));
                if !wide {
                    status_chip(ui, unresolved);
                }
            },
            |ui| {
                remove = button(ui, tr("Odstrániť", "Remove"), Kind::Quiet).clicked();
                if wide {
                    status_chip(ui, unresolved);
                }
            },
        );
    });
    remove
}

fn status_chip(ui: &mut Ui, unresolved: usize) {
    if unresolved == 0 {
        chip(ui, tr("V poriadku", "OK"), Tone::Good);
    } else {
        let words = count(
            unresolved,
            ["nejasný riadok", "nejasné riadky", "nejasných riadkov"],
            ["unclear row", "unclear rows"],
        );
        chip(ui, &words, Tone::Warn);
    }
}
