use crate::state::LunaGlassApp;
use crate::theme::typography::{font_bold, font_reg, rich_bold, rich_reg, snap_pos};
use crate::theme::{
    avatar_tone, boton_primario, boton_secundario, dibujar_glow_radial, Paleta, AVATAR_TONES,
};
use egui::{Align2, Color32, Context, Margin, Rounding, ScrollArea, Sense, Stroke, TextEdit, Vec2};

pub fn render_onboarding(ctx: &Context, app: &mut LunaGlassApp, pal: &Paleta, tiempo: f64) {
    if !app.onboarding_activo {
        return;
    }

    let screen = ctx.screen_rect();
    let card_w = (screen.width() - 32.0).clamp(284.0, 420.0);

    egui::Area::new(egui::Id::new("onboarding_card"))
        .anchor(Align2::CENTER_TOP, Vec2::new(0.0, 28.0))
        .show(ctx, |ui| {
            ui.set_max_width(card_w + 8.0);
            ScrollArea::vertical()
                .id_salt("onboarding_scroll")
                .max_height((screen.height() - 48.0).max(320.0))
                .show(ui, |ui| {
                    ui.vertical_centered(|ui| {
                        // Cabecera con luna animada
                        let pulso = 0.5 + 0.5 * (tiempo as f32 * 2.2).sin();
                        let (logo_r, _) =
                            ui.allocate_exact_size(Vec2::splat(64.0), Sense::hover());
                        let lc = logo_r.center();
                        dibujar_glow_radial(
                            ui.painter(),
                            lc,
                            30.0 + pulso * 6.0,
                            Color32::from_rgba_unmultiplied(
                                pal.accent.r(),
                                pal.accent.g(),
                                pal.accent.b(),
                                (36.0 + pulso * 24.0) as u8,
                            ),
                        );
                        ui.painter().circle_filled(lc, 24.0, pal.surface_strong);
                        ui.painter()
                            .circle_stroke(lc, 24.0, Stroke::new(1.8, pal.accent));
                        ui.painter().circle_filled(lc, 10.0, pal.accent);
                        ui.painter()
                            .circle_filled(lc + Vec2::new(4.5, -3.0), 8.2, pal.surface_strong);

                        ui.add_space(6.0);
                        ui.label(rich_bold("Luna Glass", 28.0, pal.text_primary));
                        ui.label(rich_reg(
                            "Tu espacio privado de ciclo y bienestar",
                            13.0,
                            pal.text_secondary,
                        ));
                    });

                    ui.add_space(16.0);

                    egui::Frame::none()
                        .fill(pal.surface)
                        .stroke(Stroke::new(1.0, pal.border))
                        .rounding(Rounding::same(24.0))
                        .inner_margin(Margin::same(20.0))
                        .show(ui, |ui| {
                            ui.set_width(card_w - 40.0);

                            render_indicador_pasos(ui, pal, app.onboarding_paso);
                            ui.add_space(16.0);

                            match app.onboarding_paso {
                                0 => render_paso_auth(ui, app, pal, tiempo),
                                1 => render_paso_verificacion(ui, app, pal, tiempo),
                                _ => render_paso_foto(ui, app, pal, tiempo),
                            }
                        });
                });
        });
}

fn render_indicador_pasos(ui: &mut egui::Ui, pal: &Paleta, paso_actual: u8) {
    let pasos = ["1. Cuenta", "2. Verificar", "3. Perfil"];
    ui.columns(3, |cols| {
        for (i, label) in pasos.iter().enumerate() {
            let activo = i as u8 == paso_actual;
            let hecho = (i as u8) < paso_actual;
            let col = if activo {
                pal.accent
            } else if hecho {
                pal.ok
            } else {
                pal.border
            };
            cols[i].vertical_centered(|ui| {
                let (bar, _) = ui.allocate_exact_size(
                    Vec2::new((ui.available_width() - 6.0).max(20.0), 4.0),
                    Sense::hover(),
                );
                ui.painter().rect_filled(bar, Rounding::same(2.0), col);
                ui.add_space(4.0);
                ui.label(if activo {
                    rich_bold(*label, 11.0, pal.text_primary)
                } else {
                    rich_reg(*label, 11.0, pal.text_muted)
                });
            });
        }
    });
}

