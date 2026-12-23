//! Vzhľad podľa schváleného návrhu: farby, typografia a opakované prvky.

use crate::lang::t;
use eframe::egui::{
    self, Align, Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Layout, Margin, Rect,
    Response, RichText, Sense, Stroke, StrokeKind, TextStyle, Theme, Ui, UiBuilder, Vec2, pos2, vec2,
};
use std::sync::Arc;
use taxmath_core::Decimal;

// ------------------------------------------------------------------ farby
static DARK: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

pub fn set_dark(dark: bool) {
    DARK.store(dark, std::sync::atomic::Ordering::Relaxed);
}

pub fn dark() -> bool {
    DARK.load(std::sync::atomic::Ordering::Relaxed)
}

fn pick(light: [u8; 3], dark_value: [u8; 3]) -> Color32 {
    let value = if dark() { dark_value } else { light };
    Color32::from_rgb(value[0], value[1], value[2])
}

pub fn surface() -> Color32 {
    pick([0xff, 0xfd, 0xf8], [0x16, 0x1c, 0x18])
}
pub fn soft() -> Color32 {
    pick([0xf6, 0xf3, 0xec], [0x1e, 0x26, 0x21])
}
pub fn ink() -> Color32 {
    pick([0x1c, 0x28, 0x23], [0xe9, 0xee, 0xe9])
}
pub fn ink_soft() -> Color32 {
    pick([0x3b, 0x48, 0x42], [0xc9, 0xd3, 0xcc])
}
pub fn muted() -> Color32 {
    pick([0x68, 0x73, 0x6c], [0x9a, 0xa7, 0x9e])
}
pub fn line() -> Color32 {
    pick([0xde, 0xd8, 0xcb], [0x33, 0x3d, 0x36])
}
pub fn line_strong() -> Color32 {
    pick([0xc9, 0xc1, 0xb1], [0x4a, 0x56, 0x4d])
}
pub fn green() -> Color32 {
    pick([0x1f, 0x6f, 0x55], [0x4f, 0xb6, 0x8c])
}
pub fn green_dark() -> Color32 {
    pick([0x15, 0x4d, 0x3c], [0x8a, 0xd3, 0xb3])
}
pub fn green_soft() -> Color32 {
    pick([0xe4, 0xf0, 0xe9], [0x22, 0x38, 0x2e])
}
pub fn green_border() -> Color32 {
    pick([0xbf, 0xda, 0xcc], [0x2f, 0x5a, 0x47])
}
pub fn amber() -> Color32 {
    pick([0x94, 0x62, 0x00], [0xe0, 0xb4, 0x5c])
}
pub fn amber_soft() -> Color32 {
    pick([0xfb, 0xf1, 0xda], [0x3a, 0x2f, 0x1a])
}
pub fn amber_border() -> Color32 {
    pick([0xec, 0xd9, 0xa9], [0x5b, 0x48, 0x23])
}
pub fn red() -> Color32 {
    pick([0xa3, 0x39, 0x2d], [0xe0, 0x7b, 0x6f])
}
pub fn on_green() -> Color32 {
    if dark() { Color32::from_rgb(0x10, 0x15, 0x12) } else { Color32::WHITE }
}
fn hairline() -> Color32 {
    pick([0xe6, 0xe0, 0xd4], [0x2b, 0x34, 0x2e])
}
fn hover() -> Color32 {
    pick([0xea, 0xe5, 0xda], [0x28, 0x31, 0x2b])
}
fn count_background() -> Color32 {
    pick([0xe2, 0xdc, 0xcf], [0x2c, 0x36, 0x30])
}

// ------------------------------------------------------------------ štýl
const SERIF: &str = "Serif";

fn serif_bytes() -> Option<Vec<u8>> {
    const CANDIDATES: &[&str] = &[
        "C:/Windows/Fonts/georgia.ttf",
        "C:/Windows/Fonts/times.ttf",
        "/System/Library/Fonts/Supplemental/Georgia.ttf",
        "/usr/share/fonts/truetype/dejavu/DejaVuSerif.ttf",
        "/usr/share/fonts/truetype/liberation/LiberationSerif-Regular.ttf",
    ];
    CANDIDATES.iter().find_map(|path| std::fs::read(path).ok())
}

