//! Stav aplikácie: projekt, výpočet a nastavenia. Rozloženie okna je v `shell`.

use crate::jobs::{Done, Jobs, cached_rates};
use crate::theme::Palette;
use crate::widgets::Tone;
use crate::words::{count, tr, trf};
use eframe::egui;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use taxmath_core::fx::{FxMethod, FxTable};
use taxmath_core::model::{Asset, EventKind, Money, Statement};
use taxmath_core::prefs::{AppPrefs, Language, ThemeChoice};
use taxmath_core::project::Project;
use taxmath_core::rules::Rules;
use taxmath_core::sk::{Report, Severity, Topic, calculate};
use taxmath_core::update::Release;
use taxmath_core::{diag, integration, log_error, log_info, update};

const DEMO_PROJECT: &[u8] = include_bytes!("../../../samples/DEMO-projekt.json");
const DEMO_RATES: &[u8] = include_bytes!("../../../samples/DEMO-kurzy.csv");

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Page {
    Import,
    Check,
    Result,
    File,
    Assistant,
    Settings,
}

impl Page {
    pub const STEPS: [Self; 4] = [Self::Import, Self::Check, Self::Result, Self::File];
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CheckTab {
    Issues,
    Details,
    Instruments,
}

pub struct ChatLine {
    pub from_user: bool,
    pub text: String,
}

pub struct Instrument {
    pub name: String,
    pub asset: Asset,
    pub country: String,
}

/// Čo urobiť po tom, ako sa rozhodne o neuloženom projekte.
#[derive(Clone, PartialEq, Eq)]
pub enum Next {
    Close,
    Restart,
    New,
    Demo,
    ChooseFile,
    Open(PathBuf),
}

pub enum ToastAction {
    PutBack(usize, Box<Statement>),
    ShowFile(PathBuf),
}

pub struct Toast {
    pub tone: Tone,
    pub text: String,
    pub action: Option<ToastAction>,
    /// Čas prvého zobrazenia; `None`, kým sa ešte nekreslil.
    pub since: Option<f64>,
}

pub enum UpdateState {
    Unknown,
    Current,
    Available(Release),
    Installed,
    Failed(String),
}

pub struct App {
    pub project: Project,
    pub project_path: Option<PathBuf>,
    pub demo: bool,
    pub dirty: bool,
    pub fx: FxTable,
    pub report: Option<Report>,
    pub instruments: BTreeMap<String, Instrument>,
    /// Výpisy obsahujú inú menu a načítané kurzy na ňu nestačia.
    pub rates_missing: bool,
    pub exported: bool,

    pub page: Page,
    pub check_tab: CheckTab,
    pub page_since: Option<f64>,
    pub filter: String,
    pub only_unclear: bool,
    pub other_base_text: String,
    pub other_income_text: String,
    pub chat: Vec<ChatLine>,
    pub chat_input: String,
    /// Kľúč asistenta iba počas behu; nikdy sa neukladá.
    pub api_key: String,
    pub toasts: Vec<Toast>,
    pub pending: Option<Next>,
    pub close_allowed: bool,

    pub jobs: Jobs,
    pub prefs: AppPrefs,
    pub integration_status: integration::Status,
    pub update: UpdateState,
    saved_prefs: AppPrefs,
    applied_language: Option<Language>,
    applied_scale: f32,
    /// `false` v testoch: nič sa nečíta ani nezapisuje mimo pamäte.
    persistent: bool,
}

impl App {
    pub fn new(path: Option<PathBuf>) -> Self {
        let mut app = Self::in_memory(AppPrefs::load(), integration::status());
        app.persistent = true;
        diag::set_level(diag::Level::parse(&app.prefs.log_level));
        app.apply_language();
        // Vývojové zostavenie sa do systému samo neregistruje.
        if !cfg!(debug_assertions) {
            update::clean_up_after_update();
            app.reconcile_integration();
        }
        let last = app.prefs.recent.first().filter(|path| app.prefs.reopen_last && path.is_file()).cloned();
        match path.or(last) {
            Some(path) => app.open(&path),
            None => app.use_cached_rates(),
        }
        app
    }

