//! Spoločné prvky všetkých obrazoviek.

use crate::theme::{CONTROL_HEIGHT, CONTROL_RADIUS, GAP, RADIUS, bold, bold_font, colors, text};
use crate::words::tr;
use eframe::egui::{
    self, Align, Align2, Color32, CornerRadius, FontId, Layout, Margin, Pos2, Rect, Response, RichText,
    Sense, Stroke, StrokeKind, Ui, UiBuilder, Vec2, WidgetInfo, WidgetType, pos2, vec2,
};
use taxmath_core::Decimal;

// ------------------------------------------------------------------ text

pub fn label(ui: &mut Ui, value: impl Into<RichText>) -> Response {
    ui.add(egui::Label::new(value.into()).wrap().halign(Align::Min))
}

pub fn heading(ui: &mut Ui, title: &str) {
    label(ui, bold(title, 16.0));
}

pub fn help(ui: &mut Ui, value: &str) {
    label(ui, text(value, 12.5).color(colors().muted));
}

pub fn field_label(ui: &mut Ui, value: &str) {
    label(ui, bold(value, 13.0));
}

/// Riadok „názov … hodnota“ s tenkou linkou.
pub fn key_value(ui: &mut Ui, name: &str, value: &str) {
    let row = ui.horizontal(|ui| {
        ui.label(text(name, 13.5).color(colors().muted));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.add(egui::Label::new(bold(value, 13.5)).truncate());
        });
    });
    let rect = row.response.rect;
    ui.painter().hline(rect.x_range(), rect.bottom() + 1.0, Stroke::new(1.0_f32, colors().line));
}

// ------------------------------------------------------------------ plochy

fn card_frame(fill: Color32, border: Color32) -> egui::Frame {
    egui::Frame::new()
        .fill(fill)
        .stroke(Stroke::new(1.0_f32, border))
        .corner_radius(CornerRadius::same(RADIUS))
        .inner_margin(Margin::same(18))
}

pub fn card<R>(ui: &mut Ui, add: impl FnOnce(&mut Ui) -> R) -> R {
    card_frame(colors().surface, colors().line)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            add(ui)
        })
        .inner
}

pub fn titled_card<R>(ui: &mut Ui, title: &str, add: impl FnOnce(&mut Ui) -> R) -> R {
    card(ui, |ui| {
        heading(ui, title);
        ui.add_space(GAP / 2.0);
        add(ui)
    })
}

/// Dva stĺpce, v úzkom okne pod sebou. `add` sa zavolá pre stĺpec 0 a 1.
pub fn two_columns(ui: &mut Ui, mut add: impl FnMut(&mut Ui, usize)) {
    ui.spacing_mut().item_spacing.x = GAP * 2.0;
    if ui.available_width() >= 680.0 {
        ui.columns(2, |columns| {
            for (index, column) in columns.iter_mut().enumerate() {
                column.spacing_mut().item_spacing.x = GAP;
                // `columns` inak roztiahne tlačidlá a zarovná text do bloku.
                column.with_layout(Layout::top_down(Align::Min), |ui| add(ui, index));
            }
        });
    } else {
        ui.spacing_mut().item_spacing.x = GAP;
        add(ui, 0);
        ui.add_space(GAP);
        add(ui, 1);
    }
    ui.spacing_mut().item_spacing.x = GAP;
}

// ------------------------------------------------------------------ stav

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Tone {
    Good,
    Warn,
    Bad,
    Info,
}

impl Tone {
    pub fn colors(self) -> (Color32, Color32) {
        let c = colors();
        match self {
            Self::Good => (c.good, c.good_soft),
            Self::Warn => (c.warn, c.warn_soft),
            Self::Bad => (c.bad, c.bad_soft),
            Self::Info => (c.muted, c.soft),
        }
    }

    fn icon(self) -> Icon {
        match self {
            Self::Good => Icon::Check,
            Self::Warn | Self::Bad => Icon::Alert,
            Self::Info => Icon::Info,
        }
    }
}