pub fn apply_style(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();
    let mut serif_family = Vec::new();
    if let Some(bytes) = serif_bytes() {
        fonts.font_data.insert("serif".into(), Arc::new(FontData::from_owned(bytes)));
        serif_family.push("serif".to_owned());
    }
    // Rodina musí existovať vždy, inak by RichText s neznámou rodinou nemal písmo.
    serif_family.push("Ubuntu-Light".to_owned());
    fonts.families.insert(FontFamily::Name(SERIF.into()), serif_family);
    ctx.set_fonts(fonts);

    ctx.all_styles_mut(|style| {
        style.text_styles = [
            (TextStyle::Heading, FontId::proportional(23.0)),
            (TextStyle::Body, FontId::proportional(14.0)),
            (TextStyle::Button, FontId::proportional(14.0)),
            (TextStyle::Small, FontId::proportional(12.0)),
            (TextStyle::Monospace, FontId::monospace(13.0)),
        ]
        .into();
        style.spacing.item_spacing = [10.0, 8.0].into();
        style.spacing.button_padding = [12.0, 6.0].into();
        style.spacing.interact_size.y = 30.0;
        style.spacing.scroll.bar_width = 6.0;
        // Text sa v ovládacích prvkoch nevyberá; klik patrí tlačidlu, nie kurzoru.
        style.interaction.selectable_labels = false;
    });
    apply_theme(ctx, false);
}

/// Prepne paletu aj základné farby egui. Volá sa pri zmene režimu.
pub fn apply_theme(ctx: &egui::Context, is_dark: bool) {
    set_dark(is_dark);
    ctx.set_theme(if is_dark { Theme::Dark } else { Theme::Light });
    for theme in [Theme::Light, Theme::Dark] {
        ctx.style_mut_of(theme, |style| {
            let visuals = &mut style.visuals;
            visuals.panel_fill = surface();
            visuals.window_fill = surface();
            visuals.extreme_bg_color =
                if is_dark { Color32::from_rgb(0x11, 0x17, 0x14) } else { Color32::WHITE };
            visuals.override_text_color = Some(ink());
            visuals.weak_text_color = Some(muted());
            visuals.selection.bg_fill = green_soft();
            visuals.selection.stroke = Stroke::new(1.0_f32, green_dark());
            visuals.hyperlink_color = green_dark();
            for widget in [
                &mut visuals.widgets.inactive,
                &mut visuals.widgets.hovered,
                &mut visuals.widgets.active,
                &mut visuals.widgets.open,
            ] {
                widget.corner_radius = CornerRadius::same(8);
                widget.fg_stroke = Stroke::new(1.0_f32, ink());
            }
            visuals.widgets.inactive.weak_bg_fill = surface();
            visuals.widgets.inactive.bg_fill = surface();
            visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, line_strong());
            visuals.widgets.hovered.weak_bg_fill = if is_dark { soft() } else { Color32::WHITE };
            visuals.widgets.hovered.bg_fill = if is_dark { soft() } else { Color32::WHITE };
            visuals.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, green());
            visuals.widgets.active.weak_bg_fill = green_soft();
            visuals.widgets.active.bg_fill = green_soft();
            visuals.widgets.active.bg_stroke = Stroke::new(1.0_f32, green());
            visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, line());
            visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, ink());
            visuals.window_stroke = Stroke::new(1.0_f32, line());
            visuals.window_corner_radius = CornerRadius::same(12);
        });
    }
}

// ------------------------------------------------------------------ typografia
pub fn serif_text(text: impl Into<String>, size: f32) -> RichText {
    RichText::new(text).family(FontFamily::Name(SERIF.into())).size(size)
}

pub fn serif_font(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(SERIF.into()))
}

pub fn page_title(ui: &mut Ui, title: &str, lead: &str) {
    ui.label(serif_text(title, 27.0).strong());
    ui.add_space(2.0);
    ui.add(egui::Label::new(RichText::new(lead).size(13.0).color(muted())).wrap().halign(Align::Min));
    ui.add_space(14.0);
}

pub fn section(ui: &mut Ui, title: &str, hint: &str) {
    ui.add_space(18.0);
    ui.horizontal(|ui| {
        ui.label(RichText::new(title).size(15.0).strong());
        ui.label(RichText::new(hint).size(12.0).color(muted()));
    });
    ui.add_space(6.0);
}

// ------------------------------------------------------------------ prvky

