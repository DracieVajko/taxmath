//! Krok 2: chyby na vyriešenie, údaje daňovníka a zaradenie papierov.

use crate::app::{App, CheckTab, Page};
use crate::theme::{GAP, bold, colors, text};
use crate::widgets::{
    Icon, Kind, Tone, amount_field, banner, button, card, choice, combo, empty_state, field_label, heading,
    help, label, segmented, split_row, switch, titled_card, two_columns,
};
use crate::words::{count, tr, trf};
use eframe::egui::{self, Align, Layout, Margin, Ui};
use taxmath_core::fx::FxMethod;
use taxmath_core::lots::CostMethod;
use taxmath_core::model::Asset;
use taxmath_core::project::Override;
use taxmath_core::rules::Rules;
use taxmath_core::sk::{
    DividendProfitYear, EtfDistribution, HealthInsurer, Issue, Severity, TaxpayerStatus, Topic,
};
use taxmath_core::{Decimal, countries};

/// Pri stovkách rovnakých chýb stačí začiatok zoznamu.
const SHOWN_ISSUES: usize = 25;

impl App {
    pub fn check_page(&mut self, ui: &mut Ui) {
        let open = self.issue_count(Severity::Error) + self.issue_count(Severity::Review);
        let issues = if open == 0 {
            tr("Na vyriešenie", "To resolve").to_owned()
        } else {
            trf!("Na vyriešenie ({open})", "To resolve ({open})")
        };
        let options = [
            (CheckTab::Issues, issues.as_str()),
            (CheckTab::Details, tr("Tvoje údaje", "Your details")),
            (CheckTab::Instruments, tr("Nástroje", "Instruments")),
        ];
        segmented(ui, &mut self.check_tab, &options);
        ui.add_space(GAP);
        match self.check_tab {
            CheckTab::Issues => self.issues_tab(ui),
            CheckTab::Details => self.details_tab(ui),
            CheckTab::Instruments => self.instruments_tab(ui),
        }
    }

    pub fn no_result(&mut self, ui: &mut Ui) {
        if self.project.settings.residency != "SK" {
            let clicked = banner(
                ui,
                Tone::Warn,
                tr("Výpočet je iba pre daňového rezidenta SR", "Only Slovak tax residents are supported"),
                tr(
                    "Pre inú krajinu by číslo bolo nesprávne, preto ho aplikácia neukáže.",
                    "The number would be wrong for another country, so the app does not show it.",
                ),
                Some(tr("Upraviť údaje", "Edit details")),
            );
            if clicked {
                self.go_to_topic(Topic::Details);
            }
            return;
        }
        let clicked = empty_state(
            ui,
            Icon::Import,
            tr("Zatiaľ nie je čo počítať", "Nothing to calculate yet"),
            tr(
                "Pridaj výpis od brokera a výsledok sa spočíta sám.",
                "Add a broker statement and the result is calculated automatically.",
            ),
            tr("Pridať výpisy", "Add statements"),
        );
        if clicked {
            self.go(Page::Import);
        }
    }

    // -------------------------------------------------------------- na vyriešenie

    fn issues_tab(&mut self, ui: &mut Ui) {
        let Some(report) = &self.report else { return self.no_result(ui) };
        let mut target = None;
        let groups = [
            (
                Severity::Error,
                Tone::Bad,
                tr("Chyby: výsledok je zatiaľ neúplný", "Errors: the result is incomplete"),
            ),
            (Severity::Review, Tone::Warn, tr("Skontroluj a rozhodni", "Check and decide")),
            (Severity::Info, Tone::Info, tr("Dobré vedieť", "Good to know")),
        ];
        if self.issue_count(Severity::Error) == 0 {
            banner(
                ui,
                Tone::Good,
                tr("V dátach nie sú chyby", "There are no errors in the data"),
                tr(
                    "Body nižšie výpočet nezastavia, ale môžu zmeniť výsledok.",
                    "The points below do not stop the calculation but may change the result.",
                ),
                None,
            );
        }
        for (severity, tone, title) in groups {
            let issues: Vec<&Issue> = report.issues.iter().filter(|i| i.severity == severity).collect();
            if issues.is_empty() {
                continue;
            }
            ui.add_space(GAP);
            heading(ui, title);
            for issue in issues.iter().take(SHOWN_ISSUES) {
                let action = match issue.topic {
                    Topic::Rates => Some(tr("Doplniť kurzy", "Add rates")),
                    Topic::Statements if severity == Severity::Error => {
                        Some(tr("Otvoriť výpisy", "Open statements"))
                    }
                    Topic::Statements => None,
                    Topic::Instruments => Some(tr("Otvoriť nástroje", "Open instruments")),
                    Topic::Details => Some(tr("Upraviť údaje", "Edit details")),
                    Topic::Filing => None,
                };
                ui.push_id(&issue.text, |ui| {
                    if banner(ui, tone, "", &issue.text, action) {
                        target = Some(issue.topic);
                    }
                });
            }
            if issues.len() > SHOWN_ISSUES {
                let rest = issues.len() - SHOWN_ISSUES;
                help(
                    ui,
                    &trf!(
                        "A ďalšie podobné: {rest}. Celý zoznam je v Exceli.",
                        "And {rest} more like these. The full list is in the Excel file."
                    ),
                );
            }
        }
        if let Some(topic) = target {
            self.go_to_topic(topic);
        }
    }

