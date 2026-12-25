//! Päť obrazoviek aplikácie podľa schváleného návrhu.

use crate::app::{App, ChatLine, Tab};
use crate::lang::{t, tf};
use crate::widgets::{
    self, Tone, button, card, card_title, chips, hint, ink, kv, line, line_strong, muted, notice, page_title,
    parse_amount, section, soft, surface,
};
use eframe::egui::{self, Align, CornerRadius, Layout, Margin, RichText, Sense, Stroke, Ui, pos2, vec2};
use egui_extras::{Column, TableBuilder};
use taxmath_core::euro;
use taxmath_core::fx::FxMethod;
use taxmath_core::lots::{CostMethod, Disposal};
use taxmath_core::model::Asset;
use taxmath_core::rules::{Rules, SUPPORTED_YEARS};
use taxmath_core::sk::{
    Category, DividendProfitYear, EtfDistribution, ForeignIncome, HealthInsurer, Report, Severity,
    TaxpayerStatus,
};

const ROW: f32 = 30.0;

// ------------------------------------------------------------------ pomocné

fn money_cell(ui: &mut Ui, value: impl Into<RichText>) {
    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
        ui.label(value.into());
    });
}

fn table_header(ui: &mut Ui, title: &str, align_right: bool) {
    let rect = ui.max_rect();
    ui.painter().rect_filled(rect, 0.0, soft());
    ui.painter().hline(rect.x_range(), rect.bottom(), Stroke::new(1.0_f32, line()));
    let text = RichText::new(title.to_uppercase()).size(11.0).strong().color(muted());
    if align_right {
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.label(text);
        });
    } else {
        ui.label(text);
    }
}

fn sum(rows: &[ForeignIncome], field: fn(&ForeignIncome) -> taxmath_core::Decimal) -> taxmath_core::Decimal {
    rows.iter().map(field).sum()
}

fn fieldset(ui: &mut Ui, title: &str, add: impl FnOnce(&mut Ui)) {
    egui::Frame::new()
        .fill(surface())
        .stroke(Stroke::new(1.0_f32, line()))
        .corner_radius(CornerRadius::same(12))
        .inner_margin(Margin::symmetric(16, 13))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(RichText::new(title).size(12.5).strong());
            ui.add_space(2.0);
            add(ui);
        });
}

fn radio(ui: &mut Ui, selected: bool, title: &str, help: &str) -> bool {
    // Natívny prepínač je klikateľný aj na texte a čítač obrazovky ho vie vybrať.
    let response = ui.add(egui::RadioButton::new(selected, RichText::new(title).size(12.5)));
    if !help.is_empty() {
        ui.label(RichText::new(help).size(11.0).color(muted()));
    }
    response.clicked()
}

fn file_badge(name: &str) -> &'static str {
    match name.rsplit_once('.').map(|(_, ext)| ext.to_lowercase()).as_deref() {
        Some("pdf") => "PDF",
        Some("csv") => "CSV",
        Some("xlsx") => "XLSX",
        _ => t("SÚBOR"),
    }
}

fn file_row(ui: &mut Ui, badge: &str, title: &str, info: &str, action: impl FnOnce(&mut Ui)) {
    egui::Frame::new()
        .fill(surface())
        .stroke(Stroke::new(1.0_f32, line()))
        .corner_radius(CornerRadius::same(11))
        .inner_margin(Margin::symmetric(15, 11))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                let (rect, _) = ui.allocate_exact_size(vec2(34.0, 34.0), Sense::hover());
                ui.painter().rect_filled(rect, 8.0, widgets::green_soft());
                ui.painter().text(
                    rect.center(),
                    egui::Align2::CENTER_CENTER,
                    badge,
                    egui::FontId::proportional(10.0),
                    widgets::green_dark(),
                );
                ui.vertical(|ui| {
                    ui.set_max_width(ui.available_width() - 90.0);
                    ui.label(RichText::new(title).size(12.5).strong());
                    ui.label(RichText::new(info).size(11.5).color(muted()));
                });
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| action(ui));
            });
        });
}

fn timeline(ui: &mut Ui, items: &[(&str, &str)]) {
    for (index, (title, text)) in items.iter().enumerate() {
        ui.horizontal_top(|ui| {
            let (rect, _) = ui.allocate_exact_size(vec2(14.0, 40.0), Sense::hover());
            let x = rect.center().x;
            let top = if index == 0 { rect.center().y } else { rect.top() };
            let bottom = if index + 1 == items.len() { rect.center().y } else { rect.bottom() };
            ui.painter().line_segment([pos2(x, top), pos2(x, bottom)], Stroke::new(2.0_f32, line_strong()));
            ui.painter().circle_filled(pos2(x, rect.top() + 7.0), 5.0, surface());
            ui.painter().circle_stroke(
                pos2(x, rect.top() + 7.0),
                5.0,
                Stroke::new(2.0_f32, widgets::green()),
            );
            ui.vertical(|ui| {
                ui.label(RichText::new(*title).size(12.5).strong());
                ui.label(RichText::new(*text).size(12.0).color(muted()));
            });
        });
        ui.add_space(4.0);
    }
}