/// Jednotná výška ovládacích prvkov, aby tlačidlá, polia aj prepínače sedeli.
pub const CONTROL_HEIGHT: f32 = 30.0;
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Tone {
    Ok,
    Warn,
    Plain,
}

pub fn chip(ui: &mut Ui, text: &str, tone: Tone) {
    let (bg, fg, border) = match tone {
        Tone::Ok => (green_soft(), green_dark(), green_border()),
        Tone::Warn => (amber_soft(), amber(), amber_border()),
        Tone::Plain => (surface(), muted(), line()),
    };
    egui::Frame::new()
        .fill(bg)
        .stroke(Stroke::new(1.0_f32, border))
        .corner_radius(CornerRadius::same(255))
        .inner_margin(Margin::symmetric(10, 4))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                let (rect, _) = ui.allocate_exact_size(Vec2::splat(6.0), Sense::hover());
                ui.painter().circle_filled(rect.center(), 3.0, fg);
                ui.label(RichText::new(text).size(11.5).strong().color(fg));
            });
        });
}

pub fn chips(ui: &mut Ui, items: &[(&str, Tone)]) {
    ui.horizontal_wrapped(|ui| {
        for (text, tone) in items {
            chip(ui, text, *tone);
        }
    });
}

pub fn card(ui: &mut Ui, add: impl FnOnce(&mut Ui)) {
    egui::Frame::new()
        .fill(surface())
        .stroke(Stroke::new(1.0_f32, line()))
        .corner_radius(CornerRadius::same(12))
        .inner_margin(Margin::same(16))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            add(ui);
        });
}

pub fn card_title(ui: &mut Ui, title: &str) {
    ui.label(RichText::new(title).size(13.0).strong());
    ui.add_space(1.0);
}

pub fn kv(ui: &mut Ui, label: &str, value: &str) {
    ui.horizontal(|ui| {
        ui.label(RichText::new(label).size(12.5));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.label(RichText::new(value).size(12.5).strong());
        });
    });
    let rect = ui.min_rect();
    ui.painter().hline(rect.x_range(), rect.bottom(), Stroke::new(1.0_f32, hairline()));
}

pub fn hint(ui: &mut Ui, text: &str) {
    ui.add(egui::Label::new(RichText::new(text).size(11.0).color(muted())).wrap().halign(Align::Min));
}

pub fn button(ui: &mut Ui, text: &str, primary: bool) -> Response {
    let (fill, stroke, color) = if primary {
        (green(), Stroke::new(1.0_f32, green()), on_green())
    } else {
        (surface(), Stroke::new(1.0_f32, line_strong()), ink())
    };
    ui.add(
        egui::Button::new(RichText::new(text).size(12.5).strong().color(color))
            .fill(fill)
            .stroke(stroke)
            .corner_radius(8)
            .min_size(vec2(0.0, CONTROL_HEIGHT)),
    )
    .on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// Prepínač áno/nie s väčšou plochou na kliknutie než malý checkbox.
pub fn toggle_pill(ui: &mut Ui, on: &mut bool) -> bool {
    let label = if *on { t("Áno") } else { t("Nie") };
    let (rect, response) = ui.allocate_exact_size(vec2(64.0, CONTROL_HEIGHT), Sense::click());
    let hovered = response.hovered();
    let (background, foreground, border) = if *on {
        (green_soft(), green_dark(), green_border())
    } else if hovered {
        (soft(), ink(), line_strong())
    } else {
        (surface(), muted(), line())
    };
    ui.painter().rect_filled(rect, CornerRadius::same(7), background);
    ui.painter().rect_stroke(rect, CornerRadius::same(7), Stroke::new(1.0_f32, border), StrokeKind::Inside);
    ui.painter().text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        label,
        FontId::proportional(12.0),
        foreground,
    );
    response.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::Checkbox, true, *on, label));
    if hovered {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    if response.clicked() || (response.has_focus() && keyboard_pressed(ui)) {
        *on = !*on;
        true
    } else {
        false
    }
}