pub fn chip(ui: &mut Ui, value: &str, tone: Tone) {
    let (front, back) = tone.colors();
    let galley = ui.painter().layout_no_wrap(value.to_owned(), bold_font(12.5), front);
    let (rect, response) = ui.allocate_exact_size(galley.size() + vec2(20.0, 8.0), Sense::hover());
    response.widget_info(|| WidgetInfo::labeled(WidgetType::Label, true, value));
    ui.painter().rect_filled(rect, CornerRadius::same(255), back);
    ui.painter().galley(rect.center() - galley.size() / 2.0, galley, front);
}

/// Text vľavo a prvky v pevnej šírke vpravo.
pub fn split_row(
    ui: &mut Ui,
    right_width: f32,
    layout: Layout,
    left: impl FnOnce(&mut Ui),
    right: impl FnOnce(&mut Ui),
) {
    ui.horizontal_top(|ui| {
        let width = ui.available_width() - right_width - GAP;
        ui.allocate_ui_with_layout(vec2(width, 0.0), Layout::top_down(Align::Min), |ui| {
            ui.set_width(width);
            ui.spacing_mut().item_spacing.y = 2.0;
            left(ui);
        });
        ui.allocate_ui_with_layout(vec2(right_width, CONTROL_HEIGHT), layout, right);
    });
}

/// Oznam s ikonou a nepovinným tlačidlom. Vracia, či naň používateľ klikol.
pub fn banner(ui: &mut Ui, tone: Tone, title: &str, body: &str, action: Option<&str>) -> bool {
    let (front, back) = tone.colors();
    let mut clicked = false;
    egui::Frame::new()
        .fill(back)
        .corner_radius(CornerRadius::same(RADIUS))
        .inner_margin(Margin::symmetric(14, 11))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            let beside = action.is_some() && ui.available_width() > 560.0;
            ui.horizontal_top(|ui| {
                let (rect, _) = ui.allocate_exact_size(vec2(18.0, 20.0), Sense::hover());
                paint_icon(ui.painter(), tone.icon(), rect, front);
                let reserve = if beside { 210.0 } else { 0.0 };
                ui.allocate_ui_with_layout(
                    vec2(ui.available_width() - reserve, 0.0),
                    Layout::top_down(Align::Min),
                    |ui| {
                        ui.spacing_mut().item_spacing.y = 2.0;
                        if !title.is_empty() {
                            label(ui, bold(title, 14.0));
                        }
                        if !body.is_empty() {
                            label(ui, text(body, 13.0));
                        }
                        if let Some(action) = action.filter(|_| !beside) {
                            ui.add_space(GAP / 2.0);
                            clicked = button(ui, action, Kind::Secondary).clicked();
                        }
                    },
                );
                if let Some(action) = action.filter(|_| beside) {
                    ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                        clicked = button(ui, action, Kind::Secondary).clicked();
                    });
                }
            });
        });
    clicked
}

/// Prázdna obrazovka: čo tu bude a čo urobiť ako prvé.
pub fn empty_state(ui: &mut Ui, icon: Icon, title: &str, body: &str, action: &str) -> bool {
    card(ui, |ui| {
        ui.add_space(GAP * 3.0);
        let clicked = ui
            .vertical_centered(|ui| {
                let (rect, _) = ui.allocate_exact_size(Vec2::splat(52.0), Sense::hover());
                ui.painter().circle_filled(rect.center(), 26.0, colors().accent_soft);
                paint_icon(
                    ui.painter(),
                    icon,
                    Rect::from_center_size(rect.center(), Vec2::splat(22.0)),
                    colors().accent,
                );
                ui.add_space(GAP / 2.0);
                ui.label(bold(title, 18.0));
                ui.set_max_width(ui.available_width().min(460.0));
                ui.add(egui::Label::new(text(body, 14.0).color(colors().muted)).wrap());
                ui.add_space(GAP);
                button(ui, action, Kind::Primary).clicked()
            })
            .inner;
        ui.add_space(GAP * 3.0);
        clicked
    })
}

// ------------------------------------------------------------------ ovládanie

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Primary,
    Secondary,
    Quiet,
}

