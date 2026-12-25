//! Stav aplikácie a rozloženie okna. Vykresľovanie obrazoviek je vo `views`.

use crate::jobs::{Done, Jobs};
use crate::lang::{t, tf};
use crate::widgets::{self, Icon, Tone, line, muted, nav_item, notice, serif_text, soft, surface};
use eframe::egui::{self, Align, Layout, Margin, RichText};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use taxmath_core::fx::FxTable;
use taxmath_core::model::Asset;
use taxmath_core::project::Project;
use taxmath_core::rules::Rules;
use taxmath_core::sk::{Report, calculate};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    Statements,
    Instruments,
    Settings,
    Assistant,
    Result,
    Filing,
}

const TABS: [(Tab, &str, Icon); 6] = [
    (Tab::Result, "Výsledok", Icon::Result),
    (Tab::Statements, "Výpisy", Icon::Statements),
    (Tab::Instruments, "Nástroje", Icon::Instruments),
    (Tab::Settings, "Nastavenia", Icon::Settings),
    (Tab::Assistant, "Asistent", Icon::Assistant),
    (Tab::Filing, "Ako podať", Icon::Filing),
];

/// Jedna správa v konverzácii s asistentom.
pub struct ChatLine {
    pub from_user: bool,
    pub text: String,
}

pub struct Instrument {
    pub name: String,
    pub asset: Asset,
    pub country: String,
}

pub struct App {
    pub project: Project,
    pub project_path: Option<PathBuf>,
    pub fx: FxTable,
    pub report: Option<Report>,
    pub instruments: BTreeMap<String, Instrument>,
    pub jobs: Jobs,
    pub tab: Tab,
    pub filter: String,
    pub other_base_text: String,
    pub other_income_text: String,
    pub dirty: bool,
    pub messages: Vec<(bool, String)>,
    pub chat: Vec<ChatLine>,
    pub chat_input: String,
    pub chat_waiting: bool,
    pub debug_hover: bool,
    /// Kľúč asistenta držaný iba počas behu; nikdy sa neukladá do projektu.
    pub api_key: String,
    /// Skutočný stav registrácie v systéme (vyhľadávanie/autostart), čítaný z disku.
    pub integration_status: taxmath_core::integration::Status,
    /// Voľby registrácie pre tento počítač; neukladajú sa do projektu.
    pub integration_prefs: taxmath_core::integration::Prefs,
    theme_applied: Option<bool>,
    confirm_close: bool,
    close_allowed: bool,
}

impl App {
    pub fn new(path: Option<PathBuf>) -> Self {
        let mut app = Self {
            project: Project::default(),
            project_path: None,
            fx: FxTable::default(),
            report: None,
            instruments: BTreeMap::new(),
            jobs: Jobs::default(),
            tab: Tab::Result,
            filter: String::new(),
            other_base_text: String::new(),
            other_income_text: String::new(),
            dirty: false,
            messages: Vec::new(),
            chat: Vec::new(),
            chat_input: String::new(),
            chat_waiting: false,
            debug_hover: false,
            api_key: String::new(),
            integration_status: taxmath_core::integration::status(),
            integration_prefs: taxmath_core::integration::load_prefs(),
            theme_applied: None,
            confirm_close: false,
            close_allowed: false,
        };
        // Release build: po presune exe obnoví ukazovatele naň. V debug
        // builde sa registrácia necháva na ručné prepnutie v Nastaveniach,
        // aby sa dev binárky nešírili do Start menu.
        if !cfg!(debug_assertions) {
            match taxmath_core::integration::reconcile_on_startup() {
                Ok(notes) => {
                    for note in notes {
                        taxmath_core::log_info!("Systémová integrácia: {note}");
                    }
                }
                Err(error) => taxmath_core::log_error!("Systémová integrácia: {error}"),
            }
            app.integration_status = taxmath_core::integration::status();
            app.integration_prefs = taxmath_core::integration::load_prefs();
        }
        if let Some(path) = path {
            app.open(&path);
            app.tab = Tab::Result;
        }
        app
    }

    /// Znova načíta skutočný stav položiek zo systému (napr. po ručnom
    /// zmazaní zástupcu v Start menu).
    pub fn refresh_integration(&mut self) {
        self.integration_prefs = taxmath_core::integration::load_prefs();
        self.integration_status = taxmath_core::integration::status();
    }

