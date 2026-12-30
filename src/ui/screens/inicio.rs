use crate::data::calcular_prediccion;
use crate::models::Tab;
use crate::state::LunaGlassApp;
use crate::theme::{
    avatar_tone, boton_primario, boton_secundario, glass_card, pintar_anillo_ciclo, Paleta,
};
use chrono::Local;
use egui::{Align2, Color32, FontId, Sense, Stroke, Ui, Vec2};

pub fn render_inicio(ui: &mut Ui, app: &mut LunaGlassApp, pal: &Paleta, tiempo: f64) {
    let hoy = Local::now().date_naive();
    let pred = calcular_prediccion(&app.data);

    // Encabezado ampliado (avatar 62x62 / radio 29, saludo 24.0, fecha 13.5)
    ui.horizontal(|ui| {
        let (rect, resp) = ui.allocate_exact_size(Vec2::splat(62.0), Sense::click());
        if resp.clicked() {
            app.modal_recorte = true;
        }
        let center = rect.center();
        let aro = avatar_tone(app.data.ajustes.avatar_aro_idx);
        ui.painter().circle_stroke(
            center,
            30.5,
            Stroke::new(3.0, Color32::from_rgba_unmultiplied(aro.r(), aro.g(), aro.b(), 46)),
        );
        ui.painter().circle_filled(center, 29.0, pal.accent_soft);
        ui.painter().circle_stroke(center, 29.0, Stroke::new(2.5, aro));
        let inicial = app
            .data
            .usuario
            .nombre_usuario
            .chars()
            .next()
            .unwrap_or('L')
            .to_uppercase()
            .to_string();
        ui.painter().text(
            center,
            Align2::CENTER_CENTER,
            inicial,
            FontId::proportional(24.0),
            pal.text_primary,
        );

        ui.add_space(10.0);
        ui.vertical(|ui| {
            ui.add_space(6.0);
            let nombre = if app.data.usuario.nombre_usuario.is_empty() {
                "Bienvenida".to_string()
            } else {
                format!("Hola, {}", app.data.usuario.nombre_usuario)
            };
            ui.label(
                egui::RichText::new(nombre)
                    .size(24.0)
                    .strong()
                    .color(pal.text_primary),
            );
            ui.label(
                egui::RichText::new(hoy.format("%d/%m/%Y").to_string())
                    .size(13.5)
                    .color(pal.text_secondary),
            );
        });
    });

    ui.add_space(16.0);

    // Tarjeta Hero con Anillo de Ciclo
    glass_card(ui, pal, |ui| {
        ui.vertical_centered(|ui| {
            let progreso = (pred.dia_actual_ciclo as f32 / pred.ciclo_promedio_dias.max(1) as f32)
                .clamp(0.03, 1.0);
            let color_anillo = if pred.en_periodo_hoy {
                pal.periodo
            } else if pred.en_ventana_fertil_hoy {
                pal.fertil
            } else {
                pal.accent
            };

            let titulo = format!("Día {}", pred.dia_actual_ciclo);
            let subtitulo = pred.fase_nombre;
            pintar_anillo_ciclo(ui, pal, progreso, &titulo, subtitulo, color_anillo, 76.0);

            ui.add_space(10.0);
            let msg_pred = if pred.en_periodo_hoy {
                "Periodo activo registrado".to_string()
            } else if pred.dias_para_periodo == 0 {
                "Se estima que llegue hoy".to_string()
            } else if pred.dias_para_periodo > 0 {
                format!(
                    "Próximo periodo en {} día(s) ({})",
                    pred.dias_para_periodo,
                    pred.proximo_periodo.format("%d/%m")
                )
            } else {
                format!("Retraso estimado de {} día(s)", -pred.dias_para_periodo)
            };
            ui.label(
                egui::RichText::new(msg_pred)
                    .size(15.0)
                    .strong()
                    .color(pal.text_primary),
            );
            ui.add_space(2.0);
            ui.label(
                egui::RichText::new(format!(
                    "Ovulación est.: {}  |  Ventana fértil: {} - {}",
                    pred.dia_ovulacion.format("%d/%m"),
                    pred.fertil_inicio.format("%d/%m"),
                    pred.fertil_fin.format("%d/%m"),
                ))
                .small()
                .color(pal.text_secondary),
            );
        });

        ui.add_space(14.0);
        if pred.en_periodo_hoy {
            if boton_primario(ui, pal, "Finalizar periodo hoy", 44.0).clicked() {
                app.registrar_fin_periodo(hoy, tiempo);
            }
        } else if boton_primario(ui, pal, "Registrar inicio de periodo hoy", 44.0).clicked() {
            app.registrar_inicio_periodo(hoy, tiempo);
        }

        ui.add_space(8.0);
        if boton_secundario(ui, pal, "Añadir síntomas de hoy", 40.0).clicked() {
            app.dia_seleccionado = hoy;
            app.cambiar_tab(Tab::Sintomas, tiempo);
        }
    });

    ui.add_space(12.0);

    // Tarjeta de resumen rápido
    glass_card(ui, pal, |ui| {
        ui.label(
            egui::RichText::new("Resumen de tu ciclo")
                .strong()
                .color(pal.text_primary),
        );
        ui.add_space(10.0);
        ui.columns(3, |cols| {
            cols[0].vertical_centered(|ui| {
                ui.label(
                    egui::RichText::new(format!("{} d", pred.ciclo_promedio_dias))
                        .size(20.0)
                        .strong()
                        .color(pal.accent),
                );
                ui.label(egui::RichText::new("Ciclo").small().color(pal.text_muted));
            });
            cols[1].vertical_centered(|ui| {
                ui.label(
                    egui::RichText::new(format!("{} d", pred.periodo_promedio_dias))
                        .size(20.0)
                        .strong()
                        .color(pal.periodo),
                );
                ui.label(egui::RichText::new("Periodo").small().color(pal.text_muted));
            });
            cols[2].vertical_centered(|ui| {
                ui.label(
                    egui::RichText::new(format!("{}", app.data.ciclos.len()))
                        .size(20.0)
                        .strong()
                        .color(pal.fertil),
                );
                ui.label(egui::RichText::new("Registros").small().color(pal.text_muted));
            });
        });
    });
}
