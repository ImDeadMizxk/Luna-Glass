use crate::models::{ModoFondo, TemaAcento};
use crate::state::LunaGlassApp;
use crate::theme::typography::{font_reg, rich_bold, rich_reg};
use crate::theme::{
    boton_primario, boton_secundario, color_acento, glass_card, slider_rustify, Paleta,
    AVATAR_TONES,
};
use egui::{Align, Color32, Id, Margin, Pos2, Rect, Rounding, Sense, Stroke, TextEdit, Ui, Vec2};

fn asegurar_campo_visible(ui: &Ui, resp: &egui::Response) {
    let key = Id::new("ultimo_campo_enfocado");
    let prev: Option<Id> = ui
        .ctx()
        .data(|d| d.get_temp::<Option<Id>>(key))
        .unwrap_or(None);

    if resp.has_focus() {
        let recien_enfocado = resp.gained_focus() || prev != Some(resp.id);
        let frame_key = Id::new(("scroll_frames_campo", resp.id));
        let restantes: u8 = if recien_enfocado {
            6
        } else {
            ui.ctx().data(|d| d.get_temp(frame_key)).unwrap_or(0)
        };
        if restantes > 0 {
            let target = Rect::from_min_max(
                Pos2::new(resp.rect.left(), resp.rect.top() - 52.0_f32),
                Pos2::new(resp.rect.right(), resp.rect.bottom() + 180.0_f32),
            );
            ui.scroll_to_rect(target, Some(Align::TOP));
            ui.ctx()
                .data_mut(|d| d.insert_temp(frame_key, restantes - 1));
            ui.ctx().request_repaint();
        }
        ui.ctx().data_mut(|d| d.insert_temp(key, Some(resp.id)));
    } else if prev == Some(resp.id) && !ui.ctx().wants_keyboard_input() {
        ui.ctx().data_mut(|d| d.insert_temp(key, None::<Id>));
    }
}

