use crate::state::LunaGlassApp;
use crate::storage;
use crate::theme::{avatar_tone, boton_primario, boton_secundario, Paleta};
use egui::{Align2, Color32, Context, FontId, Margin, Pos2, Rect, Rounding, Stroke, Vec2};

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
                Color32::from_rgba_unmultiplied(8, 5, 14, 210),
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
                .rounding(Rounding::same(24.0))
                .inner_margin(Margin::same(20.0)),
        )
        .show(ctx, |ui| {
            ui.set_width((screen.width() - 48.0).clamp(270.0, 360.0));
            ui.label(
                egui::RichText::new("Avatar circular")
                    .size(16.0)
                    .strong()
                    .color(pal.text_primary),
            );
            ui.add_space(10.0);

            let (rect, _) =
                ui.allocate_exact_size(Vec2::new(ui.available_width(), 132.0), egui::Sense::hover());
            let center = rect.center();
            let aro = avatar_tone(app.data.ajustes.avatar_aro_idx);

            if let Some(b64) = &app.data.ajustes.avatar_png_base64 {
                if let Some(tex) = storage::cargar_textura_avatar(ctx, b64) {
                    let img_rect = Rect::from_center_size(center, Vec2::splat(104.0));
                    ui.painter().image(
                        tex.id(),
                        img_rect,
                        Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                        Color32::WHITE,
                    );
                }
            } else {
                ui.painter().circle_filled(center, 52.0, pal.accent_soft);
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
            }
            ui.painter()
                .circle_stroke(center, 54.0, Stroke::new(3.5, aro));

            ui.add_space(10.0);
            ui.label(
                egui::RichText::new(
                    "Selecciona una imagen de tu galería. Se recorta automáticamente en círculo y se guarda en tu perfil.",
                )
                .small()
                .color(pal.text_secondary),
            );
            ui.add_space(14.0);

            if boton_primario(ui, pal, "Abrir galería", 44.0).clicked() {
                match storage::abrir_galeria() {
                    Ok(()) => app.mostrar_toast("Abriendo galería...", tiempo),
                    Err(e) => app.mostrar_toast(e, tiempo),
                }
            }
            ui.add_space(8.0);
            if app.data.ajustes.avatar_png_base64.is_some() {
                if boton_secundario(ui, pal, "Quitar foto", 38.0).clicked() {
                    app.data.ajustes.avatar_png_base64 = None;
                    app.marcar_cambio();
                    app.mostrar_toast("Foto eliminada", tiempo);
                }
                ui.add_space(8.0);
            }
            if boton_secundario(ui, pal, "Listo", 40.0).clicked() {
                app.modal_recorte = false;
                app.guardar_ahora(tiempo);
            }
        });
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
                Color32::from_rgba_unmultiplied(8, 5, 14, 210),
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
                .rounding(Rounding::same(24.0))
                .inner_margin(Margin::same(20.0)),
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
