use crate::models::FuenteApp;
use egui::{Color32, Context, FontData, FontDefinitions, FontFamily, FontId, Pos2, TextStyle};
use std::collections::BTreeMap;

const ROBOTO_REGULAR: &[u8] = include_bytes!("../fonts/Roboto-Regular.ttf");
const ROBOTO_BOLD: &[u8] = include_bytes!("../fonts/Roboto-Bold.ttf");

const FAM_BOLD: &str = "roboto_bold";

#[inline]
pub fn snap_font_pt(size: f32) -> f32 {
    let s = size.clamp(11.0, 52.0);
    if s <= 11.5 {
        11.0
    } else if s <= 12.8 {
        12.0
    } else if s <= 14.8 {
        14.0
    } else if s <= 17.5 {
        16.0
    } else if s <= 21.5 {
        20.0
    } else if s <= 26.0 {
        24.0
    } else if s <= 34.0 {
        28.0
    } else {
        48.0
    }
}

#[inline]
pub fn snap_pos(painter: &egui::Painter, pos: Pos2) -> Pos2 {
    let ppp = painter.ctx().pixels_per_point().max(1.0);
    egui::pos2((pos.x * ppp).round() / ppp, (pos.y * ppp).round() / ppp)
}

pub fn inicializar_fuentes(ctx: &Context) {
    let mut fonts = FontDefinitions::empty();

    fonts.font_data.insert(
        "roboto_regular".to_owned(),
        FontData::from_static(ROBOTO_REGULAR),
    );
    fonts
        .font_data
        .insert(FAM_BOLD.to_owned(), FontData::from_static(ROBOTO_BOLD));

    fonts
        .families
        .insert(FontFamily::Proportional, vec!["roboto_regular".to_owned()]);
    fonts
        .families
        .insert(FontFamily::Monospace, vec!["roboto_regular".to_owned()]);
    fonts.families.insert(
        FontFamily::Name(FAM_BOLD.into()),
        vec![FAM_BOLD.to_owned(), "roboto_regular".to_owned()],
    );

    ctx.set_fonts(fonts);
}

#[inline]
pub fn font_reg(size: f32) -> FontId {
    FontId::new(snap_font_pt(size), FontFamily::Proportional)
}

#[inline]
pub fn font_bold(size: f32) -> FontId {
    FontId::new(snap_font_pt(size), FontFamily::Name(FAM_BOLD.into()))
}

#[inline]
pub fn rich_reg(text: impl Into<String>, size: f32, color: Color32) -> egui::RichText {
    egui::RichText::new(text).font(font_reg(size)).color(color)
}

#[inline]
pub fn rich_bold(text: impl Into<String>, size: f32, color: Color32) -> egui::RichText {
    egui::RichText::new(text).font(font_bold(size)).color(color)
}

pub fn factor_fuente(fuente: FuenteApp) -> f32 {
    match fuente {
        FuenteApp::ModernaSans => 1.0,
        FuenteApp::Redondeada => 1.03,
        FuenteApp::EditorialSerif => 0.98,
        FuenteApp::MonoLimpia => 0.95,
    }
}

pub fn aplicar_tipografia(ctx: &Context, fuente: FuenteApp, escala_texto: f32) {
    let e = escala_texto.clamp(0.88, 1.24) * factor_fuente(fuente);

    let mut styles = BTreeMap::new();
    styles.insert(TextStyle::Heading, font_bold(24.0 * e));
    styles.insert(TextStyle::Body, font_reg(14.0 * e));
    styles.insert(TextStyle::Button, font_reg(13.5 * e));
    styles.insert(TextStyle::Monospace, font_reg(12.5 * e));
    styles.insert(TextStyle::Small, font_reg(11.5 * e));

    ctx.style_mut(|style| {
        style.text_styles = styles;
        style.spacing.scroll.floating = true;
        style.spacing.scroll.bar_width = 3.0;
        style.spacing.scroll.bar_inner_margin = 2.0;
        style.spacing.item_spacing = egui::vec2(8.0, 8.0);
        style.spacing.button_padding = egui::vec2(14.0, 9.0);
        style.spacing.interact_size.y = 34.0;
    });
}