// ------------------------------------------------------------------ App
impl App {
    pub fn statements_view(&mut self, ui: &mut Ui) {
        let rates = self.fx.last_date();
        chips(
            ui,
            &[
                (
                    &match rates {
                        Some(date) => {
                            format!("{} {}", t("Kurzy ECB načítané do"), date.format("%-d. %-m. %Y"))
                        }
                        None => t("Kurzy ECB nenačítané").to_owned(),
                    },
                    if rates.is_some() { Tone::Ok } else { Tone::Warn },
                ),
                (
                    &tf("{count} súborov", &[("count", self.project.statements.len().to_string())]),
                    Tone::Plain,
                ),
            ],
        );
        ui.add_space(14.0);

        let mut remove = None;
        for (position, statement) in self.project.statements.iter().enumerate() {
            let open = statement.skipped.iter().filter(|s| s.important).count();
            let info = format!(
                "{} · {} · {}",
                statement.broker,
                tf("{count} záznamov", &[("count", statement.events.len().to_string())]),
                if open == 0 {
                    t("0 nevyriešených").to_owned()
                } else {
                    tf("{open} nevyriešených", &[("open", open.to_string())])
                }
            );
            file_row(ui, file_badge(&statement.source_file), &statement.source_file, &info, |ui| {
                if button(ui, t("Odstrániť"), false).clicked() {
                    remove = Some(position);
                }
            });
            ui.add_space(8.0);
        }
        if let Some(position) = remove {
            self.project.statements.remove(position);
            self.changed();
        }

        widgets::dashed_box(ui, |ui| {
            ui.vertical_centered(|ui| {
                ui.label(RichText::new(t("Pridať ďalšie výpisy")).size(13.0).strong());
                ui.add_space(2.0);
                ui.add(
                    egui::Label::new(
                        RichText::new(
                            "Trading 212 (PDF, CSV), eToro a XTB (.xlsx), Interactive Brokers (.csv), \
                             vlastné CSV alebo Excel. Súbory môžeš aj presunúť do okna.",
                        )
                        .size(12.0)
                        .color(muted()),
                    )
                    .wrap(),
                );
                ui.add_space(8.0);
                if button(ui, t("Vybrať súbory"), true).clicked() {
                    let files =
                        rfd::FileDialog::new().add_filter("Výpisy", &["csv", "xlsx", "pdf"]).pick_files();
                    for path in files.unwrap_or_default() {
                        self.jobs.import(ui.ctx(), path);
                    }
                }
            });
        });

        ui.add_space(16.0);
        ui.columns(2, |columns| {
            card(&mut columns[0], |ui| {
                card_title(ui, t("Kurzy ECB"));
                ui.add_space(2.0);
                match rates {
                    Some(date) => ui.label(
                        RichText::new(format!("{} {}.", t("Načítané do"), date.format("%-d. %-m. %Y")))
                            .size(12.5),
                    ),
                    None => ui.label(
                        RichText::new(t("Potrebné, ak máš obchody alebo dividendy v inej mene ako euro."))
                            .size(12.5)
                            .color(muted()),
                    ),
                };
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    if ui
                        .add_enabled(
                            !self.jobs.busy(),
                            egui::Button::new(t("Stiahnuť z ECB")).corner_radius(8),
                        )
                        .clicked()
                    {
                        self.jobs.download_rates(ui.ctx());
                    }
                    if ui.button(t("Načítať súbor")).clicked()
                        && let Some(path) = rfd::FileDialog::new().add_filter("Kurzy", &["csv"]).pick_file()
                    {
                        self.load_rates(path);
                    }
                });
                ui.add_space(4.0);
                hint(
                    ui,
                    "Stiahnutie je jediný prípad, keď sa aplikácia pripája na internet. \
                     Neposiela žiadne tvoje dáta.",
                );
            });
            card(&mut columns[1], |ui| {
                card_title(ui, t("Čo importér overuje"));
                ui.add_space(2.0);
                ui.add(
                    egui::Label::new(
                        RichText::new(
                            "Stĺpce sa hľadajú podľa názvu, nie poradia. Neznámy riadok nikdy \
                             nezmizne potichu: skončí ako chyba a výsledok je označený ako neúplný. \
                             V PDF Trading 212 sa rozpozná aj rozdelenie akcií (BYND 1 : 30 dňa \
                             14. 8. 2026).",
                        )
                        .size(12.0)
                        .color(muted()),
                    )
                    .wrap(),
                );
                ui.add_space(6.0);
                ui.label(
                    RichText::new(
                        t("Rezident SR · zdaňovací rok {year} · pravidlá podľa roka")
                            .replace("{year}", &self.project.settings.year.to_string()),
                    )
                    .size(11.5)
                    .color(muted()),
                );
            });
        });

        ui.add_space(14.0);
        notice(
            ui,
            Tone::Warn,
            t("Staršie výpisy"),
            "",
            "Na výpočet zisku treba celú históriu účtu, nielen jeden rok. Bez starších \
             nákupov by predaj hlásil chýbajúcu nákupnú cenu.",
        );

        if self.report.is_some() {
            ui.add_space(14.0);
            if button(ui, t("Pokračovať na Nástroje"), true).clicked() {
                self.tab = Tab::Instruments;
            }
        }
    }

    pub fn instruments_view(&mut self, ui: &mut Ui) {
        let unclear = self
            .instruments
            .iter()
            .filter(|(_, instrument)| fund_hint(&instrument.country, instrument.asset).is_some())
            .count();
        let overrides = self.project.overrides.len();
        chips(
            ui,
            &[
                (&tf("{count} nástrojov", &[("count", self.instruments.len().to_string())]), Tone::Ok),
                (
                    &if unclear == 0 {
                        t("ETF a ETC nie sú sporné").to_owned()
                    } else {
                        tf("{unclear} možných ETF/ETC na overenie", &[("unclear", unclear.to_string())])
                    },
                    if unclear == 0 { Tone::Ok } else { Tone::Warn },
                ),
                (&tf("{overrides} ručných opráv", &[("overrides", overrides.to_string())]), Tone::Plain),
            ],
        );
        ui.add_space(12.0);
        notice(
            ui,
            Tone::Warn,
            t("Druh papiera sa odhaduje"),
            "",
            "PDF výpis neuvádza názov fondu, iba ticker a ISIN, preto sa ETF nedá spoľahlivo určiť \
             automaticky. Pri každom nástroji je návrh, ktorý môžeš potvrdiť hromadne alebo prepísať; \
             oprava sa uloží k ISIN a pri ďalšom importe sa použije sama.",
        );
        ui.add_space(12.0);
        if self.instruments.is_empty() {
            ui.label(RichText::new(t("Najprv pridaj výpisy.")).color(muted()));
            return;
        }
        ui.horizontal(|ui| {
            ui.label(RichText::new(t("Hľadať")).size(12.0).strong());
            ui.add(
                egui::TextEdit::singleline(&mut self.filter)
                    .desired_width(260.0)
                    .hint_text(t("ISIN, ticker alebo názov")),
            );
            if !self.filter.is_empty() && ui.small_button("×").clicked() {
                self.filter.clear();
            }
        });
        ui.add_space(8.0);

        let needle = self.filter.to_lowercase();
        let keys: Vec<String> = self
            .instruments
            .iter()
            .filter(|(key, i)| {
                key.to_lowercase().contains(&needle) || i.name.to_lowercase().contains(&needle)
            })
            .map(|(key, _)| key.clone())
            .collect();

        let mut bulk = None;
        ui.horizontal_wrapped(|ui| {
            ui.label(
                RichText::new(tf(
                    "{shown} z {total} nástrojov",
                    &[("shown", keys.len().to_string()), ("total", self.instruments.len().to_string())],
                ))
                .size(12.0)
                .color(muted()),
            );
            ui.add_space(6.0);
            for asset in [Asset::Etf, Asset::Etc, Asset::Stock] {
                if widgets::button(ui, &format!("{} {}", t("Označiť ako"), asset_label(asset)), false)
                    .clicked()
                {
                    bulk = Some(asset);
                }
            }
        });
        if let Some(asset) = bulk {
            for key in &keys {
                let imported = self.instruments[key].asset;
                let mut value = self.project.overrides.get(key).cloned().unwrap_or_default();
                value.asset = (asset != imported).then_some(asset);
                self.project.overrides.insert(key.clone(), value);
            }
            self.changed();
        }
        ui.add_space(8.0);

        let mut changed = false;
        egui::Frame::new()
            .fill(surface())
            .stroke(Stroke::new(1.0_f32, line()))
            .corner_radius(CornerRadius::same(12))
            .inner_margin(Margin::symmetric(4, 4))
            .show(ui, |ui| {
                TableBuilder::new(ui)
                    .vscroll(false)
                    .cell_layout(Layout::left_to_right(Align::Center))
                    .column(Column::initial(150.0).at_least(110.0))
                    .column(Column::remainder().at_least(120.0).clip(true))
                    .column(Column::exact(140.0))
                    .column(Column::exact(140.0))
                    .column(Column::exact(70.0))
                    .header(ROW + 6.0, |mut header| {
                        for (index, title) in
                            [t("ISIN / symbol"), t("Názov"), "Druh", t("Regulovaný"), t("Štát")]
                                .into_iter()
                                .enumerate()
                        {
                            header.col(|ui| table_header(ui, title, index >= 3));
                        }
                    })
                    .body(|body| {
                        body.rows(42.0, keys.len(), |mut row| {
                            let key = &keys[row.index()];
                            let imported = &self.instruments[key];
                            let mut value = self.project.overrides.get(key).cloned().unwrap_or_default();
                            let before = value.clone();
                            row.col(|ui| {
                                ui.label(RichText::new(key).monospace().size(12.0));
                            });
                            row.col(|ui| {
                                ui.vertical(|ui| {
                                    ui.label(RichText::new(&imported.name).size(12.5));
                                    if let Some(text) =
                                        fund_hint(&imported.country, value.asset.unwrap_or(imported.asset))
                                    {
                                        ui.label(RichText::new(text).size(10.5).color(widgets::amber()));
                                    }
                                });
                            });
                            let mut asset = value.asset.unwrap_or(imported.asset);
                            row.col(|ui| {
                                egui::ComboBox::from_id_salt(("asset", key))
                                    .selected_text(RichText::new(asset_label(asset)).size(12.5))
                                    .width(130.0)
                                    .show_ui(ui, |ui| {
                                        for option in Asset::ALL {
                                            ui.selectable_value(&mut asset, option, asset_label(option));
                                        }
                                    });
                            });
                            value.asset = (asset != imported.asset).then_some(asset);
                            row.col(|ui| {
                                if !matches!(asset, Asset::Crypto | Asset::Derivative) {
                                    let mut regulated = value.regulated_market.unwrap_or(true);
                                    widgets::toggle_pill(ui, &mut regulated);
                                    value.regulated_market = (!regulated).then_some(false);
                                }
                            });
                            row.col(|ui| {
                                let mut country =
                                    value.country.clone().unwrap_or_else(|| imported.country.clone());
                                if ui
                                    .add(
                                        egui::TextEdit::singleline(&mut country)
                                            .char_limit(2)
                                            .desired_width(46.0),
                                    )
                                    .changed()
                                {
                                    let country = country.to_uppercase();
                                    value.country = (country != imported.country).then_some(country);
                                }
                            });
                            if value != before {
                                self.project.overrides.insert(key.clone(), value);
                                changed = true;
                            }
                        });
                    });
            });
        ui.add_space(6.0);
        hint(
            ui,
            "Oprava regulovaného trhu na „nie“ zruší jednoročné oslobodenie pre daný papier. \
             Sporné prípady ostávajú v zozname „Skontroluj“ s dopadom v eurách.",
        );
        if changed {
            self.changed();
        }
    }

    /// Panel registrácie v systéme. Stav prepínačov vychádza zo skutočných
    /// položiek na disku, nie z uložených volieb projektu.
    pub fn system_panel(&mut self, ui: &mut Ui) {
        let status = self.integration_status.clone();
        fieldset(ui, t("Systém a spustenie"), |ui| {
            ui.add_space(3.0);
            ui.label(RichText::new(t("Aplikácia")).size(12.0).strong());
            ui.add(
                egui::Label::new(
                    RichText::new(status.exe.display().to_string()).monospace().size(10.5).color(muted()),
                )
                .truncate(),
            );
            ui.add_space(6.0);

            let mut search_on = status.search_registered;
            let search_response = ui.add_enabled(
                !status.inside_app_bundle,
                egui::Checkbox::new(
                    &mut search_on,
                    RichText::new(t(
                        "Nájdeš ma vo vyhľadávaní systému (Štart, Spotlight, spúšťač aplikácií)",
                    ))
                    .size(12.5),
                ),
            );
            if search_response.changed() {
                self.set_search_visible(search_on);
            }
            if status.inside_app_bundle {
                hint(ui, t("Aplikácia beží z .app balíka; Spotlight ho indexuje automaticky."));
            } else if status.search_registered && !status.search_current {
                ui.label(
                    RichText::new(t("Položka ukazuje na starú kópiu aplikácie — obnoví sa pri štarte alebo tlačidlom nižšie."))
                        .size(11.5)
                        .color(widgets::amber()),
                );
            }
            if let Some(path) = &status.search_entry {
                ui.label(RichText::new(t("Položka vyhľadávania")).size(11.0).strong().color(muted()));
                ui.add(
                    egui::Label::new(
                        RichText::new(path.display().to_string()).monospace().size(10.5).color(muted()),
                    )
                    .truncate(),
                );
            }
            ui.add_space(6.0);

            let mut login_on = status.autostart_registered;
            let login_response =
                ui.checkbox(&mut login_on, RichText::new(t("Spúšťať pri prihlásení do systému")).size(12.5));
            if login_response.changed() {
                self.set_start_at_login(login_on);
            }
            if let Some(path) = &status.autostart_entry {
                ui.label(RichText::new(t("Položka prihlásenia")).size(11.0).strong().color(muted()));
                ui.add(
                    egui::Label::new(
                        RichText::new(path.display().to_string()).monospace().size(10.5).color(muted()),
                    )
                    .truncate(),
                );
            }
            hint(
                ui,
                t(
                    "Položky sú obyčajné súbory na uvedených cestách. Môžeš ich zmazať aj ručne (napr. priečinok Startup vo Windows); aplikácia si to pri ďalšom štarte všimne a prepínač tomu prispôsobí.",
                ),
            );
            ui.add_space(4.0);
            if button(ui, t("Znova skontrolovať"), false).clicked() {
                self.reconcile_integration();
            }
        });
    }

    pub fn settings_view(&mut self, ui: &mut Ui) {
        let residency = self.project.settings.residency.clone();
        let status = status_label(self.project.settings.status);
        chips(
            ui,
            &[
                (&format!("Rok {}", self.project.settings.year), Tone::Ok),
                (
                    &if residency == "SK" {
                        t("Rezident Slovenskej republiky").to_owned()
                    } else {
                        tf(
                            "Rezidencia {residency} – zatiaľ nepodporovaná",
                            &[("residency", residency.clone())],
                        )
                    },
                    if residency == "SK" { Tone::Ok } else { Tone::Warn },
                ),
                (status, Tone::Plain),
            ],
        );
        if residency != "SK" {
            ui.add_space(8.0);
            notice(
                ui,
                Tone::Warn,
                "Rezidencia",
                "",
                "Výpočet sa robí zatiaľ iba pre daňového rezidenta SR. Inú rezidenciu appka \
                 odmietne, aby nevrátila nesprávne číslo.",
            );
        }
        ui.add_space(10.0);
        let before = self.project.settings.clone();
        if residency != "SK" {
            fieldset(ui, t("Daňovník"), |ui| {
                ui.add_space(3.0);
                ui.label(RichText::new(t("Daňová rezidencia")).size(12.0).strong());
                egui::ComboBox::from_id_salt("residency-other")
                    .selected_text(taxmath_core::countries::label(&self.project.settings.residency))
                    .width(ui.available_width())
                    .show_ui(ui, |ui| {
                        for country in taxmath_core::countries::all() {
                            ui.selectable_value(
                                &mut self.project.settings.residency,
                                country.code.clone(),
                                format!("{} ({})", country.name, country.code),
                            );
                        }
                    });
                ui.add_space(5.0);
                ui.label(RichText::new(t("Jazyk aplikácie")).size(12.0).strong());
                egui::ComboBox::from_id_salt("language-other")
                    .selected_text(if self.project.settings.language == "sk" {
                        "Slovenčina"
                    } else {
                        "English"
                    })
                    .width(ui.available_width())
                    .show_ui(ui, |ui| {
                        ui.selectable_value(&mut self.project.settings.language, "en".to_owned(), "English");
                        ui.selectable_value(
                            &mut self.project.settings.language,
                            "sk".to_owned(),
                            "Slovenčina",
                        );
                    });
            });
            ui.add_space(12.0);
            country_rules_panel(ui, &residency);
            ui.add_space(12.0);
            self.system_panel(ui);
            if self.project.settings != before {
                self.changed();
            }
            return;
        }
        ui.columns(2, |columns| {
            let (first, second) = columns.split_at_mut(1);
            let left = &mut first[0];
            let right = &mut second[0];

            fieldset(left, t("Daňovník"), |ui| {
                ui.add_space(3.0);
                ui.label(RichText::new(t("Zdaňovací rok")).size(12.0).strong());
                ui.horizontal(|ui| {
                    for year in SUPPORTED_YEARS {
                        if widgets::year_pill(ui, year, self.project.settings.year == year) {
                            self.project.settings.year = year;
                        }
                    }
                });
                hint(ui, t("Ďalšie roky pribudnú po overení pravidiel."));
                ui.add_space(5.0);
                ui.label(RichText::new(t("Daňová rezidencia")).size(12.0).strong());
                egui::ComboBox::from_id_salt("residency")
                    .selected_text(taxmath_core::countries::label(&self.project.settings.residency))
                    .width(ui.available_width())
                    .show_ui(ui, |ui| {
                        for country in taxmath_core::countries::all() {
                            ui.selectable_value(
                                &mut self.project.settings.residency,
                                country.code.clone(),
                                format!("{} ({})", country.name, country.code),
                            );
                        }
                    });
                hint(ui, t("Počíta sa zatiaľ iba pre SK; iné krajiny appka odmietne."));
                ui.add_space(5.0);
                ui.label(RichText::new(t("Stav daňovníka")).size(12.0).strong());
                egui::ComboBox::from_id_salt("status")
                    .selected_text(status_label(self.project.settings.status))
                    .width(ui.available_width())
                    .show_ui(ui, |ui| {
                        for option in TaxpayerStatus::ALL {
                            ui.selectable_value(
                                &mut self.project.settings.status,
                                option,
                                status_label(option),
                            );
                        }
                    });
                hint(ui, t("Ovplyvňuje odhad zdravotných odvodov a ročné zúčtovanie."));
            });

            left.add_space(12.0);
            fieldset(left, t("Zdravotné poistenie"), |ui| {
                ui.checkbox(
                    &mut self.project.settings.health_insured_in_sk,
                    RichText::new(t("Som verejne zdravotne poistený v SR")).size(12.5),
                );
                ui.checkbox(
                    &mut self.project.settings.health_half_rate,
                    RichText::new(t("Mám zdravotné postihnutie (polovičná sadzba)")).size(12.5),
                );
                ui.add_space(4.0);
                ui.label(RichText::new(t("Zdravotná poisťovňa")).size(12.0).strong());
                egui::ComboBox::from_id_salt("insurer")
                    .selected_text(insurer_label(self.project.settings.health_insurer))
                    .width(ui.available_width())
                    .show_ui(ui, |ui| {
                        for option in HealthInsurer::ALL {
                            ui.selectable_value(
                                &mut self.project.settings.health_insurer,
                                option,
                                insurer_label(option),
                            );
                        }
                    });
                hint(
                    ui,
                    "Sociálne odvody sa pri súkromnom investovaní z § 7 a § 8 neplatia. \
                     Sumu zdravotného poistenia zúčtuje poisťovňa v nasledujúcom roku.",
                );
            });

            left.add_space(12.0);
            fieldset(left, t("Asistent – API pripojenie"), |ui| {
                ui.horizontal(|ui| {
                    for (label, url, model) in [
                        (t("OpenAI"), "https://api.openai.com/v1", "gpt-4o-mini"),
                        (t("Unsloth"), "http://localhost:8000/v1", "unsloth/Qwen3-8B"),
                        (t("Vlastný"), "http://localhost:1234/v1", "local-model"),
                    ] {
                        if ui.small_button(label).clicked() {
                            self.project.settings.agent.base_url = url.to_owned();
                            self.project.settings.agent.model = model.to_owned();
                        }
                    }
                });
                ui.add_space(4.0);
                ui.label(RichText::new(t("Endpoint")).size(12.0).strong());
                ui.add(
                    egui::TextEdit::singleline(&mut self.project.settings.agent.base_url)
                        .desired_width(f32::INFINITY)
                        .hint_text("https://api.openai.com/v1"),
                );
                ui.add_space(4.0);
                ui.label(RichText::new(t("Model")).size(12.0).strong());
                ui.add(
                    egui::TextEdit::singleline(&mut self.project.settings.agent.model)
                        .desired_width(f32::INFINITY)
                        .hint_text("gpt-4o-mini"),
                );
                ui.add_space(4.0);
                ui.label(RichText::new(t("API kľúč")).size(12.0).strong());
                ui.add(
                    egui::TextEdit::singleline(&mut self.api_key)
                        .password(true)
                        .desired_width(f32::INFINITY)
                        .hint_text(t("leave empty to use TAXMATH_API_KEY or OPENAI_API_KEY")),
                );
                hint(
                    ui,
                    t("Kľúč sa neukladá do projektu, platí len pre toto spustenie. Prázdne pole použije TAXMATH_API_KEY alebo OPENAI_API_KEY."),
                );
            });

            fieldset(right, t("Ostatné príjmy"), |ui| {
                ui.add_space(3.0);
                for (label, help, text, target) in [
                    (
                        t("Základ dane z iných príjmov"),
                        t("mzda po odpočte poistného a nezdaniteľnej časti (r. 78)"),
                        &mut self.other_base_text,
                        &mut self.project.settings.other_tax_base,
                    ),
                    (
                        t("Hrubé príjmy mimo investícií"),
                        t("iba pre hranicu povinného podania"),
                        &mut self.other_income_text,
                        &mut self.project.settings.other_gross_income,
                    ),
                ] {
                    ui.label(RichText::new(label).size(12.0).strong());
                    ui.add(egui::TextEdit::singleline(text).desired_width(f32::INFINITY).hint_text("0,00"));
                    match parse_amount(text) {
                        Some(value) => {
                            *target = value;
                            hint(ui, help);
                        }
                        None => {
                            ui.label(
                                RichText::new(t("Zadaj sumu, napríklad 18 500,00"))
                                    .size(11.0)
                                    .color(widgets::red()),
                            );
                        }
                    }
                    ui.add_space(6.0);
                }
            });

            right.add_space(12.0);
            fieldset(right, "Dividendy", |ui| {
                hint(ui, t("Z ktorého roka je vyplatený zisk?"));
                for (value, title, help) in [
                    (
                        DividendProfitYear::Standard,
                        t("2025 a neskôr alebo 2017 až 2023: 7 %"),
                        t("Predvolená sadzba pre rok 2026."),
                    ),
                    (
                        DividendProfitYear::Profit2024,
                        t("2024: 10 %"),
                        t("Sadzba je v podkladoch označená ako neoverená."),
                    ),
                ] {
                    if radio(ui, self.project.settings.dividend_profit_year == value, title, help) {
                        self.project.settings.dividend_profit_year = value;
                    }
                }
                ui.add_space(4.0);
                hint(ui, t("Výplaty z distribučných ETF"));
                for (value, title) in [
                    (EtfDistribution::CapitalIncome, t("Kapitálový príjem § 7: 19 % a zdravotné poistenie")),
                    (EtfDistribution::ProfitShare, t("Podiel na zisku § 51e: ako dividenda")),
                ] {
                    if radio(ui, self.project.settings.etf_distribution == value, title, "") {
                        self.project.settings.etf_distribution = value;
                    }
                }
            });

            right.add_space(12.0);
            fieldset(right, t("Spôsob výpočtu"), |ui| {
                hint(ui, t("Nákupná cena predaných kusov"));
                for (value, title, help) in [
                    (
                        CostMethod::Fifo,
                        t("FIFO: najstarší nákup sa predáva prvý"),
                        t("Zákon pre nepodnikateľa metódu výslovne neurčuje; skontroluj s poradcom."),
                    ),
                    (
                        CostMethod::WeightedAverage,
                        t("Vážený priemer ceny"),
                        t("Doba držby sa určuje podľa FIFO."),
                    ),
                ] {
                    if radio(ui, self.project.settings.cost_method == value, title, help) {
                        self.project.settings.cost_method = value;
                    }
                }
                ui.add_space(4.0);
                hint(ui, t("Prepočet na eurá"));
                for (value, title, help) in [
                    (
                        FxMethod::Daily,
                        t("Kurz ECB platný v deň transakcie"),
                        t("Zahraničná daň sa vždy prepočítava ročným priemerom."),
                    ),
                    (FxMethod::AnnualAverage, t("Ročný priemerný kurz ECB"), ""),
                ] {
                    if radio(ui, self.project.settings.fx_method == value, title, help) {
                        self.project.settings.fx_method = value;
                    }
                }
            });

            right.add_space(12.0);
            fieldset(right, t("Logovanie a diagnostika"), |ui| {
                ui.label(RichText::new(t("Úroveň logovania")).size(12.0).strong());
                egui::ComboBox::from_id_salt("log-level")
                    .selected_text(level_label(&self.project.settings.log_level))
                    .width(ui.available_width())
                    .show_ui(ui, |ui| {
                        for level in taxmath_core::diag::Level::ALL {
                            ui.selectable_value(
                                &mut self.project.settings.log_level,
                                level.code().to_owned(),
                                level_label(level.code()),
                            );
                        }
                    });
                taxmath_core::diag::set_level(taxmath_core::diag::Level::parse(
                    &self.project.settings.log_level,
                ));
                hint(ui, t("Zmena platí hneď; log sa ukladá do súboru v priečinku aplikácie."));
                if let Some(path) = taxmath_core::diag::path() {
                    ui.add(
                        egui::Label::new(
                            RichText::new(path.display().to_string()).monospace().size(10.5).color(muted()),
                        )
                        .truncate(),
                    );
                }
                ui.add_space(4.0);
                ui.horizontal_wrapped(|ui| {
                    if button(ui, t("Otvoriť priečinok"), false).clicked()
                        && let Some(dir) = taxmath_core::diag::path()
                            .and_then(|path| path.parent().map(|dir| dir.to_owned()))
                    {
                        open_folder(&dir);
                    }
                    if button(ui, t("Kopírovať diagnostiku"), false).clicked() {
                        ui.ctx().copy_text(taxmath_core::diag::diagnostics());
                    }
                });
                ui.add_space(4.0);
                egui::CollapsingHeader::new(
                    RichText::new(t("Posledné záznamy")).size(12.5).strong().color(widgets::green_dark()),
                )
                .id_salt("log-tail")
                .show(ui, |ui| {
                    let lines = taxmath_core::diag::recent(120);
                    egui::ScrollArea::vertical()
                        .id_salt("log-lines")
                        .max_height(180.0)
                        .stick_to_bottom(true)
                        .show(ui, |ui| {
                            for line in &lines {
                                ui.add(egui::Label::new(RichText::new(line).monospace().size(10.5)).wrap());
                            }
                        });
                });
                ui.checkbox(&mut self.debug_hover, t("Zobraziť egui debug pri prejdení myšou"));
            });
        });
        ui.add_space(12.0);
        self.system_panel(ui);
        ui.add_space(12.0);
        country_rules_panel(ui, &residency);
        ui.add_space(10.0);
        hint(
            ui,
            "Pri sporných bodoch rozhoduješ ty. Zvolený spôsob si zapíš k podkladom; pravidlá \
             sú verzované podľa roka a oddelené od výpočtového jadra.",
        );
        if self.project.settings != before {
            self.changed();
        }
    }

    pub fn assistant_view(&mut self, ui: &mut Ui) {
        let docs = self.project.settings.agent.docs.len();
        let endpoint = format!("Endpoint {}", host_of(&self.project.settings.agent.base_url));
        let model = format!("Model {}", self.project.settings.agent.model);
        let key = key_available(&self.api_key);
        chips(
            ui,
            &[
                (&endpoint, Tone::Ok),
                (&model, Tone::Plain),
                (
                    &tf("{docs} dokumentov", &[("docs", docs.to_string())]),
                    if docs > 0 { Tone::Ok } else { Tone::Warn },
                ),
                (
                    if key { t("API kľúč nastavený") } else { t("API kľúč chýba") },
                    if key { Tone::Ok } else { Tone::Warn },
                ),
            ],
        );
        ui.add_space(12.0);

        let full = ui.available_width();
        let docs_width = (full * 0.34).clamp(260.0, 320.0);
        let chat_width = (full - docs_width - 16.0).max(300.0);
        let mut send = false;

        ui.horizontal_top(|ui| {
            ui.allocate_ui_with_layout(vec2(chat_width, 0.0), Layout::top_down(Align::Min), |ui| {
                egui::Frame::new()
                    .fill(surface())
                    .stroke(Stroke::new(1.0_f32, line()))
                    .corner_radius(CornerRadius::same(12))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.set_min_height(540.0);
                        egui::Frame::new().fill(soft()).inner_margin(Margin::symmetric(14, 9)).show(
                            ui,
                            |ui| {
                                ui.horizontal(|ui| {
                                    let (rect, _) = ui.allocate_exact_size(vec2(8.0, 8.0), Sense::hover());
                                    ui.painter().circle_filled(rect.center(), 4.0, widgets::green());
                                    ui.label(
                                        RichText::new(t("Asistent pre dane a investície"))
                                            .size(12.0)
                                            .strong(),
                                    );
                                });
                            },
                        );
                        egui::Frame::new().inner_margin(Margin::symmetric(14, 12)).show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            if self.chat.is_empty() {
                                ui.add(
                                    egui::Label::new(
                                        RichText::new(
                                            t("Opýtaj sa na svoje dane alebo pridaj dokument. Odpovedám z tvojich podkladov a z vypočítaného výsledku."),
                                        )
                                        .size(12.5)
                                        .color(muted()),
                                    )
                                    .wrap(),
                                );
                            }
                            for message in &self.chat {
                                let (fill, color) = if message.from_user {
                                    (widgets::green(), widgets::on_green())
                                } else {
                                    (soft(), ink())
                                };
                                let max_width = (chat_width - 70.0).max(180.0);
                                egui::Frame::new()
                                    .fill(fill)
                                    .corner_radius(CornerRadius::same(10))
                                    .inner_margin(Margin::symmetric(12, 8))
                                    .show(ui, |ui| {
                                        ui.set_max_width(max_width);
                                        ui.add(
                                            egui::Label::new(
                                                RichText::new(&message.text).size(12.5).color(color),
                                            )
                                            .wrap(),
                                        );
                                    });
                                ui.add_space(6.0);
                            }
                            if self.chat_waiting {
                                ui.horizontal(|ui| {
                                    ui.spinner();
                                    ui.label(
                                        RichText::new(t("Asistent premýšľa…")).size(12.0).color(muted()),
                                    );
                                });
                            }
                        });
                        if self.chat.is_empty() {
                            ui.horizontal_wrapped(|ui| {
                                for prompt in [
                                    t("Koľko zaplatím z dividend?"),
                                    t("Vysvetli časový test"),
                                    t("Skontroluj môj výsledok"),
                                ] {
                                    if ui
                                        .add(
                                            egui::Button::new(RichText::new(prompt).size(11.0))
                                                .corner_radius(255),
                                        )
                                        .clicked()
                                    {
                                        self.chat_input = prompt.to_owned();
                                    }
                                }
                            });
                        }
                        egui::Frame::new().inner_margin(Margin::symmetric(12, 10)).show(ui, |ui| {
                            ui.horizontal(|ui| {
                                let width = (ui.available_width() - 90.0).max(160.0);
                                let input = ui.add(
                                    egui::TextEdit::multiline(&mut self.chat_input)
                                        .desired_rows(2)
                                        .desired_width(width)
                                        .hint_text(t("Napíš otázku…")),
                                );
                                let enter = input.has_focus()
                                    && ui.input(|i| i.key_pressed(egui::Key::Enter) && !i.modifiers.shift);
                                let ready = !self.chat_waiting && !self.chat_input.trim().is_empty();
                                if ui
                                    .add_enabled(
                                        ready,
                                        egui::Button::new(RichText::new(t("Poslať")).strong())
                                            .corner_radius(8),
                                    )
                                    .clicked()
                                    || (ready && enter)
                                {
                                    send = true;
                                }
                            });
                        });
                    });
            });
            ui.add_space(16.0);
            ui.allocate_ui_with_layout(vec2(docs_width, 540.0), Layout::top_down(Align::Min), |ui| {
                card(ui, |ui| {
                    card_title(ui, t("Dokumenty pre odpovede"));
                    hint(ui, t("Asistent číta iba to, čo mu tu pridáš."));
                    ui.add_space(6.0);
                    let mut remove = None;
                    for (index, path) in self.project.settings.agent.docs.iter().enumerate() {
                        let name = path
                            .file_name()
                            .map(|name| name.to_string_lossy().into_owned())
                            .unwrap_or_else(|| path.display().to_string());
                        let size = std::fs::metadata(path)
                            .map(|meta| format!("{:.1} kB", meta.len() as f64 / 1024.0))
                            .unwrap_or_else(|_| t("súbor sa nenašiel").to_owned());
                        egui::Frame::new()
                            .fill(surface())
                            .stroke(Stroke::new(1.0_f32, line()))
                            .corner_radius(CornerRadius::same(9))
                            .inner_margin(Margin::symmetric(10, 7))
                            .show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                ui.horizontal(|ui| {
                                    ui.vertical(|ui| {
                                        ui.add(
                                            egui::Label::new(RichText::new(name).size(11.5).strong())
                                                .truncate(),
                                        );
                                        ui.label(RichText::new(size).size(10.5).color(muted()));
                                    });
                                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                        if ui.small_button("×").clicked() {
                                            remove = Some(index);
                                        }
                                    });
                                });
                            });
                        ui.add_space(4.0);
                    }
                    if let Some(index) = remove {
                        self.project.settings.agent.docs.remove(index);
                        self.dirty = true;
                    }
                    if button(ui, t("Pridať dokument"), false).clicked()
                        && let Some(paths) = rfd::FileDialog::new()
                            .add_filter("Dokumenty", &["pdf", "xlsx", "csv", "md", "txt", "json", "xml"])
                            .pick_files()
                    {
                        for path in paths {
                            if !self.project.settings.agent.docs.contains(&path) {
                                self.project.settings.agent.docs.push(path);
                            }
                        }
                        self.dirty = true;
                    }
                    hint(
                        ui,
                        t("PDF, XLSX, CSV, MD alebo TXT. Text sa číta lokálne a posiela sa iba v otázke, ktorú odošleš."),
                    );
                });
                ui.add_space(12.0);
                card(ui, |ui| {
                    card_title(ui, t("Stav pripojenia"));
                    kv(ui, t("Endpoint"), &host_of(&self.project.settings.agent.base_url));
                    kv(ui, t("Model"), &self.project.settings.agent.model);
                    kv(
                        ui,
                        t("Kľúč"),
                        if self.api_key.trim().is_empty()
                            && std::env::var_os("TAXMATH_API_KEY").is_none()
                            && std::env::var_os("OPENAI_API_KEY").is_none()
                        {
                            t("z prostredia")
                        } else {
                            t("z projektu")
                        },
                    );
                    ui.add_space(4.0);
                    if button(ui, t("Upraviť v Nastaveniach"), false).clicked() {
                        self.tab = Tab::Settings;
                    }
                });
                ui.add_space(12.0);
                notice(
                    ui,
                    Tone::Warn,
                    t("Čo sa posiela"),
                    "",
                    t("Iba tvoja otázka, obsah priložených dokumentov a súhrn výsledku. Kľúč a celý projekt sa nikam neposielajú."),
                );
            });
        });
        if send {
            self.send_chat(ui.ctx());
        }
    }

    fn send_chat(&mut self, ctx: &egui::Context) {
        let text = self.chat_input.trim().to_owned();
        if text.is_empty() || self.chat_waiting {
            return;
        }
        let mut messages = Vec::new();
        for line in &self.chat {
            messages.push(serde_json::json!({
                "role": if line.from_user { "user" } else { "assistant" },
                "content": line.text,
            }));
        }
        messages.push(serde_json::json!({"role": "user", "content": text}));
        let agent = self.project.settings.agent.clone();
        let request = serde_json::json!({
            "endpoint": agent.base_url,
            "model": agent.model,
            "api_key": self.api_key,
            "docs": agent.docs.iter().map(|path| path.to_string_lossy().to_string()).collect::<Vec<_>>(),
            "system": self.report_summary(),
            "messages": messages,
        });
        self.chat.push(ChatLine { from_user: true, text });
        self.chat_input.clear();
        self.chat_waiting = true;
        match serde_json::to_vec(&request) {
            Ok(json) => self.jobs.ask(ctx, json),
            Err(error) => {
                self.chat_waiting = false;
                self.fail(error.to_string());
            }
        }
    }

    fn report_summary(&self) -> String {
        let Some(report) = &self.report else {
            return t("Výsledok za tento rok zatiaľ nie je vypočítaný.").to_owned();
        };
        let mut text = format!(
            "Vypočítaný výsledok pre daňového rezidenta SR, rok {}: daň z investícií {} EUR, \
             odhad zdravotného poistenia {} EUR. ",
            report.year, report.tax_total, report.health_estimate
        );
        text += &format!(
            "Cenné papiere: príjmy {}, výdavky {}, oslobodené {}, základ {}. ",
            report.securities.income,
            report.securities.expense,
            report.securities.exemption,
            report.securities.base
        );
        text +=
            &format!("Deriváty základ {}, krypto základ {}. ", report.derivatives.base, report.crypto.base);
        text += &format!(
            "Dividendy: hrubé {}, zahraničná daň {}, zápočet {}, doplatok {}. ",
            sum(&report.dividends, |row| row.gross),
            sum(&report.dividends, |row| row.foreign_tax),
            sum(&report.dividends, |row| row.credit),
            sum(&report.dividends, |row| row.due)
        );
        text += &format!(
            "Úroky § 7: hrubé {}, doplatok {}. Hranica povinnosti podať priznanie {} EUR, \
             podať: {}. ",
            sum(&report.capital, |row| row.gross),
            sum(&report.capital, |row| row.due),
            report.filing_threshold,
            if report.must_file { "áno" } else { "nie" }
        );
        text += t("Upozornenia: ");
        for issue in &report.issues {
            let label = match issue.severity {
                Severity::Error => "chyba",
                Severity::Review => t("skontrolovať"),
                Severity::Info => "info",
            };
            text += &format!("({label}) {} ", issue.text);
        }
        text
    }

    pub fn result_view(&mut self, ui: &mut Ui) {
        notice(
            ui,
            Tone::Warn,
            t("Experimentálny nástroj"),
            "",
            t(t(
                "Experimentálny nástroj – nie je daňové poradenstvo. Plne overené sú zatiaľ iba pravidlá pre slovenskú rezidenciu; ostatné krajiny sú AI research odhady a môžu byť nesprávne.",
            )),
        );
        ui.add_space(10.0);
        let Some(report) = &self.report else {
            page_title(ui, t("Výsledok"), t("Zatiaľ nie je čo počítať."));
            if self.project.settings.residency != "SK" {
                notice(
                    ui,
                    Tone::Warn,
                    t("Rezidencia"),
                    "",
                    &tf(
                        "Pre rezidenciu {residency} zatiaľ nie sú pravidlá. V Nastaveniach prepni na Slovensko (SK).",
                        &[("residency", self.project.settings.residency.clone())],
                    ),
                );
                ui.add_space(8.0);
            }
            if button(ui, t("Pridať výpisy"), true).clicked() {
                self.tab = Tab::Statements;
            }
            return;
        };
        let errors = report.issues.iter().filter(|i| i.severity == Severity::Error).count();
        let reviews = report.issues.iter().filter(|i| i.severity == Severity::Review).count();
        let duplicates =
            report.issues.iter().find(|i| i.text.contains(t("duplicitné"))).map(|i| i.text.clone());
        let mut status: Vec<(String, Tone)> = vec![
            (
                if errors == 0 {
                    t("Bez chýb v dátach").to_owned()
                } else {
                    tf("Chyby v dátach: {errors}", &[("errors", errors.to_string())])
                },
                if errors == 0 { Tone::Ok } else { Tone::Warn },
            ),
            (
                tf("{reviews} bodov na kontrolu", &[("reviews", reviews.to_string())]),
                if reviews == 0 { Tone::Ok } else { Tone::Warn },
            ),
        ];
        let rates = self.fx.last_date();
        status.push((
            rates
                .map(|date| format!("Kurzy ECB do {}", date.format("%-d. %-m. %Y")))
                .unwrap_or_else(|| t("Kurzy ECB sú prázdne").to_owned()),
            if rates.is_some() { Tone::Ok } else { Tone::Warn },
        ));
        if let Some(duplicates) = &duplicates {
            status.push((duplicates.clone(), Tone::Ok));
        }
        let refs: Vec<(&str, Tone)> = status.iter().map(|(text, tone)| (text.as_str(), *tone)).collect();
        chips(ui, &refs);
        ui.add_space(14.0);

        let filing = (
            if report.must_file { t("Priznanie podať") } else { t("Podľa údajov netreba") },
            widgets::amber(),
            &if report.must_file {
                tf(
                    "Zdaniteľné príjmy {income} sú nad hranicou {threshold}.",
                    &[
                        ("income", euro(report.gross_taxable_income)),
                        ("threshold", euro(report.filing_threshold)),
                    ],
                )
            } else {
                tf(
                    "Zdaniteľné príjmy {income} sú pod hranicou {threshold}. Oslobodené príjmy sa nerátajú.",
                    &[
                        ("income", euro(report.gross_taxable_income)),
                        ("threshold", euro(report.filing_threshold)),
                    ],
                )
            }[..],
        );
        widgets::hero(
            ui,
            [
                (
                    t("Daň z investícií spolu"),
                    euro(report.tax_total),
                    widgets::green_dark(),
                    &format!(
                        "§ 8: {} · § 7: {} · § 51e: {}",
                        euro(report.tax_other_income),
                        euro(report.tax_capital),
                        euro(report.tax_dividends)
                    ),
                    31.0,
                ),
                (
                    t("Odhad zdravotného poistenia"),
                    euro(report.health_estimate),
                    ink(),
                    &tf(
                        "16 % zo základu § 7 + § 8. Zdravotná poisťovňa zúčtuje v roku {year}.",
                        &[("year", (report.year + 1).to_string())],
                    ),
                    31.0,
                ),
                (t("Povinnosť podať priznanie"), filing.0.to_owned(), filing.1, filing.2, 20.0),
            ],
        );
        ui.add_space(6.0);

        section(ui, t("Podľa druhu príjmu"), t("zdaňuje sa každý kôš zvlášť"));
        egui::Frame::new()
            .fill(surface())
            .stroke(Stroke::new(1.0_f32, line()))
            .corner_radius(CornerRadius::same(12))
            .inner_margin(Margin::symmetric(6, 2))
            .show(ui, |ui| {
                categories_table(ui, report);
                ui.add_space(4.0);
                let rect = ui.available_rect_before_wrap();
                ui.painter().hline(rect.x_range(), rect.top(), Stroke::new(1.0_f32, line()));
                ui.add_space(9.0);
                ui.horizontal(|ui| {
                    ui.label(RichText::new(t("Základ dane § 8")).strong().size(12.5));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(
                            RichText::new(euro(
                                report.securities.base + report.derivatives.base + report.crypto.base,
                            ))
                            .strong()
                            .size(12.5),
                        );
                    });
                });
                ui.add_space(4.0);
            });
        hint(
            ui,
            t("Oslobodenie 500 € podľa § 9 ods. 1 písm. i) je ročné a spoločné pre vybrané príjmy \
             § 8. Uplatní sa na rozdiel príjmov a výdavkov, nie na hrubý príjem."),
        );
        ui.add_space(8.0);
        ui.columns(2, |columns| {
            income_card(
                &mut columns[0],
                t("Dividendy (§ 51e)"),
                &report.dividends,
                report.dividend_rate,
                true,
            );
            income_card(
                &mut columns[1],
                t("Úroky a výplaty ETF (§ 7)"),
                &report.capital,
                "0.19".parse().unwrap(),
                false,
            );
        });

        section(ui, t("Čo treba skontrolovať"), t("sporné body nezakrývame"));
        if report.issues.is_empty() {
            notice(ui, Tone::Ok, t("Bez poznámok"), "", t("Výpočet nehlási žiadny sporný bod."));
        }
        for issue in &report.issues {
            let (tone, badge) = match issue.severity {
                Severity::Error => (Tone::Warn, "Chyba"),
                Severity::Review => (Tone::Warn, "Skontroluj"),
                Severity::Info => (Tone::Ok, t("Informácia")),
            };
            notice(ui, tone, badge, "", &issue.text);
            ui.add_space(4.0);
        }

        section(ui, t("Riadky priznania"), t("typ B"));
        if report.lines.is_empty() {
            ui.label(RichText::new(t("Žiadny príjem sa do priznania neuvádza.")).color(muted()));
        } else {
            egui::CollapsingHeader::new(
                RichText::new(tf(
                    "Zobraziť riadky priznania typu B ({count} riadkov)",
                    &[("count", report.lines.len().to_string())],
                ))
                .size(12.5)
                .strong()
                .color(widgets::green_dark()),
            )
            .id_salt("lines")
            .show(ui, |ui| form_lines(ui, report));
        }

        disposals(ui, t("Zdaniteľné predaje cenných papierov"), &report.taxable_disposals);
        disposals(ui, t("Oslobodené predaje (držba nad 1 rok)"), &report.exempt_disposals);
        disposals(ui, t("Kryptoaktíva"), &report.crypto_disposals);
    }

    pub fn filing_view(&mut self, ui: &mut Ui) {
        let Ok(rules) = Rules::for_year(self.project.settings.year) else { return };
        let filing = &rules.filing;
        chips(
            ui,
            &[
                (t("Typ B"), Tone::Ok),
                (
                    if filing.lines_verified {
                        t("Riadky tlačiva overené")
                    } else {
                        t("Riadky tlačiva treba porovnať")
                    },
                    if filing.lines_verified { Tone::Ok } else { Tone::Warn },
                ),
            ],
        );
        ui.add_space(12.0);
        let day = |date: chrono::NaiveDate| date.format("%-d. %-m. %Y").to_string();
        ui.columns(2, |columns| {
            card(&mut columns[0], |ui| {
                card_title(ui, t("Termíny"));
                ui.add_space(8.0);
                timeline(
                    ui,
                    &[
                        (&day(filing.deadline), t("Riadne podanie a platba dane")),
                        (&day(filing.deadline_extended), t("Po oznámení o predĺžení o 3 mesiace (podané do 31. 3.)")),
                        (&day(filing.deadline_foreign), t("Po oznámení o predĺžení o 6 mesiacov, ak máš príjmy zo zahraničia")),
                    ],
                );
                ui.add_space(8.0);
                kv(ui, t("Variabilný symbol"), &filing.variable_symbol);
                hint(ui, t("Odvodený zo vzoru 2025; pred platbou ho skontroluj na portáli."));
            });
            card(&mut columns[1], |ui| {
                card_title(ui, "Postup");
                ui.add_space(4.0);
                for (number, step) in [
                    t("Vyrieš všetky chyby vo Výsledku a ulož podklady do Excelu."),
                    t("Otvor priznanie k dani z príjmov FO typu B na portáli Finančnej správy."),
                    t("Doplň osobné údaje a príjmy zo zamestnania z potvrdenia od zamestnávateľa."),
                    t("Prepíš riadky z Výsledku: tabuľka č. 3 (§ 8), oddiel VII (§ 7) a príloha č. 2 (dividendy)."),
                    t("Zahraničné príjmy rozpíš po štátoch v oddiele XIII."),
                    t("Podaj ho elektronicky, poštou alebo osobne na daňovom úrade. Podnikatelia iba elektronicky."),
                    t("Zaplať daň na svoj účet daňovníka s predčíslím 500208 v Štátnej pokladnici (8180)."),
                    t("Výpisy, kurzy a podklady odlož pre prípad kontroly."),
                    t("Zdravotné poistenie doplatíš až po ročnom zúčtovaní od zdravotnej poisťovne."),
                ]
                .iter()
                .enumerate()
                {
                    ui.horizontal_top(|ui| {
                        ui.label(RichText::new(format!("{}.", number + 1)).strong().size(12.0));
                        ui.add(
                            egui::Label::new(RichText::new(*step).size(12.0))
                                .wrap()
                                .halign(Align::Min),
                        );
                    });
                }
            });
        });
        ui.add_space(14.0);
        notice(
            ui,
            Tone::Warn,
            t("Hranice aplikácie"),
            "",
            "Nenahrádza daňového poradcu. Nepočíta opcie, štátne dlhopisy, staking, akcie od \
             zamestnávateľa ani dlhodobé investičné sporenie. Aplikácia priznanie sama neodosiela.",
        );
    }
}

