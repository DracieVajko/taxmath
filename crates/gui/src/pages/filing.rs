//! Krok 4: podklady do Excelu, riadky tlačiva a postup podania.

use crate::app::App;
use crate::theme::{GAP, bold, colors, text};
use crate::widgets::{Tone, banner, card, heading, help, key_value, label, titled_card, two_columns};
use crate::words::{day, tr, trf};
use eframe::egui::{self, Align, Layout, Sense, Stroke, Ui, vec2};
use taxmath_core::euro;
use taxmath_core::rules::Rules;
use taxmath_core::sk::{Report, Severity};

impl App {
    pub fn file_page(&mut self, ui: &mut Ui) {
        let errors = self.issue_count(Severity::Error);
        if self.report.is_none() {
            return self.no_result(ui);
        }
        if errors > 0 {
            let clicked = banner(
                ui,
                Tone::Bad,
                tr("Ešte nepodávaj", "Do not file yet"),
                tr(
                    "V dátach sú chyby, čísla nižšie nie sú konečné.",
                    "There are errors in the data; the numbers below are not final.",
                ),
                Some(tr("Vyriešiť chyby", "Resolve the errors")),
            );
            if clicked {
                self.check_tab = crate::app::CheckTab::Issues;
                self.go(crate::app::Page::Check);
                return;
            }
            ui.add_space(GAP);
        }
        let Some(report) = &self.report else { return };
        lines_card(ui, report);
        let Ok(rules) = Rules::for_year(report.year) else { return };
        ui.add_space(GAP);
        two_columns(ui, |ui, column| {
            if column == 0 {
                titled_card(ui, tr("Dokedy", "By when"), |ui| {
                    let filing = &rules.filing;
                    key_value(ui, tr("Podanie a platba", "Filing and payment"), &day(filing.deadline));
                    key_value(
                        ui,
                        tr("Po oznámení o odklade", "After a notice of extension"),
                        &day(filing.deadline_extended),
                    );
                    key_value(
                        ui,
                        tr("Odklad so zahraničným príjmom", "Extension with foreign income"),
                        &day(filing.deadline_foreign),
                    );
                    help(
                        ui,
                        &trf!(
                            "Odklad treba oznámiť do {}.",
                            "The extension must be announced by {}.",
                            day(filing.deadline)
                        ),
                    );
                    ui.add_space(GAP / 2.0);
                    key_value(ui, tr("Variabilný symbol", "Payment reference"), &filing.variable_symbol);
                    if !filing.lines_verified {
                        help(
                            ui,
                            tr(
                                "Pred platbou ho over na portáli Finančnej správy.",
                                "Check it on the Financial Administration portal before paying.",
                            ),
                        );
                    }
                });
            } else {
                titled_card(ui, tr("Ako na to", "How to do it"), |ui| {
                    let steps = [
                        tr(
                            "Ulož podklady do Excelu. Je v nich súhrn, všetky predaje, dividendy aj upozornenia pre prípad kontroly.",
                            "Save the summary to Excel. It holds the totals, all sales, dividends and notices in case of an inspection.",
                        ),
                        tr(
                            "Na portáli Finančnej správy otvor priznanie fyzickej osoby typu B.",
                            "Open the type B return for individuals on the Financial Administration portal.",
                        ),
                        tr(
                            "Doplň osobné údaje a mzdu podľa potvrdenia od zamestnávateľa.",
                            "Fill in your personal data and salary from the employer's certificate.",
                        ),
                        tr("Prepíš riadky z tabuľky vyššie.", "Copy the lines from the table above."),
                        tr(
                            "Zahraničné príjmy rozpíš po štátoch v oddiele XIII.",
                            "List foreign income by country in section XIII.",
                        ),
                        tr(
                            "Podaj priznanie a zaplať daň na svoj účet daňovníka.",
                            "Submit the return and pay the tax to your taxpayer account.",
                        ),
                        tr(
                            "Zdravotné poistenie doplatíš až po ročnom zúčtovaní.",
                            "You pay health insurance only after the annual settlement.",
                        ),
                    ];
                    for (index, step) in steps.into_iter().enumerate() {
                        ui.horizontal_top(|ui| {
                            let (rect, _) = ui.allocate_exact_size(vec2(22.0, 22.0), Sense::hover());
                            ui.painter().circle_filled(rect.center(), 11.0, colors().accent_soft);
                            ui.painter().text(
                                rect.center(),
                                egui::Align2::CENTER_CENTER,
                                index + 1,
                                crate::theme::bold_font(12.5),
                                colors().accent,
                            );
                            label(ui, text(step, 13.5));
                        });
                    }
                });
            }
        });
        ui.add_space(GAP);
        banner(
            ui,
            Tone::Info,
            tr("Čo aplikácia nepočíta", "What the app does not calculate"),
            tr(
                "Opcie, štátne dlhopisy, staking, akcie od zamestnávateľa ani dlhodobé investičné sporenie. Nenahrádza daňového poradcu.",
                "Options, government bonds, staking, employer shares and long-term investment saving. It does not replace a tax adviser.",
            ),
            None,
        );
    }
}

fn lines_card(ui: &mut Ui, report: &Report) {
    card(ui, |ui| {
        heading(ui, tr("Riadky priznania typu B", "Lines of the type B return"));
        if report.lines.is_empty() {
            help(
                ui,
                tr(
                    "Do priznania sa z investícií nič neuvádza.",
                    "Nothing from investments goes into the return.",
                ),
            );
            return;
        }
        if !report.lines_verified {
            help(
                ui,
                &trf!(
                    "Čísla riadkov sú z tlačiva za rok 2025. Porovnaj ich s tlačivom {}.",
                    "The line numbers come from the 2025 form. Compare them with the form {}.",
                    report.form
                ),
            );
        }
        for line in &report.lines {
            let value = if line.place.ends_with("r. 08") {
                format!("{}\u{a0}%", line.value)
            } else {
                euro(line.value)
            };
            let row = ui.horizontal(|ui| {
                let wide = ui.available_width() > 520.0;
                let width = if wide { 160.0 } else { 118.0 };
                ui.allocate_ui_with_layout(vec2(width, 20.0), Layout::left_to_right(Align::Center), |ui| {
                    ui.set_min_width(width);
                    ui.add(egui::Label::new(text(line.place, 13.0).color(colors().muted)).truncate());
                });
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.label(bold(value, 13.5));
                    ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                        ui.add(egui::Label::new(text(line.label, 13.5)).truncate());
                    });
                });
            });
            let rect = row.response.rect;
            ui.painter().hline(rect.x_range(), rect.bottom() + 3.0, Stroke::new(1.0_f32, colors().line));
        }
    });
}