    pub fn set_search_visible(&mut self, visible: bool) {
        let result = if visible {
            taxmath_core::integration::ensure_search_entry()
        } else {
            taxmath_core::integration::remove_search_entry()
                .map(|_| self.integration_status.search_entry.clone().unwrap_or_default())
        };
        match result {
            Ok(path) => {
                self.integration_prefs.show_in_search = visible;
                if let Err(error) = taxmath_core::integration::save_prefs(&self.integration_prefs) {
                    taxmath_core::log_error!("Voľba vyhľadávania sa nezapísala: {error}");
                }
                taxmath_core::log_info!("Vyhľadávanie v systéme: {} ({})", visible, path.display());
                self.refresh_integration();
                if visible {
                    self.ok(tf(
                        "TaxMath nájdeš vo vyhľadávaní systému: {path}",
                        &[("path", path.display().to_string())],
                    ));
                } else {
                    self.ok(t("Položka vo vyhľadávaní systému bola odstránená"));
                }
            }
            Err(error) => {
                taxmath_core::log_error!("Vyhľadávanie v systéme: {error}");
                self.refresh_integration();
                self.fail(tf("Vyhľadávanie v systéme sa nepodarilo zmeniť: {error}", &[("error", error)]));
            }
        }
    }

    pub fn set_start_at_login(&mut self, enabled: bool) {
        match taxmath_core::integration::set_autostart(enabled) {
            Ok(path) => {
                self.integration_prefs.start_at_login = enabled;
                if let Err(error) = taxmath_core::integration::save_prefs(&self.integration_prefs) {
                    taxmath_core::log_error!("Voľba autostartu sa nezapísala: {error}");
                }
                taxmath_core::log_info!("Spustenie pri prihlásení: {} ({})", enabled, path.display());
                self.refresh_integration();
                if enabled {
                    self.ok(tf(
                        "TaxMath sa spustí pri prihlásení: {path}",
                        &[("path", path.display().to_string())],
                    ));
                } else {
                    self.ok(t("Spustenie pri prihlásení bolo vypnuté"));
                }
            }
            Err(error) => {
                taxmath_core::log_error!("Spustenie pri prihlásení: {error}");
                self.refresh_integration();
                self.fail(tf("Spustenie pri prihlásení sa nepodarilo zmeniť: {error}", &[("error", error)]));
            }
        }
    }

    /// Tlačidlo „Znova skontrolovať": zladí položky s uloženými voľbami
    /// (obnoví chýbajúce/vypršané ukazovatele) a načítá čerstvý stav.
    pub fn reconcile_integration(&mut self) {
        match taxmath_core::integration::reconcile_on_startup() {
            Ok(notes) => {
                for note in notes {
                    taxmath_core::log_info!("Systémová integrácia: {note}");
                }
            }
            Err(error) => {
                self.refresh_integration();
                return self.fail(tf("Systémová integrácia sa nepodarila: {error}", &[("error", error)]));
            }
        }
        self.refresh_integration();
    }

    pub fn ok(&mut self, text: impl Into<String>) {
        self.messages.push((true, text.into()));
    }

    pub fn fail(&mut self, text: impl Into<String>) {
        self.messages.push((false, text.into()));
    }

    /// Volá sa po každej zmene vstupov.
    pub fn changed(&mut self) {
        self.dirty = true;
        taxmath_core::diag::set_level(taxmath_core::diag::Level::parse(&self.project.settings.log_level));
        self.recalculate();
    }

    fn recalculate(&mut self) {
        self.instruments.clear();
        for event in self.project.statements.iter().flat_map(|s| &s.events) {
            if let Some(asset) = event.asset().filter(|_| !event.instrument().is_empty()) {
                let entry = self.instruments.entry(event.instrument().to_owned());
                let instrument = entry.or_insert_with(|| Instrument {
                    name: event.name.clone(),
                    asset,
                    country: event.isin.get(..2).unwrap_or_default().to_owned(),
                });
                if !event.country.is_empty() {
                    instrument.country.clone_from(&event.country);
                }
            }
        }
        self.report = None;
        if self.project.settings.residency != "SK" {
            // Iné rezidencie nemajú pravidlá; radšej nič nepočítať než vrátiť nesprávne číslo.
            return;
        }
        if self.project.statements.is_empty() {
            return;
        }
        match Rules::for_year(self.project.settings.year) {
            Ok(rules) => {
                let Project { statements, overrides, settings, .. } = &self.project;
                self.report = Some(calculate(statements, overrides, settings, &self.fx, &rules));
            }
            Err(error) => self.fail(error.to_string()),
        }
    }