// ------------------------------------------------------------------ pomocné 2

fn asset_label(asset: Asset) -> &'static str {
    match asset {
        Asset::Stock => t("Akcia"),
        Asset::Etf => t("ETF"),
        Asset::Etc => t("ETC / ETN"),
        Asset::Bond => t("Dlhopis"),
        Asset::Crypto => t("Kryptoaktívum"),
        Asset::Derivative => t("CFD / derivát"),
    }
}

fn status_label(status: TaxpayerStatus) -> &'static str {
    match status {
        TaxpayerStatus::Employee => t("Zamestnanec"),
        TaxpayerStatus::Student => t("Študent"),
        TaxpayerStatus::SelfEmployed => t("SZČO"),
        TaxpayerStatus::SelfPayer => t("Samoplatiteľ"),
        TaxpayerStatus::Pensioner => t("Dôchodca"),
        TaxpayerStatus::Unemployed => t("Nezamestnaný"),
        TaxpayerStatus::Other => t("Iný stav"),
    }
}

fn insurer_label(insurer: HealthInsurer) -> &'static str {
    match insurer {
        HealthInsurer::Vszp => "VšZP",
        HealthInsurer::Dovera => "Dôvera",
        HealthInsurer::Union => "Union",
        HealthInsurer::Unknown => t("Neviem"),
    }
}

