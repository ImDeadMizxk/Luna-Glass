use crate::data::{
    calcular_prediccion, esta_en_periodo_confirmado, esta_en_periodo_estimado, fecha_key,
};
use crate::models::Tab;
use crate::state::LunaGlassApp;
use crate::theme::typography::{font_bold, font_reg, rich_bold, rich_reg};
use crate::theme::{boton_primario, glass_card, Paleta};
use crate::ui::components::mood::{calcular_animo, estimar_senal_periodo};
use chrono::{Datelike, Local, NaiveDate};
use egui::{Align2, Color32, Id, Margin, Pos2, Rounding, Sense, Stroke, Ui, Vec2};

pub fn render_calendario(ui: &mut Ui, app: &mut LunaGlassApp, pal: &Paleta, tiempo: f64) {
    let hoy = Local::now().date_naive();
    let pred = calcular_prediccion(&app.data);

    let key = Id::new("cal_mes_visible");
    let (mut anio, mut mes): (i32, u32) = ui
        .ctx()
        .data(|d| d.get_temp(key))
        .unwrap_or((app.dia_seleccionado.year(), app.dia_seleccionado.month()));

    ui.horizontal(|ui| {
        ui.vertical(|ui| {
            ui.label(rich_bold("Calendario", 24.0_f32, pal.text_primary));
            ui.label(rich_reg(
                "Toca cualquier día para ver o añadir síntomas",
                14.0_f32,
                pal.text_secondary,
            ));
        });

        if anio != hoy.year() || mes != hoy.month() {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui
                    .add(
                        egui::Button::new(rich_bold("Hoy", 12.0_f32, pal.accent))
                            .fill(pal.accent_soft)
                            .stroke(Stroke::new(1.0_f32, pal.accent))
                            .rounding(Rounding::same(99.0_f32))
                            .min_size(Vec2::new(56.0_f32, 32.0_f32)),
                    )
                    .clicked()
                {
                    anio = hoy.year();
                    mes = hoy.month();
                    app.dia_seleccionado = hoy;
                }
            });
        }
    });

    ui.add_space(14.0_f32);

    glass_card(ui, pal, |ui| {
        // Cabecera de mes con ancho exacto (las flechas nunca se salen de la tarjeta)
        let nav_w = ui.available_width();
        let btn_sz = Vec2::new(38.0_f32, 38.0_f32);
        let gap = 8.0_f32;
        let mid_w = (nav_w - btn_sz.x * 2.0_f32 - gap * 2.0_f32).max(80.0_f32);

        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = gap;

            if boton_chevron(ui, pal, btn_sz, true).clicked() {
                if mes == 1 {
                    mes = 12;
                    anio -= 1;
                } else {
                    mes -= 1;
                }
            }

            let (mid_rect, _) =
                ui.allocate_exact_size(Vec2::new(mid_w, btn_sz.y), Sense::hover());
            ui.painter().text(
                mid_rect.center(),
                Align2::CENTER_CENTER,
                format!("{} {}", nombre_mes(mes), anio),
                font_bold(16.0_f32),
                pal.text_primary,
            );

            if boton_chevron(ui, pal, btn_sz, false).clicked() {
                if mes == 12 {
                    mes = 1;
                    anio += 1;
                } else {
                    mes += 1;
                }
            }
        });

        ui.ctx().data_mut(|d| d.insert_temp(key, (anio, mes)));
        ui.add_space(12.0_f32);

        let spacing = 4.0_f32;
        let total_w = ui.available_width();
        let cell_w = ((total_w - spacing * 6.0_f32) / 7.0_f32)
            .floor()
            .max(30.0_f32);
        let cell_h = (cell_w * 1.04_f32).clamp(38.0_f32, 50.0_f32);

        let dias_semana = ["L", "M", "X", "J", "V", "S", "D"];
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = spacing;
            for d in dias_semana {
                let (r, _) = ui.allocate_exact_size(Vec2::new(cell_w, 22.0_f32), Sense::hover());
                ui.painter().text(
                    r.center(),
                    Align2::CENTER_CENTER,
                    d,
                    font_bold(12.0_f32),
                    pal.text_muted,
                );
            }
        });

        ui.add_space(6.0_f32);

        let primero = NaiveDate::from_ymd_opt(anio, mes, 1).unwrap_or(hoy);
        let offset = primero.weekday().num_days_from_monday() as usize;
        let total_dias = dias_en_mes(anio, mes);
        let filas = ((offset + total_dias as usize) + 6) / 7;

        let empty_fill = if pal.es_claro {
            Color32::from_rgba_unmultiplied(30, 42, 58, 12)
        } else {
            Color32::from_rgba_unmultiplied(255, 255, 255, 10)
        };
        let empty_stroke = if pal.es_claro {
            Color32::from_rgba_unmultiplied(30, 42, 58, 28)
        } else {
            Color32::from_rgba_unmultiplied(255, 255, 255, 20)
        };

        for fila in 0..filas {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = spacing;
                for col in 0..7 {
                    let idx = fila * 7 + col;
                    let (rect, resp) =
                        ui.allocate_exact_size(Vec2::new(cell_w, cell_h), Sense::click());

                    if idx < offset || idx >= offset + total_dias as usize {
                        continue;
                    }
                    let dia = (idx - offset) as u32 + 1;
                    let Some(fecha) = NaiveDate::from_ymd_opt(anio, mes, dia) else {
                        continue;
                    };

                    if resp.clicked() {
                        app.dia_seleccionado = fecha;
                    }

                    let seleccionado = fecha == app.dia_seleccionado;
                    let es_hoy = fecha == hoy;
                    let senal_f = estimar_senal_periodo(&app.data, fecha);
                    let en_per =
                        esta_en_periodo_confirmado(&app.data, fecha) || senal_f.flujo_activo;
                    let en_est = !en_per && esta_en_periodo_estimado(&app.data, fecha);
                    let es_ovulacion = fecha == pred.dia_ovulacion;
                    let en_fertil = fecha >= pred.fertil_inicio && fecha <= pred.fertil_fin;

                    let painter = ui.painter();
                    let inner = rect.shrink(1.0_f32);
                    let rounding = Rounding::same((inner.height() * 0.34_f32).min(13.0_f32));

                    let fill = if seleccionado {
                        pal.accent
                    } else if en_per {
                        Color32::from_rgba_unmultiplied(
                            pal.periodo.r(),
                            pal.periodo.g(),
                            pal.periodo.b(),
                            if pal.es_claro { 64 } else { 80 },
                        )
                    } else if en_est {
                        Color32::from_rgba_unmultiplied(
                            pal.periodo.r(),
                            pal.periodo.g(),
                            pal.periodo.b(),
                            if pal.es_claro { 28 } else { 36 },
                        )
                    } else if en_fertil {
                        Color32::from_rgba_unmultiplied(
                            pal.fertil.r(),
                            pal.fertil.g(),
                            pal.fertil.b(),
                            if pal.es_claro { 34 } else { 40 },
                        )
                    } else {
                        empty_fill
                    };

                    painter.rect_filled(inner, rounding, fill);

                    if seleccionado {
                        painter.rect_stroke(
                            inner,
                            rounding,
                            Stroke::new(1.8_f32, pal.text_primary),
                        );
                    } else if es_hoy {
                        painter.rect_stroke(inner, rounding, Stroke::new(1.8_f32, pal.accent));
                    } else if es_ovulacion {
                        painter.rect_stroke(inner, rounding, Stroke::new(1.5_f32, pal.ovulacion));
                    } else {
                        painter.rect_stroke(inner, rounding, Stroke::new(1.0_f32, empty_stroke));
                    }

                    let text_col = if seleccionado {
                        pal.on_accent
                    } else {
                        pal.text_primary
                    };

                    painter.text(
                        inner.center() - Vec2::new(0.0_f32, 2.0_f32),
                        Align2::CENTER_CENTER,
                        format!("{}", dia),
                        if es_hoy || seleccionado {
                            font_bold(14.0_f32)
                        } else {
                            font_reg(14.0_f32)
                        },
                        text_col,
                    );

                    if en_per || en_est || es_ovulacion || en_fertil {
                        let dot_col = if seleccionado {
                            pal.on_accent
                        } else if es_ovulacion {
                            pal.ovulacion
                        } else if en_per || en_est {
                            pal.periodo
                        } else {
                            pal.fertil
                        };
                        painter.circle_filled(
                            Pos2::new(inner.center().x, inner.bottom() - 6.0_f32),
                            2.5_f32,
                            dot_col,
                        );
                    }
                }
            });
            ui.add_space(4.0_f32);
        }

        ui.add_space(10.0_f32);
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = Vec2::new(14.0_f32, 6.0_f32);
            leyenda_item(ui, pal, pal.periodo, "Periodo");
            leyenda_item(ui, pal, pal.fertil, "Fértil");
            leyenda_item(ui, pal, pal.ovulacion, "Ovulación");
        });
    });

    ui.add_space(12.0_f32);

    // Panel del día seleccionado
    let sel = app.dia_seleccionado;
    let senal_sel = estimar_senal_periodo(&app.data, sel);
    let en_per_sel = esta_en_periodo_confirmado(&app.data, sel) || senal_sel.flujo_activo;
    let (animo_sel, n_sint) = calcular_animo(&app.data, sel);
    let _clave = fecha_key(sel);

    glass_card(ui, pal, |ui| {
        ui.horizontal(|ui| {
            ui.label(rich_bold(
                format!("Día {}", sel.format("%d/%m/%Y")),
                18.0_f32,
                pal.text_primary,
            ));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(rich_bold(
                    animo_sel.titulo(),
                    12.0_f32,
                    animo_sel.color(pal),
                ));
            });
        });

        ui.add_space(4.0_f32);
        let estado = if en_per_sel {
            format!("{} síntoma(s) registrados", n_sint)
        } else if sel == pred.dia_ovulacion {
            format!("Día estimado de ovulación · {} síntoma(s)", n_sint)
        } else if senal_sel.probabilidad_pct > 0 {
            format!(
                "{} ({}%) · {} síntoma(s)",
                senal_sel.etiqueta, senal_sel.probabilidad_pct, n_sint
            )
        } else {
            format!(
                "{} síntoma(s) · Se calcula según tus síntomas y flujo",
                n_sint
            )
        };
        ui.label(rich_reg(estado, 12.0_f32, pal.text_secondary));
        ui.add_space(12.0_f32);

        if en_per_sel {
            egui::Frame::none()
                .fill(Color32::from_rgba_unmultiplied(
                    pal.periodo.r(),
                    pal.periodo.g(),
                    pal.periodo.b(),
                    if pal.es_claro { 34 } else { 44 },
                ))
                .stroke(Stroke::new(1.0_f32, pal.periodo))
                .rounding(Rounding::same(99.0_f32))
                .inner_margin(Margin::symmetric(14.0_f32, 9.0_f32))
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

        if boton_primario(ui, pal, "Añadir síntomas de este día", 48.0_f32).clicked() {
            app.cambiar_tab(Tab::Sintomas, tiempo);
        }
    });
}