fn render_paso_auth(ui: &mut egui::Ui, app: &mut LunaGlassApp, pal: &Paleta, tiempo: f64) {
    egui::Frame::none()
        .fill(pal.bg_top)
        .stroke(Stroke::new(1.0, pal.border))
        .rounding(Rounding::same(18.0))
        .inner_margin(Margin::same(4.0))
        .show(ui, |ui| {
            ui.columns(2, |cols| {
                let crear_activo = !app.auth_modo_login;
                if cols[0]
                    .add_sized(
                        Vec2::new(cols[0].available_width(), 36.0),
                        egui::Button::new(if crear_activo {
                            rich_bold("Crear cuenta", 12.0, pal.on_accent)
                        } else {
                            rich_reg("Crear cuenta", 12.0, pal.text_secondary)
                        })
                        .fill(if crear_activo {
                            pal.accent
                        } else {
                            Color32::TRANSPARENT
                        })
                        .stroke(Stroke::NONE)
                        .rounding(Rounding::same(14.0)),
                    )
                    .clicked()
                {
                    app.auth_modo_login = false;
                    app.auth_error = None;
                }

                let login_activo = app.auth_modo_login;
                if cols[1]
                    .add_sized(
                        Vec2::new(cols[1].available_width(), 36.0),
                        egui::Button::new(if login_activo {
                            rich_bold("Iniciar sesión", 12.0, pal.on_accent)
                        } else {
                            rich_reg("Iniciar sesión", 12.0, pal.text_secondary)
                        })
                        .fill(if login_activo {
                            pal.accent
                        } else {
                            Color32::TRANSPARENT
                        })
                        .stroke(Stroke::NONE)
                        .rounding(Rounding::same(14.0)),
                    )
                    .clicked()
                {
                    app.auth_modo_login = true;
                    app.auth_error = None;
                }
            });
        });

    ui.add_space(14.0);

    if !app.auth_modo_login {
        ui.label(rich_reg("Nombre de usuario", 12.0, pal.text_secondary));
        ui.add_sized(
            Vec2::new(ui.available_width(), 44.0),
            TextEdit::singleline(&mut app.onboarding_nombre)
                .font(font_reg(14.0))
                .hint_text("Tu nombre")
                .margin(Margin::symmetric(14.0, 10.0)),
        );
        ui.add_space(10.0);
    }

    ui.label(rich_reg("Correo Gmail", 12.0, pal.text_secondary));
    ui.add_sized(
        Vec2::new(ui.available_width(), 44.0),
        TextEdit::singleline(&mut app.auth_email)
            .font(font_reg(14.0))
            .hint_text("ejemplo@gmail.com")
            .margin(Margin::symmetric(14.0, 10.0)),
    );
    ui.add_space(10.0);

    ui.label(rich_reg("Contraseña", 12.0, pal.text_secondary));
    ui.horizontal(|ui| {
        let w = (ui.available_width() - 80.0).max(110.0);
        ui.add_sized(
            Vec2::new(w, 44.0),
            TextEdit::singleline(&mut app.auth_password)
                .font(font_reg(14.0))
                .password(!app.mostrar_password)
                .hint_text("Mínimo 6 caracteres")
                .margin(Margin::symmetric(14.0, 10.0)),
        );
        let label_ojo = if app.mostrar_password { "Ocultar" } else { "Ver" };
        if ui
            .add_sized(
                Vec2::new(72.0, 44.0),
                egui::Button::new(rich_bold(label_ojo, 12.0, pal.text_primary))
                    .fill(pal.surface_strong)
                    .stroke(Stroke::new(1.0, pal.border))
                    .rounding(Rounding::same(14.0)),
            )
            .clicked()
        {
            app.mostrar_password = !app.mostrar_password;
        }
    });

    if let Some(err) = &app.auth_error {
        ui.add_space(10.0);
        egui::Frame::none()
            .fill(Color32::from_rgba_unmultiplied(
                pal.danger.r(),
                pal.danger.g(),
                pal.danger.b(),
                36,
            ))
            .stroke(Stroke::new(1.0, pal.danger))
            .rounding(Rounding::same(12.0))
            .inner_margin(Margin::symmetric(12.0, 8.0))
            .show(ui, |ui| {
                ui.label(rich_reg(err, 12.0, pal.text_primary));
            });
    }

    ui.add_space(16.0);
    let texto_btn = if app.auth_cargando {
        "Conectando..."
    } else if app.auth_modo_login {
        "Entrar a mi cuenta"
    } else {
        "Crear cuenta y verificar"
    };

    if boton_primario(ui, pal, texto_btn, 46.0).clicked() && !app.auth_cargando {
        if app.auth_modo_login {
            app.accion_iniciar_sesion(tiempo);
        } else {
            app.accion_registrar(tiempo);
        }
    }
}