    // -------------------------------------------------------------- údaje

    fn details_tab(&mut self, ui: &mut Ui) {
        let before = self.project.settings.clone();
        let rules = Rules::for_year(self.project.settings.year).ok();
        self.residency_card(ui);
        if self.project.settings.residency == "SK" {
            ui.add_space(GAP);
            two_columns(ui, |ui, column| {
                if column == 0 {
                    self.income_card(ui);
                    ui.add_space(GAP);
                    self.health_card(ui, rules.as_ref());
                } else {
                    self.dividend_card(ui, rules.as_ref());
                    ui.add_space(GAP);
                    self.method_card(ui);
                }
            });
        }
        if self.project.settings != before {
            self.changed();
        }
    }

    fn residency_card(&mut self, ui: &mut Ui) {
        card(ui, |ui| {
            let mut resident = self.project.settings.residency == "SK";
            let title = tr("Som daňový rezident Slovenskej republiky", "I am a tax resident of Slovakia");
            let note = tr(
                "Zvyčajne áno, ak tu máš trvalý pobyt, bydlisko alebo tu bývaš aspoň 183 dní v roku.",
                "Usually yes if you have a permanent stay or home here, or live here at least 183 days a year.",
            );
            if switch(ui, &mut resident, title, note) {
                self.project.settings.residency = if resident { "SK" } else { "CZ" }.to_owned();
            }
            if resident {
                return;
            }
            ui.add_space(GAP / 2.0);
            banner(
                ui,
                Tone::Warn,
                tr("Pre inú krajinu sa nepočíta", "Other countries are not calculated"),
                tr(
                    "Nižšie sú iba orientačné poznámky, neoverené a v pôvodnom jazyku.",
                    "Below are only rough notes, unverified and in their original language.",
                ),
                None,
            );
            field_label(ui, tr("Krajina", "Country"));
            egui::ComboBox::from_id_salt("country")
                .selected_text(countries::label(&self.project.settings.residency))
                .width(260.0)
                .show_ui(ui, |ui| {
                    for country in countries::all().iter().filter(|country| country.code != "SK") {
                        let name = countries::label(&country.code);
                        ui.selectable_value(&mut self.project.settings.residency, country.code.clone(), name);
                    }
                });
            if let Some(country) = countries::get(&self.project.settings.residency) {
                for (title, value) in [
                    (tr("Zisk z predaja", "Capital gains"), &country.rates),
                    (tr("Časový test", "Holding period"), &country.time_test),
                    (tr("Oslobodenie", "Allowance"), &country.allowance_note),
                    (tr("Poznámky", "Notes"), &country.notes),
                ] {
                    if !value.is_empty() {
                        field_label(ui, title);
                        help(ui, value);
                    }
                }
            }
        });
    }

