//! Rozloženie okna: kroky vľavo, obsah, spodná lišta, oznamy a otázka na uloženie.

use crate::app::{App, Next, Page, Toast, ToastAction};
use crate::jobs::Task;
use crate::theme::{CONTROL_HEIGHT, GAP, RADIUS, bold, colors, text};
use crate::widgets::{
    Icon, Kind, NavItem, StepState, Tone, button, button_enabled, icon_button, label, nav_item, paint_icon,
    segmented,
};
use crate::words::{count, tr, trf};
use eframe::egui::{
    self, Align, Align2, CornerRadius, Layout, Margin, Rect, RichText, Sense, Stroke, Ui, Vec2, vec2,
};
use taxmath_core::rules::SUPPORTED_YEARS;
use taxmath_core::sk::Severity;

const CONTENT_WIDTH: f32 = 960.0;
const RAIL_BELOW: f32 = 900.0;
const TOAST_SECONDS: f64 = 7.0;

impl App {
    pub fn show(&mut self, ui: &mut Ui) {
        let ctx = ui.ctx().clone();
        self.apply_prefs(&ctx);
        self.take_finished();
        self.daily_update_check(&ctx);
        self.shortcuts(&ctx);
        for path in
            ctx.input(|i| i.raw.dropped_files.iter().filter_map(|f| f.path.clone()).collect::<Vec<_>>())
        {
            self.go(Page::Import);
            self.jobs.import(&ctx, path);
        }

        let c = colors();
        let narrow = ui.available_width() < RAIL_BELOW;
        egui::Panel::left("nav")
            .exact_size(if narrow { 66.0 } else { 232.0 })
            .resizable(false)
            .show_separator_line(false)
            .frame(egui::Frame::new().fill(c.surface).inner_margin(Margin::symmetric(12, 16)))
            .show_inside(ui, |ui| self.navigation(ui, narrow));
        if Page::STEPS.contains(&self.page) {
            egui::Panel::bottom("steps")
                .resizable(false)
                .show_separator_line(false)
                .frame(egui::Frame::new().fill(c.surface).inner_margin(Margin::symmetric(20, 10)))
                .show_inside(ui, |ui| self.footer(ui));
        }
        egui::CentralPanel::default().frame(egui::Frame::new().fill(c.page)).show_inside(ui, |ui| {
            let edge = ui.max_rect();
            egui::ScrollArea::vertical().id_salt(self.page as u8).auto_shrink(false).show(ui, |ui| {
                let side =
                    ((ui.available_width() - CONTENT_WIDTH) / 2.0).max(if narrow { 16.0 } else { 28.0 });
                egui::Frame::new()
                    .inner_margin(Margin { left: side as i8, right: side as i8, top: 24, bottom: 36 })
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        self.page_transition(ui);
                        self.page_header(ui);
                        match self.page {
                            Page::Import => self.import_page(ui),
                            Page::Check => self.check_page(ui),
                            Page::Result => self.result_page(ui),
                            Page::File => self.file_page(ui),
                            Page::Assistant => self.assistant_page(ui),
                            Page::Settings => self.settings_page(ui),
                        }
                    });
            });
            ui.painter().vline(edge.left(), edge.y_range(), Stroke::new(1.0_f32, c.line));
            if Page::STEPS.contains(&self.page) {
                ui.painter().hline(edge.x_range(), edge.bottom(), Stroke::new(1.0_f32, c.line));
            }
        });
        self.show_toasts(&ctx);
        self.save_dialog(&ctx);
        self.store_prefs(&ctx);
    }

    /// Nová obrazovka sa jemne vynorí; pri vypnutých animáciách je hneď celá.
    fn page_transition(&mut self, ui: &mut Ui) {
        let now = ui.input(|i| i.time);
        let since = *self.page_since.get_or_insert(now);
        let length = f64::from(ui.style().animation_time) * 1.2;
        if length > 0.0 && now - since < length {
            let done = ((now - since) / length) as f32;
            let eased = 1.0 - (1.0 - done).powi(3);
            ui.set_opacity(0.25 + 0.75 * eased);
            ui.add_space(6.0 * (1.0 - eased));
            ui.ctx().request_repaint();
        }
    }

    fn shortcuts(&mut self, ctx: &egui::Context) {
        use egui::{Key, KeyboardShortcut, Modifiers};
        let pressed =
            |key| ctx.input_mut(|i| i.consume_shortcut(&KeyboardShortcut::new(Modifiers::COMMAND, key)));
        if self.pending.is_some() {
            return;
        }
        if pressed(Key::S) {
            self.save(false);
        }
        if pressed(Key::O) {
            self.request(ctx, Next::ChooseFile);
        }
        if pressed(Key::N) {
            self.request(ctx, Next::New);
        }
    }

    // -------------------------------------------------------------- navigácia

    pub fn step_state(&self, page: Page) -> StepState {
        let errors = self.issue_count(Severity::Error);
        let unresolved = self.project.statements.iter().any(|s| s.skipped.iter().any(|row| row.important));
        match page {
            Page::Import if self.project.statements.is_empty() => StepState::Waiting,
            Page::Import if unresolved || self.rates_missing => StepState::Attention,
            Page::Import => StepState::Done,
            Page::Check if self.report.is_none() => StepState::Waiting,
            Page::Check if errors > 0 => StepState::Attention,
            Page::Check => StepState::Done,
            Page::Result if self.report.is_some() && errors == 0 => StepState::Done,
            Page::File if self.exported => StepState::Done,
            _ => StepState::Waiting,
        }
    }

    pub fn page_label(page: Page) -> &'static str {
        match page {
            Page::Import => tr("Výpisy", "Statements"),
            Page::Check => tr("Kontrola", "Check"),
            Page::Result => tr("Výsledok", "Result"),
            Page::File => tr("Podanie", "Filing"),
            Page::Assistant => tr("Asistent", "Assistant"),
            Page::Settings => tr("Nastavenia", "Settings"),
        }
    }

    fn navigation(&mut self, ui: &mut Ui, narrow: bool) {
        ui.set_min_height(ui.available_height());
        ui.spacing_mut().item_spacing.y = 4.0;
        self.project_menu(ui, narrow);
        ui.add_space(GAP * 1.5);
        let icon = |page| match page {
            Page::Import => Icon::Import,
            Page::Check => Icon::Review,
            Page::Result => Icon::Result,
            Page::File => Icon::Export,
            Page::Assistant => Icon::Assistant,
            Page::Settings => Icon::Settings,
        };
        let mut target = None;
        for (index, page) in Page::STEPS.into_iter().enumerate() {
            let item = NavItem {
                label: Self::page_label(page),
                icon: icon(page),
                step: Some((index + 1, self.step_state(page))),
                selected: self.page == page,
                narrow,
            };
            if nav_item(ui, &item) {
                target = Some(page);
            }
        }
        ui.with_layout(Layout::bottom_up(Align::Min), |ui| {
            for page in [Page::Settings, Page::Assistant] {
                let item = NavItem {
                    label: Self::page_label(page),
                    icon: icon(page),
                    step: None,
                    selected: self.page == page,
                    narrow,
                };
                if nav_item(ui, &item) {
                    target = Some(page);
                }
            }
            let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 9.0), Sense::hover());
            ui.painter().hline(rect.x_range(), rect.center().y, Stroke::new(1.0_f32, colors().line));
        });
        if let Some(page) = target {
            self.go(page);
        }
    }

    fn project_menu(&mut self, ui: &mut Ui, narrow: bool) {
        let c = colors();
        let name = self.project_name();
        let state = if self.demo {
            tr("vymyslené údaje", "made-up data")
        } else if self.dirty {
            tr("neuložené zmeny", "unsaved changes")
        } else if self.project_path.is_some() {
            tr("uložené", "saved")
        } else if !self.project.statements.is_empty() {
            tr("zatiaľ neuložený", "not saved yet")
        } else {
            tr("zatiaľ prázdny", "empty so far")
        };
        let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), 50.0), Sense::click());
        response.widget_info(|| {
            egui::WidgetInfo::labeled(
                egui::WidgetType::Button,
                true,
                format!("{}: {name}, {state}", tr("Projekt", "Project")),
            )
        });
        let open = egui::Popup::is_id_open(ui.ctx(), egui::Popup::default_response_id(&response));
        let fill = if response.hovered() || open || response.has_focus() { c.soft } else { c.surface };
        ui.painter().rect(
            rect,
            CornerRadius::same(10),
            fill,
            Stroke::new(1.0_f32, c.line),
            egui::StrokeKind::Inside,
        );
        let mark = if narrow { rect.center() } else { egui::pos2(rect.left() + 21.0, rect.center().y) };
        paint_icon(ui.painter(), Icon::Folder, Rect::from_center_size(mark, Vec2::splat(17.0)), c.accent);
        if self.dirty && !self.demo {
            ui.painter().circle_filled(mark + vec2(9.0, -8.0), 3.5, c.warn);
        }
        if !narrow {
            let area = Rect::from_min_max(rect.min + vec2(40.0, 7.0), rect.max - vec2(26.0, 6.0));
            crate::widgets::place(ui, area, Layout::top_down(Align::Min), |ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                ui.add(egui::Label::new(bold(&name, 14.0)).truncate());
                ui.add(egui::Label::new(text(state, 12.5).color(c.muted)).truncate());
            });
            let arrow =
                Rect::from_center_size(egui::pos2(rect.right() - 16.0, rect.center().y), Vec2::splat(13.0));
            paint_icon(ui.painter(), Icon::Down, arrow, c.muted);
        }
        let response = response.on_hover_cursor(egui::CursorIcon::PointingHand);
        let ctx = ui.ctx().clone();
        egui::Popup::menu(&response).width(230.0).show(|ui| {
            ui.set_min_width(230.0);
            let command = if cfg!(target_os = "macos") { "Cmd" } else { "Ctrl" };
            let item = |ui: &mut Ui, enabled: bool, title: &str, key: &str| {
                let mut widget = egui::Button::new(title).frame(false).min_size(vec2(218.0, 32.0));
                if !key.is_empty() {
                    widget =
                        widget.shortcut_text(text(format!("{command}+{key}"), 12.5).color(colors().muted));
                }
                ui.add_enabled(enabled, widget).clicked()
            };
            if item(ui, true, tr("Uložiť", "Save"), "S") {
                self.save(false);
            }
            if item(ui, true, tr("Uložiť ako…", "Save as…"), "") {
                self.save(true);
            }
            ui.separator();
            if item(ui, true, tr("Nový projekt", "New project"), "N") {
                self.request(&ctx, Next::New);
            }
            if item(ui, true, tr("Otvoriť projekt…", "Open project…"), "O") {
                self.request(&ctx, Next::ChooseFile);
            }
            if item(ui, true, tr("Otvoriť ukážku", "Open the demo"), "") {
                self.request(&ctx, Next::Demo);
            }
            let recent: Vec<_> = self
                .prefs
                .recent
                .iter()
                .filter(|path| Some(*path) != self.project_path.as_ref())
                .cloned()
                .collect();
            if !recent.is_empty() {
                ui.separator();
                ui.label(text(tr("Naposledy otvorené", "Recent"), 12.5).color(colors().muted));
                for path in recent {
                    let name = path.file_stem().unwrap_or_default().to_string_lossy().into_owned();
                    if item(ui, true, &name, "") {
                        self.request(&ctx, Next::Open(path));
                    }
                }
            }
        });
    }

    // -------------------------------------------------------------- hlavička a pätka

    fn page_header(&mut self, ui: &mut Ui) {
        let lead = match self.page {
            Page::Import => tr(
                "Pridaj výpisy od brokerov za celú históriu účtu. Bez starších nákupov sa zisk nedá vypočítať.",
                "Add broker statements for the whole history of the account. Without older purchases the profit cannot be calculated.",
            ),
            Page::Check => tr(
                "Vyrieš chyby, doplň svoje údaje a pozri, či sú papiere správne zaradené.",
                "Resolve the errors, fill in your details and check that securities are classified correctly.",
            ),
            Page::Result => tr(
                "Daň z investícií navyše k tomu, čo platíš z iných príjmov.",
                "Investment tax on top of what you pay on other income.",
            ),
            Page::File => tr(
                "Aplikácia pripraví čísla. Priznanie vypĺňaš a odosielaš ty.",
                "The app prepares the numbers. You fill in and submit the return yourself.",
            ),
            Page::Assistant => tr(
                "Odpovedá podľa výsledku a dokumentov, ktoré mu pridáš.",
                "Answers from the result and the documents you add.",
            ),
            Page::Settings => tr(
                "Platia pre tento počítač a ukladajú sa samy.",
                "They apply to this computer and save themselves.",
            ),
        };
        let has_year = Page::STEPS.contains(&self.page);
        let years: Vec<(i32, String)> =
            SUPPORTED_YEARS.iter().map(|year| (*year, year.to_string())).collect();
        let options: Vec<(i32, &str)> = years.iter().map(|(year, name)| (*year, name.as_str())).collect();
        let mut year = self.project.settings.year;
        let beside = has_year && ui.available_width() > 560.0;
        ui.horizontal_top(|ui| {
            let reserve = if beside { 170.0 } else { 0.0 };
            ui.allocate_ui_with_layout(
                vec2(ui.available_width() - reserve, 0.0),
                Layout::top_down(Align::Min),
                |ui| {
                    ui.spacing_mut().item_spacing.y = 3.0;
                    let title = if self.page == Page::Result {
                        trf!("Výsledok za rok {year}", "Result for {year}")
                    } else {
                        Self::page_label(self.page).to_owned()
                    };
                    ui.heading(title);
                    label(ui, text(lead, 14.0).color(colors().muted));
                },
            );
            if beside {
                ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                    ui.scope(|ui| {
                        ui.set_max_width(150.0);
                        segmented(ui, &mut year, &options);
                    })
                    .response
                    .on_hover_text(tr("Zdaňovací rok", "Tax year"));
                });
            }
        });
        if has_year && !beside {
            segmented(ui, &mut year, &options);
        }
        if year != self.project.settings.year {
            self.project.settings.year = year;
            self.changed();
        }
        ui.add_space(GAP * 1.5);
        if self.demo && has_year {
            let clicked = crate::widgets::banner(
                ui,
                Tone::Info,
                tr("Toto je ukážka s vymyslenými údajmi", "This is a demo with made-up data"),
                tr(
                    "Pokojne skúšaj, nič sa neukladá. Keď pridáš vlastný výpis, ukážka zmizne.",
                    "Feel free to try things, nothing is saved. The demo disappears when you add your own statement.",
                ),
                Some(tr("Začať s vlastnými", "Start with my own")),
            );
            if clicked {
                let ctx = ui.ctx().clone();
                self.proceed(&ctx, Next::New);
            }
            ui.add_space(GAP);
        }
    }

    fn footer(&mut self, ui: &mut Ui) {
        let position = Page::STEPS.iter().position(|page| *page == self.page).unwrap_or(0);
        let previous = position.checked_sub(1).map(|index| Page::STEPS[index]);
        let next = Page::STEPS.get(position + 1).copied();
        let errors = self.issue_count(Severity::Error);
        let foreign = self.project.settings.residency != "SK";
        let (ready, note) = match self.page {
            _ if self.jobs.runs(Task::Import) => {
                (false, tr("Čítam výpisy…", "Reading statements…").to_owned())
            }
            Page::Import if self.project.statements.is_empty() => {
                (false, tr("Najprv pridaj aspoň jeden výpis", "Add at least one statement first").to_owned())
            }
            Page::Import if self.rates_missing => {
                (true, tr("Chýbajú kurzy ECB", "ECB rates are missing").to_owned())
            }
            Page::Check if foreign => (
                false,
                tr("Výpočet je iba pre rezidenta SR", "Only Slovak tax residents are supported").to_owned(),
            ),
            Page::Check | Page::Result if errors > 0 => (
                self.report.is_some(),
                trf!(
                    "{}, výsledok zatiaľ nie je úplný",
                    "{}, the result is not complete yet",
                    count(errors, ["chyba", "chyby", "chýb"], ["error", "errors"])
                ),
            ),
            Page::Check | Page::Result => (self.report.is_some(), String::new()),
            _ => (true, String::new()),
        };
        ui.horizontal(|ui| {
            if let Some(previous) = previous
                && button(ui, tr("Späť", "Back"), Kind::Secondary).clicked()
            {
                self.go(previous);
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if let Some(next) = next {
                    let title = trf!("Ďalej: {}", "Next: {}", Self::page_label(next));
                    if button_enabled(ui, ready, &title, Kind::Primary).clicked() {
                        self.go(next);
                    }
                } else if button_enabled(
                    ui,
                    self.report.is_some() && !self.jobs.runs(Task::Export),
                    tr("Uložiť podklady do Excelu", "Save the summary to Excel"),
                    Kind::Primary,
                )
                .clicked()
                {
                    let ctx = ui.ctx().clone();
                    self.export(&ctx);
                }
                if self.jobs.runs(Task::Import) || self.jobs.runs(Task::Export) {
                    ui.spinner();
                }
                ui.add(egui::Label::new(text(note, 13.0).color(colors().muted)).truncate());
            });
        });
    }

    // -------------------------------------------------------------- oznamy

    fn show_toasts(&mut self, ctx: &egui::Context) {
        let now = ctx.input(|i| i.time);
        // Chyby ostávajú, kým ich používateľ nezavrie; ostatné zmiznú samy.
        self.toasts.retain(|toast| {
            toast.tone == Tone::Bad || toast.since.is_none_or(|since| now - since < TOAST_SECONDS)
        });
        let fade = f64::from(ctx.global_style().animation_time);
        let (mut close, mut run) = (None, false);
        let bottom = if Page::STEPS.contains(&self.page) { -70.0 } else { -16.0 };
        egui::Area::new("toasts".into())
            .anchor(Align2::RIGHT_BOTTOM, [-16.0, bottom])
            .order(egui::Order::Foreground)
            .show(ctx, |ui| {
                ui.set_max_width(380.0_f32.min(ctx.content_rect().width() - 32.0));
                let start = self.toasts.len().saturating_sub(4);
                for (index, toast) in self.toasts.iter_mut().enumerate().skip(start) {
                    let since = *toast.since.get_or_insert(now);
                    let shown = if fade > 0.0 { ((now - since) / fade).clamp(0.0, 1.0) } else { 1.0 };
                    ui.scope(|ui| {
                        ui.set_opacity(shown as f32);
                        match toast_card(ui, toast) {
                            ToastClick::None => {}
                            ToastClick::Close => close = Some(index),
                            ToastClick::Action => (close, run) = (Some(index), true),
                        }
                    });
                    if shown < 1.0 {
                        ctx.request_repaint();
                    }
                }
            });
        if self.toasts.iter().any(|toast| toast.tone != Tone::Bad) {
            ctx.request_repaint_after(std::time::Duration::from_millis(500));
        }
        if let Some(index) = close {
            let toast = self.toasts.remove(index);
            if let Some(action) = toast.action.filter(|_| run) {
                self.run_toast_action(action);
            }
        }
    }

    fn save_dialog(&mut self, ctx: &egui::Context) {
        if ctx.input(|i| i.viewport().close_requested()) {
            if self.dirty && !self.demo && !self.close_allowed {
                ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
                self.pending = Some(Next::Close);
            } else {
                self.remember_window(ctx);
            }
        }
        let Some(next) = self.pending.clone() else { return };
        let frame = egui::Frame::popup(&ctx.global_style()).inner_margin(Margin::same(22));
        let modal = egui::Modal::new("unsaved".into()).frame(frame).show(ctx, |ui| {
            ui.set_width(400.0_f32.min(ctx.content_rect().width() - 60.0));
            label(ui, bold(tr("Uložiť zmeny v projekte?", "Save changes to the project?"), 17.0));
            label(
                ui,
                text(
                    tr(
                        "Inak budeš musieť výpisy pridať a opravy zadať znova.",
                        "Otherwise you will have to add the statements and corrections again.",
                    ),
                    14.0,
                )
                .color(colors().muted),
            );
            ui.add_space(GAP);
            ui.horizontal_wrapped(|ui| {
                if button(ui, tr("Uložiť", "Save"), Kind::Primary).clicked() && self.save(false) {
                    self.proceed(ctx, next.clone());
                }
                if button(ui, tr("Neuložiť", "Don't save"), Kind::Secondary).clicked() {
                    self.proceed(ctx, next.clone());
                }
                if button(ui, tr("Zrušiť", "Cancel"), Kind::Quiet).clicked() {
                    self.pending = None;
                }
            });
        });
        if modal.should_close() {
            self.pending = None;
        }
    }
}

