use crate::data::{
    calcular_prediccion, esta_en_periodo_confirmado, esta_en_periodo_estimado,
};
use crate::models::Tab;
use crate::state::LunaGlassApp;
use crate::storage;
use crate::theme::typography::{font_bold, rich_bold, rich_reg, snap_pos};
use crate::theme::{
    avatar_tone, boton_primario, boton_secundario, glass_card, pintar_anillo_ciclo, Paleta,
};
use crate::ui::components::mood::render_card_animo;
use chrono::{Datelike, Duration, Local};
use egui::{Align2, Color32, Margin, Pos2, Rect, Rounding, Sense, Stroke, Ui, Vec2};

pub fn render_inicio(ui: &mut Ui, app: &mut LunaGlassApp, pal: &Paleta, tiempo: f64) {
    let hoy = Local::now().date_naive();
    let pred = calcular_prediccion(&app.data);

    // Encabezado con avatar real + insignia de edición
    ui.horizontal(|ui| {
        let (rect, resp) = ui.allocate_exact_size(Vec2::splat(64.0), Sense::click());
        if resp.clicked() {
            app.modal_recorte = true;
        }
        let center = rect.center();
        let aro = avatar_tone(app.data.ajustes.avatar_aro_idx);

        ui.painter().circle_stroke(
            center,
            30.5,
            Stroke::new(
                3.0,
                Color32::from_rgba_unmultiplied(aro.r(), aro.g(), aro.b(), 50),
            ),
        );

        let mut pinto_foto = false;
        if let Some(b64) = &app.data.ajustes.avatar_png_base64 {
            if let Some(tex) = storage::cargar_textura_avatar(ui.ctx(), b64) {
                let img_rect = Rect::from_center_size(center, Vec2::splat(56.0));
                ui.painter().image(
                    tex.id(),
                    img_rect,
                    Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                    Color32::WHITE,
                );
                pinto_foto = true;
            }
        }

        if !pinto_foto {
            ui.painter().circle_filled(center, 28.0, pal.accent_soft);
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
                snap_pos(ui.painter(), center),
                Align2::CENTER_CENTER,
                inicial,
                font_bold(24.0),
                pal.text_primary,
            );
        }

        ui.painter()
            .circle_stroke(center, 28.5, Stroke::new(2.5, aro));

        // Pequeña insignia de edición
        let badge_c = center + Vec2::new(20.0, 20.0);
        ui.painter().circle_filled(badge_c, 9.5, pal.bg_top);
        ui.painter().circle_filled(badge_c, 8.0, pal.accent);
        ui.painter().text(
            snap_pos(ui.painter(), badge_c),
            Align2::CENTER_CENTER,
            "+",
            font_bold(11.0),
            pal.on_accent,
        );

        ui.add_space(10.0);
        ui.vertical(|ui| {
            ui.add_space(6.0);
            let nombre = if app.data.usuario.nombre_usuario.is_empty() {
                "Bienvenida".to_string()
            } else {
                format!("Hola, {}", app.data.usuario.nombre_usuario)
            };
            ui.label(rich_bold(nombre, 24.0, pal.text_primary));
            ui.label(rich_reg(
                hoy.format("%d/%m/%Y").to_string(),
                13.0,
                pal.text_secondary,
            ));
        });
    });

    ui.add_space(14.0);

    // Tarjeta de Estado de ánimo con carita animada
    glass_card(ui, pal, |ui| {
        render_card_animo(ui, &app.data, pal, hoy, tiempo);
    });

    ui.add_space(12.0);

    // Tarjeta Hero con badge "HOY", fase y anillo de ciclo
    glass_card(ui, pal, |ui| {
        ui.horizontal(|ui| {
            egui::Frame::none()
                .fill(pal.accent_soft)
                .stroke(Stroke::new(
                    1.0,
                    Color32::from_rgba_unmultiplied(
                        pal.accent.r(),
                        pal.accent.g(),
                        pal.accent.b(),
                        110,
                    ),
                ))
                .rounding(Rounding::same(12.0))
                .inner_margin(Margin::symmetric(10.0, 4.0))
                .show(ui, |ui| {
                    ui.label(rich_bold("HOY", 11.0, pal.accent));
                });

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(rich_reg(pred.fase_nombre, 12.0, pal.text_secondary));
            });
        });

        ui.add_space(6.0);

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
            pintar_anillo_ciclo(ui, pal, progreso, &titulo, subtitulo, color_anillo, 72.0);

            ui.add_space(8.0);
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
            ui.label(rich_bold(msg_pred, 16.0, pal.text_primary));
            ui.add_space(2.0);
            ui.label(rich_reg(
                format!(
                    "Ovulación est.: {}  ·  Fértil: {} - {}",
                    pred.dia_ovulacion.format("%d/%m"),
                    pred.fertil_inicio.format("%d/%m"),
                    pred.fertil_fin.format("%d/%m"),
                ),
                12.0,
                pal.text_secondary,
            ));
        });

        ui.add_space(14.0);
        if pred.en_periodo_hoy {
            if boton_primario(ui, pal, "Finalizar periodo hoy", 46.0).clicked() {
                app.registrar_fin_periodo(hoy, tiempo);
            }
        } else if boton_primario(ui, pal, "Registrar inicio de periodo hoy", 46.0).clicked() {
            app.registrar_inicio_periodo(hoy, tiempo);
        }

        ui.add_space(8.0);
        if boton_secundario(ui, pal, "Añadir síntomas de hoy", 40.0).clicked() {
            app.dia_seleccionado = hoy;
            app.cambiar_tab(Tab::Sintomas, tiempo);
        }
    });

    ui.add_space(12.0);

    // 3 mini-tarjetas de métricas
    ui.columns(3, |cols| {
        render_metric_card(
            &mut cols[0],
            pal,
            &format!("{} d", pred.ciclo_promedio_dias),
            "Ciclo",
            pal.accent,
        );
        render_metric_card(
            &mut cols[1],
            pal,
            &format!("{} d", pred.periodo_promedio_dias),
            "Periodo",
            pal.periodo,
        );
        render_metric_card(
            &mut cols[2],
            pal,
            &format!("{}", app.data.ciclos.len()),
            "Registros",
            pal.fertil,
        );
    });

    ui.add_space(12.0);

    // Tira semanal (L M X J V S D)
    glass_card(ui, pal, |ui| {
        ui.horizontal(|ui| {
            ui.label(rich_bold("Tu semana", 16.0, pal.text_primary));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(rich_reg(
                    format!("Día {}", pred.dia_actual_ciclo),
                    12.0,
                    pal.text_secondary,
                ));
            });
        });

        ui.add_space(10.0);
        let lunes = hoy - Duration::days(hoy.weekday().num_days_from_monday() as i64);
        let letras = ["L", "M", "X", "J", "V", "S", "D"];

        ui.columns(7, |cols| {
            for i in 0..7 {
                let f = lunes + Duration::days(i as i64);
                let es_hoy = f == hoy;
                let en_per = esta_en_periodo_confirmado(&app.data, f)
                    || esta_en_periodo_estimado(&app.data, f);
                let en_fert = f >= pred.fertil_inicio && f <= pred.fertil_fin;

                let (rect, resp) = cols[i].allocate_exact_size(
                    Vec2::new(cols[i].available_width(), 44.0),
                    Sense::click(),
                );
                if resp.clicked() {
                    app.dia_seleccionado = f;
                    app.cambiar_tab(Tab::Calendario, tiempo);
                }

                let c = rect.center() - Vec2::new(0.0, 4.0);
                let painter = cols[i].painter();
                let r = 16.0;

                if es_hoy {
                    painter.circle_filled(c, r, pal.text_primary);
                } else {
                    painter.circle_filled(c, r, pal.surface_strong);
                    painter.circle_stroke(c, r, Stroke::new(1.0, pal.border));
                }

                painter.text(
                    snap_pos(painter, c),
                    Align2::CENTER_CENTER,
                    letras[i],
                    font_bold(12.0),
                    if es_hoy {
                        pal.bg_top
                    } else {
                        pal.text_primary
                    },
                );

                if en_per || en_fert {
                    let dot_col = if en_per { pal.periodo } else { pal.fertil };
                    painter.circle_filled(rect.center() + Vec2::new(0.0, 17.5), 2.6, dot_col);
                }
            }
        });
    });
}

fn render_metric_card(ui: &mut Ui, pal: &Paleta, valor: &str, etiqueta: &str, color_val: Color32) {
    let inner = egui::Frame::none()
        .fill(pal.surface)
        .stroke(Stroke::new(1.0, pal.border))
        .rounding(Rounding::same(18.0))
        .inner_margin(Margin::symmetric(8.0, 12.0))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.vertical_centered(|ui| {
                ui.label(rich_bold(valor, 20.0, color_val));
                ui.add_space(2.0);
                ui.label(rich_reg(etiqueta, 11.0, pal.text_muted));
            });
        });

    let rect = inner.response.rect;
    ui.painter().line_segment(
        [
            Pos2::new(rect.left() + 14.0, rect.top() + 1.0),
            Pos2::new(rect.right() - 14.0, rect.top() + 1.0),
        ],
        Stroke::new(
            1.0,
            Color32::from_rgba_unmultiplied(255, 255, 255, if pal.es_claro { 120 } else { 42 }),
        ),
    );
}