    pub fn in_memory(prefs: AppPrefs, integration_status: integration::Status) -> Self {
        Self {
            project: Project::default(),
            project_path: None,
            demo: false,
            dirty: false,
            fx: FxTable::default(),
            report: None,
            instruments: BTreeMap::new(),
            rates_missing: false,
            exported: false,
            page: Page::Import,
            check_tab: CheckTab::Issues,
            page_since: None,
            filter: String::new(),
            only_unclear: false,
            other_base_text: String::new(),
            other_income_text: String::new(),
            chat: Vec::new(),
            chat_input: String::new(),
            api_key: String::new(),
            toasts: Vec::new(),
            pending: None,
            close_allowed: false,
            jobs: Jobs::default(),
            saved_prefs: prefs.clone(),
            prefs,
            integration_status,
            update: UpdateState::Unknown,
            applied_language: None,
            applied_scale: 1.0,
            persistent: false,
        }
    }

    // -------------------------------------------------------------- oznamy

    pub fn ok(&mut self, text: impl Into<String>) {
        self.toast(Tone::Good, text, None);
    }

    pub fn fail(&mut self, text: impl Into<String>) {
        let text = text.into();
        log_error!("{text}");
        self.toast(Tone::Bad, text, None);
    }

    pub fn toast(&mut self, tone: Tone, text: impl Into<String>, action: Option<ToastAction>) {
        self.toasts.push(Toast { tone, text: text.into(), action, since: None });
    }

    pub fn run_toast_action(&mut self, action: ToastAction) {
        match action {
            ToastAction::PutBack(position, statement) => {
                let position = position.min(self.project.statements.len());
                self.project.statements.insert(position, *statement);
                self.changed();
            }
            ToastAction::ShowFile(path) => {
                if let Some(dir) = path.parent() {
                    open_in_system(dir.as_os_str());
                }
            }
        }
    }

    // -------------------------------------------------------------- výpočet

    /// Volá sa po každej zmene vstupov.
    pub fn changed(&mut self) {
        self.dirty = true;
        self.exported = false;
        self.recalculate();
    }