fn country_rules_panel(ui: &mut Ui, code: &str) {
    let Some(country) = taxmath_core::countries::get(code) else { return };
    fieldset(ui, t("Krajina a pravidlá (research)"), |ui| {
        let title = tf(
            "Pravidlá pre {country} ({code})",
            &[("country", country.name.clone()), ("code", country.code.clone())],
        );
        ui.label(RichText::new(title).size(12.5).strong());
        if country.code != "SK" {
            ui.add_space(4.0);
            notice(
                ui,
                Tone::Warn,
                "Research",
                "",
                t(
                    "Výpočet pre túto rezidenciu zatiaľ nie je implementovaný. Zobrazené sú iba research podklady; môžu byť nesprávne a nie sú daňovým poradenstvom.",
                ),
            );
        }
        ui.add_space(4.0);
        for (label, value) in [
            (t("Sadzba (cap. zisk)"), country.rates.clone()),
            (t("Daň z príjmu"), country.income_tax.clone()),
            (t("Časový test"), country.time_test.clone()),
            (t("Oslobodenie"), format!("{} – {}", country.allowance, country.allowance_note)),
            (t("Odvody"), format!("health {} · social {}", country.health, country.social)),
            (t("Loss offset"), country.loss_note.clone()),
            (t("Spoľahlivosť researchu"), country.confidence.clone()),
        ] {
            kv(ui, label, &value);
        }
        if !country.notes.is_empty() {
            ui.add_space(4.0);
            hint(ui, &format!("{}: {}", t("Poznámky"), country.notes));
        }
        if !country.unverified.is_empty() {
            hint(ui, &format!("{}: {}", t("Neoverené"), country.unverified.join(", ")));
        }
        if country.code != "SK" {
            hint(
                ui,
                t(
                    "Daň z investícií sa počíta iba pre slovenskú rezidenciu (SK). Zvoľ SK alebo si prečítaj research pravidlá krajiny nižšie.",
                ),
            );
        }
    });
}

