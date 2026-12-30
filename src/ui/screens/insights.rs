use crate::data::calcular_prediccion;
use crate::state::LunaGlassApp;
use crate::theme::{glass_card, Paleta};
use egui::Ui;
use std::collections::HashMap;

pub fn render_insights(ui: &mut Ui, app: &mut LunaGlassApp, pal: &Paleta, _tiempo: f64) {
    let pred = calcular_prediccion(&app.data);

    glass_card(ui, pal, |ui| {
        ui.label(
            egui::RichText::new("Estadísticas e Insights")
                .size(19.0)
                .strong()
                .color(pal.text_primary),
        );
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

        let mas_corto = duraciones.iter().min().copied().unwrap_or(pred.ciclo_promedio_dias);
        let mas_largo = duraciones.iter().max().copied().unwrap_or(pred.ciclo_promedio_dias);

        ui.columns(3, |cols| {
            cols[0].vertical_centered(|ui| {
                ui.label(
                    egui::RichText::new(format!("{} d", pred.ciclo_promedio_dias))
                        .size(20.0)
                        .strong()
                        .color(pal.accent),
                );
                ui.label(egui::RichText::new("Promedio").small().color(pal.text_muted));
            });
            cols[1].vertical_centered(|ui| {
                ui.label(
                    egui::RichText::new(format!("{} d", mas_corto))
                        .size(20.0)
                        .strong()
                        .color(pal.fertil),
                );
                ui.label(egui::RichText::new("Más corto").small().color(pal.text_muted));
            });
            cols[2].vertical_centered(|ui| {
                ui.label(
                    egui::RichText::new(format!("{} d", mas_largo))
                        .size(20.0)
                        .strong()
                        .color(pal.periodo),
                );
                ui.label(egui::RichText::new("Más largo").small().color(pal.text_muted));
            });
        });
    });

    ui.add_space(12.0);

    // Síntomas más frecuentes
    glass_card(ui, pal, |ui| {
        ui.label(
            egui::RichText::new("Síntomas más frecuentes")
                .strong()
                .color(pal.text_primary),
        );
        ui.add_space(8.0);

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
            for (id, veces) in lista.into_iter().take(6) {
                let nombre = app
                    .data
                    .catalogo_sintomas
                    .iter()
                    .find(|s| s.id == id)
                    .map(|s| s.nombre.as_str())
                    .unwrap_or(&id);
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new(nombre).color(pal.text_primary));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(
                            egui::RichText::new(format!("{} vez/veces", veces))
                                .small()
                                .color(pal.accent),
                        );
                    });
                });
            }
        }
    });

    ui.add_space(12.0);

    // Historial de ciclos
    glass_card(ui, pal, |ui| {
        ui.label(
            egui::RichText::new("Historial de periodos")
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
                ui.label(
                    egui::RichText::new(format!("{}  ->  {}", c.inicio.format("%d/%m/%Y"), fin_txt))
                        .color(pal.text_primary),
                );
            }
        }
    });
}