    pub fn load_rates(&mut self, path: PathBuf) {
        let table = std::fs::File::open(&path)
            .map_err(|e| e.to_string())
            .and_then(|file| FxTable::from_ecb_csv(file).map_err(|e| e.to_string()));
        match table {
            Ok(fx) => {
                taxmath_core::log_info!("Kurzy načítané: {}", path.display());
                self.fx = fx;
                self.project.rates_file = Some(path);
                self.changed();
            }
            Err(error) => self.fail(tf("Kurzy sa nenačítali: {error}", &[("error", error.to_string())])),
        }
    }

    pub fn open(&mut self, path: &Path) {
        match Project::load(path) {
            Ok(project) => {
                taxmath_core::log_info!("Projekt otvorený: {}", path.display());
                taxmath_core::diag::set_level(taxmath_core::diag::Level::parse(&project.settings.log_level));
                self.other_base_text = project.settings.other_tax_base.to_string();
                self.other_income_text = project.settings.other_gross_income.to_string();
                self.project = project;
                self.fx = FxTable::default();
                if let Some(rates) = self.project.rates_file.clone() {
                    self.load_rates(rates);
                }
                self.recalculate();
                self.project_path = Some(path.to_owned());
                self.dirty = false;
                self.tab = Tab::Result;
            }
            Err(error) => self.fail(tf("Projekt sa neotvoril: {error}", &[("error", error.to_string())])),
        }
    }

    pub fn save(&mut self) -> bool {
        let path = self.project_path.clone().or_else(|| {
            rfd::FileDialog::new()
                .add_filter("Projekt", &["json"])
                .set_file_name(format!("dane-{}.json", self.project.settings.year))
                .save_file()
        });
        let Some(path) = path else { return false };
        match self.project.save(&path) {
            Ok(()) => {
                taxmath_core::log_info!("Projekt uložený: {}", path.display());
                self.project_path = Some(path);
                self.dirty = false;
                true
            }
            Err(error) => {
                taxmath_core::log_error!("Projekt sa neuložil: {error}");
                self.fail(tf("Projekt sa neuložil: {error}", &[("error", error.to_string())]));
                false
            }
        }
    }

    pub fn export(&mut self, ctx: &egui::Context) {
        let Some(report) = &self.report else { return };
        let json = match serde_json::to_vec(report) {
            Ok(json) => json,
            Err(error) => return self.fail(error.to_string()),
        };
        let name = format!("danove-podklady-{}.xlsx", report.year);
        let target = rfd::FileDialog::new().add_filter("Excel", &["xlsx"]).set_file_name(name).save_file();
        if let Some(target) = target {
            self.jobs.export(ctx, json, target);
        }
    }

    fn take_finished(&mut self) {
        for done in self.jobs.finished() {
            match done {
                Done::Imported { file, result: Ok(statement) } => {
                    taxmath_core::log_info!(
                        "Import {file}: {} záznamov, {} nevyriešených",
                        statement.events.len(),
                        statement.skipped.iter().filter(|item| item.important).count()
                    );
                    if self.project.statements.contains(&statement) {
                        self.fail(tf("{file}: tento výpis už je načítaný", &[("file", file.clone())]));
                        continue;
                    }
                    self.ok(tf(
                        "{file}: {broker}, {count} záznamov",
                        &[
                            ("file", file.clone()),
                            ("broker", statement.broker.clone()),
                            ("count", statement.events.len().to_string()),
                        ],
                    ));
                    self.project.statements.push(statement);
                    self.changed();
                }
                Done::Imported { file, result: Err(error) } => {
                    taxmath_core::log_error!("Import {file} zlyhal: {error}");
                    self.fail(format!("{file}: {error}"));
                }
                Done::Rates(Ok(path)) => self.load_rates(path),
                Done::Exported(Ok(path)) => {
                    self.ok(tf("Uložené: {path}", &[("path", path.display().to_string())]))
                }
                Done::Chat(Ok(answer)) => {
                    taxmath_core::log_info!("Asistent odpovedal ({} znakov)", answer.len());
                    self.chat_waiting = false;
                    self.chat.push(ChatLine { from_user: false, text: answer });
                }
                Done::Chat(Err(error)) => {
                    taxmath_core::log_error!("Asistent zlyhal: {error}");
                    self.chat_waiting = false;
                    self.fail(format!("Asistent: {error}"));
                }
                Done::Update(Ok(message)) => {
                    taxmath_core::log_info!("Aktualizácia: {message}");
                    self.ok(message);
                }
                Done::Update(Err(error)) => {
                    taxmath_core::log_error!("Aktualizácia zlyhala: {error}");
                    self.fail(format!("{}: {error}", t("Aktualizácia zlyhala")));
                }
                Done::Rates(Err(error)) | Done::Exported(Err(error)) => self.fail(error),
            }
        }
    }