/// Slabý, ale čestný návrh: podľa krajiny ISIN nemusí ísť o akciu.
fn fund_hint(isin_prefix: &str, asset: Asset) -> Option<&'static str> {
    if matches!(asset, Asset::Etf | Asset::Etc | Asset::Crypto | Asset::Derivative | Asset::Bond) {
        return None;
    }
    match isin_prefix {
        "IE" | "LU" | "JE" | "GG" | "KY" => Some(t("možný fond podľa ISIN – over typ")),
        _ => None,
    }
}

fn level_label(code: &str) -> &'static str {
    match code {
        "error" => t("Chyba"),
        "warn" => t("Upozornenie"),
        "debug" => "Debug",
        "trace" => "Trace",
        _ => t("Informácia"),
    }
}

fn open_folder(path: &std::path::Path) {
    #[cfg(target_os = "windows")]
    let _ = std::process::Command::new("explorer").arg(path).spawn();
    #[cfg(target_os = "macos")]
    let _ = std::process::Command::new("open").arg(path).spawn();
    #[cfg(all(unix, not(target_os = "macos")))]
    let _ = std::process::Command::new("xdg-open").arg(path).spawn();
}

fn host_of(url: &str) -> String {
    let rest = url.split_once("://").map_or(url, |(_, rest)| rest);
    rest.split('/').next().unwrap_or(rest).to_owned()
}

