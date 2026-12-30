use crate::data::calcular_prediccion;
use crate::state::LunaGlassApp;
use crate::theme::typography::{rich_bold, rich_reg};
use crate::theme::{glass_card, Paleta};
use egui::{Pos2, Rect, Rounding, Sense, Ui, Vec2};
use std::collections::BTreeMap;

pub fn render_insights(ui: &mut Ui, app: &mut LunaGlassApp, pal: &Paleta, _tiempo: f64) {
    let pred = calcular_prediccion(&app.data);

    glass_card(ui, pal, |ui| {
        ui.label(rich_bold("Estadísticas e Insights", 20.0_f32, pal.text_primary));
        ui.add_space(2.0_f32);
        ui.label(rich_reg(
            "La predicción mejora automáticamente con cada ciclo registrado.",
            12.0_f32,
            pal.text_secondary,
        ));
    });

    ui.add_space(12.0_f32);

    glass_card(ui, pal, |ui| {
        let mut ordenados = app.data.ciclos.clone();
        ordenados.sort_by_key(|c| c.inicio);
        let duraciones: Vec<i64> = ordenados
            .windows(2)
            .map(|w| (w[1].inicio - w[0].inicio).num_days())
            .filter(|d| (21..=45).contains(d))
            .collect();

        let mas_corto = duraciones
            .iter()
            .min()
            .copied()
            .unwrap_or(pred.ciclo_promedio_dias);
        let mas_largo = duraciones
            .iter()
            .max()
            .copied()
            .unwrap_or(pred.ciclo_promedio_dias);

        ui.columns(3, |cols| {
            cols[0].vertical_centered(|ui| {
                ui.label(rich_bold(
                    format!("{} d", pred.ciclo_promedio_dias),
                    24.0_f32,
                    pal.accent,
                ));
                ui.label(rich_reg("Promedio", 12.0_f32, pal.text_muted));
            });
            cols[1].vertical_centered(|ui| {
                ui.label(rich_bold(format!("{} d", mas_corto), 24.0_f32, pal.fertil));
                ui.label(rich_reg("Más corto", 12.0_f32, pal.text_muted));
            });
            cols[2].vertical_centered(|ui| {
                ui.label(rich_bold(format!("{} d", mas_largo), 24.0_f32, pal.periodo));
                ui.label(rich_reg("Más largo", 12.0_f32, pal.text_muted));
            });
        });
    });

    ui.add_space(12.0_f32);

    // Síntomas más frecuentes con orden 100% estable (sin HashMap aleatorio)
    glass_card(ui, pal, |ui| {
        ui.label(rich_bold(
            "Síntomas más frecuentes",
            16.0_f32,
            pal.text_primary,
        ));
        ui.add_space(10.0_f32);

        let mut conteo: BTreeMap<String, usize> = BTreeMap::new();
        for reg in app.data.registros_diarios.values() {
            for id in &reg.sintomas_ids {
                *conteo.entry(id.clone()).or_insert(0) += 1;
            }
        }

        if conteo.is_empty() {
            ui.label(rich_reg(
                "Aún no has registrado síntomas.",
                12.0_f32,
                pal.text_secondary,
            ));
        } else {
            let mut lista: Vec<(String, String, usize)> = conteo
                .into_iter()
                .map(|(id, veces)| {
                    let nombre = app
                        .data
                        .catalogo_sintomas
                        .iter()
                        .find(|s| s.id == id)
                        .map(|s| s.nombre.clone())
                        .unwrap_or_else(|| id.clone());
                    (id, nombre, veces)
                })
                .collect();

            lista.sort_by(|a, b| {
                b.2.cmp(&a.2)
                    .then_with(|| a.1.to_lowercase().cmp(&b.1.to_lowercase()))
                    .then_with(|| a.0.cmp(&b.0))
            });

            let max_v = lista.first().map(|(_, _, v)| *v).unwrap_or(1).max(1) as f32;

            for (_id, nombre, veces) in lista.into_iter().take(6) {
                let frac = (veces as f32 / max_v).clamp(0.08_f32, 1.0_f32);

                ui.horizontal(|ui| {
                    ui.label(rich_reg(&nombre, 14.0_f32, pal.text_primary));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(rich_bold(format!("{}x", veces), 12.0_f32, pal.accent));
                    });
                });

                let (bar_rect, _) = ui.allocate_exact_size(
                    Vec2::new(ui.available_width(), 8.0_f32),
                    Sense::hover(),
                );
                let painter = ui.painter();
                painter.rect_filled(bar_rect, Rounding::same(4.0_f32), pal.border);
                let fill_rect = Rect::from_min_max(
                    bar_rect.min,
                    Pos2::new(bar_rect.left() + bar_rect.width() * frac, bar_rect.bottom()),
                );
                painter.rect_filled(fill_rect, Rounding::same(4.0_f32), pal.accent);
                ui.add_space(8.0_f32);
            }
        }
    });

    ui.add_space(12.0_f32);

    // Historial de periodos ordenado de forma estable por fecha descendente
    glass_card(ui, pal, |ui| {
        ui.label(rich_bold("Historial de periodos", 16.0_f32, pal.text_primary));
        ui.add_space(8.0_f32);
        if app.data.ciclos.is_empty() {
            ui.label(rich_reg(
                "Registra tu primer periodo añadiendo flujo en Síntomas.",
                12.0_f32,
                pal.text_secondary,
            ));
        } else {
            let mut historial = app.data.ciclos.clone();
            historial.sort_by(|a, b| b.inicio.cmp(&a.inicio));
            for c in historial.into_iter().take(10) {
                let fin_txt = c
                    .fin
                    .map(|f| f.format("%d/%m/%Y").to_string())
                    .unwrap_or_else(|| "En curso".to_string());
                ui.horizontal(|ui| {
                    let (dot_rect, _) =
                        ui.allocate_exact_size(Vec2::new(10.0_f32, 10.0_f32), Sense::hover());
                    ui.painter().circle_filled(
                        dot_rect.center(),
                        3.8_f32,
                        if c.fin.is_none() {
                            pal.periodo
                        } else {
                            pal.accent
                        },
                    );
                    ui.label(rich_reg(
                        format!("{}  →  {}", c.inicio.format("%d/%m/%Y"), fin_txt),
                        14.0_f32,
                        pal.text_primary,
                    ));
                });
                ui.add_space(4.0_f32);
            }
        }
    });
}