/// Ikona slnka/mesiaca pre prepnutie režimu.
pub fn theme_button(ui: &mut Ui, is_dark: bool) -> bool {
    let (rect, response) = ui.allocate_exact_size(vec2(34.0, CONTROL_HEIGHT), Sense::click());
    let hovered = response.hovered();
    let background = if hovered { soft() } else { surface() };
    ui.painter().rect_filled(rect, CornerRadius::same(8), background);
    ui.painter().rect_stroke(
        rect,
        CornerRadius::same(8),
        Stroke::new(1.0_f32, if hovered { green() } else { line_strong() }),
        StrokeKind::Inside,
    );
    let center = rect.center();
    if is_dark {
        // Mesiac: kruh s prekrytím vo farbe podkladu.
        ui.painter().circle_filled(center, 6.0, ink());
        ui.painter().circle_filled(center + vec2(3.2, -2.2), 5.6, background);
    } else {
        ui.painter().circle_stroke(center, 4.0, Stroke::new(1.4_f32, ink()));
        for angle in [0.0_f32, 45.0, 90.0, 135.0, 180.0, 225.0, 270.0, 315.0] {
            let direction = vec2(angle.to_radians().cos(), angle.to_radians().sin());
            ui.painter().line_segment(
                [center + direction * 5.8, center + direction * 7.8],
                Stroke::new(1.4_f32, ink()),
            );
        }
    }
    response.widget_info(|| {
        egui::WidgetInfo::labeled(
            egui::WidgetType::Button,
            true,
            if is_dark { t("Svetlý režim") } else { t("Tmavý režim") },
        )
    });
    if hovered {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    response.clicked() || (response.has_focus() && keyboard_pressed(ui))
}

/// Výber roka ako tri väčšie prepínače.
pub fn year_pill(ui: &mut Ui, year: i32, selected: bool) -> bool {
    let (rect, response) = ui.allocate_exact_size(vec2(58.0, CONTROL_HEIGHT), Sense::click());
    let hovered = response.hovered();
    let (background, foreground, border) = if selected {
        (green(), on_green(), green())
    } else if hovered {
        (soft(), ink(), line_strong())
    } else {
        (surface(), ink_soft(), line_strong())
    };
    ui.painter().rect_filled(rect, CornerRadius::same(7), background);
    ui.painter().rect_stroke(rect, CornerRadius::same(7), Stroke::new(1.0_f32, border), StrokeKind::Inside);
    ui.painter().text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        year.to_string(),
        FontId::proportional(12.5),
        foreground,
    );
    response.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::RadioButton, true, selected, year));
    if hovered {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    response.clicked() || (response.has_focus() && keyboard_pressed(ui))
}

fn keyboard_pressed(ui: &Ui) -> bool {
    ui.input(|i| i.key_pressed(egui::Key::Enter) || i.key_pressed(egui::Key::Space))
}

/// Rámik so slabým okrajom pre zoznam problémov.
pub fn notice(ui: &mut Ui, tone: Tone, badge: &str, title: &str, text: &str) {
    let (badge_bg, badge_fg) = match tone {
        Tone::Ok => (green_soft(), green_dark()),
        Tone::Warn => (amber_soft(), amber()),
        Tone::Plain => (soft(), muted()),
    };
    egui::Frame::new()
        .fill(surface())
        .stroke(Stroke::new(1.0_f32, line()))
        .corner_radius(CornerRadius::same(10))
        .inner_margin(Margin::symmetric(12, 10))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal_top(|ui| {
                egui::Frame::new()
                    .fill(badge_bg)
                    .corner_radius(CornerRadius::same(5))
                    .inner_margin(Margin::symmetric(6, 2))
                    .show(ui, |ui| {
                        ui.label(RichText::new(badge).size(10.0).strong().color(badge_fg));
                    });
                ui.vertical(|ui| {
                    if !title.is_empty() {
                        ui.label(RichText::new(title).size(12.0).strong());
                    }
                    ui.add(
                        egui::Label::new(RichText::new(text).size(12.0).color(ink_soft()))
                            .wrap()
                            .halign(Align::Min),
                    );
                });
            });
        });
}

// ------------------------------------------------------------------ ikony
#[derive(Clone, Copy)]
pub enum Icon {
    Result,
    Statements,
    Instruments,
    Settings,
    Assistant,
    Filing,
}