enum ToastClick {
    None,
    Close,
    Action,
}

fn toast_card(ui: &mut Ui, toast: &Toast) -> ToastClick {
    let c = colors();
    let (front, _) = toast.tone.colors();
    let mut click = ToastClick::None;
    egui::Frame::new()
        .fill(c.surface)
        .stroke(Stroke::new(1.0_f32, c.line_strong))
        .corner_radius(CornerRadius::same(RADIUS))
        .shadow(egui::Shadow {
            offset: [0, 4],
            blur: 18,
            spread: 0,
            color: egui::Color32::from_black_alpha(if c.dark { 90 } else { 28 }),
        })
        .inner_margin(Margin { left: 14, right: 6, top: 6, bottom: 6 })
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal_top(|ui| {
                let (rect, _) = ui.allocate_exact_size(vec2(16.0, CONTROL_HEIGHT), Sense::hover());
                let icon = match toast.tone {
                    Tone::Good => Icon::Check,
                    Tone::Info => Icon::Info,
                    Tone::Warn | Tone::Bad => Icon::Alert,
                };
                paint_icon(ui.painter(), icon, rect, front);
                ui.allocate_ui_with_layout(
                    vec2(ui.available_width() - CONTROL_HEIGHT - GAP, 0.0),
                    Layout::top_down(Align::Min),
                    |ui| {
                        ui.set_width(ui.available_width());
                        ui.add_space(8.0);
                        label(ui, RichText::new(&toast.text).size(13.5));
                        let action = toast.action.as_ref().map(|action| match action {
                            ToastAction::PutBack(..) => tr("Vrátiť späť", "Undo"),
                            ToastAction::ShowFile(_) => tr("Otvoriť priečinok", "Open folder"),
                        });
                        if let Some(action) = action
                            && button(ui, action, Kind::Secondary).clicked()
                        {
                            click = ToastClick::Action;
                        }
                        ui.add_space(4.0);
                    },
                );
                if icon_button(ui, Icon::Close, tr("Zavrieť oznam", "Close the message")).clicked() {
                    click = ToastClick::Close;
                }
            });
        });
    click
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        self.show(ui);
    }
}
