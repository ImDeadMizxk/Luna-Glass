use crate::state::LunaGlassApp;
use crate::theme::{avatar_tone, boton_primario, boton_secundario, Paleta, AVATAR_TONES};
use egui::{Align2, Color32, Context, FontId, Margin, Pos2, Rounding, Sense, Stroke, TextEdit, Vec2};

pub fn render_onboarding(ctx: &Context, app: &mut LunaGlassApp, pal: &Paleta, tiempo: f64) {
    if !app.onboarding_activo {
        return;
    }

    let screen = ctx.screen_rect();
    egui::Area::new(egui::Id::new("onboarding_backdrop"))
        .fixed_pos(screen.min)
        .show(ctx, |ui| {
            let backdrop = if pal.es_claro {
                Color32::from_rgba_unmultiplied(24, 16, 28, 185)
            } else {
                Color32::from_rgba_unmultiplied(10, 7, 15, 232)
            };
            ui.painter().rect_filled(screen, Rounding::ZERO, backdrop);
            ui.allocate_space(screen.size());
        });

    let card_w = (screen.width() - 32.0).clamp(284.0, 420.0);
    egui::Area::new(egui::Id::new("onboarding_card"))
        .anchor(Align2::CENTER_TOP, Vec2::new(0.0, 40.0))
        .show(ctx, |ui| {
            let inner = egui::Frame::none()
                .fill(pal.surface_strong)
                .stroke(Stroke::new(1.0, pal.border))
                .rounding(Rounding::same(26.0))
                .inner_margin(Margin::same(22.0))
                .show(ui, |ui| {
                    ui.set_width(card_w);

                    // Cabecera de marca
                    ui.horizontal(|ui| {
                        let (logo_r, _) = ui.allocate_exact_size(Vec2::splat(34.0), Sense::hover());
                        ui.painter().circle_filled(logo_r.center(), 16.0, pal.accent_soft);
                        ui.painter().circle_stroke(logo_r.center(), 16.0, Stroke::new(1.5, pal.accent));
                        ui.painter().circle_filled(logo_r.center(), 6.0, pal.accent);
                        ui.add_space(6.0);
                        ui.vertical(|ui| {
                            ui.label(
                                egui::RichText::new("Luna Glass")
                                    .size(23.0)
                                    .strong()
                                    .color(pal.text_primary),
                            );
                            ui.label(
                                egui::RichText::new("Tu espacio privado de ciclo y bienestar")
                                    .small()
                                    .color(pal.text_secondary),
                            );
                        });
                    });

                    ui.add_space(12.0);
                    render_indicador_pasos(ui, pal, app.onboarding_paso);
                    ui.add_space(14.0);

                    match app.onboarding_paso {
                        0 => render_paso_auth(ui, app, pal, tiempo),
                        1 => render_paso_verificacion(ui, app, pal, tiempo),
                        _ => render_paso_foto(ui, app, pal, tiempo),
                    }
                });

            let rect = inner.response.rect;
            ui.painter().line_segment(
                [
                    Pos2::new(rect.left() + 22.0, rect.top() + 1.0),
                    Pos2::new(rect.right() - 22.0, rect.top() + 1.0),
                ],
                Stroke::new(
                    1.0,
                    Color32::from_rgba_unmultiplied(
                        255,
                        255,
                        255,
                        if pal.es_claro { 140 } else { 54 },
                    ),
                ),
            );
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
                let (bar, _) =
                    ui.allocate_exact_size(Vec2::new(ui.available_width() - 6.0, 4.0), Sense::hover());
                ui.painter().rect_filled(bar, Rounding::same(2.0), col);
                ui.add_space(3.0);
                ui.label(
                    egui::RichText::new(*label)
                        .size(11.0)
                        .color(if activo { pal.text_primary } else { pal.text_muted }),
                );
            });
        }
    });
}