    fn subtitle(&self) -> (&'static str, &'static str) {
        match self.tab {
            Tab::Result => (
                t("Výsledok za rok"),
                t(
                    "Suma navyše k tomu, čo platíš z iných príjmov. Každé číslo sa dá rozbaliť až po jednotlivú transakciu.",
                ),
            ),
            Tab::Statements => (
                t("Výpisy z účtov"),
                t(
                    "Načítaj celú históriu účtu, nie iba jeden rok. Bez starších nákupov sa zisk nedá vypočítať.",
                ),
            ),
            Tab::Instruments => (
                t("Nástroje"),
                t(
                    "Druh papiera odhadujem z tickeru a ISIN. Skontroluj hlavne ETF, ETC a papiere mimo regulovaného trhu.",
                ),
            ),
            Tab::Settings => (
                t("Nastavenia výpočtu"),
                t("Rok, rezidencia, stav daňovníka, odvody aj pripojenie asistenta na jednom mieste."),
            ),
            Tab::Assistant => (
                t("Asistent"),
                t("Pýtaj sa na svoje dane. Odpovedá z tvojich dokumentov a z vypočítaného výsledku."),
            ),
            Tab::Filing => {
                (t("Ako podať priznanie"), t("Aplikácia pripraví čísla. Priznanie vypĺňaš a odosielaš ty."))
            }
        }
    }

    pub fn toggle_theme(&mut self, ctx: &egui::Context) {
        self.project.settings.dark_mode = !self.project.settings.dark_mode;
        widgets::apply_theme(ctx, self.project.settings.dark_mode);
        self.theme_applied = Some(self.project.settings.dark_mode);
        self.dirty = true;
        ctx.request_repaint();
    }

