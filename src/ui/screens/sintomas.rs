use crate::data::fecha_key;
use crate::models::{CategoriaSintoma, NivelFlujo};
use crate::state::LunaGlassApp;
use crate::theme::{boton_primario, glass_card, Paleta};
use egui::{Color32, Margin, Rounding, Stroke, TextEdit, Ui, Vec2};

pub fn render_sintomas(ui: &mut Ui, app: &mut LunaGlassApp, pal: &Paleta, tiempo: f64) {
    let fecha = app.dia_seleccionado;
    let key = fecha_key(fecha);

    glass_card(ui, pal, |ui| {
        ui.label(
            egui::RichText::new(format!("Síntomas del {}", fecha.format("%d/%m/%Y")))
                .size(20.0)
                .strong()
                .color(pal.text_primary),
        );
        ui.add_space(2.0);
        ui.label(
            egui::RichText::new("Toca para seleccionar o quitar los síntomas de este día.")
                .small()
                .color(pal.text_secondary),
        );
    });

    ui.add_space(12.0);

    // Nivel de flujo
    glass_card(ui, pal, |ui| {
        ui.label(
            egui::RichText::new("Nivel de flujo")
                .size(15.5)
                .strong()
                .color(pal.text_primary),
        );
        ui.add_space(8.0);
        let flujo_actual = app
            .data
            .registros_diarios
            .get(&key)
            .map(|r| r.flujo)
            .unwrap_or_default();

        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = Vec2::new(8.0, 8.0);
            for nivel in NivelFlujo::ALL {
                let activo = flujo_actual == nivel;
                let borde = if activo {
                    Color32::from_rgba_unmultiplied(255, 255, 255, 70)
                } else {
                    pal.border
                };
                if ui
                    .add(
                        egui::Button::new(
                            egui::RichText::new(nivel.nombre())
                                .small()
                                .strong()
                                .color(if activo { Color32::WHITE } else { pal.text_primary }),
                        )
                        .fill(if activo { pal.periodo } else { pal.surface_strong })
                        .stroke(Stroke::new(1.0, borde))
                        .min_size(Vec2::new(0.0, 34.0))
                        .rounding(Rounding::same(14.0)),
                    )
                    .clicked()
                {
                    app.registro_de(fecha).flujo = nivel;
                    app.marcar_cambio();
                }
            }
        });
    });

    ui.add_space(12.0);

    // Síntomas por categoría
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
            ui.label(
                egui::RichText::new(cat.nombre())
                    .size(15.5)
                    .strong()
                    .color(pal.text_primary),
            );
            ui.add_space(8.0);
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = Vec2::new(8.0, 8.0);
                for item in items {
                    let activo = app
                        .data
                        .registros_diarios
                        .get(&key)
                        .map(|r| r.sintomas_ids.iter().any(|id| id == &item.id))
                        .unwrap_or(false);
                    let borde = if activo {
                        Color32::from_rgba_unmultiplied(255, 255, 255, 70)
                    } else {
                        pal.border
                    };

                    if ui
                        .add(
                            egui::Button::new(
                                egui::RichText::new(&item.nombre)
                                    .small()
                                    .color(if activo { Color32::WHITE } else { pal.text_primary }),
                            )
                            .fill(if activo { pal.accent } else { pal.surface_strong })
                            .stroke(Stroke::new(1.0, borde))
                            .min_size(Vec2::new(0.0, 34.0))
                            .rounding(Rounding::same(14.0)),
                        )
                        .clicked()
                    {
                        app.toggle_sintoma(fecha, &item.id);
                    }
                }
            });
        });
        ui.add_space(10.0);
    }

    // Notas del día
    glass_card(ui, pal, |ui| {
        ui.label(
            egui::RichText::new("Notas del día")
                .size(15.5)
                .strong()
                .color(pal.text_primary),
        );
        ui.add_space(8.0);
        let reg = app.registro_de(fecha);
        if ui
            .add_sized(
                Vec2::new(ui.available_width(), 72.0),
                TextEdit::multiline(&mut reg.notas)
                    .hint_text("Escribe cómo te sentiste hoy, medicamentos, etc.")
                    .margin(Margin::symmetric(12.0, 10.0)),
            )
            .changed()
        {
            app.marcar_cambio();
        }
    });

    ui.add_space(10.0);

    // Crear síntoma propio
    glass_card(ui, pal, |ui| {
        ui.label(
            egui::RichText::new("Agregar síntoma propio")
                .size(15.5)
                .strong()
                .color(pal.text_primary),
        );
        ui.add_space(8.0);
        ui.add_sized(
            Vec2::new(ui.available_width(), 40.0),
            TextEdit::singleline(&mut app.nuevo_sintoma_nombre)
                .hint_text("Ej. Migraña, antojo dulce...")
                .margin(Margin::symmetric(12.0, 9.0)),
        );
        ui.add_space(8.0);
        if boton_primario(ui, pal, "Guardar nuevo síntoma", 42.0).clicked() {
            app.agregar_sintoma_propio(tiempo);
        }
    });
}