    fn income_card(&mut self, ui: &mut Ui) {
        titled_card(ui, tr("Ostatné príjmy", "Other income"), |ui| {
            amount_field(
                ui,
                tr("Základ dane z iných príjmov", "Tax base from other income"),
                tr(
                    "Mzda po odpočte poistného a nezdaniteľnej časti. Určuje, či investície spadnú do vyššej sadzby.",
                    "Salary after contributions and the non-taxable part. It decides whether investments fall into a higher rate.",
                ),
                &mut self.other_base_text,
                &mut self.project.settings.other_tax_base,
            );
            ui.add_space(GAP / 2.0);
            amount_field(
                ui,
                tr("Hrubé príjmy mimo investícií", "Gross income outside investments"),
                tr(
                    "Iba na zistenie, či musíš podať priznanie.",
                    "Only to find out whether you must file a return.",
                ),
                &mut self.other_income_text,
                &mut self.project.settings.other_gross_income,
            );
            ui.add_space(GAP / 2.0);
            field_label(ui, tr("Tvoja situácia", "Your situation"));
            let options = TaxpayerStatus::ALL.map(|status| (status, status.label().to_owned()));
            combo(ui, "status", 220.0, &mut self.project.settings.status, &options);
            help(
                ui,
                tr(
                    "Iba poznámka k podkladom, výpočet nemení.",
                    "Only a note, it does not change the calculation.",
                ),
            );
        });
    }

    fn health_card(&mut self, ui: &mut Ui, rules: Option<&Rules>) {
        titled_card(ui, tr("Zdravotné poistenie", "Health insurance"), |ui| {
            let settings = &mut self.project.settings;
            let rate = rules.map(|r| percent(r.rates.health)).unwrap_or_default();
            switch(
                ui,
                &mut settings.health_insured_in_sk,
                tr("Som poistený na Slovensku", "I am insured in Slovakia"),
                &trf!(
                    "Z investícií sa platí {rate} pri ročnom zúčtovaní.",
                    "Investments are charged {rate} in the annual settlement."
                ),
            );
            if settings.health_insured_in_sk {
                switch(
                    ui,
                    &mut settings.health_half_rate,
                    tr("Mám zdravotné postihnutie", "I have a disability"),
                    tr("Sadzba je polovičná.", "The rate is halved."),
                );
                field_label(ui, tr("Poisťovňa", "Insurer"));
                let options = HealthInsurer::ALL.map(|insurer| (insurer, insurer.label().to_owned()));
                combo(ui, "insurer", 220.0, &mut settings.health_insurer, &options);
            }
        });
    }

    fn dividend_card(&mut self, ui: &mut Ui, rules: Option<&Rules>) {
        titled_card(ui, tr("Dividendy a fondy", "Dividends and funds"), |ui| {
            let settings = &mut self.project.settings;
            let (standard, older, capital) = rules
                .map(|r| (r.rates.dividend, r.rates.dividend_profit_2024, r.rates.capital_income))
                .map(|(a, b, c)| (percent(a), percent(b), percent(c)))
                .unwrap_or_default();
            field_label(ui, tr("Z ktorého roka je vyplatený zisk?", "Which year's profit was paid out?"));
            for (value, title) in [
                (
                    DividendProfitYear::Standard,
                    trf!("Iný rok ako 2024: {standard}", "Other than 2024: {standard}"),
                ),
                (DividendProfitYear::Profit2024, trf!("Rok 2024: {older}", "2024: {older}")),
            ] {
                if choice(ui, settings.dividend_profit_year == value, &title, "") {
                    settings.dividend_profit_year = value;
                }
            }
            ui.add_space(GAP / 2.0);
            field_label(ui, tr("Výplaty z ETF", "Payouts from ETFs"));
            for (value, title, note) in [
                (
                    EtfDistribution::CapitalIncome,
                    trf!("Kapitálový príjem § 7: {capital}", "Capital income § 7: {capital}"),
                    tr(
                        "Opatrnejší výklad, platí sa aj zdravotné poistenie.",
                        "The more careful reading; health insurance is also paid.",
                    ),
                ),
                (
                    EtfDistribution::ProfitShare,
                    trf!("Podiel na zisku § 51e: {standard}", "Profit share § 51e: {standard}"),
                    tr(
                        "Ako dividenda, bez zdravotného poistenia.",
                        "Like a dividend, without health insurance.",
                    ),
                ),
            ] {
                if choice(ui, settings.etf_distribution == value, &title, note) {
                    settings.etf_distribution = value;
                }
            }
        });
    }

