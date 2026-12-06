//! Light and dark palettes. Interface code asks for colours through these
//! functions, so switching theme repaints everything with no restart. Most
//! UI greys are authored once for the dark theme and translated by
//! `ui_rgb`; surfaces with a specific role have explicit values.

use eframe::egui::{
    self, Color32, CornerRadius, FontFamily, FontId, Stroke, TextStyle, Theme, ThemePreference,
    Visuals,
};
use std::sync::atomic::{AtomicU8, Ordering};

/// 0 is dark, 1 is light.
static STYLE: AtomicU8 = AtomicU8::new(0);
/// The surfaces of one light style. Generic greys are mapped relative to
/// `toolbar`, and `tint` warms or cools every mapped grey slightly.
struct LightPalette {
    toolbar: [u8; 3],
    strip: [u8; 3],
    canvas: [u8; 3],
    sidebar: [u8; 3],
    address: [u8; 3],
    panel: [u8; 3],
    field: [u8; 3],
    tint: [i16; 3],
}

const LIGHT_STYLES: [LightPalette; 1] = [
    // Firefox's light PDF viewer: a near-white toolbar over a soft grey
    // canvas, white fields with thin grey outlines, a faint cool cast.
    LightPalette {
        toolbar: [250, 250, 252],
        strip: [235, 235, 240],
        canvas: [225, 225, 230],
        sidebar: [244, 244, 247],
        address: [237, 237, 242],
        panel: [252, 252, 253],
        field: [255, 255, 255],
        tint: [-1, -1, 3],
    },
];

pub fn is_light() -> bool {
    style() != 0
}

/// 0 for dark, 1 for light.
pub fn style() -> u8 {
    STYLE.load(Ordering::Relaxed)
}

fn light_palette() -> Option<&'static LightPalette> {
    LIGHT_STYLES.get(usize::from(style()).checked_sub(1)?)
}

fn rgb(channels: [u8; 3]) -> Color32 {
    Color32::from_rgb(channels[0], channels[1], channels[2])
}

/// `dark` is the final dark-theme colour; `light` derives the light one.
fn pick(dark: Color32, light: impl Fn(&LightPalette) -> Color32) -> Color32 {
    light_palette().map_or(dark, light)
}

/// The dark theme, modelled on Edge's PDF viewer: neutral greys with no
/// tint, a toolbar (#3a3a3a) lighter than the canvas (#323232) it sits
/// over, and a darker tab strip. Interface greys are authored as levels
/// around a toolbar of 43; this maps each onto that palette, stepping
/// hovers and raised fills up clearly. Real colours pass through.
fn dark_map(color: Color32) -> Color32 {
    let [r, g, b, a] = color.to_array();
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    if max - min > 16 {
        return color;
    }
    let level = (f32::from(r) + f32::from(g) + f32::from(b)) / 3.0;
    let mapped = if level <= 110.0 {
        if level >= 43.0 {
            58.0 + (level - 43.0) * 1.3
        } else {
            58.0 - (43.0 - level)
        }
    } else {
        level + (255.0 - level) * 0.3
    };
    let channel = |value: u8| (mapped + f32::from(value) - level).clamp(0.0, 255.0) as u8;
    Color32::from_rgba_unmultiplied(channel(r), channel(g), channel(b), a)
}

/// Where a dark-theme grey level lands in the light theme. Surfaces sit
/// around the toolbar's level (43 dark, 250 light) and move darker the
/// further they were from it, so hover and pressed states still read as
/// changes; text-range greys (above 110) invert to dark text.
fn light_level(level: u8, top: f32) -> u8 {
    let level = f32::from(level);
    let light = if level <= 110.0 {
        // A steeper step than one-to-one keeps hover fills, pills and
        // dividers visibly distinct from the surface they sit on.
        (top - (level - 43.0).abs() * 1.6).max(160.0)
    } else {
        280.0 - 1.05 * level
    };
    light.clamp(18.0, 255.0) as u8
}

/// A colour authored for the dark theme, adapted to the current theme:
/// near-greys (including faintly tinted ones) are remapped, real colours
/// pass through unchanged.
pub fn adapt(color: Color32) -> Color32 {
    let Some(palette) = light_palette() else {
        return dark_map(color);
    };
    let [r, g, b, a] = color.to_array();
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    if max - min > 16 {
        return color;
    }
    let average = ((u16::from(r) + u16::from(g) + u16::from(b)) / 3) as i16;
    let top = f32::from(palette.toolbar[1]);
    let level = i16::from(light_level(average as u8, top));
    // Only surfaces take the style's warmth; dark text stays neutral.
    let tinted = level > 150;
    let shift = |channel: u8, index: usize| {
        let tint = if tinted { palette.tint[index] } else { 0 };
        (level + i16::from(channel) - average + tint).clamp(0, 255) as u8
    };
    Color32::from_rgba_unmultiplied(shift(r, 0), shift(g, 1), shift(b, 2), a)
}