fn render_paso_verificacion(
    ui: &mut egui::Ui,
    app: &mut LunaGlassApp,
    pal: &Paleta,
    tiempo: f64,
) {
    ui.label(rich_bold("Verifica tu correo Gmail", 18.0, pal.text_primary));
    ui.add_space(6.0);
    ui.label(rich_reg(
        format!(
            "Enviamos un enlace de verificación a:\n{}\n\nÁbrelo en tu Gmail (revisa también Spam) y luego confirma abajo.",
            app.data.usuario.email
        ),
        14.0,
        pal.text_secondary,
    ));

    if let Some(err) = &app.auth_error {
        ui.add_space(8.0);
        ui.label(rich_reg(err, 12.0, pal.danger));
    }

    ui.add_space(16.0);
    if boton_primario(ui, pal, "Ya verifiqué mi correo", 46.0).clicked() {
        app.accion_comprobar_verificacion(tiempo);
    }
    ui.add_space(8.0);
    if boton_secundario(ui, pal, "Reenviar correo de verificación", 42.0).clicked() {
        app.accion_reenviar_verificacion(tiempo);
    }
    ui.add_space(8.0);
    if boton_secundario(ui, pal, "Cambiar correo", 40.0).clicked() {
        app.onboarding_paso = 0;
        app.auth_error = None;
    }
}

fn render_paso_foto(ui: &mut egui::Ui, app: &mut LunaGlassApp, pal: &Paleta, tiempo: f64) {
    ui.vertical_centered(|ui| {
        ui.label(rich_bold("Personaliza tu perfil", 18.0, pal.text_primary));
        ui.add_space(4.0);
        ui.label(rich_reg(
            "Elige tu color de aro o añade una foto (opcional).",
            12.0,
            pal.text_secondary,
        ));
        ui.add_space(12.0);

        let (rect, _) = ui.allocate_exact_size(Vec2::splat(92.0), Sense::hover());
        let center = rect.center();
        let aro = avatar_tone(app.data.ajustes.avatar_aro_idx);
        ui.painter().circle_filled(center, 40.0, pal.accent_soft);
        ui.painter()
            .circle_stroke(center, 42.0, Stroke::new(3.0, aro));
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
            snap_pos(ui.painter(), center),
            Align2::CENTER_CENTER,
            inicial,
            font_bold(28.0),
            pal.text_primary,
        );
    });

    ui.add_space(10.0);
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = Vec2::splat(6.0);
        for (idx, col) in AVATAR_TONES.iter().enumerate() {
            let activo = app.data.ajustes.avatar_aro_idx == idx;
            let (rect, resp) = ui.allocate_exact_size(Vec2::splat(28.0), Sense::click());
            if resp.clicked() {
                app.data.ajustes.avatar_aro_idx = idx;
                app.marcar_cambio();
            }
            ui.painter().circle_filled(rect.center(), 10.5, *col);
            if activo {
                ui.painter()
                    .circle_stroke(rect.center(), 12.8, Stroke::new(2.0, pal.text_primary));
            }
        }
    });

    ui.add_space(14.0);
    if boton_secundario(ui, pal, "Elegir foto de perfil", 42.0).clicked() {
        app.modal_recorte = true;
    }
    ui.add_space(8.0);
    if boton_primario(ui, pal, "Entrar a Luna Glass", 46.0).clicked() {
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
                snap_pos(p, screen.center() - Vec2::new(0.0, 18.0)),
                Align2::CENTER_CENTER,
                "Luna Glass",
                font_bold(28.0),
                Color32::from_rgba_unmultiplied(pal.accent.r(), pal.accent.g(), pal.accent.b(), alpha),
            );
            let saludo = if app.data.usuario.nombre_usuario.is_empty() {
                "Bienvenida".to_string()
            } else {
                format!("Hola, {}", app.data.usuario.nombre_usuario)
            };
            p.text(
                snap_pos(p, screen.center() + Vec2::new(0.0, 20.0)),
                Align2::CENTER_CENTER,
                saludo,
                font_reg(16.0),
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
        .anchor(Align2::CENTER_TOP, Vec2::new(0.0, 20.0))
        .show(ctx, |ui| {
            egui::Frame::none()
                .fill(pal.surface_strong)
                .stroke(Stroke::new(1.0, pal.accent))
                .rounding(Rounding::same(18.0))
                .inner_margin(Margin::symmetric(16.0, 10.0))
                .show(ui, |ui| {
                    ui.label(rich_bold(msg, 12.0, pal.text_primary));
                });
        });
}