fn render_paso_auth(ui: &mut egui::Ui, app: &mut LunaGlassApp, pal: &Paleta, tiempo: f64) {
    // Selector pill: Crear cuenta | Iniciar sesión
    egui::Frame::none()
        .fill(pal.bg_top)
        .stroke(Stroke::new(1.0, pal.border))
        .rounding(Rounding::same(16.0))
        .inner_margin(Margin::same(4.0))
        .show(ui, |ui| {
            ui.columns(2, |cols| {
                let crear_activo = !app.auth_modo_login;
                if cols[0]
                    .add_sized(
                        Vec2::new(cols[0].available_width(), 34.0),
                        egui::Button::new(
                            egui::RichText::new("Crear cuenta")
                                .small()
                                .strong()
                                .color(if crear_activo {
                                    Color32::from_rgb(20, 14, 26)
                                } else {
                                    pal.text_secondary
                                }),
                        )
                        .fill(if crear_activo {
                            pal.accent
                        } else {
                            Color32::TRANSPARENT
                        })
                        .stroke(Stroke::NONE)
                        .rounding(Rounding::same(12.0)),
                    )
                    .clicked()
                {
                    app.auth_modo_login = false;
                    app.auth_error = None;
                }

                let login_activo = app.auth_modo_login;
                if cols[1]
                    .add_sized(
                        Vec2::new(cols[1].available_width(), 34.0),
                        egui::Button::new(
                            egui::RichText::new("Iniciar sesión")
                                .small()
                                .strong()
                                .color(if login_activo {
                                    Color32::from_rgb(20, 14, 26)
                                } else {
                                    pal.text_secondary
                                }),
                        )
                        .fill(if login_activo {
                            pal.accent
                        } else {
                            Color32::TRANSPARENT
                        })
                        .stroke(Stroke::NONE)
                        .rounding(Rounding::same(12.0)),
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
        ui.label(
            egui::RichText::new("Nombre de usuario")
                .small()
                .color(pal.text_secondary),
        );
        ui.add_sized(
            Vec2::new(ui.available_width(), 42.0),
            TextEdit::singleline(&mut app.onboarding_nombre)
                .hint_text("Tu nombre")
                .margin(Margin::symmetric(14.0, 10.0)),
        );
        ui.add_space(10.0);
    }

    ui.label(
        egui::RichText::new("Correo Gmail")
            .small()
            .color(pal.text_secondary),
    );
    ui.add_sized(
        Vec2::new(ui.available_width(), 42.0),
        TextEdit::singleline(&mut app.auth_email)
            .hint_text("ejemplo@gmail.com")
            .margin(Margin::symmetric(14.0, 10.0)),
    );
    ui.add_space(10.0);

    ui.label(
        egui::RichText::new("Contraseña")
            .small()
            .color(pal.text_secondary),
    );
    ui.horizontal(|ui| {
        let w = (ui.available_width() - 80.0).max(120.0);
        ui.add_sized(
            Vec2::new(w, 42.0),
            TextEdit::singleline(&mut app.auth_password)
                .password(!app.mostrar_password)
                .hint_text("Mínimo 6 caracteres")
                .margin(Margin::symmetric(14.0, 10.0)),
        );
        let label_ojo = if app.mostrar_password { "Ocultar" } else { "Ver" };
        if ui
            .add_sized(
                Vec2::new(72.0, 42.0),
                egui::Button::new(egui::RichText::new(label_ojo).small().color(pal.text_primary))
                    .fill(pal.accent_soft)
                    .stroke(Stroke::new(1.0, pal.border))
                    .rounding(Rounding::same(12.0)),
            )
            .clicked()
        {
            app.mostrar_password = !app.mostrar_password;
        }
    });

    if let Some(err) = &app.auth_error {
        ui.add_space(8.0);
        egui::Frame::none()
            .fill(Color32::from_rgba_unmultiplied(pal.danger.r(), pal.danger.g(), pal.danger.b(), 36))
            .stroke(Stroke::new(1.0, pal.danger))
            .rounding(Rounding::same(10.0))
            .inner_margin(Margin::symmetric(10.0, 7.0))
            .show(ui, |ui| {
                ui.label(egui::RichText::new(err).small().color(pal.text_primary));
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
    ui.label(
        egui::RichText::new("Verifica tu correo Gmail")
            .size(18.0)
            .strong()
            .color(pal.text_primary),
    );
    ui.add_space(6.0);
    ui.label(
        egui::RichText::new(format!(
            "Enviamos un enlace de verificación a:\n{}\n\nÁbrelo en tu Gmail (revisa también Spam) y luego confirma abajo.",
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
    if boton_secundario(ui, pal, "Reenviar correo de verificación", 40.0).clicked() {
        app.accion_reenviar_verificacion(tiempo);
    }
    ui.add_space(8.0);
    if boton_secundario(ui, pal, "Cambiar correo", 38.0).clicked() {
        app.onboarding_paso = 0;
        app.auth_error = None;
    }
}

fn render_paso_foto(ui: &mut egui::Ui, app: &mut LunaGlassApp, pal: &Paleta, tiempo: f64) {
    ui.vertical_centered(|ui| {
        ui.label(
            egui::RichText::new("Personaliza tu perfil")
                .size(18.0)
                .strong()
                .color(pal.text_primary),
        );
        ui.add_space(4.0);
        ui.label(
            egui::RichText::new("Elige tu color de aro o añade una foto (opcional).")
                .small()
                .color(pal.text_secondary),
        );
        ui.add_space(12.0);

        let (rect, _) = ui.allocate_exact_size(Vec2::splat(92.0), Sense::hover());
        let center = rect.center();
        let aro = avatar_tone(app.data.ajustes.avatar_aro_idx);
        ui.painter().circle_filled(center, 40.0, pal.accent_soft);
        ui.painter().circle_stroke(center, 42.0, Stroke::new(3.0, aro));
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
            FontId::proportional(32.0),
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
    if boton_secundario(ui, pal, "Elegir foto de perfil", 40.0).clicked() {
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
        .anchor(Align2::CENTER_TOP, Vec2::new(0.0, 24.0))
        .show(ctx, |ui| {
            egui::Frame::none()
                .fill(pal.surface_strong)
                .stroke(Stroke::new(1.0, pal.accent))
                .rounding(Rounding::same(18.0))
                .inner_margin(Margin::symmetric(16.0, 10.0))
                .show(ui, |ui| {
                    ui.label(
                        egui::RichText::new(msg)
                            .small()
                            .strong()
                            .color(pal.text_primary),
                    );
                });
        });
}
