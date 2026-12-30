use crate::data::{
    calcular_prediccion, esta_en_periodo_confirmado, esta_en_periodo_estimado,
};
use crate::models::Tab;
use crate::state::LunaGlassApp;
use crate::storage;
use crate::theme::typography::{font_bold, rich_bold, rich_reg};
use crate::theme::{avatar_tone, boton_primario, glass_card, pintar_anillo_ciclo, Paleta};
use crate::ui::components::mood::{estimar_senal_periodo, render_card_animo};
use chrono::{Datelike, Duration, Local};
use egui::{Align2, Color32, Margin, Pos2, Rect, Rounding, Sense, Stroke, Ui, Vec2};

pub fn render_inicio(ui: &mut Ui, app: &mut LunaGlassApp, pal: &Paleta, tiempo: f64) {
    let hoy = Local::now().date_naive();
    let pred = calcular_prediccion(&app.data);
    let senal = estimar_senal_periodo(&app.data, hoy);
    let es_dia_periodo = pred.en_periodo_hoy || senal.flujo_activo;

    // Encabezado con avatar real + insignia
    ui.horizontal(|ui| {
        let (rect, resp) = ui.allocate_exact_size(Vec2::splat(64.0_f32), Sense::click());
        if resp.clicked() {
            app.modal_recorte = true;
        }
        let center = rect.center();
        let aro = avatar_tone(app.data.ajustes.avatar_aro_idx);

        ui.painter().circle_stroke(
            center,
            30.5_f32,
            Stroke::new(
                3.0_f32,
                Color32::from_rgba_unmultiplied(aro.r(), aro.g(), aro.b(), 52),
            ),
        );

        let mut pinto_foto = false;
        if let Some(b64) = &app.data.ajustes.avatar_png_base64 {
            if let Some(tex) = storage::cargar_textura_avatar(ui.ctx(), b64) {
                let img_rect = Rect::from_center_size(center, Vec2::splat(56.0_f32));
                ui.painter().image(
                    tex.id(),
                    img_rect,
                    Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0_f32, 1.0_f32)),
                    Color32::WHITE,
                );
                pinto_foto = true;
            }
        }

        if !pinto_foto {
            ui.painter()
                .circle_filled(center, 28.0_f32, pal.accent_soft);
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
                font_bold(24.0_f32),
                pal.text_primary,
            );
        }

        ui.painter()
            .circle_stroke(center, 28.5_f32, Stroke::new(2.5_f32, aro));

        let badge_c = center + Vec2::new(20.0_f32, 20.0_f32);
        ui.painter().circle_filled(badge_c, 9.5_f32, pal.bg_top);
        ui.painter().circle_filled(badge_c, 8.0_f32, pal.accent);
        ui.painter().text(
            badge_c,
            Align2::CENTER_CENTER,
            "+",
            font_bold(12.0_f32),
            pal.on_accent,
        );

        ui.add_space(10.0_f32);
        ui.vertical(|ui| {
            ui.add_space(6.0_f32);
            let nombre = if app.data.usuario.nombre_usuario.is_empty() {
                "Bienvenida".to_string()
            } else {
                format!("Hola, {}", app.data.usuario.nombre_usuario)
            };
            ui.label(rich_bold(nombre, 24.0_f32, pal.text_primary));
            ui.label(rich_reg(
                hoy.format("%d/%m/%Y").to_string(),
                14.0_f32,
                pal.text_secondary,
            ));
        });
    });

    ui.add_space(16.0_f32);

    // Estado de ánimo con carita animada
    glass_card(ui, pal, |ui| {
        render_card_animo(ui, &app.data, pal, hoy, tiempo);
    });

    ui.add_space(12.0_f32);

    // Tarjeta Hero con anillo de ciclo
    glass_card(ui, pal, |ui| {
        ui.horizontal(|ui| {
            egui::Frame::none()
                .fill(pal.accent_soft)
                .stroke(Stroke::new(
                    1.0_f32,
                    Color32::from_rgba_unmultiplied(
                        pal.accent.r(),
                        pal.accent.g(),
                        pal.accent.b(),
                        110,
                    ),
                ))
                .rounding(Rounding::same(99.0_f32))
                .inner_margin(Margin::symmetric(12.0_f32, 4.0_f32))
                .show(ui, |ui| {
                    ui.label(rich_bold("HOY", 12.0_f32, pal.accent));
                });

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(rich_reg(pred.fase_nombre, 12.0_f32, pal.text_secondary));
            });
        });

        ui.add_space(8.0_f32);

        ui.vertical_centered(|ui| {
            let progreso = (pred.dia_actual_ciclo as f32 / pred.ciclo_promedio_dias.max(1) as f32)
                .clamp(0.03_f32, 1.0_f32);
            let color_anillo = if es_dia_periodo {
                pal.periodo
            } else if pred.en_ventana_fertil_hoy {
                pal.fertil
            } else {
                pal.accent
            };

            let titulo = format!("Día {}", pred.dia_actual_ciclo);
            pintar_anillo_ciclo(
                ui,
                pal,
                progreso,
                &titulo,
                pred.fase_nombre,
                color_anillo,
                74.0_f32,
            );

            ui.add_space(10.0_f32);
            let msg_pred = if es_dia_periodo {
                "Día de periodo registrado".to_string()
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
            ui.label(rich_bold(msg_pred, 16.0_f32, pal.text_primary));
            ui.add_space(4.0_f32);
            ui.label(rich_reg(
                format!(
                    "Ovulación est.: {} · Fértil: {} - {}",
                    pred.dia_ovulacion.format("%d/%m"),
                    pred.fertil_inicio.format("%d/%m"),
                    pred.fertil_fin.format("%d/%m"),
                ),
                12.0_f32,
                pal.text_secondary,
            ));

            if !es_dia_periodo && senal.probabilidad_pct > 0 {
                ui.add_space(6.0_f32);
                ui.label(rich_reg(
                    format!("{} ({}%)", senal.etiqueta, senal.probabilidad_pct),
                    12.0_f32,
                    pal.periodo,
                ));
            }
        });

        ui.add_space(14.0_f32);

        // Si ya llegó, mostramos indicador confirmado; la acción principal siempre es añadir síntomas
        if es_dia_periodo {
            egui::Frame::none()
                .fill(Color32::from_rgba_unmultiplied(
                    pal.periodo.r(),
                    pal.periodo.g(),
                    pal.periodo.b(),
                    if pal.es_claro { 34 } else { 44 },
                ))
                .stroke(Stroke::new(1.0_f32, pal.periodo))
                .rounding(Rounding::same(99.0_f32))
                .inner_margin(Margin::symmetric(14.0_f32, 10.0_f32))
                .show(ui, |ui| {
                    ui.set_min_width(ui.available_width());
                    ui.horizontal(|ui| {
                        let (dot_r, _) =
                            ui.allocate_exact_size(Vec2::splat(16.0_f32), Sense::hover());
                        let dc = dot_r.center();
                        ui.painter().circle_filled(dc, 7.0_f32, pal.periodo);
                        ui.painter().line_segment(
                            [
                                dc + Vec2::new(-3.0_f32, 0.2_f32),
                                dc + Vec2::new(-0.8_f32, 2.5_f32),
                            ],
                            Stroke::new(1.6_f32, Color32::WHITE),
                        );
                        ui.painter().line_segment(
                            [
                                dc + Vec2::new(-0.8_f32, 2.5_f32),
                                dc + Vec2::new(3.3_f32, -2.2_f32),
                            ],
                            Stroke::new(1.6_f32, Color32::WHITE),
                        );
                        ui.add_space(4.0_f32);
                        ui.label(rich_bold(
                            "Día de periodo registrado",
                            14.0_f32,
                            pal.text_primary,
                        ));
                    });
                });
            ui.add_space(10.0_f32);
        }

        if boton_primario(ui, pal, "Añadir síntomas de hoy", 48.0_f32).clicked() {
            app.dia_seleccionado = hoy;
            app.cambiar_tab(Tab::Sintomas, tiempo);
        }
    });

    ui.add_space(12.0_f32);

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

    ui.add_space(12.0_f32);

    // Tira semanal (L M X J V S D)
    glass_card(ui, pal, |ui| {
        ui.horizontal(|ui| {
            ui.label(rich_bold("Tu semana", 16.0_f32, pal.text_primary));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(rich_reg(
                    format!("Día {}", pred.dia_actual_ciclo),
                    12.0_f32,
                    pal.text_secondary,
                ));
            });
        });

        ui.add_space(10.0_f32);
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
                    Vec2::new(cols[i].available_width(), 48.0_f32),
                    Sense::click(),
                );
                if resp.clicked() {
                    app.dia_seleccionado = f;
                    app.cambiar_tab(Tab::Calendario, tiempo);
                }

                let c = rect.center() - Vec2::new(0.0_f32, 4.0_f32);
                let painter = cols[i].painter();
                let r = 17.0_f32;

                if es_hoy {
                    painter.circle_filled(c, r, pal.text_primary);
                } else {
                    let chip_bg = if pal.es_claro {
                        Color32::from_rgba_unmultiplied(30, 42, 58, 12)
                    } else {
                        Color32::from_rgba_unmultiplied(255, 255, 255, 10)
                    };
                    painter.circle_filled(c, r, chip_bg);
                    painter.circle_stroke(c, r, Stroke::new(1.0_f32, pal.border));
                }

                painter.text(
                    c,
                    Align2::CENTER_CENTER,
                    letras[i],
                    font_bold(12.0_f32),
                    if es_hoy {
                        pal.bg_top
                    } else {
                        pal.text_primary
                    },
                );

                if en_per || en_fert {
                    let dot_col = if en_per { pal.periodo } else { pal.fertil };
                    painter.circle_filled(
                        rect.center() + Vec2::new(0.0_f32, 18.0_f32),
                        2.8_f32,
                        dot_col,
                    );
                }
            }
        });
    });
}

fn render_metric_card(ui: &mut Ui, pal: &Paleta, valor: &str, etiqueta: &str, color_val: Color32) {
    let inner = egui::Frame::none()
        .fill(pal.surface)
        .stroke(Stroke::new(1.0_f32, pal.border))
        .rounding(Rounding::same(20.0_f32))
        .inner_margin(Margin::symmetric(8.0_f32, 14.0_f32))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.vertical_centered(|ui| {
                ui.label(rich_bold(valor, 20.0_f32, color_val));
                ui.add_space(2.0_f32);
                ui.label(rich_reg(etiqueta, 12.0_f32, pal.text_muted));
            });
        });

    let rect = inner.response.rect;
    ui.painter().line_segment(
        [
            Pos2::new(rect.left() + 14.0_f32, rect.top() + 1.0_f32),
            Pos2::new(rect.right() - 14.0_f32, rect.top() + 1.0_f32),
        ],
        Stroke::new(
            1.0_f32,
            Color32::from_rgba_unmultiplied(255, 255, 255, if pal.es_claro { 140 } else { 36 }),
        ),
    );
}
