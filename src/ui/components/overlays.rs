use crate::state::LunaGlassApp;
use crate::storage;
use crate::theme::typography::{font_bold, font_reg, rich_bold, rich_reg};
use crate::theme::{
    avatar_tone, boton_primario, boton_secundario, dibujar_glow_radial, glass_card, Paleta,
    AVATAR_TONES,
};
use egui::{
    Align, Align2, Color32, Context, Id, LayerId, Margin, Order, Pos2, Rect, Rounding, Sense,
    Stroke, TextEdit, Ui, Vec2,
};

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

/// Renderiza el onboarding / login directo en el CentralPanel (sin egui::Area).
pub fn render_onboarding_inline(
    ui: &mut Ui,
    app: &mut LunaGlassApp,
    pal: &Paleta,
    tiempo: f64,
) {
    if !app.onboarding_activo {
        return;
    }

    let avail = ui.available_width();
    let card_w = avail.min(420.0_f32);
    let pad_side = ((avail - card_w) * 0.5_f32).max(0.0_f32);

    ui.horizontal(|ui| {
        if pad_side > 0.0_f32 {
            ui.add_space(pad_side);
        }
        ui.vertical(|ui| {
            ui.set_width(card_w);

            // Cabecera con luna animada
            ui.vertical_centered(|ui| {
                let pulso = 0.5_f32 + 0.5_f32 * (tiempo as f32 * 2.2_f32).sin();
                let (logo_r, _) = ui.allocate_exact_size(Vec2::splat(78.0_f32), Sense::hover());
                let lc = logo_r.center();
                dibujar_glow_radial(
                    ui.painter(),
                    lc,
                    36.0_f32 + pulso * 7.0_f32,
                    Color32::from_rgba_unmultiplied(
                        pal.accent.r(),
                        pal.accent.g(),
                        pal.accent.b(),
                        (42.0_f32 + pulso * 26.0_f32) as u8,
                    ),
                );
                ui.painter()
                    .circle_filled(lc, 30.0_f32, pal.surface_strong);
                ui.painter()
                    .circle_stroke(lc, 30.0_f32, Stroke::new(2.0_f32, pal.accent));
                ui.painter().circle_filled(lc, 12.5_f32, pal.accent);
                ui.painter().circle_filled(
                    lc + Vec2::new(5.5_f32, -3.5_f32),
                    10.2_f32,
                    pal.surface_strong,
                );

                ui.add_space(8.0_f32);
                ui.label(rich_bold("Luna Glass", 28.0_f32, pal.text_primary));
                ui.add_space(2.0_f32);
                ui.label(rich_reg(
                    "Tu espacio privado de ciclo y bienestar",
                    14.0_f32,
                    pal.text_secondary,
                ));
            });

            ui.add_space(20.0_f32);

            glass_card(ui, pal, |ui| {
                render_indicador_pasos(ui, pal, app.onboarding_paso);
                ui.add_space(18.0_f32);

                match app.onboarding_paso {
                    0 => render_paso_auth(ui, app, pal, tiempo),
                    1 => render_paso_verificacion(ui, app, pal, tiempo),
                    _ => render_paso_foto(ui, app, pal, tiempo),
                }
            });
        });
    });
}

fn render_indicador_pasos(ui: &mut Ui, pal: &Paleta, paso_actual: u8) {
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
                    Vec2::new((ui.available_width() - 6.0_f32).max(24.0_f32), 4.0_f32),
                    Sense::hover(),
                );
                ui.painter().rect_filled(bar, Rounding::same(2.0_f32), col);
                ui.add_space(6.0_f32);
                ui.label(if activo {
                    rich_bold(*label, 12.0_f32, pal.text_primary)
                } else {
                    rich_reg(*label, 12.0_f32, pal.text_muted)
                });
            });
        }
    });
}