fn key_available(key: &str) -> bool {
    !key.trim().is_empty()
        || std::env::var_os("OPENAI_API_KEY").is_some()
        || std::env::var_os("TAXMATH_API_KEY").is_some()
}

// ------------------------------------------------------------------ tabuľky

fn categories_table(ui: &mut Ui, report: &Report) {
    let rows: [(&str, &str, &Category, bool); 4] = [
        (t("Cenné papiere do 1 roka"), t("§ 8 ods. 1 písm. e)"), &report.securities, false),
        (t("Cenné papiere nad 1 rok"), t("časový test a regulovaný trh"), &report.securities_exempt, true),
        (t("CFD a deriváty"), t("§ 8 ods. 1 písm. k)"), &report.derivatives, false),
        (t("Kryptoaktíva"), t("§ 8 ods. 1 písm. t)"), &report.crypto, false),
    ];
    TableBuilder::new(ui)
        .vscroll(false)
        .cell_layout(Layout::left_to_right(Align::Center))
        .column(Column::remainder().at_least(170.0))
        .columns(Column::exact(100.0), 4)
        .column(Column::exact(100.0))
        .header(32.0, |mut header| {
            header.col(|ui| table_header(ui, t("Kôš"), false));
            for title in [t("Príjmy"), t("Výdavky"), t("Oslobodené"), t("Základ dane"), t("Výsledok")] {
                header.col(|ui| table_header(ui, title, true));
            }
        })
        .body(|body| {
            body.rows(46.0, rows.len(), |mut row| {
                let (label, sub, category, exempt) = rows[row.index()];
                row.col(|ui| {
                    ui.vertical(|ui| {
                        ui.label(RichText::new(label).size(12.5).strong());
                        ui.label(RichText::new(sub).size(11.0).color(muted()));
                    });
                });
                let exemption = if exempt { category.result().max(0.into()) } else { category.exemption };
                for value in [category.income, category.expense, exemption, category.base] {
                    row.col(|ui| {
                        let text = RichText::new(euro(value)).size(12.5).color(if value.is_zero() {
                            muted()
                        } else {
                            ink()
                        });
                        money_cell(ui, text);
                    });
                }
                row.col(|ui| {
                    let result = category.result();
                    let text = RichText::new(euro(result)).size(12.5).strong().color(if result < 0.into() {
                        widgets::red()
                    } else if result.is_zero() {
                        muted()
                    } else {
                        ink()
                    });
                    money_cell(ui, text);
                });
            });
        });
}

