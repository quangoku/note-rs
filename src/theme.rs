//! Colours, fonts and egui visuals, taken from the design's spec board.

use std::path::PathBuf;
use std::sync::Arc;

use egui::{Color32, FontData, FontDefinitions, FontFamily, FontId};

use crate::model::PaperColor;

pub const INK: Color32 = Color32::from_rgb(0x2B, 0x2A, 0x27);
pub const INK_HOVER: Color32 = Color32::from_rgb(0x44, 0x42, 0x3D);
pub const INK_MUTED: Color32 = Color32::from_rgb(0x4F, 0x4B, 0x44);
pub const PLACEHOLDER: Color32 = Color32::from_rgb(0x6B, 0x65, 0x59);
pub const ON_INK: Color32 = Color32::WHITE;

pub const BAR_FILL: Color32 = Color32::from_rgb(0xFA, 0xF9, 0xF6);
pub const BAR_DIVIDER: Color32 = Color32::from_rgb(0xDC, 0xD8, 0xCF);
pub const BAR_HOVER: Color32 = Color32::from_rgb(0xEC, 0xE9, 0xE2);
pub const BAR_ACTIVE: Color32 = Color32::from_rgb(0xE4, 0xE0, 0xD7);
pub const BAR_LABEL: Color32 = Color32::from_rgb(0x5F, 0x5B, 0x53);

/// Colours of one paper: the sheet and its magnet.
#[derive(Debug, Clone, Copy)]
pub struct Paper {
    pub fill: Color32,
    pub magnet: Color32,
}

pub fn paper(color: PaperColor) -> Paper {
    let (fill, magnet) = match color {
        PaperColor::Yellow => (0xFFE58A, 0xE5484D),
        PaperColor::Pink => (0xFFC9D6, 0x3E63DD),
        PaperColor::Mint => (0xBDEBD0, 0xD9560B),
        PaperColor::Blue => (0xC3DEFF, 0xE5484D),
        PaperColor::Orange => (0xFFD3A8, 0x2F9C64),
    };
    Paper {
        fill: hex(fill),
        magnet: hex(magnet),
    }
}

const fn hex(rgb: u32) -> Color32 {
    Color32::from_rgb((rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8)
}

// ---------------------------------------------------------------------------
// Fonts

const HAND_FAMILY: &str = "hand";
const BOLD_FAMILY: &str = "ui-bold";

/// Handwritten font for note text.
pub fn hand(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(HAND_FAMILY.into()))
}

/// Regular UI font.
pub fn ui(size: f32) -> FontId {
    FontId::proportional(size)
}

/// Semi-bold UI font for the primary button.
pub fn ui_bold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(BOLD_FAMILY.into()))
}

/// Installs fonts and light visuals on the context.
pub fn install(ctx: &egui::Context) {
    ctx.set_fonts(font_definitions());
    ctx.set_visuals(visuals());
}

/// System fonts that cover Vietnamese. Missing files fall back to egui's
/// built-in fonts, so the app still runs on other systems.
struct SystemFonts {
    ui: Option<&'static str>,
    ui_bold: Option<&'static str>,
    hand: Option<&'static str>,
}

#[cfg(windows)]
const SYSTEM_FONTS: SystemFonts = SystemFonts {
    ui: Some("segoeui.ttf"),
    ui_bold: Some("segoeuib.ttf"),
    hand: Some("segoepr.ttf"),
};

#[cfg(not(windows))]
const SYSTEM_FONTS: SystemFonts = SystemFonts {
    ui: None,
    ui_bold: None,
    hand: None,
};

fn font_definitions() -> FontDefinitions {
    let mut fonts = FontDefinitions::default();
    let fallback = fonts
        .families
        .get(&FontFamily::Proportional)
        .cloned()
        .unwrap_or_default();

    let mut load = |key: &str, file: Option<&str>| -> Option<String> {
        let bytes = std::fs::read(system_font_dir()?.join(file?))
            .inspect_err(|err| log::warn!("font {key} not loaded: {err}"))
            .ok()?;
        fonts
            .font_data
            .insert(key.to_owned(), Arc::new(FontData::from_owned(bytes)));
        Some(key.to_owned())
    };
    let ui = load("system-ui", SYSTEM_FONTS.ui);
    let ui_bold = load("system-ui-bold", SYSTEM_FONTS.ui_bold);
    let hand = load("system-hand", SYSTEM_FONTS.hand);

    let with_fallback = |first: Option<String>| -> Vec<String> {
        first.into_iter().chain(fallback.iter().cloned()).collect()
    };
    fonts
        .families
        .insert(FontFamily::Proportional, with_fallback(ui.clone()));
    fonts.families.insert(
        FontFamily::Name(BOLD_FAMILY.into()),
        with_fallback(ui_bold.or(ui)),
    );
    fonts
        .families
        .insert(FontFamily::Name(HAND_FAMILY.into()), with_fallback(hand));
    fonts
}

fn system_font_dir() -> Option<PathBuf> {
    std::env::var_os("WINDIR").map(|dir| PathBuf::from(dir).join("Fonts"))
}

fn visuals() -> egui::Visuals {
    let mut visuals = egui::Visuals::light();
    visuals.override_text_color = Some(INK);
    visuals.text_cursor.stroke = egui::Stroke::new(2.0, INK);
    visuals.selection.bg_fill = Color32::from_rgba_unmultiplied(0x3E, 0x63, 0xDD, 70);
    visuals.selection.stroke = egui::Stroke::new(1.0, INK);
    visuals
}