pub fn button(ui: &mut Ui, value: &str, kind: Kind) -> Response {
    button_enabled(ui, true, value, kind)
}

pub fn button_enabled(ui: &mut Ui, enabled: bool, value: &str, kind: Kind) -> Response {
    let c = colors();
    let (fill, border, front) = match kind {
        Kind::Primary => (Some(c.accent), c.accent, c.on_accent),
        Kind::Secondary => (None, c.line_strong, c.ink),
        Kind::Quiet => (Some(Color32::TRANSPARENT), Color32::TRANSPARENT, c.accent),
    };
    let mut widget = egui::Button::new(bold(value, 13.5).color(front))
        .corner_radius(CONTROL_RADIUS)
        .min_size(vec2(0.0, CONTROL_HEIGHT));
    if let Some(fill) = fill {
        widget = widget.fill(fill).stroke(Stroke::new(1.0_f32, border));
    }
    let response = ui.add_enabled(enabled, widget).on_hover_cursor(egui::CursorIcon::PointingHand);
    if enabled && kind == Kind::Primary && (response.hovered() || response.has_focus()) {
        ui.painter().rect_stroke(
            response.rect.expand(2.0),
            CornerRadius::same(CONTROL_RADIUS + 2),
            Stroke::new(1.5_f32, c.accent.gamma_multiply(0.45)),
            StrokeKind::Inside,
        );
    }
    response
}

/// Malé tlačidlo s ikonou; `name` číta čítač obrazovky a zobrazí sa pri podržaní myši.
pub fn icon_button(ui: &mut Ui, icon: Icon, name: &str) -> Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(CONTROL_HEIGHT), Sense::click());
    response.widget_info(|| WidgetInfo::labeled(WidgetType::Button, true, name));
    if response.hovered() || response.has_focus() {
        ui.painter().rect_filled(rect, CornerRadius::same(CONTROL_RADIUS), colors().soft);
    }
    paint_icon(ui.painter(), icon, Rect::from_center_size(rect.center(), Vec2::splat(16.0)), colors().muted);
    response.on_hover_text(name).on_hover_cursor(egui::CursorIcon::PointingHand)
}

fn activated(ui: &Ui, response: &Response) -> bool {
    response.clicked()
        || (response.has_focus()
            && ui.input(|i| i.key_pressed(egui::Key::Enter) || i.key_pressed(egui::Key::Space)))
}

/// Prepínač s popisom; kliknúť sa dá na celý riadok.
pub fn switch(ui: &mut Ui, on: &mut bool, title: &str, description: &str) -> bool {
    switch_enabled(ui, true, on, title, description)
}

pub fn switch_enabled(ui: &mut Ui, enabled: bool, on: &mut bool, title: &str, description: &str) -> bool {
    let c = colors();
    let width = ui.available_width();
    let text_width = (width - 58.0).max(60.0);
    let front = if enabled { c.ink } else { c.muted };
    let title_text = ui.painter().layout(title.to_owned(), FontId::proportional(14.0), front, text_width);
    let help_text = (!description.is_empty()).then(|| {
        ui.painter().layout(description.to_owned(), FontId::proportional(12.5), c.muted, text_width)
    });
    let height = title_text.size().y + help_text.as_ref().map_or(0.0, |g| g.size().y + 2.0);
    let sense = if enabled { Sense::click() } else { Sense::hover() };
    let (rect, response) = ui.allocate_exact_size(vec2(width, height.max(24.0) + 6.0), sense);
    response.widget_info(|| WidgetInfo::selected(WidgetType::Checkbox, enabled, *on, title));

    let title_height = title_text.size().y;
    let top = rect.top() + 3.0;
    ui.painter().galley(pos2(rect.left(), top), title_text, front);
    if let Some(galley) = help_text {
        ui.painter().galley(pos2(rect.left(), top + title_height + 2.0), galley, c.muted);
    }
    let track = Rect::from_min_size(pos2(rect.right() - 40.0, top - 1.0), vec2(40.0, 22.0));
    let how_on = ui.ctx().animate_bool(response.id, *on);
    let fill = c.line_strong.lerp_to_gamma(c.accent, how_on);
    let strength = if enabled { 1.0 } else { 0.5 };
    ui.painter().rect_filled(track, CornerRadius::same(11), fill.gamma_multiply(strength));
    let knob = pos2(egui::lerp(track.left() + 11.0..=track.right() - 11.0, how_on), track.center().y);
    ui.painter().circle_filled(knob, 8.0, c.surface);
    if response.has_focus() {
        focus_ring(ui, track.expand(3.0), 14);
    }
    let changed = enabled && activated(ui, &response);
    if changed {
        *on = !*on;
    }
    if enabled {
        response.on_hover_cursor(egui::CursorIcon::PointingHand);
    }
    changed
}