    pub fn recalculate(&mut self) {
        self.instruments.clear();
        for event in self.project.statements.iter().flat_map(|s| &s.events) {
            if let Some(asset) = event.asset().filter(|_| !event.instrument().is_empty()) {
                let instrument =
                    self.instruments.entry(event.instrument().to_owned()).or_insert_with(|| Instrument {
                        name: event.name.clone(),
                        asset,
                        country: event.isin_country().unwrap_or_default().to_owned(),
                    });
                if !event.country.is_empty() {
                    instrument.country.clone_from(&event.country);
                }
            }
        }
        self.rates_missing = self.needs_rates();
        self.report = None;
        // Iné rezidencie nemajú pravidlá; radšej nič nepočítať než ukázať nesprávne číslo.
        if self.project.settings.residency != "SK" || self.project.statements.is_empty() {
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

    fn needs_rates(&self) -> bool {
        let year = self.project.settings.year;
        self.project
            .statements
            .iter()
            .flat_map(|statement| &statement.events)
            .filter(|event| chrono::Datelike::year(&event.time) <= year)
            .any(|event| {
                let date = event.time.date();
                let missing = |money: &Money| self.fx.to_eur(money, date, FxMethod::Daily).is_err();
                event.fees.iter().any(missing)
                    || match &event.kind {
                        EventKind::Buy { amount, .. } | EventKind::Sell { amount, .. } => missing(amount),
                        EventKind::ClosedPosition { proceeds, .. } => missing(proceeds),
                        EventKind::DerivativeResult { result } => missing(result),
                        EventKind::Dividend { amount, .. } | EventKind::Interest { amount, .. } => {
                            missing(amount)
                        }
                        EventKind::Split { .. } => false,
                    }
            })
    }

    pub fn issue_count(&self, severity: Severity) -> usize {
        self.report.as_ref().map_or(0, |r| r.issues.iter().filter(|i| i.severity == severity).count())
    }

    pub fn go(&mut self, page: Page) {
        if self.page != page {
            self.page = page;
            self.page_since = None;
        }
    }

    pub fn go_to_topic(&mut self, topic: Topic) {
        match topic {
            Topic::Rates | Topic::Statements => self.go(Page::Import),
            Topic::Instruments => {
                self.check_tab = CheckTab::Instruments;
                self.go(Page::Check);
            }
            Topic::Details => {
                self.check_tab = CheckTab::Details;
                self.go(Page::Check);
            }
            Topic::Filing => self.go(Page::File),
        }
    }

    pub fn remove_statement(&mut self, position: usize) {
        let statement = self.project.statements.remove(position);
        let file = statement.source_file.clone();
        self.toast(
            Tone::Info,
            trf!("Výpis {file} je odstránený z projektu", "{file} was removed from the project"),
            Some(ToastAction::PutBack(position, Box::new(statement))),
        );
        self.changed();
    }

    // -------------------------------------------------------------- kurzy

    pub fn load_rates(&mut self, path: PathBuf) -> bool {
        let table = std::fs::File::open(&path)
            .map_err(|error| error.to_string())
            .and_then(|file| FxTable::from_ecb_csv(file).map_err(|error| error.to_string()));
        match table {
            Ok(fx) => {
                self.fx = fx;
                self.project.rates_file = Some(path);
                self.changed();
                true
            }
            Err(error) => {
                self.fail(trf!("Kurzy sa nenačítali: {error}", "The rates were not loaded: {error}"));
                false
            }
        }
    }

    fn use_cached_rates(&mut self) {
        let path = cached_rates();
        if self.persistent && path.is_file() && self.load_rates(path) {
            self.dirty = false;
        }
    }

    // -------------------------------------------------------------- projekt

    pub fn project_name(&self) -> String {
        match (&self.project_path, self.demo) {
            (Some(path), _) => path.file_stem().unwrap_or_default().to_string_lossy().into_owned(),
            (None, true) => tr("Ukážka", "Demo").to_owned(),
            (None, false) => tr("Nový projekt", "New project").to_owned(),
        }
    }

    /// Pred zahodením neuložených zmien sa opýta.
    pub fn request(&mut self, ctx: &egui::Context, next: Next) {
        if self.dirty && !self.demo {
            self.pending = Some(next);
        } else {
            self.proceed(ctx, next);
        }
    }

    pub fn proceed(&mut self, ctx: &egui::Context, next: Next) {
        self.pending = None;
        match next {
            Next::Close | Next::Restart => {
                self.close_allowed = true;
                if next == Next::Restart
                    && let Err(error) = std::process::Command::new(integration::current_exe()).spawn()
                {
                    return self.fail(trf!(
                        "Aplikáciu sa nepodarilo znova spustiť: {error}",
                        "The app could not be restarted: {error}"
                    ));
                }
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
            Next::New => {
                self.set_project(Project::default(), None);
                self.use_cached_rates();
            }
            Next::Demo => self.open_demo(),
            Next::ChooseFile => {
                let dialog = rfd::FileDialog::new().add_filter(tr("Projekt", "Project"), &["json"]);
                if let Some(path) = dialog.pick_file() {
                    self.open(&path);
                }
            }
            Next::Open(path) => self.open(&path),
        }
    }

    fn set_project(&mut self, project: Project, path: Option<PathBuf>) {
        let show = |value: taxmath_core::Decimal| {
            if value.is_zero() { String::new() } else { value.normalize().to_string().replace('.', ",") }
        };
        self.other_base_text = show(project.settings.other_tax_base);
        self.other_income_text = show(project.settings.other_gross_income);
        self.project = project;
        self.project_path = path;
        self.demo = false;
        self.fx = FxTable::default();
        self.chat.clear();
        self.filter.clear();
        self.check_tab = CheckTab::Issues;
        self.exported = false;
        self.recalculate();
        self.dirty = false;
        self.go(Page::Import);
    }

    pub fn open(&mut self, path: &Path) {
        match Project::load(path) {
            Ok(project) => {
                log_info!("Projekt otvorený: {}", path.display());
                let rates = project.rates_file.clone();
                self.set_project(project, Some(path.to_owned()));
                match rates {
                    Some(rates) if rates.is_file() => {
                        self.load_rates(rates);
                    }
                    _ => self.use_cached_rates(),
                }
                self.dirty = false;
                self.prefs.remember_project(path);
                if self.report.is_some() {
                    self.go(Page::Result);
                }
            }
            Err(error) => {
                self.prefs.recent.retain(|known| known != path);
                self.fail(trf!("Projekt sa neotvoril: {error}", "The project was not opened: {error}"));
            }
        }
    }

    pub fn open_demo(&mut self) {
        let project = serde_json::from_slice::<Project>(DEMO_PROJECT).map_err(|e| e.to_string());
        let rates = FxTable::from_ecb_csv(DEMO_RATES).map_err(|e| e.to_string());
        match (project, rates) {
            (Ok(mut project), Ok(rates)) => {
                project.rates_file = None;
                if taxmath_core::i18n::is_english() {
                    // Poznámky vznikli pri importe po slovensky.
                    project.statements.iter_mut().for_each(|statement| statement.warnings.clear());
                }
                self.set_project(project, None);
                self.fx = rates;
                self.demo = true;
                self.recalculate();
            }
            (Err(error), _) | (_, Err(error)) => self.fail(error),
        }
    }

    pub fn save(&mut self, choose: bool) -> bool {
        let path = self.project_path.clone().filter(|_| !choose).or_else(|| {
            rfd::FileDialog::new()
                .add_filter(tr("Projekt", "Project"), &["json"])
                .set_file_name(trf!("dane-{}.json", "tax-{}.json", self.project.settings.year))
                .save_file()
        });
        let Some(path) = path else { return false };
        match self.project.save(&path) {
            Ok(()) => {
                log_info!("Projekt uložený: {}", path.display());
                self.prefs.remember_project(&path);
                self.project_path = Some(path);
                self.demo = false;
                self.dirty = false;
                self.ok(tr("Projekt je uložený", "The project is saved"));
                true
            }
            Err(error) => {
                self.fail(trf!("Projekt sa neuložil: {error}", "The project was not saved: {error}"));
                false
            }
        }
    }

    pub fn choose_statements(&mut self, ctx: &egui::Context) {
        let dialog = rfd::FileDialog::new().add_filter(tr("Výpisy", "Statements"), &["csv", "xlsx", "pdf"]);
        for path in dialog.pick_files().unwrap_or_default() {
            self.jobs.import(ctx, path);
        }
    }

    pub fn export(&mut self, ctx: &egui::Context) {
        let Some(report) = &self.report else { return };
        let json = match serde_json::to_vec(report) {
            Ok(json) => json,
            Err(error) => return self.fail(error.to_string()),
        };
        let name = trf!("danove-podklady-{}.xlsx", "tax-summary-{}.xlsx", report.year);
        let dialog = rfd::FileDialog::new().add_filter("Excel", &["xlsx"]).set_file_name(name);
        if let Some(target) = dialog.save_file() {
            self.jobs.export(ctx, json, target);
        }
    }

    // -------------------------------------------------------------- systém

    pub fn reconcile_integration(&mut self) {
        match integration::reconcile_on_startup() {
            Ok(notes) => notes.iter().for_each(|note| log_info!("Systémová integrácia: {note}")),
            Err(error) => log_error!("Systémová integrácia: {error}"),
        }
        self.integration_status = integration::status();
    }

    pub fn set_search_visible(&mut self, visible: bool) {
        let result = if visible {
            integration::ensure_search_entry().map(|_| ())
        } else {
            integration::remove_search_entry().map(|_| ())
        };
        self.finish_integration(result, |prefs| prefs.show_in_search = visible);
    }

    pub fn set_start_at_login(&mut self, enabled: bool) {
        let result = integration::set_autostart(enabled).map(|_| ());
        self.finish_integration(result, |prefs| prefs.start_at_login = enabled);
    }

    fn finish_integration(
        &mut self,
        result: Result<(), String>,
        update: impl FnOnce(&mut integration::Prefs),
    ) {
        let result = result.and_then(|()| {
            let mut prefs = integration::load_prefs();
            update(&mut prefs);
            integration::save_prefs(&prefs).map(|_| ())
        });
        self.integration_status = integration::status();
        match result {
            Ok(()) => self.ok(tr("Nastavenie systému je zmenené", "The system setting was changed")),
            Err(error) => self.fail(trf!(
                "Nastavenie systému sa nepodarilo zmeniť: {error}",
                "The system setting could not be changed: {error}"
            )),
        }
    }

    // -------------------------------------------------------------- každá snímka

    fn apply_language(&mut self) {
        if self.applied_language != Some(self.prefs.language) {
            self.applied_language = Some(self.prefs.language);
            taxmath_core::i18n::set_english(self.prefs.language.is_english());
            self.recalculate();
        }
    }

    pub fn apply_prefs(&mut self, ctx: &egui::Context) {
        self.apply_language();
        // Mierku môže zmeniť aj klávesová skratka egui (Ctrl a plus alebo mínus).
        let current = ctx.zoom_factor();
        if (current - self.applied_scale).abs() > 0.001 {
            let range = taxmath_core::prefs::SCALE_RANGE;
            self.prefs.scale = current.clamp(*range.start(), *range.end());
        }
        if (self.prefs.scale - current).abs() > 0.001 {
            ctx.set_zoom_factor(self.prefs.scale);
        }
        self.applied_scale = self.prefs.scale;
        let dark = match self.prefs.theme {
            ThemeChoice::Light => false,
            ThemeChoice::Dark => true,
            ThemeChoice::System => ctx.system_theme() == Some(egui::Theme::Dark),
        };
        crate::theme::apply(ctx, Palette::new(dark, self.prefs.accent), self.prefs.reduced_motion);
    }

    pub fn store_prefs(&mut self, ctx: &egui::Context) {
        if self.persistent && self.prefs != self.saved_prefs && !ctx.egui_is_using_pointer() {
            if let Err(error) = self.prefs.save() {
                log_error!("Nastavenia sa neuložili: {error}");
            }
            self.saved_prefs = self.prefs.clone();
        }
    }

    pub fn remember_window(&mut self, ctx: &egui::Context) {
        let zoom = ctx.zoom_factor();
        let size = ctx.input(|i| {
            let viewport = i.viewport();
            let normal = viewport.maximized != Some(true) && viewport.minimized != Some(true);
            viewport.inner_rect.filter(|_| normal).map(|rect| [rect.width() * zoom, rect.height() * zoom])
        });
        self.prefs.window = size.or(self.prefs.window);
        self.store_prefs(ctx);
    }

    pub fn daily_update_check(&mut self, ctx: &egui::Context) {
        let today = chrono::Local::now().date_naive();
        if self.persistent && self.prefs.update_check_due(today) {
            self.prefs.last_update_check = Some(today);
            self.jobs.check_update(ctx, false);
        }
    }

    pub fn take_finished(&mut self) {
        for done in self.jobs.finished() {
            match done {
                Done::Imported { file, result: Ok(statement) } => self.add_statement(&file, statement),
                Done::Imported { file, result: Err(error) } => self.fail(format!("{file}: {error}")),
                Done::Rates(Ok(path)) => {
                    if self.load_rates(path) {
                        self.ok(tr("Kurzy ECB sú stiahnuté", "The ECB rates are downloaded"));
                    }
                }
                Done::Rates(Err(error)) => {
                    self.fail(trf!("Kurzy sa nestiahli: {error}", "The rates were not downloaded: {error}"));
                }
                Done::Exported(Ok(path)) => {
                    self.exported = true;
                    let name = path.file_name().unwrap_or_default().to_string_lossy().into_owned();
                    self.toast(
                        Tone::Good,
                        trf!("Podklady sú uložené: {name}", "The summary is saved: {name}"),
                        Some(ToastAction::ShowFile(path)),
                    );
                }
                Done::Exported(Err(error)) => self.fail(error),
                Done::Chat(Ok(answer)) => self.chat.push(ChatLine { from_user: false, text: answer }),
                Done::Chat(Err(error)) => {
                    self.fail(trf!("Asistent neodpovedal: {error}", "The assistant did not answer: {error}"));
                }
                Done::UpdateChecked { asked, result } => {
                    self.update = match result {
                        Ok(Some(release)) => {
                            if !asked {
                                let version = &release.version;
                                self.toast(
                                    Tone::Info,
                                    trf!(
                                        "Je dostupná nová verzia {version}, nájdeš ju v Nastaveniach",
                                        "Version {version} is available, see Settings"
                                    ),
                                    None,
                                );
                            }
                            UpdateState::Available(release)
                        }
                        Ok(None) => UpdateState::Current,
                        Err(error) => {
                            log_error!("Kontrola verzie: {error}");
                            if asked { UpdateState::Failed(error) } else { UpdateState::Unknown }
                        }
                    };
                }
                Done::UpdateInstalled(Ok(())) => self.update = UpdateState::Installed,
                Done::UpdateInstalled(Err(error)) => {
                    log_error!("Aktualizácia: {error}");
                    self.update = UpdateState::Failed(error);
                }
            }
        }
    }

    fn add_statement(&mut self, file: &str, statement: Statement) {
        if self.demo {
            // Vlastné údaje sa nesmú zmiešať s ukážkou.
            self.set_project(Project::default(), None);
            self.use_cached_rates();
        }
        if self.project.statements.contains(&statement) {
            return self.toast(Tone::Info, trf!("{file} už je načítaný", "{file} is already loaded"), None);
        }
        let records = count(statement.events.len(), ["záznam", "záznamy", "záznamov"], ["record", "records"]);
        log_info!("Import: {}, {} záznamov", statement.broker, statement.events.len());
        self.ok(format!("{file}: {}, {records}", statement.broker));
        self.project.statements.push(statement);
        self.changed();
    }
}

/// Otvorí priečinok alebo webovú stránku v predvolenom programe.
pub fn open_in_system(target: &std::ffi::OsStr) {
    let program = if cfg!(windows) {
        "explorer"
    } else if cfg!(target_os = "macos") {
        "open"
    } else {
        "xdg-open"
    };
    if let Err(error) = std::process::Command::new(program).arg(target).spawn() {
        log_error!("{program}: {error}");
    }
}
