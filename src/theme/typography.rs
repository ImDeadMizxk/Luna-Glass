use crate::models::FuenteApp;
use egui::{Color32, Context, FontData, FontDefinitions, FontFamily, FontId, Pos2, TextStyle};
use std::collections::BTreeMap;

const ROBOTO_REGULAR: &[u8] = include_bytes!("../fonts/Roboto-Regular.ttf");
const ROBOTO_BOLD: &[u8] = include_bytes!("../fonts/Roboto-Bold.ttf");

const FAM_BOLD: &str = "roboto_bold";

/// Únicamente tamaños pares para que siempre coincidan con píxeles físicos enteros.
#[inline]
pub fn snap_font_pt(size: f32) -> f32 {
    let s = size.clamp(12.0_f32, 52.0_f32);
    if s <= 13.0_f32 {
        12.0_f32
    } else if s <= 15.0_f32 {
        14.0_f32
    } else if s <= 17.0_f32 {
        16.0_f32
    } else if s <= 19.0_f32 {
        18.0_f32
    } else if s <= 21.0_f32 {
        20.0_f32
    } else if s <= 23.0_f32 {
        22.0_f32
    } else if s <= 26.0_f32 {
        24.0_f32
    } else if s <= 34.0_f32 {
        28.0_f32
    } else {
        48.0_f32
    }
}

#[inline]
pub fn snap_pos(painter: &egui::Painter, pos: Pos2) -> Pos2 {
    let ppp = painter.ctx().pixels_per_point().max(1.0_f32);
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

pub fn aplicar_tipografia(ctx: &Context, _fuente: FuenteApp, escala_texto: f32) {
    let e = escala_texto.clamp(0.88_f32, 1.24_f32);

    let mut styles = BTreeMap::new();
    styles.insert(TextStyle::Heading, font_bold(24.0_f32 * e));
    styles.insert(TextStyle::Body, font_reg(14.0_f32 * e));
    styles.insert(TextStyle::Button, font_reg(14.0_f32 * e));
    styles.insert(TextStyle::Monospace, font_reg(12.0_f32 * e));
    styles.insert(TextStyle::Small, font_reg(12.0_f32 * e));

    ctx.style_mut(|style| {
        style.text_styles = styles;
        style.spacing.scroll.floating = true;
        style.spacing.scroll.bar_width = 3.0_f32;
        style.spacing.scroll.bar_inner_margin = 2.0_f32;
        style.spacing.item_spacing = egui::vec2(8.0_f32, 8.0_f32);
        style.spacing.button_padding = egui::vec2(14.0_f32, 10.0_f32);
        style.spacing.interact_size.y = 38.0_f32;
    });
}