fn income_card(
    ui: &mut Ui,
    title: &str,
    rows: &[ForeignIncome],
    rate: taxmath_core::Decimal,
    dividend: bool,
) {
    card(ui, |ui| {
        card_title(ui, title);
        ui.add_space(3.0);
        let gross = sum(rows, |r| r.gross);
        let foreign = sum(rows, |r| r.foreign_tax);
        let credit = sum(rows, |r| r.credit);
        let due = sum(rows, |r| r.due);
        kv(ui, t("Hrubý príjem"), &euro(gross));
        kv(ui, t("Zrazené v zahraničí"), &euro(foreign));
        kv(ui, t("Uznaný zápočet"), &euro(credit));
        kv(ui, t("Doplatok dane"), &euro(due));
        ui.add_space(5.0);
        if dividend {
            let alternative = rows
                .iter()
                .map(|r| {
                    (r.gross * taxmath_core::Decimal::new(10, 2) - r.foreign_tax)
                        .max(taxmath_core::Decimal::ZERO)
                })
                .sum::<taxmath_core::Decimal>();
            hint(
                ui,
                &tf(
                    "Sadzba {rate} %. Ak zisk pochádza z roku 2024, sadzba je 10 % a doplatok by vyšiel {alternative}.",
                    &[
                        ("rate", (rate * taxmath_core::Decimal::ONE_HUNDRED).normalize().to_string()),
                        ("alternative", euro(alternative)),
                    ],
                ),
            );
        } else {
            hint(ui, t("Daň 19 % a zdravotné poistenie 16 %."));
        }
    });
}