fn focus_ring(ui: &Ui, rect: Rect, radius: u8) {
    ui.painter().rect_stroke(
        rect,
        CornerRadius::same(radius),
        Stroke::new(1.5_f32, colors().accent),
        StrokeKind::Inside,
    );
}

/// Jedna z viacerých možností s vysvetlením.
pub fn choice(ui: &mut Ui, selected: bool, title: &str, description: &str) -> bool {
    let c = colors();
    let width = ui.available_width();
    let inner = (width - 52.0).max(60.0);
    let title_text = ui.painter().layout(title.to_owned(), FontId::proportional(14.0), c.ink, inner);
    let help_text = (!description.is_empty())
        .then(|| ui.painter().layout(description.to_owned(), FontId::proportional(12.5), c.muted, inner));
    let height = title_text.size().y + help_text.as_ref().map_or(0.0, |g| g.size().y + 2.0);
    let (rect, response) = ui.allocate_exact_size(vec2(width, height + 18.0), Sense::click());
    response.widget_info(|| WidgetInfo::selected(WidgetType::RadioButton, true, selected, title));
    let how_on = ui.ctx().animate_bool(response.id, selected);
    let border = if response.hovered() { c.muted } else { c.line };
    let rest = if response.hovered() { c.soft } else { c.surface };
    ui.painter().rect(
        rect,
        CornerRadius::same(CONTROL_RADIUS),
        rest.lerp_to_gamma(c.accent_soft, how_on),
        Stroke::new(1.0_f32, border.lerp_to_gamma(c.accent, how_on)),
        StrokeKind::Inside,
    );
    let title_height = title_text.size().y;
    let dot = pos2(rect.left() + 20.0, rect.top() + 9.0 + title_height / 2.0);
    ui.painter().circle_stroke(dot, 7.0, Stroke::new(1.5_f32, c.line_strong.lerp_to_gamma(c.accent, how_on)));
    ui.painter().circle_filled(dot, 4.0 * how_on, c.accent);
    let start = pos2(rect.left() + 38.0, rect.top() + 9.0);
    ui.painter().galley(start, title_text, c.ink);
    if let Some(galley) = help_text {
        ui.painter().galley(start + vec2(0.0, title_height + 2.0), galley, c.muted);
    }
    if response.has_focus() {
        focus_ring(ui, rect.expand(2.0), CONTROL_RADIUS + 2);
    }
    let picked = activated(ui, &response) && !selected;
    response.on_hover_cursor(egui::CursorIcon::PointingHand);
    picked
}