pub fn ui_rgb(r: u8, g: u8, b: u8) -> Color32 {
    adapt(Color32::from_rgb(r, g, b))
}

pub fn sidebar_bg() -> Color32 {
    pick(Color32::from_gray(44), |palette| rgb(palette.sidebar))
}

pub fn canvas_bg() -> Color32 {
    // Mid grey rather than near-black: pages sit on it without glare.
    pick(Color32::from_gray(50), |palette| rgb(palette.canvas))
}

pub fn tab_strip_bg() -> Color32 {
    pick(Color32::from_gray(36), |palette| rgb(palette.strip))
}

pub fn toolbar_bg() -> Color32 {
    pick(Color32::from_gray(58), |palette| rgb(palette.toolbar))
}

pub fn address_bg() -> Color32 {
    pick(Color32::from_gray(46), |palette| rgb(palette.address))
}

pub fn panel_bg() -> Color32 {
    pick(Color32::from_gray(46), |palette| rgb(palette.panel))
}

/// Neutral fill for a selected sidebar row.
pub fn accent() -> Color32 {
    pick(Color32::from_gray(140), |_| Color32::from_gray(150))
}

/// The one colour that marks what is active: selected tool, focus, primary
/// buttons.
pub fn accent_blue() -> Color32 {
    // Fluent's dark-theme blue; Firefox's blue in light mode.
    pick(Color32::from_rgb(71, 158, 245), |_| Color32::from_rgb(0, 97, 224))
}

pub fn accent_blue_text() -> Color32 {
    pick(Color32::from_rgb(98, 171, 245), |_| Color32::from_rgb(0, 84, 196))
}

/// Indent guide lines in the project tree.
pub fn tree_guide() -> Color32 {
    pick(Color32::from_gray(78), |_| Color32::from_rgb(212, 212, 220))
}

/// Text on an accent fill: near-black on the light dark-theme blue (as on
/// Windows 11 accent buttons), white on the deeper light-theme blue.
pub fn on_accent() -> Color32 {
    pick(Color32::from_gray(12), |_| Color32::WHITE)
}

/// Outlines of cards and fields that sit on the canvas or a panel.
pub fn border() -> Color32 {
    pick(Color32::from_gray(80), |_| Color32::from_rgb(207, 207, 216))
}

/// The hairline under the toolbar and between chrome regions.
pub fn chrome_line() -> Color32 {
    pick(Color32::from_gray(32), |_| Color32::from_rgb(214, 214, 221))
}

/// Hover fill for cards and list rows.
pub fn hover_bg() -> Color32 {
    pick(Color32::from_gray(66), |_| Color32::from_rgb(240, 240, 244))
}

/// Raised cards and text fields: the brightest surface of a style.
pub fn field_bg() -> Color32 {
    pick(Color32::from_gray(57), |palette| rgb(palette.field))
}

pub fn muted() -> Color32 {
    pick(Color32::from_gray(178), |_| Color32::from_rgb(91, 91, 102))
}

/// Text on a selected or emphasised row: white on dark, near-black on light.
pub fn strong_text() -> Color32 {
    pick(Color32::WHITE, |_| Color32::from_rgb(21, 20, 26))
}

pub fn success_text() -> Color32 {
    pick(Color32::from_rgb(120, 200, 140), |_| {
        Color32::from_rgb(22, 128, 61)
    })
}

pub fn error_text() -> Color32 {
    pick(Color32::from_rgb(235, 120, 110), |_| {
        Color32::from_rgb(190, 40, 30)
    })
}

pub fn warning_text() -> Color32 {
    pick(Color32::from_rgb(255, 196, 92), |_| {
        Color32::from_rgb(166, 98, 0)
    })
}