    fn header(&mut self, ui: &mut egui::Ui) {
        let (eyebrow, lead) = self.subtitle();
        ui.horizontal_top(|ui| {
            ui.vertical(|ui| {
                ui.set_max_width(560.0);
                let year = self.project.settings.year;
                let eyebrow = if matches!(self.tab, Tab::Result) {
                    format!("{eyebrow} {year}")
                } else {
                    eyebrow.to_owned()
                };
                ui.label(
                    RichText::new(eyebrow.to_uppercase()).size(11.0).strong().color(crate::widgets::green()),
                );
                ui.add_space(3.0);
                ui.label(serif_text(self.title(), 27.0).strong());
                ui.add_space(4.0);
                ui.add(
                    egui::Label::new(RichText::new(lead).size(13.0).color(muted())).wrap().halign(Align::Min),
                );
            });
            ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                let can_export = self.report.is_some() && !self.jobs.busy();
                if ui
                    .add_enabled(
                        can_export,
                        egui::Button::new(
                            RichText::new(t("Uložiť do Excelu")).size(12.5).strong().color(if can_export {
                                widgets::on_green()
                            } else {
                                muted()
                            }),
                        )
                        .fill(if can_export { crate::widgets::green() } else { soft() })
                        .stroke(egui::Stroke::new(
                            1.0_f32,
                            if can_export { crate::widgets::green() } else { line() },
                        ))
                        .corner_radius(8)
                        .min_size(egui::vec2(0.0, 30.0)),
                    )
                    .clicked()
                {
                    self.export(ui.ctx());
                }
                if ui
                    .add_enabled(self.dirty, egui::Button::new(t("Uložiť projekt")).corner_radius(8))
                    .clicked()
                {
                    self.save();
                }
                if ui.button(t("Otvoriť projekt")).clicked()
                    && (!self.dirty || self.save())
                    && let Some(path) = rfd::FileDialog::new().add_filter("Projekt", &["json"]).pick_file()
                {
                    self.open(&path);
                }
                if ui
                    .add_enabled(
                        !self.jobs.busy(),
                        egui::Button::new(
                            RichText::new(format!("↻ {}", t("Aktualizovať z GitHubu"))).size(12.5),
                        )
                        .corner_radius(8),
                    )
                    .on_hover_text(t("Stiahne najnovšiu verziu z GitHubu a prepíše súbory aplikácie. Osobné dáta ostávajú nedotknuté."))
                    .clicked()
                {
                    let root = std::env::current_dir().unwrap_or_default();
                    self.jobs.update(ui.ctx(), root);
                }
                if widgets::theme_button(ui, self.project.settings.dark_mode) {
                    self.toggle_theme(ui.ctx());
                }
            });
        });
        ui.add_space(14.0);
        let rect = ui.available_rect_before_wrap();
        ui.painter().hline(rect.x_range(), rect.top(), egui::Stroke::new(1.0_f32, line()));
    }

    fn title(&self) -> String {
        match self.tab {
            Tab::Result => format!("{} {}", t("Výsledok za rok"), self.project.settings.year),
            Tab::Statements => t("Výpisy z účtov").to_owned(),
            Tab::Instruments => t("Nástroje a ich zaradenie").to_owned(),
            Tab::Settings => t("Nastavenia výpočtu").to_owned(),
            Tab::Assistant => t("Asistent pre dane a investície").to_owned(),
            Tab::Filing => t("Ako podať priznanie").to_owned(),
        }
    }

    fn navigation(&mut self, ui: &mut egui::Ui) {
        ui.set_min_height(ui.available_height());
        ui.horizontal(|ui| {
            let (rect, _) = ui.allocate_exact_size(egui::vec2(36.0, 36.0), egui::Sense::hover());
            ui.painter().rect_filled(rect, 10.0, crate::widgets::green());
            ui.painter().text(
                rect.center(),
                egui::Align2::CENTER_CENTER,
                "D",
                crate::widgets::serif_font(20.0),
                eframe::egui::Color32::WHITE,
            );
            ui.vertical(|ui| {
                ui.label(serif_text("TaxMath", 19.0).strong());
                ui.label(
                    RichText::new(format!(
                        "{} {} · {}",
                        t("Rok"),
                        self.project.settings.year,
                        t("daňový rezident SR")
                    ))
                    .size(11.5)
                    .color(muted()),
                );
            });
        });
        ui.add_space(18.0);
        for (tab, label, icon) in TABS {
            let count = match tab {
                Tab::Statements if !self.project.statements.is_empty() => Some(self.project.statements.len()),
                Tab::Instruments if !self.instruments.is_empty() => Some(self.instruments.len()),
                _ => None,
            };
            if nav_item(ui, t(label), icon, count, self.tab == tab) {
                self.tab = tab;
            }
            ui.add_space(2.0);
        }
        ui.with_layout(Layout::bottom_up(Align::Min), |ui| {
            ui.add_space(8.0);
            egui::Frame::new()
                .fill(surface().gamma_multiply(0.65))
                .stroke(egui::Stroke::new(1.0_f32, line()))
                .corner_radius(11)
                .inner_margin(Margin::symmetric(12, 11))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.vertical(|ui| {
                        ui.label(RichText::new(t("Experimentálny nástroj")).size(12.0).strong().color(crate::widgets::amber()));
                        ui.add_space(2.0);
                        ui.add(
                            egui::Label::new(
                                RichText::new(t("Experimentálny nástroj – nie je daňové poradenstvo. Plne overené sú zatiaľ iba pravidlá pre slovenskú rezidenciu; ostatné krajiny sú AI research odhady a môžu byť nesprávne."))
                                    .size(10.5)
                                    .color(muted()),
                            )
                            .wrap(),
                        );
                        ui.add_space(8.0);
                        ui.label(RichText::new(t("Dáta zostávajú v tomto počítači")).size(12.0).strong());
                        ui.add_space(2.0);
                        ui.add(
                            egui::Label::new(
                                RichText::new(t(
                                    "Projekt, výpisy a opravy sú v lokálnom súbore. Na internet sa \
                                     aplikácia pripája iba pri stiahnutí kurzov ECB.",
                                ))
                                .size(11.5)
                                .color(muted()),
                            )
                            .wrap(),
                        );
                    });
                });
            if self.jobs.busy() {
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.label(RichText::new(t("Spracúvam")).size(12.0).color(muted()));
                });
            }
        });
    }

    fn message_bar(&mut self, ui: &mut egui::Ui) {
        if self.messages.is_empty() {
            return;
        }
        for (good, text) in self.messages.iter().rev().take(3).rev() {
            if *good {
                notice(ui, Tone::Ok, "Hotovo", "", text);
            } else {
                notice(ui, Tone::Warn, t("Nepodarilo sa"), "", text);
            }
            ui.add_space(4.0);
        }
        if ui.small_button(t("Zavrieť správy")).clicked() {
            self.messages.clear();
        }
        ui.add_space(8.0);
    }

    fn close_dialog(&mut self, ctx: &egui::Context) {
        if ctx.input(|i| i.viewport().close_requested()) && self.dirty && !self.close_allowed {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            self.confirm_close = true;
        }
        if !self.confirm_close {
            return;
        }
        let mut close = false;
        egui::Modal::new("close".into()).show(ctx, |ui| {
            ui.label(RichText::new(t("Projekt nie je uložený")).strong().color(crate::widgets::amber()));
            ui.label(t("Bez uloženia budeš musieť výpisy a opravy zadať znova."));
            ui.horizontal(|ui| {
                close = ui.button(t("Uložiť a zavrieť")).clicked() && self.save();
                close |= ui.button(t("Zahodiť zmeny")).clicked();
                if ui.button(t("Späť")).clicked() {
                    self.confirm_close = false;
                }
            });
        });
        if close {
            self.close_allowed = true;
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
    }
}