    fn method_card(&mut self, ui: &mut Ui) {
        titled_card(ui, tr("Spôsob výpočtu", "Calculation method"), |ui| {
            let settings = &mut self.project.settings;
            field_label(ui, tr("Nákupná cena predaných kusov", "Purchase price of sold units"));
            for (value, title, note) in [
                (
                    CostMethod::Fifo,
                    tr("Najstarší nákup ako prvý (FIFO)", "Oldest purchase first (FIFO)"),
                    tr("Zákon spôsob výslovne neurčuje.", "The law does not name a method explicitly."),
                ),
                (
                    CostMethod::WeightedAverage,
                    tr("Vážený priemer", "Weighted average"),
                    tr(
                        "Dĺžka držby sa aj tak určuje od najstaršieho nákupu.",
                        "The holding period still follows the oldest purchase.",
                    ),
                ),
            ] {
                if choice(ui, settings.cost_method == value, title, note) {
                    settings.cost_method = value;
                }
            }
            ui.add_space(GAP / 2.0);
            field_label(ui, tr("Prepočet na eurá", "Conversion to euros"));
            for (value, title, note) in [
                (
                    FxMethod::Daily,
                    tr("Kurz ECB v deň transakcie", "ECB rate on the transaction day"),
                    tr(
                        "Nákup kurzom z dňa nákupu, predaj kurzom z dňa predaja.",
                        "Purchases at the purchase day rate, sales at the sale day rate.",
                    ),
                ),
                (
                    FxMethod::AnnualAverage,
                    tr("Priemerný kurz za rok", "Average rate for the year"),
                    tr(
                        "Priemer roka, v ktorom transakcia prebehla.",
                        "The average of the year of the transaction.",
                    ),
                ),
            ] {
                if choice(ui, settings.fx_method == value, title, note) {
                    settings.fx_method = value;
                }
            }
        });
    }

    // -------------------------------------------------------------- nástroje

    fn instruments_tab(&mut self, ui: &mut Ui) {
        if self.instruments.is_empty() {
            return self.no_result(ui);
        }
        let asset_of = |app: &Self, key: &str| {
            let manual = app.project.overrides.get(key).and_then(|value| value.asset);
            manual.unwrap_or(app.instruments[key].asset)
        };
        let unclear = self
            .instruments
            .iter()
            .filter(|(key, item)| looks_like_fund(&item.country, asset_of(self, key)))
            .count();
        if unclear > 0 {
            let title = count(
                unclear,
                ["papier môže byť fond", "papiere môžu byť fondy", "papierov môže byť fond"],
                ["security may be a fund", "securities may be funds"],
            );
            let action = if self.only_unclear {
                tr("Ukázať všetky", "Show all")
            } else {
                tr("Ukázať iba tieto", "Show only these")
            };
            let body = tr(
                "ISIN začína kódom štátu, kde zvyčajne sídlia fondy. Od druhu závisí daň z výplat.",
                "The ISIN starts with a country where funds usually have their seat. The tax on payouts depends on the type.",
            );
            if banner(ui, Tone::Warn, &title, body, Some(action)) {
                self.only_unclear = !self.only_unclear;
            }
        } else {
            self.only_unclear = false;
        }

        let search = tr("Hľadať podľa názvu, ISIN alebo symbolu", "Search by name, ISIN or symbol");
        let field = egui::TextEdit::singleline(&mut self.filter)
            .desired_width(ui.available_width().min(380.0))
            .margin(Margin::symmetric(10, 8))
            .hint_text(search);
        ui.add(field).widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::TextEdit, true, search));

        let needle = self.filter.to_lowercase();
        let keys: Vec<String> = self
            .instruments
            .iter()
            .filter(|(key, item)| {
                key.to_lowercase().contains(&needle) || item.name.to_lowercase().contains(&needle)
            })
            .filter(|(key, item)| !self.only_unclear || looks_like_fund(&item.country, asset_of(self, key)))
            .map(|(key, _)| key.clone())
            .collect();
        if keys.is_empty() {
            help(ui, tr("Nič sa nenašlo. Skús kratší text.", "Nothing found. Try a shorter text."));
            return;
        }

        let mut changes: Vec<(String, Override)> = Vec::new();
        if keys.len() > 1 && (self.only_unclear || !needle.is_empty()) {
            ui.horizontal_wrapped(|ui| {
                let shown = count(keys.len(), ["papier", "papiere", "papierov"], ["security", "securities"]);
                ui.label(text(trf!("Označiť {shown} ako:", "Mark {shown} as:"), 13.5).color(colors().muted));
                for asset in [Asset::Etf, Asset::Etc, Asset::Stock] {
                    if button(ui, asset_label(asset), Kind::Secondary).clicked() {
                        for key in &keys {
                            let mut value = self.project.overrides.get(key).cloned().unwrap_or_default();
                            value.asset = (asset != self.instruments[key].asset).then_some(asset);
                            changes.push((key.clone(), value));
                        }
                    }
                }
            });
        }
        for key in &keys {
            let before = self.project.overrides.get(key).cloned().unwrap_or_default();
            let mut value = before.clone();
            self.instrument_card(ui, key, &mut value);
            if value != before {
                changes.push((key.clone(), value));
            }
        }
        help(
            ui,
            tr(
                "Oprava platí aj pre výpisy, ktoré pridáš neskôr.",
                "A correction also applies to statements you add later.",
            ),
        );
        if !changes.is_empty() {
            self.project.overrides.extend(changes);
            self.changed();
        }
    }

    fn instrument_card(&self, ui: &mut Ui, key: &str, value: &mut Override) {
        let imported = &self.instruments[key];
        let current = value.asset.unwrap_or(imported.asset);
        let mut asset = current;
        card(ui, |ui| {
            ui.push_id(key, |ui| {
                let wide = ui.available_width() > 640.0;
                let names = |ui: &mut Ui| {
                    ui.spacing_mut().item_spacing.y = 2.0;
                    ui.add(egui::Label::new(bold(&imported.name, 14.0)).truncate());
                    let note = if looks_like_fund(&imported.country, current) {
                        text(trf!("{key} · možno fond", "{key} · may be a fund"), 12.5).color(colors().warn)
                    } else {
                        text(key, 12.5).color(colors().muted)
                    };
                    label(ui, note);
                };
                let controls = |ui: &mut Ui| {
                    let options = Asset::ALL.map(|asset| (asset, asset_label(asset).to_owned()));
                    combo(ui, "asset", 128.0, &mut asset, &options);
                    value.asset = (asset != imported.asset).then_some(asset);
                    let mut country = value.country.clone().unwrap_or_else(|| imported.country.clone());
                    ui.label(text(tr("Štát", "Country"), 13.0).color(colors().muted));
                    let field = egui::TextEdit::singleline(&mut country)
                        .char_limit(2)
                        .desired_width(44.0)
                        .margin(Margin::symmetric(10, 8));
                    if ui.add(field).changed() {
                        let country = country.to_uppercase();
                        value.country = (country != imported.country).then_some(country);
                    }
                    if wide {
                        ui.scope(|ui| {
                            ui.set_max_width(126.0);
                            listed_switch(ui, asset, &mut value.regulated_market, "");
                        })
                        .response
                        .on_hover_text(listed_note());
                    }
                };
                if wide {
                    split_row(ui, 410.0, Layout::left_to_right(Align::Center), names, controls);
                } else {
                    names(ui);
                    ui.horizontal_wrapped(controls);
                    listed_switch(ui, asset, &mut value.regulated_market, listed_note());
                }
            });
        });
    }
}