fn render_paso_auth(ui: &mut Ui, app: &mut LunaGlassApp, pal: &Paleta, tiempo: f64) {
    egui::Frame::none()
        .fill(pal.bg_top)
        .stroke(Stroke::new(1.0_f32, pal.border))
        .rounding(Rounding::same(22.0_f32))
        .inner_margin(Margin::same(4.0_f32))
        .show(ui, |ui| {
            ui.columns(2, |cols| {
                let crear_activo = !app.auth_modo_login;
                if cols[0]
                    .add_sized(
                        Vec2::new(cols[0].available_width(), 40.0_f32),
                        egui::Button::new(if crear_activo {
                            rich_bold("Crear cuenta", 14.0_f32, pal.on_accent)
                        } else {
                            rich_reg("Crear cuenta", 14.0_f32, pal.text_secondary)
                        })
                        .fill(if crear_activo {
                            pal.accent
                        } else {
                            Color32::TRANSPARENT
                        })
                        .stroke(Stroke::NONE)
                        .rounding(Rounding::same(18.0_f32)),
                    )
                    .clicked()
                {
                    app.auth_modo_login = false;
                    app.auth_error = None;
                }

                let login_activo = app.auth_modo_login;
                if cols[1]
                    .add_sized(
                        Vec2::new(cols[1].available_width(), 40.0_f32),
                        egui::Button::new(if login_activo {
                            rich_bold("Iniciar sesión", 14.0_f32, pal.on_accent)
                        } else {
                            rich_reg("Iniciar sesión", 14.0_f32, pal.text_secondary)
                        })
                        .fill(if login_activo {
                            pal.accent
                        } else {
                            Color32::TRANSPARENT
                        })
                        .stroke(Stroke::NONE)
                        .rounding(Rounding::same(18.0_f32)),
                    )
                    .clicked()
                {
                    app.auth_modo_login = true;
                    app.auth_error = None;
                }
            });
        });

    ui.add_space(16.0_f32);

    if !app.auth_modo_login {
        ui.label(rich_reg("Nombre de usuario", 12.0_f32, pal.text_secondary));
        ui.add_space(4.0_f32);
        let resp_nombre = ui.add_sized(
            Vec2::new(ui.available_width(), 48.0_f32),
            TextEdit::singleline(&mut app.onboarding_nombre)
                .font(font_reg(14.0_f32))
                .hint_text("Tu nombre")
                .margin(Margin::symmetric(14.0_f32, 12.0_f32)),
        );
        asegurar_campo_visible(ui, &resp_nombre);
        ui.add_space(12.0_f32);
    }

    ui.label(rich_reg("Correo Gmail", 12.0_f32, pal.text_secondary));
    ui.add_space(4.0_f32);
    let resp_email = ui.add_sized(
        Vec2::new(ui.available_width(), 48.0_f32),
        TextEdit::singleline(&mut app.auth_email)
            .font(font_reg(14.0_f32))
            .hint_text("ejemplo@gmail.com")
            .margin(Margin::symmetric(14.0_f32, 12.0_f32)),
    );
    asegurar_campo_visible(ui, &resp_email);
    ui.add_space(12.0_f32);

    ui.label(rich_reg("Contraseña", 12.0_f32, pal.text_secondary));
    ui.add_space(4.0_f32);
    let row_w = ui.available_width();
    let btn_w = 78.0_f32;
    let gap = 8.0_f32;
    let field_w = (row_w - btn_w - gap).max(120.0_f32);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = gap;
        let resp_pass = ui.add_sized(
            Vec2::new(field_w, 48.0_f32),
            TextEdit::singleline(&mut app.auth_password)
                .font(font_reg(14.0_f32))
                .password(!app.mostrar_password)
                .hint_text("Mínimo 6 caracteres")
                .margin(Margin::symmetric(14.0_f32, 12.0_f32)),
        );
        asegurar_campo_visible(ui, &resp_pass);
        let label_ojo = if app.mostrar_password {
            "Ocultar"
        } else {
            "Ver"
        };
        if ui
            .add_sized(
                Vec2::new(btn_w, 48.0_f32),
                egui::Button::new(rich_bold(label_ojo, 12.0_f32, pal.text_primary))
                    .fill(pal.surface_strong)
                    .stroke(Stroke::new(1.0_f32, pal.border))
                    .rounding(Rounding::same(24.0_f32)),
            )
            .clicked()
        {
            app.mostrar_password = !app.mostrar_password;
        }
    });

    if let Some(err) = &app.auth_error {
        ui.add_space(12.0_f32);
        egui::Frame::none()
            .fill(Color32::from_rgba_unmultiplied(
                pal.danger.r(),
                pal.danger.g(),
                pal.danger.b(),
                36,
            ))
            .stroke(Stroke::new(1.0_f32, pal.danger))
            .rounding(Rounding::same(14.0_f32))
            .inner_margin(Margin::symmetric(12.0_f32, 10.0_f32))
            .show(ui, |ui| {
                ui.label(rich_reg(err, 12.0_f32, pal.text_primary));
            });
    }

    ui.add_space(20.0_f32);
    let texto_btn = if app.auth_cargando {
        "Conectando..."
    } else if app.auth_modo_login {
        "Entrar a mi cuenta"
    } else {
        "Crear cuenta y verificar"
    };

    if boton_primario(ui, pal, texto_btn, 50.0_f32).clicked() && !app.auth_cargando {
        if app.auth_modo_login {
            app.accion_iniciar_sesion(tiempo);
        } else {
            app.accion_registrar(tiempo);
        }
    }
}

