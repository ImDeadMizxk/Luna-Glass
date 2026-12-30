use crate::state::LunaGlassApp;
use crate::theme::{avatar_tone, boton_primario, boton_secundario, Paleta};
use egui::{Align2, Color32, Context, FontId, Rounding, Stroke, Vec2};

pub fn render_modal_recorte(ctx: &Context, app: &mut LunaGlassApp, pal: &Paleta, tiempo: f64) {
    if !app.modal_recorte {
        return;
    }

    let screen = ctx.screen_rect();
    egui::Area::new(egui::Id::new("modal_recorte_bg"))
        .fixed_pos(screen.min)
        .show(ctx, |ui| {
            ui.painter().rect_filled(
                screen,
                Rounding::ZERO,
                Color32::from_rgba_unmultiplied(0, 0, 0, 175),
            );
            ui.allocate_space(screen.size());
        });

    egui::Window::new("Foto de perfil")
        .collapsible(false)
        .resizable(false)
        .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
        .frame(
            egui::Frame::none()
                .fill(pal.surface_strong)
                .stroke(Stroke::new(1.0, pal.border))
                .rounding(Rounding::same(22.0))
                .inner_margin(egui::Margin::same(18.0)),
        )
        .show(ctx, |ui| {
            ui.set_width((screen.width() - 48.0).clamp(260.0, 360.0));
            ui.label(
                egui::RichText::new("Encuadre circular de avatar")
                    .strong()
                    .color(pal.text_primary),
            );
            ui.add_space(10.0);

            let (rect, _) =
                ui.allocate_exact_size(Vec2::new(ui.available_width(), 140.0), egui::Sense::hover());
            let center = rect.center();
            let aro = avatar_tone(app.data.ajustes.avatar_aro_idx);
            ui.painter().circle_filled(center, 52.0, pal.accent_soft);
            ui.painter()
                .circle_stroke(center, 54.0, Stroke::new(3.5, aro));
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
                FontId::proportional(38.0),
                pal.text_primary,
            );

            ui.add_space(10.0);
            ui.label(
                egui::RichText::new(
                    "Los permisos de galería (READ_MEDIA_IMAGES) se gestionan desde MainActivity.java. Aquí puedes elegir tu imagen o ajustar el color del aro en Ajustes.",
                )
                .small()
                .color(pal.text_secondary),
            );
            ui.add_space(14.0);

            if boton_primario(ui, pal, "Abrir galería", 42.0).clicked() {
                match abrir_galeria_desde_main_activity() {
                    Ok(()) => app.mostrar_toast("Abriendo galería...", tiempo),
                    Err(e) => app.mostrar_toast(e, tiempo),
                }
            }
            ui.add_space(8.0);
            if boton_secundario(ui, pal, "Guardar avatar", 40.0).clicked() {
                app.modal_recorte = false;
                app.marcar_cambio();
                app.mostrar_toast("Avatar actualizado", tiempo);
            }
            ui.add_space(8.0);
            if boton_secundario(ui, pal, "Cerrar", 38.0).clicked() {
                app.modal_recorte = false;
            }
        });
}

fn abrir_galeria_desde_main_activity() -> Result<(), String> {
    // Se conectará al puntero JavaVM / Activity guardado al iniciar android_main en Etapa 1b (src/storage.rs).
    Err("Puente nativo con MainActivity.java pendiente de conectar en src/storage.rs".into())
}

pub fn render_modal_reset(ctx: &Context, app: &mut LunaGlassApp, pal: &Paleta, tiempo: f64) {
    if !app.modal_reset {
        return;
    }

    let screen = ctx.screen_rect();
    egui::Area::new(egui::Id::new("modal_reset_bg"))
        .fixed_pos(screen.min)
        .show(ctx, |ui| {
            ui.painter().rect_filled(
                screen,
                Rounding::ZERO,
                Color32::from_rgba_unmultiplied(0, 0, 0, 175),
            );
            ui.allocate_space(screen.size());
        });

    egui::Window::new("Restablecer todo")
        .collapsible(false)
        .resizable(false)
        .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
        .frame(
            egui::Frame::none()
                .fill(pal.surface_strong)
                .stroke(Stroke::new(1.0, pal.border))
                .rounding(Rounding::same(22.0))
                .inner_margin(egui::Margin::same(18.0)),
        )
        .show(ctx, |ui| {
            ui.set_width((screen.width() - 48.0).clamp(260.0, 350.0));
            ui.label(
                egui::RichText::new("¿Seguro que quieres restablecer todos los datos?")
                    .strong()
                    .color(pal.text_primary),
            );
            ui.add_space(6.0);
            ui.label(
                egui::RichText::new(
                    "Se borrarán los registros locales de esta sesión y volverás al inicio.",
                )
                .color(pal.text_secondary),
            );
            ui.add_space(16.0);

            if ui
                .add_sized(
                    Vec2::new(ui.available_width(), 42.0),
                    egui::Button::new(
                        egui::RichText::new("Sí, restablecer todo")
                            .strong()
                            .color(Color32::WHITE),
                    )
                    .fill(pal.danger)
                    .rounding(Rounding::same(14.0)),
                )
                .clicked()
            {
                app.restablecer_todo(tiempo);
            }
            ui.add_space(8.0);
            if boton_secundario(ui, pal, "Cancelar", 38.0).clicked() {
                app.modal_reset = false;
            }
        });
}
