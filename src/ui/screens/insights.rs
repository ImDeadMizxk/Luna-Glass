use crate::data::calcular_prediccion;
use crate::state::LunaGlassApp;
use crate::theme::{glass_card, Paleta};
use egui::{Pos2, Rect, Rounding, Sense, Ui, Vec2};
use std::collections::HashMap;

pub fn render_insights(ui: &mut Ui, app: &mut LunaGlassApp, pal: &Paleta, _tiempo: f64) {
    let pred = calcular_prediccion(&app.data);

    glass_card(ui, pal, |ui| {
        ui.label(
            egui::RichText::new("Estadísticas e Insights")
                .size(20.0)
                .strong()
                .color(pal.text_primary),
        );
        ui.add_space(2.0);
        ui.label(
            egui::RichText::new("La predicción mejora automáticamente con cada ciclo registrado.")
                .small()
                .color(pal.text_secondary),
        );
    });

    ui.add_space(12.0);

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
                ui.label(
                    egui::RichText::new(format!("{} d", pred.ciclo_promedio_dias))
                        .size(22.0)
                        .strong()
                        .color(pal.accent),
                );
                ui.label(egui::RichText::new("Promedio").small().color(pal.text_muted));
            });
            cols[1].vertical_centered(|ui| {
                ui.label(
                    egui::RichText::new(format!("{} d", mas_corto))
                        .size(22.0)
                        .strong()
                        .color(pal.fertil),
                );
                ui.label(egui::RichText::new("Más corto").small().color(pal.text_muted));
            });
            cols[2].vertical_centered(|ui| {
                ui.label(
                    egui::RichText::new(format!("{} d", mas_largo))
                        .size(22.0)
                        .strong()
                        .color(pal.periodo),
                );
                ui.label(egui::RichText::new("Más largo").small().color(pal.text_muted));
            });
        });
    });

    ui.add_space(12.0);

    // Síntomas más frecuentes con barra visual proporcional
    glass_card(ui, pal, |ui| {
        ui.label(
            egui::RichText::new("Síntomas más frecuentes")
                .size(15.5)
                .strong()
                .color(pal.text_primary),
        );
        ui.add_space(10.0);

        let mut conteo: HashMap<String, usize> = HashMap::new();
        for reg in app.data.registros_diarios.values() {
            for id in &reg.sintomas_ids {
                *conteo.entry(id.clone()).or_insert(0) += 1;
            }
        }

        if conteo.is_empty() {
            ui.label(
                egui::RichText::new("Aún no has registrado síntomas.")
                    .small()
                    .color(pal.text_secondary),
            );
        } else {
            let mut lista: Vec<_> = conteo.into_iter().collect();
            lista.sort_by(|a, b| b.1.cmp(&a.1));
            let max_v = lista.first().map(|(_, v)| *v).unwrap_or(1).max(1) as f32;

            for (id, veces) in lista.into_iter().take(6) {
                let nombre = app
                    .data
                    .catalogo_sintomas
                    .iter()
                    .find(|s| s.id == id)
                    .map(|s| s.nombre.as_str())
                    .unwrap_or(&id);
                let frac = (veces as f32 / max_v).clamp(0.08, 1.0);

                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new(nombre).color(pal.text_primary));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(
                            egui::RichText::new(format!("{}x", veces))
                                .small()
                                .strong()
                                .color(pal.accent),
                        );
                    });
                });

                let (bar_rect, _) =
                    ui.allocate_exact_size(Vec2::new(ui.available_width(), 6.0), Sense::hover());
                let painter = ui.painter();
                painter.rect_filled(bar_rect, Rounding::same(3.0), pal.border);
                let fill_rect = Rect::from_min_max(
                    bar_rect.min,
                    Pos2::new(bar_rect.left() + bar_rect.width() * frac, bar_rect.bottom()),
                );
                painter.rect_filled(fill_rect, Rounding::same(3.0), pal.accent);
                ui.add_space(6.0);
            }
        }
    });

    ui.add_space(12.0);

    // Historial de ciclos
    glass_card(ui, pal, |ui| {
        ui.label(
            egui::RichText::new("Historial de periodos")
                .size(15.5)
                .strong()
                .color(pal.text_primary),
        );
        ui.add_space(8.0);
        if app.data.ciclos.is_empty() {
            ui.label(
                egui::RichText::new("Registra tu primer inicio de periodo en Inicio o Calendario.")
                    .small()
                    .color(pal.text_secondary),
            );
        } else {
            for c in app.data.ciclos.iter().rev().take(10) {
                let fin_txt = c
                    .fin
                    .map(|f| f.format("%d/%m/%Y").to_string())
                    .unwrap_or_else(|| "En curso".to_string());
                ui.horizontal(|ui| {
                    let (dot_rect, _) =
                        ui.allocate_exact_size(Vec2::new(10.0, 10.0), Sense::hover());
                    ui.painter().circle_filled(
                        dot_rect.center(),
                        3.5,
                        if c.fin.is_none() {
                            pal.periodo
                        } else {
                            pal.accent
                        },
                    );
                    ui.label(
                        egui::RichText::new(format!(
                            "{}  →  {}",
                            c.inicio.format("%d/%m/%Y"),
                            fin_txt
                        ))
                        .color(pal.text_primary),
                    );
                });
                ui.add_space(4.0);
            }
        }
    });
}
