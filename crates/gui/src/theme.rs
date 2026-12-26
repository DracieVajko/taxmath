//! Farby, písmo a mierka. Všetky obrazovky berú farby iba odtiaľto.

use eframe::egui::{
    self, Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, RichText, Stroke, TextStyle,
    Theme,
};
use std::cell::Cell;
use std::sync::Arc;
use taxmath_core::prefs::Accent;

pub const RADIUS: u8 = 12;
pub const CONTROL_RADIUS: u8 = 8;
pub const CONTROL_HEIGHT: f32 = 34.0;
/// Základ rozostupov; iné medzery sú jeho násobky.
pub const GAP: f32 = 8.0;

#[derive(Clone, Copy, PartialEq)]
pub struct Palette {
    pub dark: bool,
    pub page: Color32,
    pub surface: Color32,
    pub soft: Color32,
    pub line: Color32,
    pub line_strong: Color32,
    pub ink: Color32,
    pub muted: Color32,
    pub accent: Color32,
    pub accent_soft: Color32,
    pub on_accent: Color32,
    pub good: Color32,
    pub good_soft: Color32,
    pub warn: Color32,
    pub warn_soft: Color32,
    pub bad: Color32,
    pub bad_soft: Color32,
}

const fn rgb(value: u32) -> Color32 {
    Color32::from_rgb((value >> 16) as u8, (value >> 8) as u8, value as u8)
}

fn mix(base: Color32, tint: Color32, amount: f32) -> Color32 {
    base.lerp_to_gamma(tint, amount)
}

pub fn accent_color(accent: Accent, dark: bool) -> Color32 {
    let (light, night) = match accent {
        Accent::Green => (0x1b7454, 0x5fcb9f),
        Accent::Blue => (0x1f5fc4, 0x86b4ff),
        Accent::Violet => (0x6847c0, 0xb9a4ff),
        Accent::Orange => (0xa84a0c, 0xf6a766),
        Accent::Pink => (0xaa2a60, 0xf592b8),
        Accent::Graphite => (0x3e4958, 0xc3cbd7),
    };
    rgb(if dark { night } else { light })
}

impl Palette {
    pub fn new(dark: bool, accent: Accent) -> Self {
        let accent = accent_color(accent, dark);
        let (good, warn, bad) = if dark {
            (rgb(0x6fce9c), rgb(0xebbb62), rgb(0xf4948b))
        } else {
            (rgb(0x1a6e45), rgb(0x845300), rgb(0xb0281f))
        };
        let surface = rgb(if dark { 0x1c2027 } else { 0xffffff });
        let tint = if dark { 0.16 } else { 0.09 };
        Self {
            dark,
            page: rgb(if dark { 0x14171c } else { 0xf5f6f8 }),
            surface,
            soft: rgb(if dark { 0x262b34 } else { 0xeff1f4 }),
            line: rgb(if dark { 0x2f3540 } else { 0xe1e4e9 }),
            line_strong: rgb(if dark { 0x4a5361 } else { 0xc4cad3 }),
            ink: rgb(if dark { 0xe9ebef } else { 0x1b2028 }),
            muted: rgb(if dark { 0xa6aebb } else { 0x586170 }),
            accent,
            accent_soft: mix(surface, accent, tint),
            on_accent: rgb(if dark { 0x10141a } else { 0xffffff }),
            good,
            good_soft: mix(surface, good, tint),
            warn,
            warn_soft: mix(surface, warn, tint),
            bad,
            bad_soft: mix(surface, bad, tint),
        }
    }
}

thread_local! {
    static CURRENT: Cell<Palette> = Cell::new(Palette::new(false, Accent::Green));
}

/// Paleta práve kreslenej snímky.
pub fn colors() -> Palette {
    CURRENT.get()
}

const BOLD: &str = "Bold";

pub fn bold_font(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(BOLD.into()))
}

pub fn text(value: impl Into<String>, size: f32) -> RichText {
    RichText::new(value).size(size)
}

pub fn bold(value: impl Into<String>, size: f32) -> RichText {
    RichText::new(value).font(bold_font(size))
}

/// Písmo systému v bežnom a tučnom reze; ak dvojica chýba, ostane písmo z egui.
fn system_fonts() -> Option<(Vec<u8>, Vec<u8>)> {
    let windows = std::env::var("SystemRoot").unwrap_or_else(|_| "C:/Windows".into());
    let pairs = [
        (format!("{windows}/Fonts/segoeui.ttf"), format!("{windows}/Fonts/seguisb.ttf")),
        (
            "/System/Library/Fonts/Supplemental/Arial.ttf".into(),
            "/System/Library/Fonts/Supplemental/Arial Bold.ttf".into(),
        ),
        (
            "/usr/share/fonts/truetype/noto/NotoSans-Regular.ttf".into(),
            "/usr/share/fonts/truetype/noto/NotoSans-Bold.ttf".into(),
        ),
        (
            "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf".into(),
            "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf".into(),
        ),
        (
            "/usr/share/fonts/truetype/liberation/LiberationSans-Regular.ttf".into(),
            "/usr/share/fonts/truetype/liberation/LiberationSans-Bold.ttf".into(),
        ),
    ];
    pairs.iter().find_map(|(regular, bold)| Some((std::fs::read(regular).ok()?, std::fs::read(bold).ok()?)))
}