fn paint_icon(ui: &mut Ui, icon: Icon, color: Color32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(16.0), Sense::hover());
    let p = ui.painter();
    let stroke = Stroke::new(1.6_f32, color);
    let r = rect.shrink(1.5);
    match icon {
        Icon::Result => {
            for (index, height) in [5.0, 9.0, 6.5, 12.0].into_iter().enumerate() {
                let x = r.left() + 1.5 + index as f32 * 3.4;
                p.line_segment([pos2(x, r.bottom()), pos2(x, r.bottom() - height)], stroke);
            }
        }
        Icon::Statements => {
            let paper = Rect::from_min_size(r.min + vec2(2.5, 0.5), vec2(9.0, 12.5));
            p.rect_stroke(paper, CornerRadius::same(2), stroke, StrokeKind::Inside);
            for y in [3.5, 6.5, 9.5] {
                p.line_segment(
                    [pos2(paper.left() + 2.0, paper.top() + y), pos2(paper.right() - 2.0, paper.top() + y)],
                    Stroke::new(1.2_f32, color),
                );
            }
        }
        Icon::Instruments => {
            for y in [3.5, 8.0, 12.5] {
                p.line_segment([pos2(r.left(), r.top() + y), pos2(r.right(), r.top() + y)], stroke);
            }
            p.circle_filled(pos2(r.left() + 10.0, r.top() + 3.5), 1.8, color);
            p.circle_filled(pos2(r.left() + 5.0, r.top() + 8.0), 1.8, color);
            p.circle_filled(pos2(r.left() + 9.0, r.top() + 12.5), 1.8, color);
        }
        Icon::Settings => {
            for (y, knob) in [(4.0, 10.0), (8.0, 5.0), (12.0, 8.5)] {
                p.line_segment([pos2(r.left(), r.top() + y), pos2(r.right(), r.top() + y)], stroke);
                p.circle_filled(pos2(r.left() + knob, r.top() + y), 2.0, color);
            }
        }
        Icon::Assistant => {
            let bubble = Rect::from_min_size(r.min + vec2(0.5, 1.0), vec2(14.0, 10.5));
            p.rect_stroke(bubble, CornerRadius::same(4), stroke, StrokeKind::Inside);
            let tail = vec![
                pos2(bubble.left() + 3.5, bubble.bottom() - 0.5),
                pos2(bubble.left() + 3.5, bubble.bottom() + 3.0),
                pos2(bubble.left() + 8.0, bubble.bottom() - 0.5),
            ];
            p.add(egui::Shape::convex_polygon(tail, Color32::TRANSPARENT, stroke));
            for (index, width) in [6.0_f32, 4.0].into_iter().enumerate() {
                let y = bubble.top() + 3.5 + index as f32 * 3.0;
                p.line_segment(
                    [pos2(bubble.left() + 3.0, y), pos2(bubble.left() + 3.0 + width, y)],
                    Stroke::new(1.2_f32, color),
                );
            }
        }
        Icon::Filing => {
            let paper = Rect::from_min_size(r.min + vec2(2.0, 0.5), vec2(10.0, 12.5));
            p.rect_stroke(paper, CornerRadius::same(2), stroke, StrokeKind::Inside);
            for (index, width) in [5.0, 5.0, 3.0].into_iter().enumerate() {
                let y = paper.top() + 3.5 + index as f32 * 3.0;
                p.line_segment([pos2(paper.left() + 2.0, y), pos2(paper.left() + 2.0 + width, y)], stroke);
            }
        }
    }
}

pub fn nav_item(ui: &mut Ui, label: &str, icon: Icon, count: Option<usize>, selected: bool) -> bool {
    let width = ui.available_width();
    let (rect, response) = ui.allocate_exact_size(vec2(width, 34.0), Sense::click());
    let hovered = response.hovered();
    let background = if selected {
        green()
    } else if hovered {
        hover()
    } else {
        Color32::TRANSPARENT
    };
    ui.painter().rect_filled(rect, CornerRadius::same(9), background);
    let foreground = if selected { on_green() } else { ink_soft() };
    let inner = rect.shrink2(vec2(11.0, 0.0));
    let mut child =
        ui.new_child(UiBuilder::new().max_rect(inner).layout(Layout::left_to_right(Align::Center)));
    paint_icon(&mut child, icon, foreground);
    child.add_space(2.0);
    child.label(RichText::new(label).size(14.0).strong().color(foreground));
    if let Some(count) = count {
        child.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let (bg, fg) = if selected {
                (Color32::from_white_alpha(46), on_green())
            } else {
                (count_background(), muted())
            };
            egui::Frame::new()
                .fill(bg)
                .corner_radius(CornerRadius::same(255))
                .inner_margin(Margin::symmetric(7, 1))
                .show(ui, |ui| {
                    ui.label(RichText::new(count.to_string()).size(11.0).strong().color(fg));
                });
        });
    }
    if hovered {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, label));
    if response.has_focus() && keyboard_activated(ui) {
        return true;
    }
    response.clicked()
}