/// Switch palettes and restyle egui's own widgets to match.
pub fn apply(ctx: &egui::Context, palette_style: u8) {
    STYLE.store(
        palette_style.min(LIGHT_STYLES.len() as u8),
        Ordering::Relaxed,
    );
    let light = is_light();
    let theme = if light { Theme::Light } else { Theme::Dark };
    ctx.set_theme(if light {
        ThemePreference::Light
    } else {
        ThemePreference::Dark
    });
    let mut style = (*ctx.style_of(theme)).clone();
    style.spacing.item_spacing = egui::vec2(6.0, 6.0);
    style.spacing.button_padding = egui::vec2(10.0, 6.0);
    style.spacing.menu_margin = egui::Margin::same(6);
    style.visuals = if light {
        Visuals::light()
    } else {
        Visuals::dark()
    };
    let gray = |level: u8| adapt(Color32::from_gray(level));
    style.visuals.panel_fill = panel_bg();
    style.visuals.window_fill = panel_bg();
    style.visuals.extreme_bg_color = pick(Color32::from_gray(34), |palette| rgb(palette.field));
    style.visuals.faint_bg_color = gray(42);
    style.visuals.selection.bg_fill = accent_blue().gamma_multiply(if light { 0.25 } else { 0.45 });
    style.visuals.selection.stroke = Stroke::new(1.0, accent_blue());
    style.visuals.hyperlink_color = accent_blue_text();
    // One shape language: 6 px controls, 8 px menus, 10 px windows.
    style.visuals.window_corner_radius = CornerRadius::same(10);
    style.visuals.menu_corner_radius = CornerRadius::same(8);
    for widget in [
        &mut style.visuals.widgets.noninteractive,
        &mut style.visuals.widgets.inactive,
        &mut style.visuals.widgets.hovered,
        &mut style.visuals.widgets.active,
        &mut style.visuals.widgets.open,
    ] {
        widget.corner_radius = CornerRadius::same(6);
        widget.expansion = 0.0;
    }
    let shadow = egui::Shadow {
        offset: [0, 4],
        blur: 18,
        spread: 0,
        color: Color32::from_black_alpha(if light { 32 } else { 90 }),
    };
    style.visuals.popup_shadow = shadow;
    style.visuals.window_shadow = shadow;
    style.visuals.widgets.inactive.bg_fill = gray(42);
    style.visuals.widgets.inactive.weak_bg_fill = gray(36);
    // Flat controls: a soft fill, no outline, as in Edge and Firefox.
    style.visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, gray(46));
    style.visuals.widgets.hovered.bg_fill = gray(51);
    style.visuals.widgets.hovered.weak_bg_fill = gray(47);
    style.visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, gray(58));
    style.visuals.widgets.active.bg_fill = gray(61);
    style.visuals.widgets.active.bg_stroke = Stroke::new(1.0, gray(64));
    if light {
        style.visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, gray(60));
        style.visuals.widgets.noninteractive.fg_stroke.color = Color32::from_gray(40);
        style.visuals.widgets.inactive.fg_stroke.color = Color32::from_gray(30);
        style.visuals.widgets.hovered.fg_stroke.color = Color32::from_gray(10);
    } else {
        // egui's dark default renders plain labels at grey 140, too dim on
        // these mid-grey surfaces; Edge's text is near white.
        style.visuals.widgets.noninteractive.fg_stroke.color = Color32::from_gray(218);
        style.visuals.widgets.inactive.fg_stroke.color = Color32::from_gray(226);
        style.visuals.widgets.hovered.fg_stroke.color = Color32::from_gray(244);
    }
    style.scroll_animation =
        egui::style::ScrollAnimation::new(1_900.0, egui::Rangef::new(0.06, 0.18));
    style.text_styles.insert(
        TextStyle::Heading,
        FontId::new(20.0, FontFamily::Proportional),
    );
    style
        .text_styles
        .insert(TextStyle::Body, FontId::new(14.0, FontFamily::Proportional));
    // egui's 10 pt default for small text is hard to read in hints and labels.
    style.text_styles.insert(
        TextStyle::Small,
        FontId::new(11.5, FontFamily::Proportional),
    );
    ctx.set_style_of(theme, style);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn light_mapping_keeps_surfaces_light_and_text_dark() {
        // Toolbar, hover, and divider greys stay light and get darker in step.
        assert_eq!(light_level(43, 238.0), 238);
        assert!(light_level(54, 238.0) < light_level(43, 238.0));
        assert!(light_level(70, 238.0) < light_level(54, 238.0));
        // Text greys become dark text, brighter text darker.
        assert!(light_level(240, 238.0) < 40);
        assert!(light_level(200, 238.0) < light_level(170, 238.0));
    }
}