/// Prepínanie medzi niekoľkými krátkymi možnosťami vedľa seba.
pub fn segmented<T: PartialEq + Copy>(ui: &mut Ui, value: &mut T, options: &[(T, &str)]) -> bool {
    let c = colors();
    let mut changed = false;
    let font = bold_font(13.0);
    let widths: Vec<f32> = options
        .iter()
        .map(|(_, name)| ui.painter().layout_no_wrap((*name).to_owned(), font.clone(), c.ink).size().x + 28.0)
        .collect();
    let total: f32 = widths.iter().sum::<f32>() + 6.0;
    // Keď sa možnosti nezmestia, rozdelia si šírku rovnomerne a text sa skráti.
    let available = ui.available_width();
    let shrink = if total > available { (available - 6.0) / (total - 6.0) } else { 1.0 };
    let (outer, area) =
        ui.allocate_exact_size(vec2(total.min(available), CONTROL_HEIGHT + 4.0), Sense::hover());
    let outer_id = area.id;
    ui.painter().rect_filled(outer, CornerRadius::same(CONTROL_RADIUS + 2), c.soft);
    let mut x = outer.left() + 3.0;
    for ((option, name), width) in options.iter().zip(widths) {
        let rect =
            Rect::from_min_size(pos2(x, outer.top() + 3.0), vec2(width * shrink, outer.height() - 6.0));
        x += width * shrink;
        let response = ui.interact(rect, outer_id.with(*name), Sense::click());
        let selected = *value == *option;
        response.widget_info(|| WidgetInfo::selected(WidgetType::RadioButton, true, selected, *name));
        let how_on = ui.ctx().animate_bool(response.id, selected);
        let radius = CornerRadius::same(CONTROL_RADIUS - 1);
        ui.painter().rect(
            rect,
            radius,
            c.surface.gamma_multiply(how_on),
            Stroke::new(1.0_f32, c.line_strong.gamma_multiply(how_on)),
            StrokeKind::Inside,
        );
        let front = if selected || response.hovered() { c.ink } else { c.muted };
        let mut job = egui::text::LayoutJob::simple_singleline((*name).to_owned(), font.clone(), front);
        job.wrap = egui::text::TextWrapping::truncate_at_width(rect.width() - 8.0);
        let galley = ui.painter().layout_job(job);
        ui.painter().galley(rect.center() - galley.size() / 2.0, galley, front);
        if response.has_focus() {
            focus_ring(ui, rect, CONTROL_RADIUS - 1);
        }
        if activated(ui, &response) && !selected {
            *value = *option;
            changed = true;
        }
        response.on_hover_cursor(egui::CursorIcon::PointingHand);
    }
    changed
}

pub fn combo<T: PartialEq + Copy>(
    ui: &mut Ui,
    id: impl std::hash::Hash,
    width: f32,
    value: &mut T,
    options: &[(T, String)],
) -> bool {
    let before = *value;
    let current = options.iter().find(|(option, _)| option == value).map_or("", |(_, name)| name.as_str());
    egui::ComboBox::from_id_salt(id).selected_text(text(current, 13.5)).width(width).truncate().show_ui(
        ui,
        |ui| {
            for (option, name) in options {
                ui.selectable_value(value, *option, name);
            }
        },
    );
    *value != before
}

/// Pole na sumu v eurách. Neplatný text nezmení uloženú hodnotu a vysvetlí prečo.
pub fn amount_field(ui: &mut Ui, title: &str, note: &str, buffer: &mut String, target: &mut Decimal) {
    field_label(ui, title);
    ui.horizontal(|ui| {
        let edit = egui::TextEdit::singleline(buffer)
            .desired_width((ui.available_width() - 40.0).min(220.0))
            .margin(Margin::symmetric(10, 8))
            .hint_text("0,00");
        let response = ui.add(edit);
        response.widget_info(|| WidgetInfo::labeled(WidgetType::TextEdit, true, title));
        ui.label(text("€", 14.0).color(colors().muted));
    });
    match parse_amount(buffer) {
        Some(value) => {
            *target = value;
            help(ui, note);
        }
        None => {
            let message = tr("Zadaj sumu, napríklad 18 500,00", "Enter an amount, for example 18 500.00");
            label(ui, text(message, 12.5).color(colors().bad));
        }
    }
}

