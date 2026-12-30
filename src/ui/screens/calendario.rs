use crate::data::{
    calcular_prediccion, esta_en_periodo_confirmado, esta_en_periodo_estimado,
};
use crate::models::Tab;
use crate::state::LunaGlassApp;
use crate::theme::typography::{font_bold, font_reg, rich_bold, rich_reg, snap_pos};
use crate::theme::{boton_primario, boton_secundario, glass_card, Paleta};
use chrono::{Datelike, Local, NaiveDate};
use egui::{Align2, Color32, Id, Rounding, Sense, Stroke, Ui, Vec2};

pub fn render_calendario(ui: &mut Ui, app: &mut LunaGlassApp, pal: &Paleta, tiempo: f64) {
    let hoy = Local::now().date_naive();
    let pred = calcular_prediccion(&app.data);

    let key = Id::new("cal_mes_visible");
    let (mut anio, mut mes): (i32, u32) = ui
        .ctx()
        .data(|d| d.get_temp(key))
        .unwrap_or((app.dia_seleccionado.year(), app.dia_seleccionado.month()));

    ui.label(rich_bold("Calendario", 24.0, pal.text_primary));
    ui.label(rich_reg(
        "Toca cualquier día para ver o registrar síntomas",
        13.0,
        pal.text_secondary,
    ));
    ui.add_space(12.0);

    glass_card(ui, pal, |ui| {
        // Navegación de mes
        ui.horizontal(|ui| {
            if ui
                .add_sized(
                    Vec2::new(38.0, 36.0),
                    egui::Button::new(rich_bold("<", 16.0, pal.text_primary))
                        .fill(pal.surface_strong)
                        .stroke(Stroke::new(1.0, pal.border))
                        .rounding(Rounding::same(12.0)),
                )
                .clicked()
            {
                if mes == 1 {
                    mes = 12;
                    anio -= 1;
                } else {
                    mes -= 1;
                }
            }

            ui.with_layout(egui::Layout::centered_and_justified(egui::Direction::LeftToRight), |ui| {
                ui.label(rich_bold(
                    format!("{} {}", nombre_mes(mes), anio),
                    16.0,
                    pal.text_primary,
                ));
            });

            if ui
                .add_sized(
                    Vec2::new(38.0, 36.0),
                    egui::Button::new(rich_bold(">", 16.0, pal.text_primary))
                        .fill(pal.surface_strong)
                        .stroke(Stroke::new(1.0, pal.border))
                        .rounding(Rounding::same(12.0)),
                )
                .clicked()
            {
                if mes == 12 {
                    mes = 1;
                    anio += 1;
                } else {
                    mes += 1;
                }
            }
        });

        ui.ctx().data_mut(|d| d.insert_temp(key, (anio, mes)));
        ui.add_space(10.0);

        // Cálculo exacto para que las 7 columnas siempre encajen en pantalla
        let spacing = 4.0;
        let total_w = ui.available_width();
        let cell_w = ((total_w - spacing * 6.0) / 7.0).floor().max(32.0);
        let cell_h = (cell_w * 1.04).clamp(36.0, 48.0);

        let dias_semana = ["L", "M", "X", "J", "V", "S", "D"];
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = spacing;
            for d in dias_semana {
                let (r, _) = ui.allocate_exact_size(Vec2::new(cell_w, 22.0), Sense::hover());
                ui.painter().text(
                    snap_pos(ui.painter(), r.center()),
                    Align2::CENTER_CENTER,
                    d,
                    font_bold(11.0),
                    pal.text_muted,
                );
            }
        });

        ui.add_space(4.0);

        let primero = NaiveDate::from_ymd_opt(anio, mes, 1).unwrap_or(hoy);
        let offset = primero.weekday().num_days_from_monday() as usize;
        let total_dias = dias_en_mes(anio, mes);
        let filas = ((offset + total_dias as usize) + 6) / 7;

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
                    let en_per = esta_en_periodo_confirmado(&app.data, fecha);
                    let en_est = !en_per && esta_en_periodo_estimado(&app.data, fecha);
                    let es_ovulacion = fecha == pred.dia_ovulacion;
                    let en_fertil = fecha >= pred.fertil_inicio && fecha <= pred.fertil_fin;

                    let painter = ui.painter();
                    let inner = rect.shrink(1.5);
                    let rounding = Rounding::same((inner.height() * 0.34).min(12.0));

                    let fill = if seleccionado {
                        pal.accent
                    } else if en_per {
                        Color32::from_rgba_unmultiplied(
                            pal.periodo.r(),
                            pal.periodo.g(),
                            pal.periodo.b(),
                            76,
                        )
                    } else if en_est {
                        Color32::from_rgba_unmultiplied(
                            pal.periodo.r(),
                            pal.periodo.g(),
                            pal.periodo.b(),
                            30,
                        )
                    } else if en_fertil {
                        Color32::from_rgba_unmultiplied(
                            pal.fertil.r(),
                            pal.fertil.g(),
                            pal.fertil.b(),
                            34,
                        )
                    } else {
                        pal.surface_strong
                    };

                    painter.rect_filled(inner, rounding, fill);

                    if seleccionado {
                        painter.rect_stroke(inner, rounding, Stroke::new(1.5, pal.text_primary));
                    } else if es_hoy {
                        painter.rect_stroke(inner, rounding, Stroke::new(1.5, pal.accent));
                    } else if es_ovulacion {
                        painter.rect_stroke(inner, rounding, Stroke::new(1.4, pal.ovulacion));
                    } else {
                        painter.rect_stroke(inner, rounding, Stroke::new(0.8, pal.border));
                    }

                    let text_col = if seleccionado {
                        pal.on_accent
                    } else {
                        pal.text_primary
                    };

                    painter.text(
                        snap_pos(painter, inner.center() - Vec2::new(0.0, 2.0)),
                        Align2::CENTER_CENTER,
                        format!("{}", dia),
                        if es_hoy || seleccionado {
                            font_bold(12.0)
                        } else {
                            font_reg(12.0)
                        },
                        text_col,
                    );

                    // Punto indicador inferior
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
                            Vec2::new(inner.center().x, inner.bottom() - 5.5).to_pos2(),
                            2.4,
                            dot_col,
                        );
                    }
                }
            });
            ui.add_space(4.0);
        }

        ui.add_space(8.0);
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = Vec2::new(12.0, 4.0);
            leyenda_item(ui, pal, pal.periodo, "Periodo");
            leyenda_item(ui, pal, pal.fertil, "Fértil");
            leyenda_item(ui, pal, pal.ovulacion, "Ovulación");
        });
    });

    ui.add_space(12.0);

    // Panel del día seleccionado
    let sel = app.dia_seleccionado;
    let en_per_sel = esta_en_periodo_confirmado(&app.data, sel);
    let clave = sel.format("%Y-%m-%d").to_string();
    let n_sint = app
        .data
        .registros_diarios
        .get(&clave)
        .map(|r| r.sintomas_ids.len())
        .unwrap_or(0);

    glass_card(ui, pal, |ui| {
        ui.label(rich_bold(
            format!("Día {}", sel.format("%d/%m/%Y")),
            16.0,
            pal.text_primary,
        ));
        ui.add_space(2.0);
        let estado = if en_per_sel {
            format!("Periodo registrado · {} síntoma(s)", n_sint)
        } else if sel == pred.dia_ovulacion {
            format!("Día estimado de ovulación · {} síntoma(s)", n_sint)
        } else {
            format!("{} síntoma(s) registrados", n_sint)
        };
        ui.label(rich_reg(estado, 12.0, pal.text_secondary));
        ui.add_space(12.0);

        if en_per_sel {
            if boton_primario(ui, pal, "Finalizar periodo en este día", 44.0).clicked() {
                app.registrar_fin_periodo(sel, tiempo);
            }
        } else if boton_primario(ui, pal, "Iniciar periodo en este día", 44.0).clicked() {
            app.registrar_inicio_periodo(sel, tiempo);
        }
        ui.add_space(8.0);
        if boton_secundario(ui, pal, "Registrar síntomas de este día", 40.0).clicked() {
            app.cambiar_tab(Tab::Sintomas, tiempo);
        }
    });
}

fn leyenda_item(ui: &mut Ui, pal: &Paleta, color: Color32, texto: &str) {
    ui.horizontal(|ui| {
        let (r, _) = ui.allocate_exact_size(Vec2::splat(10.0), Sense::hover());
        ui.painter().circle_filled(r.center(), 4.0, color);
        ui.label(rich_reg(texto, 11.0, pal.text_secondary));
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
