//! Krok 3: suma, z čoho vznikla a jednotlivé obchody.

use crate::app::{App, CheckTab, Page};
use crate::pages::check::percent;
use crate::theme::{GAP, bold, colors, text};
use crate::widgets::{Tone, banner, card, help, key_value, label, titled_card, two_columns};
use crate::words::{count, day, tr, trf};
use eframe::egui::{self, Align, Color32, Layout, Margin, Stroke, Ui, vec2};
use egui_extras::{Column, TableBuilder};
use taxmath_core::lots::Disposal;
use taxmath_core::sk::{Category, ForeignIncome, Report, Severity};
use taxmath_core::{Decimal, cents, euro};

impl App {
    pub fn result_page(&mut self, ui: &mut Ui) {
        let (errors, reviews) = (self.issue_count(Severity::Error), self.issue_count(Severity::Review));
        let Some(report) = &self.report else { return self.no_result(ui) };
        let mut open_issues = false;
        if errors > 0 {
            open_issues = banner(
                ui,
                Tone::Bad,
                tr("Výsledok ešte nie je úplný", "The result is not complete yet"),
                &trf!(
                    "{} v dátach. Suma nižšie sa po oprave zmení.",
                    "{} in the data. The amount below will change once fixed.",
                    count(errors, ["chyba", "chyby", "chýb"], ["error", "errors"])
                ),
                Some(tr("Vyriešiť chyby", "Resolve the errors")),
            );
            ui.add_space(GAP);
        }
        total_card(ui, report);
        ui.add_space(GAP);
        two_columns(
            ui,
            |ui, column| {
                if column == 0 { filing_card(ui, report) } else { health_card(ui, report) }
            },
        );
        if errors == 0 && reviews > 0 {
            ui.add_space(GAP);
            open_issues |= banner(
                ui,
                Tone::Warn,
                &count(
                    reviews,
                    ["bod na kontrolu", "body na kontrolu", "bodov na kontrolu"],
                    ["point to check", "points to check"],
                ),
                tr("Tieto rozhodnutia môžu sumu zmeniť.", "These decisions may change the amount."),
                Some(tr("Pozrieť body", "See the points")),
            );
        }
        ui.add_space(GAP);
        categories_card(ui, report);
        ui.add_space(GAP);
        two_columns(ui, |ui, column| {
            if column == 0 {
                let title = tr("Dividendy (§ 51e)", "Dividends (§ 51e)");
                foreign_card(ui, title, &report.dividends, report.dividend_rate);
            } else {
                let title = tr("Úroky a výplaty z ETF (§ 7)", "Interest and ETF payouts (§ 7)");
                let base: Decimal = report.capital.iter().map(|row| row.gross).sum();
                let tax: Decimal = report.capital.iter().map(|row| row.sk_tax).sum();
                let rate = if base.is_zero() { Decimal::ZERO } else { (tax / base).round_dp(2) };
                foreign_card(ui, title, &report.capital, rate);
            }
        });
        ui.add_space(GAP);
        disposals(ui, tr("Zdaniteľné predaje", "Taxable sales"), &report.taxable_disposals);
        disposals(
            ui,
            tr("Oslobodené predaje po roku držby", "Sales exempt after one year"),
            &report.exempt_disposals,
        );
        disposals(ui, tr("Predaje krypta", "Crypto sales"), &report.crypto_disposals);
        if open_issues {
            self.check_tab = CheckTab::Issues;
            self.go(Page::Check);
        }
    }
}

fn total_card(ui: &mut Ui, report: &Report) {
    card(ui, |ui| {
        label(ui, text(tr("Daň z investícií", "Investment tax"), 14.0).color(colors().muted));
        ui.label(bold(euro(report.tax_total), 40.0).color(colors().accent));
        let parts = [
            (tr("obchody § 8", "trades § 8"), report.tax_other_income),
            (tr("úroky § 7", "interest § 7"), report.tax_capital),
            (tr("dividendy § 51e", "dividends § 51e"), report.tax_dividends),
        ];
        let shown: Vec<_> = parts.iter().filter(|(_, tax)| !tax.is_zero()).collect();
        if shown.is_empty() {
            help(
                ui,
                tr("Zo zadaných údajov nevychádza žiadna daň.", "No tax results from the entered data."),
            );
        } else {
            proportion_bar(ui, &parts.map(|(_, tax)| tax));
            let words: Vec<String> =
                shown.iter().map(|(name, tax)| format!("{name}: {}", euro(*tax))).collect();
            help(ui, &words.join("   ·   "));
        }
    });
}

/// Pomer troch častí dane; presné sumy sú v texte pod pásikom.
fn proportion_bar(ui: &mut Ui, parts: &[Decimal; 3]) {
    let total: f32 = parts.iter().map(|part| to_f32(*part)).sum();
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 8.0), egui::Sense::hover());
    let c = colors();
    let mut left = rect.left();
    for (part, strength) in parts.iter().zip([1.0, 0.6, 0.3]) {
        let width = rect.width() * to_f32(*part) / total;
        if width > 0.0 {
            let piece =
                egui::Rect::from_min_size(egui::pos2(left, rect.top()), vec2((width - 2.0).max(1.0), 8.0));
            ui.painter().rect_filled(piece, 4.0, c.soft.lerp_to_gamma(c.accent, strength));
            left += width;
        }
    }
}