/// Prijme `1 234,56`, `1.234,56` aj `1,234.56`; záporné a nejasné vstupy odmietne.
pub fn parse_amount(input: &str) -> Option<Decimal> {
    let cleaned: String = input.chars().filter(|c| !c.is_whitespace() && *c != '€').collect();
    if cleaned.is_empty() {
        return Some(Decimal::ZERO);
    }
    let decimal = cleaned.rfind([',', '.']);
    let (whole, fraction) = match decimal {
        Some(position) => (&cleaned[..position], &cleaned[position + 1..]),
        None => (cleaned.as_str(), ""),
    };
    let grouped = whole.contains([',', '.']);
    let valid_groups = whole.split([',', '.']).enumerate().all(|(index, part)| {
        part.bytes().all(|b| b.is_ascii_digit())
            && if index == 0 { !part.is_empty() } else { part.len() == 3 }
    });
    let same_mark = decimal.is_some_and(|p| whole.contains(&cleaned[p..=p]));
    if !valid_groups
        || (grouped && same_mark)
        || fraction.len() > 2
        || !fraction.bytes().all(|b| b.is_ascii_digit())
    {
        return None;
    }
    format!("{}.{}", whole.replace([',', '.'], ""), if fraction.is_empty() { "0" } else { fraction })
        .parse()
        .ok()
        .filter(|value: &Decimal| *value < Decimal::from(1_000_000_000_000_i64))
}

/// Plocha na vloženie súborov. Zvýrazní sa, keď nad oknom držíš súbor.
pub fn drop_zone(ui: &mut Ui, title: &str, body: &str, action: &str, compact: bool) -> bool {
    let c = colors();
    let hovering = ui.input(|i| !i.raw.hovered_files.is_empty());
    let how_on = ui.ctx().animate_bool(ui.id().with("drop"), hovering);
    let padding = if compact { 16 } else { 30 };
    let frame = egui::Frame::new()
        .fill(c.surface.lerp_to_gamma(c.accent_soft, how_on))
        .corner_radius(CornerRadius::same(RADIUS))
        .inner_margin(Margin::symmetric(20, padding))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.vertical_centered(|ui| {
                if !compact {
                    let (rect, _) = ui.allocate_exact_size(Vec2::splat(34.0), Sense::hover());
                    paint_icon(ui.painter(), Icon::Import, rect, c.accent);
                }
                ui.label(bold(title, if compact { 14.5 } else { 19.0 }));
                ui.add(egui::Label::new(text(body, 13.0).color(c.muted)).wrap());
                ui.add_space(GAP / 2.0);
                button(ui, action, if compact { Kind::Secondary } else { Kind::Primary }).clicked()
            })
            .inner
        });
    let edge = c.line_strong.lerp_to_gamma(c.accent, how_on);
    let rect = frame.response.rect.shrink(1.0);
    let path = dashed_outline(rect, f32::from(RADIUS));
    ui.painter().extend(egui::Shape::dashed_line(&path, Stroke::new(1.5_f32, edge), 6.0, 5.0));
    frame.inner
}

fn dashed_outline(rect: Rect, radius: f32) -> Vec<Pos2> {
    let corners = [
        (pos2(rect.right() - radius, rect.top() + radius), -90.0_f32),
        (pos2(rect.right() - radius, rect.bottom() - radius), 0.0),
        (pos2(rect.left() + radius, rect.bottom() - radius), 90.0),
        (pos2(rect.left() + radius, rect.top() + radius), 180.0),
    ];
    let mut path = Vec::new();
    for (center, start) in corners {
        for step in 0..=6 {
            let angle = (start + 15.0 * step as f32).to_radians();
            path.push(center + radius * vec2(angle.cos(), angle.sin()));
        }
    }
    path.push(path[0]);
    path
}

// ------------------------------------------------------------------ navigácia

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum StepState {
    Waiting,
    Attention,
    Done,
}

pub struct NavItem<'a> {
    pub label: &'a str,
    pub icon: Icon,
    /// Číslo a stav kroku; pomocné obrazovky ho nemajú.
    pub step: Option<(usize, StepState)>,
    pub selected: bool,
    /// Úzke okno: iba ikona, názov je v bubline.
    pub narrow: bool,
}