fn form_lines(ui: &mut Ui, report: &Report) {
    egui::Grid::new("form-lines").num_columns(3).spacing([20.0, 5.0]).striped(true).show(ui, |ui| {
        for title in ["Riadok", "Popis", "Hodnota"] {
            ui.label(RichText::new(title).size(11.0).strong().color(muted()));
        }
        ui.end_row();
        for line in &report.lines {
            ui.label(RichText::new(line.place).monospace().size(11.5));
            ui.label(RichText::new(t(line.label)).size(12.0));
            let value =
                if line.label.ends_with('%') { format!("{} %", line.value) } else { euro(line.value) };
            money_cell(ui, RichText::new(value).size(12.0));
            ui.end_row();
        }
    });
}

fn disposals(ui: &mut Ui, title: &str, rows: &[Disposal]) {
    if rows.is_empty() {
        return;
    }
    ui.add_space(8.0);
    egui::CollapsingHeader::new(
        RichText::new(format!("{title} ({})", rows.len())).size(12.5).strong().color(widgets::green_dark()),
    )
    .id_salt(title)
    .show(ui, |ui| {
        egui::Frame::new()
            .fill(surface())
            .stroke(Stroke::new(1.0_f32, line()))
            .corner_radius(CornerRadius::same(10))
            .inner_margin(Margin::symmetric(6, 2))
            .show(ui, |ui| {
                TableBuilder::new(ui)
                    .cell_layout(Layout::left_to_right(Align::Center))
                    .max_scroll_height(320.0)
                    .column(Column::exact(92.0))
                    .column(Column::exact(92.0))
                    .column(Column::remainder().at_least(130.0).clip(true))
                    .columns(Column::exact(104.0), 3)
                    .header(28.0, |mut header| {
                        for (index, title) in
                            [t("Nákup"), "Predaj", t("Nástroj"), t("Príjem"), t("Výdavok"), "Zisk"]
                                .into_iter()
                                .enumerate()
                        {
                            header.col(|ui| table_header(ui, title, index >= 3));
                        }
                    })
                    .body(|body| {
                        body.rows(28.0, rows.len(), |mut row| {
                            let item = &rows[row.index()];
                            let day = |date: chrono::NaiveDate| date.format("%-d. %-m. %Y").to_string();
                            let acquired = item.acquired.map_or_else(|| t("chýba").to_owned(), day);
                            row.col(|ui| {
                                ui.label(RichText::new(acquired).size(11.5));
                            });
                            row.col(|ui| {
                                ui.label(RichText::new(day(item.sold)).size(11.5));
                            });
                            row.col(|ui| {
                                ui.add(egui::Label::new(RichText::new(&item.name).size(12.0)).truncate());
                            });
                            for (value, color) in [
                                (item.proceeds, ink()),
                                (item.expense(), ink()),
                                (
                                    item.gain(),
                                    if item.gain() < 0.into() {
                                        widgets::red()
                                    } else {
                                        widgets::green_dark()
                                    },
                                ),
                            ] {
                                row.col(|ui| {
                                    money_cell(ui, RichText::new(euro(value)).size(12.0).color(color));
                                });
                            }
                        });
                    });
            });
    });
}