fn listed_note() -> &'static str {
    tr(
        "Papier je na burze dlhšie ako rok. Bez toho neplatí oslobodenie po roku držby.",
        "On an exchange for over a year. Otherwise the one-year exemption does not apply.",
    )
}

/// Krypto a deriváty oslobodenie po roku nemajú, preto sa pri nich nepýta.
fn listed_switch(ui: &mut Ui, asset: Asset, value: &mut Option<bool>, note: &str) {
    if !matches!(asset, Asset::Crypto | Asset::Derivative) {
        let mut listed = value.unwrap_or(true);
        switch(ui, &mut listed, tr("Na burze", "Listed"), note);
        *value = (!listed).then_some(false);
    }
}

pub fn percent(rate: Decimal) -> String {
    format!("{}\u{a0}%", (rate * Decimal::ONE_HUNDRED).normalize()).replace('.', ",")
}

pub fn asset_label(asset: Asset) -> &'static str {
    match asset {
        Asset::Stock => tr("Akcia", "Stock"),
        Asset::Etf => "ETF",
        Asset::Etc => "ETC / ETN",
        Asset::Bond => tr("Dlhopis", "Bond"),
        Asset::Crypto => tr("Krypto", "Crypto"),
        Asset::Derivative => tr("CFD / derivát", "CFD / derivative"),
    }
}

/// Slabý, ale poctivý odhad: v týchto štátoch zvyčajne sídlia fondy.
fn looks_like_fund(country: &str, asset: Asset) -> bool {
    asset == Asset::Stock && matches!(country, "IE" | "LU" | "JE" | "GG" | "KY")
}