pub fn nav_item(ui: &mut Ui, item: &NavItem<'_>) -> bool {
    let c = colors();
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), 42.0), Sense::click());
    let spoken = match item.step {
        Some((number, StepState::Done)) => format!("{number}. {} – {}", item.label, tr("hotovo", "done")),
        Some((number, StepState::Attention)) => {
            format!("{number}. {} – {}", item.label, tr("treba skontrolovať", "needs attention"))
        }
        Some((number, StepState::Waiting)) => format!("{number}. {}", item.label),
        None => item.label.to_owned(),
    };
    response.widget_info(|| WidgetInfo::selected(WidgetType::Button, true, item.selected, &spoken));
    let how_on = ui.ctx().animate_bool(response.id, item.selected);
    let rest = if response.hovered() { c.soft } else { Color32::TRANSPARENT };
    let fill = if item.selected { rest.lerp_to_gamma(c.accent_soft, how_on) } else { rest };
    ui.painter().rect_filled(rect, CornerRadius::same(9), fill);
    let front = if item.selected { c.accent } else { c.ink };

    let mark_center = if item.narrow { rect.center() } else { pos2(rect.left() + 22.0, rect.center().y) };
    match item.step {
        Some((number, state)) => {
            let (fill, border, front) = match (state, item.selected) {
                (StepState::Attention, _) => (c.warn_soft, c.warn, c.warn),
                (StepState::Done, false) => (c.good_soft, c.good_soft, c.good),
                (_, true) => (c.accent, c.accent, c.on_accent),
                (StepState::Waiting, false) => (Color32::TRANSPARENT, c.line_strong, c.muted),
            };
            ui.painter().circle(mark_center, 12.0, fill, Stroke::new(1.0_f32, border));
            let mark = Rect::from_center_size(mark_center, Vec2::splat(12.0));
            match state {
                StepState::Done => paint_icon(ui.painter(), Icon::Check, mark, front),
                StepState::Attention => {
                    ui.painter().text(mark_center, Align2::CENTER_CENTER, "!", bold_font(14.0), front);
                }
                StepState::Waiting => {
                    ui.painter().text(mark_center, Align2::CENTER_CENTER, number, bold_font(12.5), front);
                }
            }
        }
        None => {
            let place = Rect::from_center_size(mark_center, Vec2::splat(17.0));
            paint_icon(ui.painter(), item.icon, place, if item.selected { c.accent } else { c.muted });
        }
    }
    if !item.narrow {
        let font = if item.selected { bold_font(14.0) } else { FontId::proportional(14.0) };
        let place = pos2(rect.left() + 44.0, rect.center().y);
        ui.painter().text(place, Align2::LEFT_CENTER, item.label, font, front);
    }
    if response.has_focus() {
        focus_ring(ui, rect, 9);
    }
    let clicked = activated(ui, &response);
    let response = response.on_hover_cursor(egui::CursorIcon::PointingHand);
    if item.narrow {
        response.on_hover_text(spoken);
    }
    clicked
}

// ------------------------------------------------------------------ ikony

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Icon {
    Import,
    Review,
    Result,
    Export,
    Assistant,
    Settings,
    Check,
    Alert,
    Info,
    Close,
    Folder,
    Down,
    Minus,
    Plus,
}