pub fn install_fonts(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();
    let fallback = fonts.families[&FontFamily::Proportional].clone();
    let mut bold = fallback;
    if let Some((regular, strong)) = system_fonts() {
        fonts.font_data.insert("system".into(), Arc::new(FontData::from_owned(regular)));
        fonts.font_data.insert("system-bold".into(), Arc::new(FontData::from_owned(strong)));
        fonts.families.entry(FontFamily::Proportional).or_default().insert(0, "system".into());
        bold.insert(0, "system-bold".into());
    }
    // Rodina musí existovať vždy, inak by egui pri prvom použití skončilo.
    fonts.families.insert(FontFamily::Name(BOLD.into()), bold);
    ctx.set_fonts(fonts);
}

pub fn apply(ctx: &egui::Context, palette: Palette, reduced_motion: bool) {
    CURRENT.set(palette);
    ctx.set_theme(if palette.dark { Theme::Dark } else { Theme::Light });
    ctx.all_styles_mut(|style| {
        style.text_styles = [
            (TextStyle::Heading, bold_font(24.0)),
            (TextStyle::Body, FontId::proportional(14.0)),
            (TextStyle::Button, FontId::proportional(14.0)),
            (TextStyle::Small, FontId::proportional(12.5)),
            (TextStyle::Monospace, FontId::monospace(12.5)),
        ]
        .into();
        style.animation_time = if reduced_motion { 0.0 } else { 0.14 };
        style.scroll_animation = if reduced_motion {
            egui::style::ScrollAnimation::none()
        } else {
            egui::style::ScrollAnimation::default()
        };
        style.spacing.item_spacing = [GAP, GAP].into();
        style.spacing.button_padding = [12.0, 6.0].into();
        style.spacing.interact_size.y = CONTROL_HEIGHT;
        style.spacing.combo_height = 320.0;
        style.spacing.menu_margin = egui::Margin::same(6);
        style.interaction.selectable_labels = false;

        let visuals = &mut style.visuals;
        visuals.dark_mode = palette.dark;
        visuals.panel_fill = palette.page;
        visuals.window_fill = palette.surface;
        visuals.extreme_bg_color = if palette.dark { palette.page } else { palette.surface };
        visuals.faint_bg_color = palette.soft;
        visuals.override_text_color = Some(palette.ink);
        visuals.weak_text_color = Some(palette.muted);
        visuals.selection.bg_fill = mix(palette.surface, palette.accent, 0.28);
        visuals.selection.stroke = Stroke::new(1.0_f32, palette.accent);
        visuals.hyperlink_color = palette.accent;
        visuals.warn_fg_color = palette.warn;
        visuals.error_fg_color = palette.bad;
        visuals.window_stroke = Stroke::new(1.0_f32, palette.line);
        visuals.window_corner_radius = CornerRadius::same(RADIUS);
        visuals.menu_corner_radius = CornerRadius::same(10);
        let widgets = &mut visuals.widgets;
        for (state, fill, border) in [
            (&mut widgets.inactive, palette.surface, palette.line_strong),
            (&mut widgets.hovered, palette.soft, palette.muted),
            (&mut widgets.active, palette.accent_soft, palette.accent),
            (&mut widgets.open, palette.soft, palette.accent),
        ] {
            state.corner_radius = CornerRadius::same(CONTROL_RADIUS);
            state.weak_bg_fill = fill;
            state.bg_fill = fill;
            state.bg_stroke = Stroke::new(1.0_f32, border);
            state.fg_stroke = Stroke::new(1.0_f32, palette.ink);
            state.expansion = 0.0;
        }
        widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, palette.line);
        widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, palette.ink);
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn luminance(color: Color32) -> f32 {
        let channel = |value: u8| {
            let value = f32::from(value) / 255.0;
            if value <= 0.040_45 { value / 12.92 } else { ((value + 0.055) / 1.055).powf(2.4) }
        };
        0.2126 * channel(color.r()) + 0.7152 * channel(color.g()) + 0.0722 * channel(color.b())
    }

    fn contrast(a: Color32, b: Color32) -> f32 {
        let (a, b) = (luminance(a), luminance(b));
        (a.max(b) + 0.05) / (a.min(b) + 0.05)
    }

    #[test]
    fn every_text_colour_is_readable_in_every_theme() {
        for dark in [false, true] {
            for accent in Accent::ALL {
                let p = Palette::new(dark, accent);
                for (front, back) in [
                    (p.ink, p.page),
                    (p.ink, p.surface),
                    (p.muted, p.page),
                    (p.muted, p.surface),
                    (p.muted, p.soft),
                    (p.on_accent, p.accent),
                    (p.accent, p.surface),
                    (p.accent, p.accent_soft),
                    (p.ink, p.accent_soft),
                    (p.good, p.good_soft),
                    (p.warn, p.warn_soft),
                    (p.bad, p.bad_soft),
                    (p.bad, p.surface),
                ] {
                    let ratio = contrast(front, back);
                    assert!(ratio >= 4.5, "dark={dark} {accent:?} {front:?} na {back:?}: {ratio:.2}");
                }
            }
        }
    }
}
