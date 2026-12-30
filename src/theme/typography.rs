use crate::models::FuenteApp;
use egui::{Context, FontFamily, FontId, TextStyle};
use std::collections::BTreeMap;

pub fn familia_por_fuente(fuente: FuenteApp) -> FontFamily {
    match fuente {
        FuenteApp::MonoLimpia => FontFamily::Monospace,
        _ => FontFamily::Proportional,
    }
}

/// Ajusta el factor visual según el estilo de fuente elegido para darle personalidad distinta.
pub fn factor_fuente(fuente: FuenteApp) -> f32 {
    match fuente {
        FuenteApp::ModernaSans => 1.0,
        FuenteApp::Redondeada => 1.03,
        FuenteApp::EditorialSerif => 0.98,
        FuenteApp::MonoLimpia => 0.93,
    }
}

pub fn aplicar_tipografia(ctx: &Context, fuente: FuenteApp, escala_texto: f32) {
    let e = escala_texto.clamp(0.8, 1.35) * factor_fuente(fuente);
    let fam = familia_por_fuente(fuente);

    let mut styles = BTreeMap::new();
    styles.insert(TextStyle::Heading, FontId::new(22.0 * e, fam.clone()));
    styles.insert(TextStyle::Body, FontId::new(14.5 * e, fam.clone()));
    styles.insert(TextStyle::Button, FontId::new(14.0 * e, fam.clone()));
    styles.insert(TextStyle::Monospace, FontId::new(13.0 * e, FontFamily::Monospace));
    styles.insert(TextStyle::Small, FontId::new(12.0 * e, fam));

    ctx.style_mut(|style| {
        style.text_styles = styles;
    });
}
