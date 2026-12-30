use crate::models::{FuenteApp, ModoFondo, TemaAcento};
use crate::state::LunaGlassApp;
use crate::theme::{
    boton_primario, boton_secundario, color_acento, glass_card, slider_rustify, Paleta,
    AVATAR_TONES,
};
use egui::{Color32, Rounding, Sense, Stroke, TextEdit, Ui, Vec2};

pub fn render_ajustes(ui: &mut Ui, app: &mut LunaGlassApp, pal: &Paleta, tiempo: f64) {
    // Perfil activo (guardado automático silencioso)
    glass_card(ui, pal, |ui| {
        ui.label(
            egui::RichText::new("Perfil y cuenta")
                .size(18.0)
                .strong()
                .color(pal.text_primary),
        );
        ui.add_space(8.0);

        ui.label(egui::RichText::new("Nombre").small().color(pal.text_secondary));
        if ui
            .add_sized(
                Vec2::new(ui.available_width(), 40.0),
                TextEdit::singleline(&mut app.data.usuario.nombre_usuario)
                    .hint_text("Tu nombre")
                    .margin(egui::Margin::symmetric(12.0, 9.0)),
            )
            .changed()
        {
            app.marcar_cambio();
        }

        ui.add_space(6.0);
        ui.label(
            egui::RichText::new(format!("Correo: {}", app.data.usuario.email))
                .small()
                .color(pal.text_secondary),
        );
        if let Some(sync) = &app.data.ultima_sync {
            ui.label(
                egui::RichText::new(format!("Última copia en nube: {}", sync))
                    .small()
                    .color(pal.text_muted),
            );
        }

        ui.add_space(10.0);
        if boton_secundario(ui, pal, "Cambiar foto de perfil", 40.0).clicked() {
            app.modal_recorte = true;
        }
        ui.add_space(8.0);
        if boton_primario(ui, pal, "Guardar copia en mi correo", 42.0).clicked() {
            app.sincronizar_nube(tiempo);
        }

        ui.add_space(12.0);
        ui.label(
            egui::RichText::new("Color del aro (16 opciones)")
                .small()
                .color(pal.text_secondary),
        );
        ui.add_space(6.0);
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = Vec2::splat(6.0);
            for (idx, col) in AVATAR_TONES.iter().enumerate() {
                let activo = app.data.ajustes.avatar_aro_idx == idx;
                let (rect, resp) = ui.allocate_exact_size(Vec2::splat(32.0), Sense::click());
                if resp.clicked() {
                    app.data.ajustes.avatar_aro_idx = idx;
                    app.marcar_cambio();
                }
                ui.painter().circle_filled(rect.center(), 11.5, *col);
                if activo {
                    ui.painter()
                        .circle_stroke(rect.center(), 14.0, Stroke::new(2.2, pal.text_primary));
                }
            }
        });
    });

    ui.add_space(12.0);

    // Temas (12 opciones)
    glass_card(ui, pal, |ui| {
        ui.label(egui::RichText::new("Temas (12)").strong().color(pal.text_primary));
        ui.add_space(8.0);
        ui.horizontal_wrapped(|ui| {
            for modo in ModoFondo::ALL {
                let activo = app.data.ajustes.modo_fondo == modo;
                if ui
                    .add(
                        egui::Button::new(
                            egui::RichText::new(modo.nombre())
                                .small()
                                .color(if activo { Color32::WHITE } else { pal.text_primary }),
                        )
                        .fill(if activo { pal.accent } else { pal.surface_strong })
                        .stroke(Stroke::new(1.0, pal.border))
                        .rounding(Rounding::same(12.0)),
                    )
                    .clicked()
                {
                    app.data.ajustes.modo_fondo = modo;
                    app.marcar_cambio();
                }
            }
        });

        ui.add_space(12.0);
        ui.label(
            egui::RichText::new("Color de acento (10)")
                .strong()
                .color(pal.text_primary),
        );
        ui.add_space(8.0);
        ui.horizontal_wrapped(|ui| {
            for acento in TemaAcento::ALL {
                let activo = app.data.ajustes.tema_acento == acento;
                let col = color_acento(acento);
                if ui
                    .add(
                        egui::Button::new(
                            egui::RichText::new(acento.nombre())
                                .small()
                                .color(if activo { Color32::WHITE } else { pal.text_primary }),
                        )
                        .fill(if activo { col } else { pal.surface_strong })
                        .stroke(Stroke::new(1.5, col))
                        .rounding(Rounding::same(12.0)),
                    )
                    .clicked()
                {
                    app.data.ajustes.tema_acento = acento;
                    app.marcar_cambio();
                }
            }
        });

        ui.add_space(12.0);
        ui.label(
            egui::RichText::new("Fuente de letra")
                .strong()
                .color(pal.text_primary),
        );
        ui.add_space(8.0);
        ui.horizontal_wrapped(|ui| {
            for fuente in FuenteApp::ALL {
                let activo = app.data.ajustes.fuente == fuente;
                if ui
                    .add(
                        egui::Button::new(
                            egui::RichText::new(fuente.nombre())
                                .small()
                                .color(if activo { Color32::WHITE } else { pal.text_primary }),
                        )
                        .fill(if activo { pal.accent } else { pal.surface_strong })
                        .stroke(Stroke::new(1.0, pal.border))
                        .rounding(Rounding::same(12.0)),
                    )
                    .clicked()
                {
                    app.data.ajustes.fuente = fuente;
                    app.marcar_cambio();
                }
            }
        });

        ui.add_space(10.0);
        if ui
            .checkbox(&mut app.data.ajustes.fondo_animado, "Fondo animado")
            .changed()
        {
            app.marcar_cambio();
        }
    });

    ui.add_space(12.0);

    // Controles `-` / `+` alineados con ancho fijo (64.0 px central)
    glass_card(ui, pal, |ui| {
        ui.label(
            egui::RichText::new("Apariencia y ciclo")
                .strong()
                .color(pal.text_primary),
        );
        ui.add_space(8.0);

        let d_contraste = slider_rustify(
            ui,
            pal,
            "Contraste",
            &format!("{}%", (app.data.ajustes.contraste * 100.0).round() as i32),
        );
        if d_contraste != 0 {
            app.data.ajustes.contraste =
                (app.data.ajustes.contraste + d_contraste as f32 * 0.05).clamp(0.8, 1.3);
            app.marcar_cambio();
        }

        let d_texto = slider_rustify(
            ui,
            pal,
            "Tamaño de texto",
            &format!("{}%", (app.data.ajustes.escala_texto * 100.0).round() as i32),
        );
        if d_texto != 0 {
            app.data.ajustes.escala_texto =
                (app.data.ajustes.escala_texto + d_texto as f32 * 0.05).clamp(0.85, 1.3);
            app.marcar_cambio();
        }

        let d_margen = slider_rustify(
            ui,
            pal,
            "Márgenes",
            &format!("{} px", app.data.ajustes.margen_horizontal.round() as i32),
        );
        if d_margen != 0 {
            app.data.ajustes.margen_horizontal =
                (app.data.ajustes.margen_horizontal + d_margen as f32 * 2.0).clamp(10.0, 28.0);
            app.marcar_cambio();
        }

        let d_ciclo = slider_rustify(
            ui,
            pal,
            "Ciclo base",
            &format!("{} d", app.data.ajustes.duracion_ciclo_base),
        );
        if d_ciclo != 0 {
            app.data.ajustes.duracion_ciclo_base =
                (app.data.ajustes.duracion_ciclo_base + d_ciclo as i64).clamp(21, 45);
            app.marcar_cambio();
        }

        let d_per = slider_rustify(
            ui,
            pal,
            "Periodo base",
            &format!("{} d", app.data.ajustes.duracion_periodo_base),
        );
        if d_per != 0 {
            app.data.ajustes.duracion_periodo_base =
                (app.data.ajustes.duracion_periodo_base + d_per as i64).clamp(2, 10);
            app.marcar_cambio();
        }

        let d_lutea = slider_rustify(
            ui,
            pal,
            "Fase lútea",
            &format!("{} d", app.data.ajustes.fase_lutea_dias),
        );
        if d_lutea != 0 {
            app.data.ajustes.fase_lutea_dias =
                (app.data.ajustes.fase_lutea_dias + d_lutea as i64).clamp(10, 16);
            app.marcar_cambio();
        }
    });

    ui.add_space(12.0);

    // Sesión y reset
    glass_card(ui, pal, |ui| {
        if boton_secundario(ui, pal, "Cerrar sesión", 40.0).clicked() {
            app.cerrar_sesion(tiempo);
        }
        ui.add_space(8.0);
        if ui
            .add_sized(
                Vec2::new(ui.available_width(), 42.0),
                egui::Button::new(
                    egui::RichText::new("Restablecer todo")
                        .strong()
                        .color(Color32::WHITE),
                )
                .fill(pal.danger)
                .rounding(Rounding::same(14.0)),
            )
            .clicked()
        {
            app.modal_reset = true;
        }
    });
}