fn to_f32(value: Decimal) -> f32 {
    value.to_string().parse().unwrap_or(0.0)
}

fn filing_card(ui: &mut Ui, report: &Report) {
    card(ui, |ui| {
        label(ui, text(tr("Daňové priznanie", "Tax return"), 14.0).color(colors().muted));
        let (title, limit) = if report.must_file {
            (tr("Treba podať", "Must be filed"), tr("nad hranicou", "above the threshold of"))
        } else {
            (
                tr("Podľa údajov netreba", "Not needed by the data"),
                tr("neprekročili hranicu", "not above the threshold of"),
            )
        };
        ui.label(bold(title, 20.0));
        help(
            ui,
            &trf!(
                "Zdaniteľné príjmy {} sú {limit} {}.",
                "Taxable income {} is {limit} {}.",
                euro(report.gross_taxable_income),
                euro(report.filing_threshold)
            )
            .replace("sú neprekročili", "neprekročili"),
        );
        if report.must_file {
            help(ui, &trf!("Termín: {}", "Deadline: {}", day(report.deadline)));
        }
    });
}

fn health_card(ui: &mut Ui, report: &Report) {
    card(ui, |ui| {
        label(
            ui,
            text(tr("Zdravotné poistenie, odhad", "Health insurance, estimate"), 14.0).color(colors().muted),
        );
        ui.label(bold(euro(report.health_estimate), 20.0));
        let year = report.year + 1;
        let rate = percent(report.health_rate);
        help(
            ui,
            &trf!(
                "{rate} zo základov § 7 a § 8. Platí sa zvlášť, poisťovňa ho zúčtuje v roku {year}.",
                "{rate} of the § 7 and § 8 bases. Paid separately; the insurer settles it in {year}."
            ),
        );
    });
}

fn categories_card(ui: &mut Ui, report: &Report) {
    titled_card(ui, tr("Obchody podľa druhu", "Trades by type"), |ui| {
        help(
            ui,
            tr(
                "Každý druh sa zdaňuje zvlášť, strata z jedného neznižuje druhý.",
                "Each type is taxed separately; a loss in one does not reduce another.",
            ),
        );
        let wide = ui.available_width() > 620.0;
        let rows: [(&str, &Category, bool); 4] = [
            (tr("Cenné papiere do roka", "Securities up to one year"), &report.securities, false),
            (tr("Cenné papiere nad rok", "Securities over one year"), &report.securities_exempt, true),
            (tr("CFD a deriváty", "CFDs and derivatives"), &report.derivatives, false),
            (tr("Kryptoaktíva", "Crypto-assets"), &report.crypto, false),
        ];
        let used: Vec<_> =
            rows.iter().filter(|(_, c, _)| !(c.income.is_zero() && c.expense.is_zero())).collect();
        if used.is_empty() {
            help(ui, tr("V tomto roku nie sú žiadne predaje.", "There are no sales in this year."));
            return;
        }
        let numbers = |category: &Category, exempt: bool| {
            let free = if exempt { category.result().max(Decimal::ZERO) } else { category.exemption };
            [category.income, category.expense, free, category.base]
        };
        let titles = [
            tr("Príjmy", "Income"),
            tr("Výdavky", "Expenses"),
            tr("Oslobodené", "Exempt"),
            tr("Základ dane", "Tax base"),
        ];
        if wide {
            number_row(ui, "", &titles.map(str::to_owned), |_| colors().muted, false);
        }
        for (name, category, exempt) in &used {
            let values = numbers(category, *exempt);
            if wide {
                number_row(
                    ui,
                    name,
                    &values.map(euro),
                    |index| if index == 3 { colors().ink } else { colors().muted },
                    true,
                );
            } else {
                label(ui, bold(*name, 14.0));
                for (title, value) in titles.iter().zip(values) {
                    key_value(ui, title, &euro(value));
                }
                ui.add_space(GAP);
            }
        }
        let base = report.securities.base + report.derivatives.base + report.crypto.base;
        key_value(ui, tr("Základ dane § 8 spolu", "Total tax base § 8"), &euro(base));
        help(
            ui,
            tr(
                "Zo zisku z cenných papierov a derivátov je ročne oslobodených spolu 500 €. Krypto toto oslobodenie nemá.",
                "A total of 500 € a year is exempt from the profit on securities and derivatives. Crypto has no such exemption.",
            ),
        );
    });
}

