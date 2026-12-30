use crate::models::FuenteApp;
use egui::{Context, FontData, FontDefinitions, FontFamily, FontId, FontTweak, TextStyle};
use std::collections::BTreeMap;

/// Carga la fuente Roboto nativa de Android con ajuste de línea (`FontTweak`)
/// para evitar recortes en tildes, descendentes y botones.
pub fn inicializar_fuentes(ctx: &Context) {
    let mut fonts = FontDefinitions::default();

    #[cfg(target_os = "android")]
    {
        let rutas = [
            "/system/fonts/Roboto-Regular.ttf",
            "/system/fonts/NotoSans-Regular.ttf",
        ];
        for ruta in rutas {
            if let Ok(bytes) = std::fs::read(ruta) {
                let mut data = FontData::from_owned(bytes);
                // Compensa la métrica vertical de Roboto/Noto en egui móvil
                data.tweak = FontTweak {
                    scale: 1.0,
                    y_offset_factor: 0.04,
                    y_offset: 0.0,
                    baseline_offset_factor: 0.0,
                };
                fonts.font_data.insert("android_sans".to_owned(), data);
                fonts
                    .families
                    .entry(FontFamily::Proportional)
                    .or_default()
                    .insert(0, "android_sans".to_owned());
                break;
            }
        }
    }

    ctx.set_fonts(fonts);
}

pub fn familia_por_fuente(fuente: FuenteApp) -> FontFamily {
    match fuente {
        FuenteApp::MonoLimpia => FontFamily::Monospace,
        _ => FontFamily::Proportional,
    }
}

pub fn factor_fuente(fuente: FuenteApp) -> f32 {
    match fuente {
        FuenteApp::ModernaSans => 1.0,
        FuenteApp::Redondeada => 1.03,
        FuenteApp::EditorialSerif => 0.98,
        FuenteApp::MonoLimpia => 0.93,
    }
}

pub fn aplicar_tipografia(ctx: &Context, fuente: FuenteApp, escala_texto: f32) {
    let e = escala_texto.clamp(0.82, 1.32) * factor_fuente(fuente);
    let fam = familia_por_fuente(fuente);

    let mut styles = BTreeMap::new();
    styles.insert(TextStyle::Heading, FontId::new(22.0 * e, fam.clone()));
    styles.insert(TextStyle::Body, FontId::new(14.5 * e, fam.clone()));
    styles.insert(TextStyle::Button, FontId::new(14.0 * e, fam.clone()));
    styles.insert(
        TextStyle::Monospace,
        FontId::new(13.0 * e, FontFamily::Monospace),
    );
    styles.insert(TextStyle::Small, FontId::new(12.2 * e, fam));

    ctx.style_mut(|style| {
        style.text_styles = styles;
        style.spacing.item_spacing = egui::vec2(8.0, 8.0);
        style.spacing.button_padding = egui::vec2(14.0, 9.0);
        style.spacing.interact_size.y = 32.0;
        style.visuals.clip_rect_margin = 4.0;
    });
}
