use crate::data::{
    calcular_prediccion, esta_en_periodo_confirmado, esta_en_periodo_estimado, fecha_key,
};
use crate::models::Tab;
use crate::state::LunaGlassApp;
use crate::theme::{boton_primario, boton_secundario, glass_card, Paleta};
use chrono::{Datelike, Local, NaiveDate};
use egui::{Align2, Color32, FontId, Rounding, Sense, Stroke, Ui, Vec2};

pub fn render_calendario(ui: &mut Ui, app: &mut LunaGlassApp, pal: &Paleta, tiempo: f64) {
    let hoy = Local::now().date_naive();
    let pred = calcular_prediccion(&app.data);

    glass_card(ui, pal, |ui| {
        // Cabecera de mes con "<" y ">"
        ui.horizontal(|ui| {
            if ui
                .add_sized(
                    Vec2::new(38.0, 36.0),
                    egui::Button::new(egui::RichText::new("<").strong().color(pal.text_primary))
                        .fill(pal.surface_strong)
                        .stroke(Stroke::new(1.0, pal.border))
                        .rounding(Rounding::same(12.0)),
                )
                .clicked()
            {
                app.cambiar_mes(-1);
            }

            ui.with_layout(
                egui::Layout::centered_and_justified(egui::Direction::LeftToRight),
                |ui| {
                    let titulo = format!("{} {}", nombre_mes(app.cal_mes), app.cal_anio);
                    ui.label(
                        egui::RichText::new(titulo)
                            .size(18.5)
                            .strong()
                            .color(pal.text_primary),
                    );
                },
            );

            if ui
                .add_sized(
                    Vec2::new(38.0, 36.0),
                    egui::Button::new(egui::RichText::new(">").strong().color(pal.text_primary))
                        .fill(pal.surface_strong)
                        .stroke(Stroke::new(1.0, pal.border))
                        .rounding(Rounding::same(12.0)),
                )
                .clicked()
            {
                app.cambiar_mes(1);
            }
        });

        ui.add_space(12.0);

        // Nombres de días
        let dias_sem = ["L", "M", "X", "J", "V", "S", "D"];
        ui.columns(7, |cols| {
            for (i, d) in dias_sem.iter().enumerate() {
                cols[i].vertical_centered(|ui| {
                    ui.label(egui::RichText::new(*d).small().strong().color(pal.text_muted));
                });
            }
        });

        ui.add_space(6.0);

        let primero = NaiveDate::from_ymd_opt(app.cal_anio, app.cal_mes, 1).unwrap_or(hoy);
        let offset = primero.weekday().num_days_from_monday() as i32;
        let dias_en_mes = dias_del_mes(app.cal_anio, app.cal_mes) as i32;
        let total_celdas = ((offset + dias_en_mes + 6) / 7) * 7;

        let mut celda = 0;
        while celda < total_celdas {
            ui.columns(7, |cols| {
                for c in 0..7 {
                    let dia_num = (celda + c) - offset + 1;
                    if dia_num < 1 || dia_num > dias_en_mes {
                        cols[c as usize].allocate_space(Vec2::new(24.0, 42.0));
                        continue;
                    }

                    let fecha = NaiveDate::from_ymd_opt(app.cal_anio, app.cal_mes, dia_num as u32)
                        .unwrap_or(hoy);
                    let confirmado = esta_en_periodo_confirmado(&app.data, fecha);
                    let estimado = !confirmado && esta_en_periodo_estimado(&app.data, fecha);
                    let fertil = fecha >= pred.fertil_inicio && fecha <= pred.fertil_fin;
                    let ovul = fecha == pred.dia_ovulacion;
                    let tiene_sintomas = app
                        .data
                        .registros_diarios
                        .get(&fecha_key(fecha))
                        .map(|r| !r.sintomas_ids.is_empty() || !r.notas.is_empty())
                        .unwrap_or(false);
                    let seleccionado = fecha == app.dia_seleccionado;
                    let es_hoy = fecha == hoy;

                    let bg = if confirmado {
                        pal.periodo
                    } else if estimado {
                        pal.periodo_estimado
                    } else if ovul {
                        pal.ovulacion
                    } else if fertil {
                        Color32::from_rgba_unmultiplied(
                            pal.fertil.r(),
                            pal.fertil.g(),
                            pal.fertil.b(),
                            105,
                        )
                    } else {
                        Color32::TRANSPARENT
                    };

                    let (rect, resp) = cols[c as usize].allocate_exact_size(
                        Vec2::new(cols[c as usize].available_width(), 42.0),
                        Sense::click(),
                    );
                    if resp.clicked() {
                        app.dia_seleccionado = fecha;
                    }

                    let painter = cols[c as usize].painter();
                    let pill = rect.shrink(2.5);
                    if bg != Color32::TRANSPARENT {
                        painter.rect_filled(pill, Rounding::same(12.0), bg);
                    }
                    if seleccionado {
                        painter.rect_stroke(
                            pill,
                            Rounding::same(12.0),
                            Stroke::new(2.0, pal.text_primary),
                        );
                    } else if es_hoy {
                        painter.rect_stroke(
                            pill,
                            Rounding::same(12.0),
                            Stroke::new(1.6, pal.accent),
                        );
                    }

                    let text_col = if confirmado || ovul {
                        Color32::WHITE
                    } else {
                        pal.text_primary
                    };

                    painter.text(
                        pill.center() - Vec2::new(0.0, if tiene_sintomas { 2.5 } else { 0.0 }),
                        Align2::CENTER_CENTER,
                        format!("{}", dia_num),
                        FontId::proportional(13.5),
                        text_col,
                    );

                    if tiene_sintomas {
                        painter.circle_filled(
                            pill.center() + Vec2::new(0.0, 11.5),
                            2.4,
                            if confirmado || ovul {
                                Color32::WHITE
                            } else {
                                pal.accent
                            },
                        );
                    }
                }
            });
            celda += 7;
        }

        ui.add_space(12.0);
        // Leyenda
        ui.horizontal_wrapped(|ui| {
            chip_leyenda(ui, pal.periodo, "Periodo", pal);
            chip_leyenda(ui, pal.periodo_estimado, "Estimado", pal);
            chip_leyenda(ui, pal.fertil, "Fértil", pal);
            chip_leyenda(ui, pal.ovulacion, "Ovulación", pal);
        });
    });

    ui.add_space(12.0);

    // Panel inferior del día seleccionado
    let sel = app.dia_seleccionado;
    glass_card(ui, pal, |ui| {
        ui.label(
            egui::RichText::new(format!("Día seleccionado: {}", sel.format("%d/%m/%Y")))
                .size(16.0)
                .strong()
                .color(pal.text_primary),
        );
        ui.add_space(4.0);

        let cant_sint = app
            .data
            .registros_diarios
            .get(&fecha_key(sel))
            .map(|r| r.sintomas_ids.len())
            .unwrap_or(0);
        ui.label(
            egui::RichText::new(format!("Síntomas registrados: {}", cant_sint))
                .small()
                .color(pal.text_secondary),
        );

        ui.add_space(12.0);
        if boton_primario(ui, pal, "Marcar inicio de periodo aquí", 42.0).clicked() {
            app.registrar_inicio_periodo(sel, tiempo);
        }
        ui.add_space(8.0);
        if boton_secundario(ui, pal, "Marcar fin de periodo aquí", 40.0).clicked() {
            app.registrar_fin_periodo(sel, tiempo);
        }
        ui.add_space(8.0);
        if boton_secundario(ui, pal, "Editar síntomas y notas de este día", 40.0).clicked() {
            app.cambiar_tab(Tab::Sintomas, tiempo);
        }
    });
}

fn chip_leyenda(ui: &mut Ui, color: Color32, texto: &str, pal: &Paleta) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(10.0, 10.0), Sense::hover());
    ui.painter().circle_filled(rect.center(), 4.5, color);
    ui.label(egui::RichText::new(texto).small().color(pal.text_secondary));
    ui.add_space(8.0);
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

fn dias_del_mes(anio: i32, mes: u32) -> u32 {
    let (next_a, next_m) = if mes == 12 { (anio + 1, 1) } else { (anio, mes + 1) };
    let next = NaiveDate::from_ymd_opt(next_a, next_m, 1).unwrap();
    let curr = NaiveDate::from_ymd_opt(anio, mes, 1).unwrap();
    (next - curr).num_days() as u32
}
