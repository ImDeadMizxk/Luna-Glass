use crate::data::{esta_en_periodo_confirmado, fecha_key};
use crate::models::{CategoriaSintoma, NivelFlujo};
use crate::state::LunaGlassApp;
use crate::theme::typography::{font_reg, rich_bold, rich_reg};
use crate::theme::{boton_primario, glass_card, Paleta};
use crate::ui::components::mood::render_card_animo;
use egui::{Align, Color32, Id, Margin, Pos2, Rect, Rounding, Stroke, TextEdit, Ui, Vec2};

fn asegurar_campo_visible(ui: &Ui, resp: &egui::Response, extra_bottom: f32) {
    let key = Id::new("ultimo_campo_enfocado");
    let prev: Option<Id> = ui
        .ctx()
        .data(|d| d.get_temp::<Option<Id>>(key))
        .unwrap_or(None);

    if resp.has_focus() {
        let recien_enfocado = resp.gained_focus() || prev != Some(resp.id);
        let frame_key = Id::new(("scroll_frames_campo", resp.id));
        let restantes: u8 = if recien_enfocado {
            8
        } else {
            ui.ctx().data(|d| d.get_temp(frame_key)).unwrap_or(0)
        };
        if restantes > 0 {
            let visual_kb = ui
                .ctx()
                .data(|d| d.get_temp::<bool>(Id::new("kb_visual_activo")))
                .unwrap_or(false);
            let bottom_extra = if visual_kb {
                extra_bottom
            } else {
                extra_bottom + 24.0_f32
            };
            let target = Rect::from_min_max(
                Pos2::new(resp.rect.left(), resp.rect.top() - 18.0_f32),
                Pos2::new(resp.rect.right(), resp.rect.bottom() + bottom_extra),
            );
            let align = if visual_kb {
                Align::BOTTOM
            } else {
                Align::Center
            };
            ui.scroll_to_rect(target, Some(align));
            ui.ctx()
                .data_mut(|d| d.insert_temp(frame_key, restantes - 1));
            ui.ctx().request_repaint();
        }
        ui.ctx().data_mut(|d| d.insert_temp(key, Some(resp.id)));
    } else if prev == Some(resp.id) && !ui.ctx().wants_keyboard_input() {
        ui.ctx().data_mut(|d| d.insert_temp(key, None::<Id>));
    }
}