fn keyboard_activated(ui: &Ui) -> bool {
    keyboard_pressed(ui)
}

/// Trojbunová karta s veľkými číslami a zvislými oddeľovačmi.
pub fn hero(ui: &mut Ui, cells: [(&str, String, Color32, &str, f32); 3]) {
    let response = egui::Frame::new()
        .fill(surface())
        .stroke(Stroke::new(1.0_f32, line()))
        .corner_radius(CornerRadius::same(14))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.columns(3, |columns| {
                for (column, (label, value, color, sub, size)) in columns.iter_mut().zip(cells) {
                    egui::Frame::new().inner_margin(Margin::symmetric(20, 17)).show(column, |ui| {
                        ui.label(RichText::new(label).size(12.0).color(muted()));
                        ui.add_space(4.0);
                        ui.label(serif_text(value, size).strong().color(color));
                        ui.add_space(5.0);
                        ui.add(
                            egui::Label::new(RichText::new(sub).size(11.5).color(muted()))
                                .wrap()
                                .halign(Align::Min),
                        );
                    });
                }
            });
        })
        .response;
    let rect = response.rect;
    for part in [1.0 / 3.0, 2.0 / 3.0] {
        let x = rect.left() + rect.width() * part;
        ui.painter().vline(x, rect.y_range().shrink(1.0), Stroke::new(1.0_f32, line()));
    }
}

/// Prerušovaný rámik oblasti na vloženie súborov.
pub fn dashed_box(ui: &mut Ui, add: impl FnOnce(&mut Ui)) {
    let frame = egui::Frame::new()
        .fill(Color32::from_rgb(0xfa, 0xf7, 0xf0))
        .corner_radius(CornerRadius::same(12))
        .inner_margin(Margin::symmetric(18, 16))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            add(ui);
        });
    dashed_rect(ui, frame.response.rect, Stroke::new(1.5_f32, line_strong()));
}

fn dashed_rect(ui: &Ui, rect: Rect, stroke: Stroke) {
    let dash = 7.0;
    let gap = 5.0;
    let radius = 12.0;
    let edge = |from: egui::Pos2, to: egui::Pos2| {
        let length = from.distance(to);
        if length <= 0.0 {
            return;
        }
        let direction = (to - from) / length;
        let mut travelled = 0.0;
        while travelled < length {
            let end = (travelled + dash).min(length);
            ui.painter().line_segment([from + direction * travelled, from + direction * end], stroke);
            travelled += dash + gap;
        }
    };
    let r = rect.shrink(1.0);
    let _inner = r.shrink(radius);
    edge(pos2(r.left() + radius, r.top()), pos2(r.right() - radius, r.top()));
    edge(pos2(r.left() + radius, r.bottom()), pos2(r.right() - radius, r.bottom()));
    edge(pos2(r.left(), r.top() + radius), pos2(r.left(), r.bottom() - radius));
    edge(pos2(r.right(), r.top() + radius), pos2(r.right(), r.bottom() - radius));
    // Zaoblenie kreslíme plnou tenkou čiarou cez rohy.
    ui.painter().rect_stroke(
        r,
        CornerRadius::same(12),
        Stroke::new(1.0_f32, line_strong()),
        StrokeKind::Inside,
    );
}

/// Prijme `1 234,56` aj `1234.56`; záporné a nečíselné vstupy odmietne.
pub fn parse_amount(input: &str) -> Option<Decimal> {
    let cleaned: String =
        input.chars().filter(|c| !c.is_whitespace() && *c != '€').collect::<String>().replace(',', ".");
    if cleaned.is_empty() {
        return Some(Decimal::ZERO);
    }
    cleaned.parse().ok().filter(|value| *value >= Decimal::ZERO)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_what_people_type() {
        assert_eq!(parse_amount("1 234,56"), Some("1234.56".parse().unwrap()));
        assert_eq!(parse_amount(""), Some(Decimal::ZERO));
        assert_eq!(parse_amount("-5"), None);
        assert_eq!(parse_amount("1.234,56"), None);
    }
}
