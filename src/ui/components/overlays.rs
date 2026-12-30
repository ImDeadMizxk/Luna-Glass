use crate::state::LunaGlassApp;
use crate::theme::{boton_primario, boton_secundario, Paleta};
use egui::{Align2, Color32, Context, FontId, Rounding, Stroke, TextEdit, Vec2};

pub fn render_onboarding(ctx: &Context, app: &mut LunaGlassApp, pal: &Paleta, tiempo: f64) {
    if !app.onboarding_activo {
        return;
    }

    let screen = ctx.screen_rect();
    egui::Area::new(egui::Id::new("onboarding_backdrop"))
        .fixed_pos(screen.min)
        .show(ctx, |ui| {
            ui.painter().rect_filled(
                screen,
                Rounding::ZERO,
                Color32::from_rgba_unmultiplied(8, 10, 18, 220),
            );
            ui.allocate_space(screen.size());
        });

    // Anclada en la parte superior para que el teclado nativo de Android no tape los campos
    let card_w = (screen.width() - 32.0).clamp(280.0, 420.0);
    egui::Area::new(egui::Id::new("onboarding_card"))
        .anchor(Align2::CENTER_TOP, Vec2::new(0.0, 46.0))
        .show(ctx, |ui| {
            egui::Frame::none()
                .fill(pal.surface_strong)
                .stroke(Stroke::new(1.0, pal.border))
                .rounding(Rounding::same(24.0))
                .inner_margin(egui::Margin::same(20.0))
                .show(ui, |ui| {
                    ui.set_width(card_w);

                    ui.label(
                        egui::RichText::new("Luna Glass")
                            .size(26.0)
                            .strong()
                            .color(pal.accent),
                    );
                    ui.add_space(4.0);

                    match app.onboarding_paso {
                        0 => render_paso_auth(ui, app, pal, tiempo),
                        1 => render_paso_verificacion(ui, app, pal, tiempo),
                        _ => render_paso_foto(ui, app, pal, tiempo),
                    }
                });
        });
}

fn render_paso_auth(ui: &mut egui::Ui, app: &mut LunaGlassApp, pal: &Paleta, tiempo: f64) {
    let titulo = if app.auth_modo_login {
        "Inicia sesión con tu correo"
    } else {
        "Crea tu cuenta"
    };
    ui.label(egui::RichText::new(titulo).size(17.0).strong().color(pal.text_primary));
    ui.label(
        egui::RichText::new("Tus ciclos, síntomas y temas se guardarán en tu correo.")
            .small()
            .color(pal.text_secondary),
    );
    ui.add_space(14.0);

    if !app.auth_modo_login {
        ui.label(egui::RichText::new("Nombre de usuario").small().color(pal.text_secondary));
        ui.add_sized(
            Vec2::new(ui.available_width(), 38.0),
            TextEdit::singleline(&mut app.onboarding_nombre)
                .hint_text("Tú nombre")
                .margin(egui::Margin::symmetric(12.0, 9.0)),
        );
        ui.add_space(10.0);
    }

    ui.label(egui::RichText::new("Correo Gmail").small().color(pal.text_secondary));
    ui.add_sized(
        Vec2::new(ui.available_width(), 38.0),
        TextEdit::singleline(&mut app.auth_email)
            .hint_text("ejemplo@gmail.com")
            .margin(egui::Margin::symmetric(12.0, 9.0)),
    );
    ui.add_space(10.0);

    ui.label(egui::RichText::new("Contraseña").small().color(pal.text_secondary));
    ui.horizontal(|ui| {
        let w = (ui.available_width() - 78.0).max(120.0);
        ui.add_sized(
            Vec2::new(w, 38.0),
            TextEdit::singleline(&mut app.auth_password)
                .password(!app.mostrar_password)
                .hint_text("Mínimo 6 caracteres")
                .margin(egui::Margin::symmetric(12.0, 9.0)),
        );
        let label_ojo = if app.mostrar_password { "Ocultar" } else { "Ver" };
        if ui
            .add_sized(
                Vec2::new(70.0, 38.0),
                egui::Button::new(egui::RichText::new(label_ojo).small().color(pal.text_primary))
                    .fill(pal.accent_soft)
                    .rounding(Rounding::same(12.0)),
            )
            .clicked()
        {
            app.mostrar_password = !app.mostrar_password;
        }
    });

    if let Some(err) = &app.auth_error {
        ui.add_space(8.0);
        ui.label(egui::RichText::new(err).small().color(pal.danger));
    }

    ui.add_space(16.0);
    let texto_btn = if app.auth_cargando {
        "Conectando..."
    } else if app.auth_modo_login {
        "Entrar"
    } else {
        "Registrarme y enviar verificación"
    };

    if boton_primario(ui, pal, texto_btn, 44.0).clicked() && !app.auth_cargando {
        if app.auth_modo_login {
            app.accion_iniciar_sesion(tiempo);
        } else {
            app.accion_registrar(tiempo);
        }
    }

    ui.add_space(10.0);
    let texto_switch = if app.auth_modo_login {
        "¿No tienes cuenta? Regístrate aquí"
    } else {
        "¿Ya tienes cuenta? Inicia sesión"
    };
    if boton_secundario(ui, pal, texto_switch, 38.0).clicked() {
        app.auth_modo_login = !app.auth_modo_login;
        app.auth_error = None;
    }
}

