use crate::data::fecha_key;
use crate::models::{CategoriaSintoma, NivelFlujo};
use crate::state::LunaGlassApp;
use crate::theme::{boton_primario, glass_card, Paleta};
use egui::{Color32, Rounding, Stroke, TextEdit, Ui, Vec2};

pub fn render_sintomas(ui: &mut Ui, app: &mut LunaGlassApp, pal: &Paleta, tiempo: f64) {
    let fecha = app.dia_seleccionado;
    let key = fecha_key(fecha);

    glass_card(ui, pal, |ui| {
        ui.label(
            egui::RichText::new(format!("Síntomas del {}", fecha.format("%d/%m/%Y")))
                .size(19.0)
                .strong()
                .color(pal.text_primary),
        );
        ui.label(
            egui::RichText::new("Toca para seleccionar o quitar. Se guarda automáticamente.")
                .small()
                .color(pal.text_secondary),
        );
    });

    ui.add_space(12.0);

    // Nivel de flujo
    glass_card(ui, pal, |ui| {
        ui.label(egui::RichText::new("Flujo").strong().color(pal.text_primary));
        ui.add_space(8.0);
        let flujo_actual = app
            .data
            .registros_diarios
            .get(&key)
            .map(|r| r.flujo)
            .unwrap_or_default();

        ui.horizontal_wrapped(|ui| {
            for nivel in NivelFlujo::ALL {
                let activo = flujo_actual == nivel;
                if ui
                    .add(
                        egui::Button::new(
                            egui::RichText::new(nivel.nombre())
                                .small()
                                .color(if activo { Color32::WHITE } else { pal.text_primary }),
                        )
                        .fill(if activo { pal.periodo } else { pal.surface_strong })
                        .stroke(Stroke::new(1.0, pal.border))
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
            ui.label(egui::RichText::new(cat.nombre()).strong().color(pal.text_primary));
            ui.add_space(8.0);
            ui.horizontal_wrapped(|ui| {
                for item in items {
                    let activo = app
                        .data
                        .registros_diarios
                        .get(&key)
                        .map(|r| r.sintomas_ids.iter().any(|id| id == &item.id))
                        .unwrap_or(false);

                    if ui
                        .add(
                            egui::Button::new(
                                egui::RichText::new(&item.nombre)
                                    .small()
                                    .color(if activo { Color32::WHITE } else { pal.text_primary }),
                            )
                            .fill(if activo { pal.accent } else { pal.surface_strong })
                            .stroke(Stroke::new(1.0, pal.border))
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
        ui.label(egui::RichText::new("Notas del día").strong().color(pal.text_primary));
        ui.add_space(6.0);
        let reg = app.registro_de(fecha);
        if ui
            .add_sized(
                Vec2::new(ui.available_width(), 64.0),
                TextEdit::multiline(&mut reg.notas)
                    .hint_text("Escribe cómo te sentiste hoy, medicamentos, etc."),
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
                .strong()
                .color(pal.text_primary),
        );
        ui.add_space(6.0);
        ui.add_sized(
            Vec2::new(ui.available_width(), 38.0),
            TextEdit::singleline(&mut app.nuevo_sintoma_nombre)
                .hint_text("Ej. Migraña, antojo dulce..."),
        );
        ui.add_space(8.0);
        if boton_primario(ui, pal, "Guardar nuevo síntoma", 38.0).clicked() {
            app.agregar_sintoma_propio(tiempo);
        }
    });
}
