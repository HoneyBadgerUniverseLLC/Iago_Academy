//! Appearance: Honey Badger Contemporary Classic.
//!
//! Muted, readable and restrained: warm paper, dark ink, a sage board and one
//! ochre accent for selection. No gradients, no glow, no animation. A high
//! contrast variant raises the contrast of text and of the disc edges for
//! readers who need it, without changing the layout.

use eframe::egui::{Color32, CornerRadius, FontFamily, FontId, Stroke, Style, TextStyle, Visuals};

/// Page and panel background.
pub const PAPER: Color32 = Color32::from_rgb(0xF5, 0xF2, 0xEB);
/// Alternate panel tone, a shade deeper than the paper.
pub const PAPER_DEEP: Color32 = Color32::from_rgb(0xEC, 0xE8, 0xDF);
/// Body text.
pub const INK: Color32 = Color32::from_rgb(0x2A, 0x27, 0x23);
/// Secondary text.
pub const INK_MUTED: Color32 = Color32::from_rgb(0x6B, 0x65, 0x5C);
/// Rule lines and edges.
pub const RULE: Color32 = Color32::from_rgb(0xC9, 0xC3, 0xB6);
/// Board squares, alternating.
pub const BOARD_LIGHT: Color32 = Color32::from_rgb(0x7E, 0x8C, 0x70);
pub const BOARD_DARK: Color32 = Color32::from_rgb(0x6E, 0x7C, 0x62);
/// The frame around the board.
pub const BOARD_EDGE: Color32 = Color32::from_rgb(0x5A, 0x63, 0x51);
/// Black discs.
pub const DISC_BLACK: Color32 = Color32::from_rgb(0x24, 0x21, 0x1E);
/// White discs.
pub const DISC_WHITE: Color32 = Color32::from_rgb(0xF7, 0xF5, 0xEF);
/// Selection and focus accent.
pub const ACCENT: Color32 = Color32::from_rgb(0x9A, 0x6B, 0x3A);
/// Hint markers.
pub const HINT: Color32 = Color32::from_rgb(0x3F, 0x6B, 0x5A);
/// Last-move marker.
pub const LAST_MOVE: Color32 = Color32::from_rgb(0x7A, 0x4A, 0x2E);

/// Choose the palette for the contrast setting.
pub struct Palette {
    pub paper: Color32,
    pub paper_deep: Color32,
    pub ink: Color32,
    pub ink_muted: Color32,
    pub rule: Color32,
    pub board_light: Color32,
    pub board_dark: Color32,
    pub board_edge: Color32,
    pub disc_black: Color32,
    pub disc_white: Color32,
    pub accent: Color32,
    pub hint: Color32,
    pub last_move: Color32,
    pub disc_stroke: Stroke,
}

impl Palette {
    pub fn classic() -> Self {
        Self {
            paper: PAPER,
            paper_deep: PAPER_DEEP,
            ink: INK,
            ink_muted: INK_MUTED,
            rule: RULE,
            board_light: BOARD_LIGHT,
            board_dark: BOARD_DARK,
            board_edge: BOARD_EDGE,
            disc_black: DISC_BLACK,
            disc_white: DISC_WHITE,
            accent: ACCENT,
            hint: HINT,
            last_move: LAST_MOVE,
            disc_stroke: Stroke::new(1.0, Color32::from_rgb(0x2F, 0x2C, 0x27)),
        }
    }

    pub fn high_contrast() -> Self {
        Self {
            paper: Color32::WHITE,
            paper_deep: Color32::from_rgb(0xF0, 0xF0, 0xF0),
            ink: Color32::BLACK,
            ink_muted: Color32::from_rgb(0x33, 0x33, 0x33),
            rule: Color32::from_rgb(0x70, 0x70, 0x70),
            board_light: Color32::from_rgb(0xD8, 0xD8, 0xCC),
            board_dark: Color32::from_rgb(0xA8, 0xA8, 0x96),
            board_edge: Color32::BLACK,
            disc_black: Color32::BLACK,
            disc_white: Color32::WHITE,
            accent: Color32::from_rgb(0x8A, 0x33, 0x00),
            hint: Color32::from_rgb(0x00, 0x50, 0x40),
            last_move: Color32::from_rgb(0xA0, 0x20, 0x00),
            disc_stroke: Stroke::new(2.0, Color32::BLACK),
        }
    }
}