/// Názov vľavo a štyri čísla zarovnané doprava v rovnakých stĺpcoch.
fn number_row(ui: &mut Ui, name: &str, values: &[String; 4], color: impl Fn(usize) -> Color32, strong: bool) {
    let width = 108.0;
    let (rect, _) = ui.allocate_exact_size(
        vec2(ui.available_width(), if strong { 32.0 } else { 22.0 }),
        egui::Sense::hover(),
    );
    let font = |bold_value: bool, size: f32| {
        if bold_value { crate::theme::bold_font(size) } else { egui::FontId::proportional(size) }
    };
    ui.painter().text(rect.left_center(), egui::Align2::LEFT_CENTER, name, font(strong, 14.0), colors().ink);
    for (index, value) in values.iter().enumerate() {
        let right = rect.right() - width * (values.len() - 1 - index) as f32;
        let size = if strong { 13.5 } else { 12.5 };
        ui.painter().text(
            egui::pos2(right, rect.center().y),
            egui::Align2::RIGHT_CENTER,
            value,
            font(strong && index == 3, size),
            color(index),
        );
    }
    ui.painter().hline(rect.x_range(), rect.bottom() + 3.0, Stroke::new(1.0_f32, colors().line));
}

fn foreign_card(ui: &mut Ui, title: &str, rows: &[ForeignIncome], rate: Decimal) {
    titled_card(ui, title, |ui| {
        if rows.is_empty() {
            help(ui, tr("V tomto roku nič.", "Nothing in this year."));
            return;
        }
        let sum = |field: fn(&ForeignIncome) -> Decimal| rows.iter().map(field).sum::<Decimal>();
        key_value(ui, tr("Hrubý príjem", "Gross income"), &euro(sum(|r| r.gross)));
        let tax = trf!("Slovenská daň {}", "Slovak tax {}", percent(rate));
        key_value(ui, &tax, &euro(sum(|r| r.sk_tax)));
        key_value(ui, tr("Uznaná daň zo zahraničia", "Foreign tax credited"), &euro(sum(|r| r.credit)));
        key_value(ui, tr("Doplatok", "Tax due"), &euro(sum(|r| r.due)));
        let states: Vec<&str> = rows.iter().map(|r| r.country.as_str()).filter(|c| *c != "??").collect();
        if !states.is_empty() {
            help(ui, &trf!("Štáty zdroja: {}", "Source countries: {}", states.join(", ")));
        }
    });
}

fn disposals(ui: &mut Ui, title: &str, rows: &[Disposal]) {
    if rows.is_empty() {
        return;
    }
    // Rovnaké zaokrúhlenie ako v tabuľke podľa druhu: najprv súčty, potom rozdiel.
    let sum = |field: fn(&Disposal) -> Decimal| cents(rows.iter().map(field).sum());
    let gain = sum(|row| row.proceeds) - sum(Disposal::expense);
    card(ui, |ui| {
        help(ui, &trf!("Zisk spolu {}", "Total profit {}", euro(gain)));
        egui::CollapsingHeader::new(bold(format!("{title} ({})", rows.len()), 14.5))
            .id_salt(title)
            .show_unindented(ui, |ui| {
                ui.add_space(GAP / 2.0);
                if ui.available_width() > 640.0 {
                    disposal_table(ui, rows);
                } else {
                    for row in rows.iter().take(200) {
                        key_value(ui, &format!("{} · {}", row.name, day(row.sold)), &euro(row.gain()));
                    }
                }
            });
    });
}

fn disposal_table(ui: &mut Ui, rows: &[Disposal]) {
    let right = |ui: &mut Ui, value: String, color: Color32| {
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| ui.label(text(value, 13.0).color(color)));
    };
    egui::Frame::new().inner_margin(Margin::symmetric(0, 2)).show(ui, |ui| {
        TableBuilder::new(ui)
            .cell_layout(Layout::left_to_right(Align::Center))
            .max_scroll_height(360.0)
            .column(Column::exact(100.0))
            .column(Column::exact(100.0))
            .column(Column::remainder().at_least(110.0).clip(true))
            .columns(Column::exact(100.0), 3)
            .header(26.0, |mut header| {
                let titles = [
                    tr("Nákup", "Bought"),
                    tr("Predaj", "Sold"),
                    tr("Papier", "Security"),
                    tr("Príjem", "Income"),
                    tr("Výdavok", "Expense"),
                    tr("Zisk", "Profit"),
                ];
                for (index, title) in titles.into_iter().enumerate() {
                    header.col(|ui| {
                        if index >= 3 {
                            right(ui, title.to_owned(), colors().muted);
                        } else {
                            ui.label(text(title, 12.5).color(colors().muted));
                        }
                    });
                }
            })
            .body(|body| {
                body.rows(28.0, rows.len(), |mut line| {
                    let item = &rows[line.index()];
                    let bought = item.acquired.map_or_else(|| tr("chýba", "missing").to_owned(), day);
                    line.col(|ui| {
                        ui.label(text(bought, 13.0));
                    });
                    line.col(|ui| {
                        ui.label(text(day(item.sold), 13.0));
                    });
                    line.col(|ui| {
                        ui.add(egui::Label::new(text(&item.name, 13.0)).truncate());
                    });
                    let gain = item.gain();
                    let color = if gain < Decimal::ZERO { colors().bad } else { colors().good };
                    line.col(|ui| right(ui, euro(item.proceeds), colors().ink));
                    line.col(|ui| right(ui, euro(item.expense()), colors().ink));
                    line.col(|ui| right(ui, euro(gain), color));
                });
            });
    });
}