pub fn render_ajustes(ui: &mut Ui, app: &mut LunaGlassApp, pal: &Paleta, tiempo: f64) {
    // Perfil activo (guardado automático silencioso)
    glass_card(ui, pal, |ui| {
        ui.label(rich_bold("Perfil y cuenta", 18.0_f32, pal.text_primary));
        ui.add_space(8.0_f32);

        ui.label(rich_reg("Nombre", 12.0_f32, pal.text_secondary));
        let resp_nombre = ui.add_sized(
            Vec2::new(ui.available_width(), 44.0_f32),
            TextEdit::singleline(&mut app.data.usuario.nombre_usuario)
                .font(font_reg(14.0_f32))
                .hint_text("Tu nombre")
                .margin(Margin::symmetric(12.0_f32, 10.0_f32)),
        );
        asegurar_campo_visible(ui, &resp_nombre);
        if resp_nombre.changed() {
            app.marcar_cambio();
        }

        ui.add_space(6.0_f32);
        ui.label(rich_reg(
            format!("Correo: {}", app.data.usuario.email),
            12.0_f32,
            pal.text_secondary,
        ));
        if let Some(sync) = &app.data.ultima_sync {
            ui.label(rich_reg(
                format!("Última copia en nube: {}", sync),
                12.0_f32,
                pal.text_muted,
            ));
        }

        ui.add_space(10.0_f32);
        if boton_secundario(ui, pal, "Cambiar foto de perfil", 40.0_f32).clicked() {
            app.modal_recorte = true;
        }
        ui.add_space(8.0_f32);
        if boton_primario(ui, pal, "Guardar copia en mi correo", 42.0_f32).clicked() {
            app.sincronizar_nube(tiempo);
        }

        ui.add_space(12.0_f32);
        ui.label(rich_reg(
            "Color del aro (16 opciones)",
            12.0_f32,
            pal.text_secondary,
        ));
        ui.add_space(6.0_f32);
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = Vec2::splat(6.0_f32);
            for (idx, col) in AVATAR_TONES.iter().enumerate() {
                let activo = app.data.ajustes.avatar_aro_idx == idx;
                let (rect, resp) = ui.allocate_exact_size(Vec2::splat(32.0_f32), Sense::click());
                if resp.clicked() {
                    app.data.ajustes.avatar_aro_idx = idx;
                    app.marcar_cambio();
                }
                ui.painter().circle_filled(rect.center(), 11.5_f32, *col);
                if activo {
                    ui.painter().circle_stroke(
                        rect.center(),
                        14.0_f32,
                        Stroke::new(2.2_f32, pal.text_primary),
                    );
                }
            }
        });
    });

    ui.add_space(12.0_f32);

    // Temas (12 opciones)
    glass_card(ui, pal, |ui| {
        ui.label(rich_bold("Temas (12)", 16.0_f32, pal.text_primary));
        ui.add_space(8.0_f32);
        ui.horizontal_wrapped(|ui| {
            for modo in ModoFondo::ALL {
                let activo = app.data.ajustes.modo_fondo == modo;
                if ui
                    .add(
                        egui::Button::new(if activo {
                            rich_bold(modo.nombre(), 12.0_f32, pal.on_accent)
                        } else {
                            rich_reg(modo.nombre(), 12.0_f32, pal.text_primary)
                        })
                        .fill(if activo {
                            pal.accent
                        } else {
                            pal.surface_strong
                        })
                        .stroke(Stroke::new(1.0_f32, pal.border))
                        .rounding(Rounding::same(12.0_f32)),
                    )
                    .clicked()
                {
                    app.data.ajustes.modo_fondo = modo;
                    app.marcar_cambio();
                }
            }
        });

        ui.add_space(12.0_f32);
        ui.label(rich_bold(
            "Color de acento (10)",
            16.0_f32,
            pal.text_primary,
        ));
        ui.add_space(8.0_f32);
        ui.horizontal_wrapped(|ui| {
            for acento in TemaAcento::ALL {
                let activo = app.data.ajustes.tema_acento == acento;
                let col = color_acento(acento);
                if ui
                    .add(
                        egui::Button::new(if activo {
                            rich_bold(acento.nombre(), 12.0_f32, Color32::WHITE)
                        } else {
                            rich_reg(acento.nombre(), 12.0_f32, pal.text_primary)
                        })
                        .fill(if activo { col } else { pal.surface_strong })
                        .stroke(Stroke::new(1.5_f32, col))
                        .rounding(Rounding::same(12.0_f32)),
                    )
                    .clicked()
                {
                    app.data.ajustes.tema_acento = acento;
                    app.marcar_cambio();
                }
            }
        });

        ui.add_space(10.0_f32);
        if ui
            .checkbox(
                &mut app.data.ajustes.fondo_animado,
                rich_reg("Fondo animado", 14.0_f32, pal.text_primary),
            )
            .changed()
        {
            app.marcar_cambio();
        }
    });

    ui.add_space(12.0_f32);

    // Controles `-` / `+` alineados con ancho fijo (64.0 px central)
    glass_card(ui, pal, |ui| {
        ui.label(rich_bold(
            "Apariencia y ciclo",
            16.0_f32,
            pal.text_primary,
        ));
        ui.add_space(8.0_f32);

        let d_contraste = slider_rustify(
            ui,
            pal,
            "Contraste",
            &format!("{}%", (app.data.ajustes.contraste * 100.0_f32).round() as i32),
        );
        if d_contraste != 0 {
            app.data.ajustes.contraste =
                (app.data.ajustes.contraste + d_contraste as f32 * 0.05_f32).clamp(0.8_f32, 1.3_f32);
            app.marcar_cambio();
        }

        let d_texto = slider_rustify(
            ui,
            pal,
            "Tamaño de texto",
            &format!(
                "{}%",
                (app.data.ajustes.escala_texto * 100.0_f32).round() as i32
            ),
        );
        if d_texto != 0 {
            app.data.ajustes.escala_texto = (app.data.ajustes.escala_texto
                + d_texto as f32 * 0.05_f32)
                .clamp(0.85_f32, 1.3_f32);
            app.marcar_cambio();
        }

        let d_margen = slider_rustify(
            ui,
            pal,
            "Márgenes",
            &format!("{} px", app.data.ajustes.margen_horizontal.round() as i32),
        );
        if d_margen != 0 {
            app.data.ajustes.margen_horizontal = (app.data.ajustes.margen_horizontal
                + d_margen as f32 * 2.0_f32)
                .clamp(10.0_f32, 28.0_f32);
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

    ui.add_space(12.0_f32);

    // Sesión y reset
    glass_card(ui, pal, |ui| {
        if boton_secundario(ui, pal, "Cerrar sesión", 40.0_f32).clicked() {
            app.cerrar_sesion(tiempo);
        }
        ui.add_space(8.0_f32);
        if ui
            .add_sized(
                Vec2::new(ui.available_width(), 42.0_f32),
                egui::Button::new(rich_bold("Restablecer todo", 14.0_f32, Color32::WHITE))
                    .fill(pal.danger)
                    .rounding(Rounding::same(14.0_f32)),
            )
            .clicked()
        {
            app.modal_reset = true;
        }
    });
}