fn boton_chevron(ui: &mut Ui, pal: &Paleta, size: Vec2, izquierda: bool) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    let fill = if resp.hovered() || resp.is_pointer_button_down_on() {
        pal.accent_soft
    } else {
        pal.surface_strong
    };
    ui.painter()
        .rect_filled(rect, Rounding::same(12.0_f32), fill);
    ui.painter()
        .rect_stroke(rect, Rounding::same(12.0_f32), Stroke::new(1.0_f32, pal.border));

    let c = rect.center();
    let dx = if izquierda { -3.0_f32 } else { 3.0_f32 };
    let st = Stroke::new(2.0_f32, pal.text_primary);
    ui.painter().line_segment(
        [
            Pos2::new(c.x - dx, c.y - 5.5_f32),
            Pos2::new(c.x + dx, c.y),
        ],
        st,
    );
    ui.painter().line_segment(
        [
            Pos2::new(c.x + dx, c.y),
            Pos2::new(c.x - dx, c.y + 5.5_f32),
        ],
        st,
    );
    resp
}

fn leyenda_item(ui: &mut Ui, pal: &Paleta, color: Color32, texto: &str) {
    ui.horizontal(|ui| {
        let (r, _) = ui.allocate_exact_size(Vec2::splat(10.0_f32), Sense::hover());
        ui.painter().circle_filled(r.center(), 4.2_f32, color);
        ui.label(rich_reg(texto, 12.0_f32, pal.text_secondary));
    });
}

fn nombre_mes(mes: u32) -> &'static str {
    match mes {
        1 => "Enero",
        2 => "Febrero",
        3 => "Marzo",
        4 => "Abril",
        5 => "Mayo",
        6 => "Junio",
        7 => "Julio",
        8 => "Agosto",
        9 => "Septiembre",
        10 => "Octubre",
        11 => "Noviembre",
        _ => "Diciembre",
    }
}

fn dias_en_mes(anio: i32, mes: u32) -> u32 {
    let (ny, nm) = if mes == 12 {
        (anio + 1, 1)
    } else {
        (anio, mes + 1)
    };
    let a = NaiveDate::from_ymd_opt(anio, mes, 1).unwrap();
    let b = NaiveDate::from_ymd_opt(ny, nm, 1).unwrap();
    (b - a).num_days() as u32
}