fn render_paso_verificacion(
    ui: &mut Ui,
    app: &mut LunaGlassApp,
    pal: &Paleta,
    tiempo: f64,
) {
    ui.label(rich_bold(
        "Verifica tu correo Gmail",
        18.0_f32,
        pal.text_primary,
    ));
    ui.add_space(8.0_f32);
    ui.label(rich_reg(
        format!(
            "Enviamos un enlace de verificación a:\n{}\n\nÁbrelo en tu Gmail (revisa también Spam) y luego confirma abajo.",
            app.data.usuario.email
        ),
        14.0_f32,
        pal.text_secondary,
    ));

    if let Some(err) = &app.auth_error {
        ui.add_space(8.0_f32);
        ui.label(rich_reg(err, 12.0_f32, pal.danger));
    }

    ui.add_space(18.0_f32);
    if boton_primario(ui, pal, "Ya verifiqué mi correo", 48.0_f32).clicked() {
        app.accion_comprobar_verificacion(tiempo);
    }
    ui.add_space(8.0_f32);
    if boton_secundario(ui, pal, "Reenviar correo de verificación", 44.0_f32).clicked() {
        app.accion_reenviar_verificacion(tiempo);
    }
    ui.add_space(8.0_f32);
    if boton_secundario(ui, pal, "Cambiar correo", 44.0_f32).clicked() {
        app.onboarding_paso = 0;
        app.auth_error = None;
    }
}