/// Bočné odsadenie tak, aby obsah bol v širokom okne vycentrovaný.
fn side_padding(ui: &egui::Ui) -> i8 {
    const CONTENT_MAX: f32 = 1020.0;
    ((ui.available_width() - CONTENT_MAX) / 2.0).max(30.0) as i8
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        #[cfg(debug_assertions)]
        ctx.set_debug_on_hover(self.debug_hover);
        crate::lang::set_lang(crate::lang::from_code(&self.project.settings.language));
        widgets::set_dark(self.project.settings.dark_mode);
        if self.theme_applied != Some(self.project.settings.dark_mode) {
            widgets::apply_theme(&ctx, self.project.settings.dark_mode);
            self.theme_applied = Some(self.project.settings.dark_mode);
        }
        self.take_finished();
        for file in ctx.input(|i| i.raw.dropped_files.clone()) {
            if let Some(path) = file.path {
                self.jobs.import(&ctx, path);
            }
        }
        egui::Panel::left("nav")
            .exact_size(244.0)
            .resizable(false)
            .show_separator_line(false)
            .frame(egui::Frame::new().fill(soft()).inner_margin(Margin {
                left: 16,
                right: 16,
                top: 22,
                bottom: 16,
            }))
            .show_inside(ui, |ui| self.navigation(ui));
        egui::CentralPanel::default().frame(egui::Frame::new().fill(surface())).show_inside(ui, |ui| {
            let pad = side_padding(ui);
            egui::Frame::new()
                .inner_margin(Margin { left: pad, right: pad, top: 22, bottom: 0 })
                .show(ui, |ui| self.header(ui));
            egui::ScrollArea::vertical().id_salt(self.tab as u8).auto_shrink(false).show(ui, |ui| {
                egui::Frame::new().inner_margin(Margin { left: pad, right: pad, top: 18, bottom: 40 }).show(
                    ui,
                    |ui| {
                        ui.set_max_width(ui.available_width().min(1020.0));
                        self.message_bar(ui);
                        match self.tab {
                            Tab::Result => self.result_view(ui),
                            Tab::Statements => self.statements_view(ui),
                            Tab::Instruments => self.instruments_view(ui),
                            Tab::Settings => self.settings_view(ui),
                            Tab::Assistant => self.assistant_view(ui),
                            Tab::Filing => self.filing_view(ui),
                        }
                    },
                );
            });
        });
        self.close_dialog(&ctx);
    }
}