pub fn render_sintomas(ui: &mut Ui, app: &mut LunaGlassApp, pal: &Paleta, tiempo: f64) {
    let fecha = app.dia_seleccionado;
    let key = fecha_key(fecha);

    glass_card(ui, pal, |ui| {
        ui.label(rich_bold(
            format!("Síntomas del {}", fecha.format("%d/%m/%Y")),
            20.0_f32,
            pal.text_primary,
        ));
        ui.add_space(2.0_f32);
        ui.label(rich_reg(
            "Toca tus síntomas y flujo: tu estado de ánimo y periodo se calculan solos.",
            12.0_f32,
            pal.text_secondary,
        ));
    });

    ui.add_space(12.0_f32);

    glass_card(ui, pal, |ui| {
        render_card_animo(ui, &app.data, pal, fecha, tiempo);
    });

    ui.add_space(12.0_f32);

    glass_card(ui, pal, |ui| {
        ui.label(rich_bold("Nivel de flujo", 16.0_f32, pal.text_primary));
        ui.add_space(2.0_f32);
        ui.label(rich_reg(
            "Flujo ligero, medio o abundante marca el día como periodo automáticamente.",
            12.0_f32,
            pal.text_muted,
        ));
        ui.add_space(8.0_f32);
        let flujo_actual = app
            .data
            .registros_diarios
            .get(&key)
            .map(|r| r.flujo)
            .unwrap_or_default();

        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = Vec2::new(8.0_f32, 8.0_f32);
            for nivel in NivelFlujo::ALL {
                let activo = flujo_actual == nivel;
                let borde = if activo {
                    Color32::from_rgba_unmultiplied(255, 255, 255, 80)
                } else {
                    pal.border
                };
                if ui
                    .add(
                        egui::Button::new(if activo {
                            rich_bold(nivel.nombre(), 12.0_f32, Color32::WHITE)
                        } else {
                            rich_reg(nivel.nombre(), 12.0_f32, pal.text_primary)
                        })
                        .fill(if activo {
                            pal.periodo
                        } else {
                            pal.surface_strong
                        })
                        .stroke(Stroke::new(1.0_f32, borde))
                        .min_size(Vec2::new(0.0_f32, 38.0_f32))
                        .rounding(Rounding::same(16.0_f32)),
                    )
                    .clicked()
                {
                    app.registro_de(fecha).flujo = nivel;
                    if matches!(
                        nivel,
                        NivelFlujo::Ligero | NivelFlujo::Medio | NivelFlujo::Abundante
                    ) && !esta_en_periodo_confirmado(&app.data, fecha)
                    {
                        app.registrar_inicio_periodo(fecha, tiempo);
                    } else {
                        app.marcar_cambio();
                    }
                }
            }
        });
    });

    ui.add_space(12.0_f32);

    let categorias = [
        CategoriaSintoma::Fisico,
        CategoriaSintoma::Emocional,
        CategoriaSintoma::SuenoEnergia,
        CategoriaSintoma::PielDigestivo,
        CategoriaSintoma::Personalizado,
    ];

    let catalogo = app.data.catalogo_sintomas.clone();
    for cat in categorias {
        let items: Vec<_> = catalogo.iter().filter(|s| s.categoria == cat).collect();
        if items.is_empty() {
            continue;
        }

        glass_card(ui, pal, |ui| {
            ui.label(rich_bold(cat.nombre(), 16.0_f32, pal.text_primary));
            ui.add_space(8.0_f32);
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = Vec2::new(8.0_f32, 8.0_f32);
                for item in items {
                    let activo = app
                        .data
                        .registros_diarios
                        .get(&key)
                        .map(|r| r.sintomas_ids.iter().any(|id| id == &item.id))
                        .unwrap_or(false);
                    let borde = if activo {
                        Color32::from_rgba_unmultiplied(255, 255, 255, 80)
                    } else {
                        pal.border
                    };

                    if ui
                        .add(
                            egui::Button::new(if activo {
                                rich_bold(&item.nombre, 12.0_f32, pal.on_accent)
                            } else {
                                rich_reg(&item.nombre, 12.0_f32, pal.text_primary)
                            })
                            .fill(if activo {
                                pal.accent
                            } else {
                                pal.surface_strong
                            })
                            .stroke(Stroke::new(1.0_f32, borde))
                            .min_size(Vec2::new(0.0_f32, 38.0_f32))
                            .rounding(Rounding::same(16.0_f32)),
                        )
                        .clicked()
                    {
                        app.toggle_sintoma(fecha, &item.id);
                    }
                }
            });
        });
        ui.add_space(10.0_f32);
    }

    glass_card(ui, pal, |ui| {
        ui.label(rich_bold("Notas del día", 16.0_f32, pal.text_primary));
        ui.add_space(8.0_f32);
        let reg = app.registro_de(fecha);
        let resp_notas = ui.add_sized(
            Vec2::new(ui.available_width(), 78.0_f32),
            TextEdit::multiline(&mut reg.notas)
                .font(font_reg(14.0_f32))
                .hint_text("Escribe cómo te sentiste hoy, medicamentos, etc.")
                .margin(Margin::symmetric(12.0_f32, 10.0_f32)),
        );
        asegurar_campo_visible(ui, &resp_notas, 20.0_f32);
        if resp_notas.changed() {
            app.marcar_cambio();
        }
    });

    ui.add_space(10.0_f32);

    glass_card(ui, pal, |ui| {
        ui.label(rich_bold(
            "Agregar síntoma propio",
            16.0_f32,
            pal.text_primary,
        ));
        ui.add_space(8.0_f32);
        let resp_nuevo = ui.add_sized(
            Vec2::new(ui.available_width(), 44.0_f32),
            TextEdit::singleline(&mut app.nuevo_sintoma_nombre)
                .font(font_reg(14.0_f32))
                .hint_text("Ej. Migraña, antojo dulce...")
                .margin(Margin::symmetric(12.0_f32, 10.0_f32)),
        );
        // Incluye la altura del botón "Guardar nuevo síntoma" para que quede justo sobre el teclado
        asegurar_campo_visible(ui, &resp_nuevo, 76.0_f32);
        ui.add_space(10.0_f32);
        if boton_primario(ui, pal, "Guardar nuevo síntoma", 46.0_f32).clicked() {
            app.agregar_sintoma_propio(tiempo);
        }
    });
}