fn render_paso_verificacion(
    ui: &mut egui::Ui,
    app: &mut LunaGlassApp,
    pal: &Paleta,
    tiempo: f64,
) {
    ui.label(
        egui::RichText::new("Verifica tu correo Gmail")
            .size(18.0)
            .strong()
            .color(pal.text_primary),
    );
    ui.add_space(6.0);
    ui.label(
        egui::RichText::new(format!(
            "Enviamos un enlace de verificación a:\n{}\n\nÁbrelo en tu Gmail (revisa también Spam) y luego toca el botón de abajo.",
            app.data.usuario.email
        ))
        .color(pal.text_secondary),
    );

    if let Some(err) = &app.auth_error {
        ui.add_space(8.0);
        ui.label(egui::RichText::new(err).small().color(pal.danger));
    }

    ui.add_space(16.0);
    if boton_primario(ui, pal, "Ya verifiqué mi correo", 44.0).clicked() {
        app.accion_comprobar_verificacion(tiempo);
    }
    ui.add_space(8.0);
    if boton_secundario(ui, pal, "Reenviar correo de verificación", 38.0).clicked() {
        app.accion_reenviar_verificacion(tiempo);
    }
    ui.add_space(8.0);
    if boton_secundario(ui, pal, "Cambiar correo", 36.0).clicked() {
        app.onboarding_paso = 0;
        app.auth_error = None;
    }
}

fn render_paso_foto(ui: &mut egui::Ui, app: &mut LunaGlassApp, pal: &Paleta, tiempo: f64) {
    ui.label(
        egui::RichText::new("Foto de perfil (opcional)")
            .size(18.0)
            .strong()
            .color(pal.text_primary),
    );
    ui.add_space(6.0);
    ui.label(
        egui::RichText::new("Puedes elegir tu imagen ahora o cambiarla cuando quieras en Ajustes.")
            .color(pal.text_secondary),
    );
    ui.add_space(14.0);

    if boton_secundario(ui, pal, "Elegir foto de perfil", 42.0).clicked() {
        app.modal_recorte = true;
    }
    ui.add_space(10.0);
    if boton_primario(ui, pal, "Entrar a Luna Glass", 44.0).clicked() {
        app.onboarding_activo = false;
        app.splash_inicio = tiempo;
        app.splash_activo = true;
        app.guardar_ahora(tiempo);
    }
}

pub fn render_splash(ctx: &Context, app: &mut LunaGlassApp, pal: &Paleta, tiempo: f64) {
    if !app.splash_activo {
        return;
    }
    let dt = (tiempo - app.splash_inicio) as f32;
    if dt > 1.8 {
        app.splash_activo = false;
        return;
    }

    let alpha = if dt < 1.2 {
        245
    } else {
        (245.0 * (1.0 - (dt - 1.2) / 0.6).clamp(0.0, 1.0)) as u8
    };
    let screen = ctx.screen_rect();
    egui::Area::new(egui::Id::new("splash_overlay"))
        .fixed_pos(screen.min)
        .show(ctx, |ui| {
            let p = ui.painter();
            p.rect_filled(
                screen,
                Rounding::ZERO,
                Color32::from_rgba_unmultiplied(pal.bg_top.r(), pal.bg_top.g(), pal.bg_top.b(), alpha),
            );
            p.text(
                screen.center() - Vec2::new(0.0, 18.0),
                Align2::CENTER_CENTER,
                "Luna Glass",
                FontId::proportional(34.0),
                Color32::from_rgba_unmultiplied(pal.accent.r(), pal.accent.g(), pal.accent.b(), alpha),
            );
            let saludo = if app.data.usuario.nombre_usuario.is_empty() {
                "Bienvenida".to_string()
            } else {
                format!("Hola, {}", app.data.usuario.nombre_usuario)
            };
            p.text(
                screen.center() + Vec2::new(0.0, 22.0),
                Align2::CENTER_CENTER,
                saludo,
                FontId::proportional(17.0),
                Color32::from_rgba_unmultiplied(
                    pal.text_primary.r(),
                    pal.text_primary.g(),
                    pal.text_primary.b(),
                    alpha,
                ),
            );
        });
}

pub fn render_toast(ctx: &Context, app: &mut LunaGlassApp, pal: &Paleta, tiempo: f64) {
    let Some(msg) = app.toast_msg.clone() else {
        return;
    };
    if tiempo > app.toast_hasta {
        app.toast_msg = None;
        return;
    }

    egui::Area::new(egui::Id::new("toast_overlay"))
        .anchor(Align2::CENTER_TOP, Vec2::new(0.0, 22.0))
        .show(ctx, |ui| {
            egui::Frame::none()
                .fill(pal.surface_strong)
                .stroke(Stroke::new(1.0, pal.accent))
                .rounding(Rounding::same(18.0))
                .inner_margin(egui::Margin::symmetric(16.0, 9.0))
                .show(ui, |ui| {
                    ui.label(egui::RichText::new(msg).small().strong().color(pal.text_primary));
                });
        });
}