/// Install the palette and spacing.
///
/// `reduced_motion` removes egui's own short transitions so nothing moves
/// unless the reader moves it.
pub fn apply(ctx: &eframe::egui::Context, high_contrast: bool, reduced_motion: bool) {
    let palette = if high_contrast {
        Palette::high_contrast()
    } else {
        Palette::classic()
    };

    ctx.set_theme(eframe::egui::Theme::Light);
    ctx.all_styles_mut(|style| {
        style.visuals = visuals(&palette);
        style.animation_time = if reduced_motion { 0.0 } else { 0.12 };
        style.spacing.item_spacing = eframe::egui::vec2(8.0, 6.0);
        style.spacing.button_padding = eframe::egui::vec2(10.0, 5.0);
        style.spacing.interact_size.y = 24.0;
        texts(style);
    });
}

fn texts(style: &mut Style) {
    style.text_styles = [
        (
            TextStyle::Heading,
            FontId::new(19.0, FontFamily::Proportional),
        ),
        (TextStyle::Body, FontId::new(15.0, FontFamily::Proportional)),
        (
            TextStyle::Monospace,
            FontId::new(14.0, FontFamily::Monospace),
        ),
        (
            TextStyle::Button,
            FontId::new(15.0, FontFamily::Proportional),
        ),
        (
            TextStyle::Small,
            FontId::new(12.5, FontFamily::Proportional),
        ),
    ]
    .into();
}

fn visuals(palette: &Palette) -> Visuals {
    let mut visuals = Visuals::light();
    visuals.override_text_color = Some(palette.ink);
    visuals.panel_fill = palette.paper;
    visuals.window_fill = palette.paper;
    visuals.faint_bg_color = palette.paper_deep;
    visuals.extreme_bg_color = palette.paper_deep;
    visuals.window_stroke = Stroke::new(1.0, palette.rule);
    visuals.hyperlink_color = palette.accent;
    visuals.selection.bg_fill = palette.accent.gamma_multiply(0.35);
    visuals.selection.stroke = Stroke::new(1.0, palette.ink);

    let radius = CornerRadius::same(2);
    let idle = visuals.widgets.noninteractive;
    visuals.widgets.noninteractive = eframe::egui::style::WidgetVisuals {
        bg_fill: palette.paper,
        weak_bg_fill: palette.paper,
        bg_stroke: Stroke::new(1.0, palette.rule),
        corner_radius: radius,
        fg_stroke: Stroke::new(1.0, palette.ink),
        expansion: 0.0,
    };
    visuals.widgets.inactive = eframe::egui::style::WidgetVisuals {
        bg_fill: palette.paper_deep,
        weak_bg_fill: palette.paper_deep,
        bg_stroke: Stroke::new(1.0, palette.rule),
        corner_radius: radius,
        fg_stroke: Stroke::new(1.0, palette.ink),
        expansion: 0.0,
    };
    visuals.widgets.hovered = eframe::egui::style::WidgetVisuals {
        bg_fill: palette.paper_deep,
        weak_bg_fill: palette.paper_deep,
        bg_stroke: Stroke::new(1.0, palette.accent),
        corner_radius: radius,
        fg_stroke: Stroke::new(1.0, palette.ink),
        expansion: 0.5,
    };
    visuals.widgets.active = eframe::egui::style::WidgetVisuals {
        bg_fill: palette.accent.gamma_multiply(0.25),
        weak_bg_fill: palette.accent.gamma_multiply(0.25),
        bg_stroke: Stroke::new(1.5, palette.accent),
        corner_radius: radius,
        fg_stroke: Stroke::new(1.5, palette.ink),
        expansion: 0.5,
    };
    visuals.widgets.open = idle;
    visuals
}

/// WCAG relative luminance of a colour.
fn relative_luminance(color: Color32) -> f32 {
    fn channel(value: u8) -> f32 {
        let value = f32::from(value) / 255.0;
        if value <= 0.040_45 {
            value / 12.92
        } else {
            ((value + 0.055) / 1.055).powf(2.4)
        }
    }
    0.2126 * channel(color.r()) + 0.7152 * channel(color.g()) + 0.0722 * channel(color.b())
}

/// WCAG contrast ratio between two colours, from 1.0 to 21.0.
///
/// Used by the palette tests to keep text and discs readable in both themes.
pub fn contrast_ratio(a: Color32, b: Color32) -> f32 {
    let la = relative_luminance(a);
    let lb = relative_luminance(b);
    let (lighter, darker) = if la >= lb { (la, lb) } else { (lb, la) };
    (lighter + 0.05) / (darker + 0.05)
}