fn render_paso_foto(ui: &mut Ui, app: &mut LunaGlassApp, pal: &Paleta, tiempo: f64) {
    ui.vertical_centered(|ui| {
        ui.label(rich_bold(
            "Personaliza tu perfil",
            18.0_f32,
            pal.text_primary,
        ));
        ui.add_space(4.0_f32);
        ui.label(rich_reg(
            "Elige tu color de aro o añade una foto (opcional).",
            12.0_f32,
            pal.text_secondary,
        ));
        ui.add_space(14.0_f32);

        let (rect, _) = ui.allocate_exact_size(Vec2::splat(100.0_f32), Sense::hover());
        let center = rect.center();
        let aro = avatar_tone(app.data.ajustes.avatar_aro_idx);

        let mut pinto_foto = false;
        if let Some(b64) = &app.data.ajustes.avatar_png_base64 {
            if let Some(tex) = storage::cargar_textura_avatar(ui.ctx(), b64) {
                let img_rect = Rect::from_center_size(center, Vec2::splat(88.0_f32));
                ui.painter().image(
                    tex.id(),
                    img_rect,
                    Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0_f32, 1.0_f32)),
                    Color32::WHITE,
                );
                pinto_foto = true;
            }
        }

        if !pinto_foto {
            ui.painter()
                .circle_filled(center, 44.0_f32, pal.accent_soft);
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
                font_bold(28.0_f32),
                pal.text_primary,
            );
        }
        ui.painter()
            .circle_stroke(center, 46.0_f32, Stroke::new(3.0_f32, aro));
    });

    ui.add_space(14.0_f32);
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = Vec2::splat(6.0_f32);
        for (idx, col) in AVATAR_TONES.iter().enumerate() {
            let activo = app.data.ajustes.avatar_aro_idx == idx;
            let (rect, resp) = ui.allocate_exact_size(Vec2::splat(30.0_f32), Sense::click());
            if resp.clicked() {
                app.data.ajustes.avatar_aro_idx = idx;
                app.marcar_cambio();
            }
            ui.painter().circle_filled(rect.center(), 11.0_f32, *col);
            if activo {
                ui.painter().circle_stroke(
                    rect.center(),
                    13.5_f32,
                    Stroke::new(2.0_f32, pal.text_primary),
                );
            }
        }
    });

    ui.add_space(16.0_f32);
    if boton_secundario(ui, pal, "Elegir foto de perfil", 44.0_f32).clicked() {
        app.modal_recorte = true;
    }
    ui.add_space(8.0_f32);
    if boton_primario(ui, pal, "Entrar a Luna Glass", 50.0_f32).clicked() {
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

    if app.splash_inicio <= 0.0 || tiempo < app.splash_inicio {
        app.splash_inicio = tiempo;
    }

    let dt = (tiempo - app.splash_inicio) as f32;
    let total = 2.2_f32;
    if dt >= total {
        app.splash_activo = false;
        return;
    }

    ctx.request_repaint();

    // Fade-in suave (0..0.35s), pausa (0.35..1.65s) y fade-out cúbico (1.65..2.2s)
    let fade_in = (dt / 0.35_f32).clamp(0.0_f32, 1.0_f32);
    let ease_in = 1.0_f32 - (1.0_f32 - fade_in).powi(3);
    let fade_out = if dt < 1.65_f32 {
        1.0_f32
    } else {
        let p = ((dt - 1.65_f32) / (total - 1.65_f32)).clamp(0.0_f32, 1.0_f32);
        1.0_f32 - p * p * p
    };
    let vis = (ease_in * fade_out).clamp(0.0_f32, 1.0_f32);
    let bg_alpha = (255.0_f32 * fade_out) as u8;
    let fg_alpha = (255.0_f32 * vis) as u8;
    let rise = (1.0_f32 - ease_in) * 14.0_f32;

    let screen = ctx.screen_rect();
    let p = ctx.layer_painter(LayerId::new(Order::Foreground, Id::new("splash_layer")));

    // Fondo sólido que cubre toda la pantalla sin parpadeos
    p.rect_filled(
        screen,
        Rounding::ZERO,
        Color32::from_rgba_unmultiplied(pal.bg_top.r(), pal.bg_top.g(), pal.bg_top.b(), bg_alpha),
    );

    // Resplandor radial suave central
    let center = screen.center() + Vec2::new(0.0_f32, -16.0_f32 + rise);
    let pulso = 0.5_f32 + 0.5_f32 * (dt * 2.6_f32).sin();
    dibujar_glow_radial(
        &p,
        center,
        130.0_f32 + pulso * 18.0_f32,
        Color32::from_rgba_unmultiplied(
            pal.accent.r(),
            pal.accent.g(),
            pal.accent.b(),
            (54.0_f32 * vis) as u8,
        ),
    );

    // Emblema circular de Luna Glass
    let moon_c = center - Vec2::new(0.0_f32, 46.0_f32);
    p.circle_filled(
        moon_c,
        34.0_f32,
        Color32::from_rgba_unmultiplied(
            pal.surface_strong.r(),
            pal.surface_strong.g(),
            pal.surface_strong.b(),
            fg_alpha,
        ),
    );
    p.circle_stroke(
        moon_c,
        34.0_f32,
        Stroke::new(
            2.2_f32,
            Color32::from_rgba_unmultiplied(pal.accent.r(), pal.accent.g(), pal.accent.b(), fg_alpha),
        ),
    );
    p.circle_filled(
        moon_c,
        14.0_f32,
        Color32::from_rgba_unmultiplied(pal.accent.r(), pal.accent.g(), pal.accent.b(), fg_alpha),
    );
    p.circle_filled(
        moon_c + Vec2::new(6.2_f32, -3.8_f32),
        11.4_f32,
        Color32::from_rgba_unmultiplied(
            pal.surface_strong.r(),
            pal.surface_strong.g(),
            pal.surface_strong.b(),
            fg_alpha,
        ),
    );

    // Saludo exacto: primera vez vs. usuario registrado
    let nombre = app.data.usuario.nombre_usuario.trim();
    let es_primera_vez =
        app.onboarding_activo || app.data.usuario.email.trim().is_empty() || nombre.is_empty();

    let (titulo, subtitulo) = if es_primera_vez {
        (
            "Bienvenido a Luna Glass".to_string(),
            "Tu espacio privado de ciclo y bienestar",
        )
    } else {
        (format!("Hola, {}", nombre), "Luna Glass")
    };

    p.text(
        center + Vec2::new(0.0_f32, 18.0_f32),
        Align2::CENTER_CENTER,
        titulo,
        font_bold(24.0_f32),
        Color32::from_rgba_unmultiplied(
            pal.text_primary.r(),
            pal.text_primary.g(),
            pal.text_primary.b(),
            fg_alpha,
        ),
    );
    p.text(
        center + Vec2::new(0.0_f32, 48.0_f32),
        Align2::CENTER_CENTER,
        subtitulo,
        font_reg(14.0_f32),
        Color32::from_rgba_unmultiplied(
            pal.text_secondary.r(),
            pal.text_secondary.g(),
            pal.text_secondary.b(),
            fg_alpha,
        ),
    );
}

pub fn render_toast(ctx: &Context, app: &mut LunaGlassApp, pal: &Paleta, tiempo: f64) {
    let Some(msg) = app.toast_msg.clone() else {
        return;
    };
    if tiempo > app.toast_hasta {
        app.toast_msg = None;
        return;
    }

    let restante = (app.toast_hasta - tiempo) as f32;
    if restante < 0.25_f32 {
        ctx.request_repaint();
    }

    egui::Area::new(egui::Id::new("toast_overlay"))
        .order(Order::Foreground)
        .anchor(Align2::CENTER_TOP, Vec2::new(0.0_f32, 38.0_f32))
        .show(ctx, |ui| {
            egui::Frame::none()
                .fill(pal.surface_strong)
                .stroke(Stroke::new(1.0_f32, pal.accent))
                .rounding(Rounding::same(99.0_f32))
                .inner_margin(Margin::symmetric(18.0_f32, 10.0_f32))
                .show(ui, |ui| {
                    ui.label(rich_bold(msg, 12.0_f32, pal.text_primary));
                });
        });
}