/// Ikony sa kreslia na mriežke 16 × 16, čiarou hrubou ako okolitý text.
pub fn paint_icon(painter: &egui::Painter, icon: Icon, rect: Rect, color: Color32) {
    let scale = rect.width().min(rect.height()) / 16.0;
    let origin = rect.center() - Vec2::splat(8.0 * scale);
    let at = |x: f32, y: f32| origin + vec2(x, y) * scale;
    let stroke = Stroke::new((1.6 * scale).max(1.4), color);
    let path = |points: &[(f32, f32)]| {
        painter.add(egui::Shape::line(points.iter().map(|(x, y)| at(*x, *y)).collect(), stroke));
    };
    let dot = |x: f32, y: f32, radius: f32| {
        painter.circle_filled(at(x, y), radius * scale, color);
    };
    match icon {
        Icon::Import => {
            path(&[(8.0, 1.5), (8.0, 10.0)]);
            path(&[(4.5, 6.8), (8.0, 10.3), (11.5, 6.8)]);
            path(&[(2.0, 10.5), (2.0, 14.0), (14.0, 14.0), (14.0, 10.5)]);
        }
        Icon::Export => {
            path(&[(8.0, 10.5), (8.0, 2.0)]);
            path(&[(4.5, 5.2), (8.0, 1.7), (11.5, 5.2)]);
            path(&[(2.0, 10.5), (2.0, 14.0), (14.0, 14.0), (14.0, 10.5)]);
        }
        Icon::Review => {
            path(&[(1.5, 4.0), (3.0, 5.5), (5.5, 2.5)]);
            path(&[(1.5, 11.5), (3.0, 13.0), (5.5, 10.0)]);
            path(&[(8.0, 4.2), (14.5, 4.2)]);
            path(&[(8.0, 11.8), (14.5, 11.8)]);
        }
        Icon::Result => {
            path(&[(2.5, 14.0), (2.5, 9.0)]);
            path(&[(8.0, 14.0), (8.0, 2.5)]);
            path(&[(13.5, 14.0), (13.5, 6.0)]);
        }
        Icon::Assistant => {
            let bubble = Rect::from_min_max(at(1.5, 2.0), at(14.5, 11.5));
            painter.rect_stroke(bubble, 3.0 * scale, stroke, StrokeKind::Middle);
            path(&[(4.5, 11.5), (4.5, 14.5), (8.0, 11.5)]);
            for x in [5.0, 8.0, 11.0] {
                dot(x, 6.8, 0.9);
            }
        }
        Icon::Settings => {
            for (y, knob) in [(3.5, 10.5), (8.0, 5.0), (12.5, 9.0)] {
                path(&[(1.5, y), (14.5, y)]);
                dot(knob, y, 2.2);
            }
        }
        Icon::Check => path(&[(2.5, 8.5), (6.3, 12.2), (13.5, 4.2)]),
        Icon::Alert => {
            path(&[(8.0, 1.8), (15.0, 14.0), (1.0, 14.0), (8.0, 1.8)]);
            path(&[(8.0, 6.0), (8.0, 9.6)]);
            dot(8.0, 11.8, 0.9);
        }
        Icon::Info => {
            painter.circle_stroke(at(8.0, 8.0), 6.6 * scale, stroke);
            path(&[(8.0, 7.4), (8.0, 11.4)]);
            dot(8.0, 4.9, 0.95);
        }
        Icon::Close => {
            path(&[(4.0, 4.0), (12.0, 12.0)]);
            path(&[(12.0, 4.0), (4.0, 12.0)]);
        }
        Icon::Minus => path(&[(3.0, 8.0), (13.0, 8.0)]),
        Icon::Plus => {
            path(&[(3.0, 8.0), (13.0, 8.0)]);
            path(&[(8.0, 3.0), (8.0, 13.0)]);
        }
        Icon::Folder => {
            path(&[(1.5, 13.0), (1.5, 3.0), (6.2, 3.0), (7.8, 5.0), (14.5, 5.0), (14.5, 13.0), (1.5, 13.0)])
        }
        Icon::Down => path(&[(4.5, 6.5), (8.0, 10.0), (11.5, 6.5)]),
    }
}

/// Potomok s presným obdĺžnikom, keď poradie prvkov nestačí na zarovnanie.
pub fn place(ui: &mut Ui, rect: Rect, layout: Layout, add: impl FnOnce(&mut Ui)) {
    let mut child = ui.new_child(UiBuilder::new().max_rect(rect).layout(layout));
    child.set_clip_rect(rect.intersect(ui.clip_rect()));
    add(&mut child);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_what_people_type() {
        for (input, expected) in [
            ("1 234,56", "1234.56"),
            ("1.234,56", "1234.56"),
            ("1,234.56", "1234.56"),
            ("18500", "18500"),
            ("18500,", "18500"),
            ("0,5 €", "0.5"),
            ("", "0"),
        ] {
            assert_eq!(parse_amount(input), Some(expected.parse().unwrap()), "{input}");
        }
        for input in ["-5", "abc", "1.2.3", "1.234", "12,34,56", "1,23.45", ",5"] {
            assert_eq!(parse_amount(input), None, "{input}");
        }
    }
}
