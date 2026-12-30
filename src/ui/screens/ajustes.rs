use crate::models::{ModoFondo, TemaAcento};
use crate::state::LunaGlassApp;
use crate::storage;
use crate::theme::typography::{font_bold, font_reg, rich_bold, rich_reg};
use crate::theme::{
    avatar_tone, boton_primario, boton_secundario, color_acento, glass_card, slider_rustify,
    Paleta, AVATAR_TONES,
};
use egui::{
    Align, Align2, Color32, Id, Key, Margin, Pos2, Rect, Rounding, Sense, Stroke, TextEdit, Ui,
    Vec2,
};

fn asegurar_campo_visible(ui: &Ui, resp: &egui::Response, extra_bottom: f32) {
    let key = Id::new("ultimo_campo_enfocado");
    let prev: Option<Id> = ui
        .ctx()
        .data(|d| d.get_temp::<Option<Id>>(key))
        .unwrap_or(None);

    if resp.has_focus() {
        let recien_enfocado = resp.gained_focus() || prev != Some(resp.id);
        let frame_key = Id::new(("scroll_frames_campo", resp.id));
        let restantes: u8 = if recien_enfocado {
            8
        } else {
            ui.ctx().data(|d| d.get_temp(frame_key)).unwrap_or(0)
        };
        if restantes > 0 {
            let visual_kb = ui
                .ctx()
                .data(|d| d.get_temp::<bool>(Id::new("kb_visual_activo")))
                .unwrap_or(false);
            let target = Rect::from_min_max(
                Pos2::new(resp.rect.left(), resp.rect.top() - 18.0_f32),
                Pos2::new(resp.rect.right(), resp.rect.bottom() + extra_bottom),
            );
            let align = if visual_kb {
                Align::BOTTOM
            } else {
                Align::Center
            };
            ui.scroll_to_rect(target, Some(align));
            ui.ctx()
                .data_mut(|d| d.insert_temp(frame_key, restantes - 1));
            ui.ctx().request_repaint();
        }
        ui.ctx().data_mut(|d| d.insert_temp(key, Some(resp.id)));
    } else if prev == Some(resp.id) && !ui.ctx().wants_keyboard_input() {
        ui.ctx().data_mut(|d| d.insert_temp(key, None::<Id>));
    }
}

fn recortar_texto_ancho(
    painter: &egui::Painter,
    texto: &str,
    font: &egui::FontId,
    color: Color32,
    max_w: f32,
) -> String {
    if painter
        .layout_no_wrap(texto.to_string(), font.clone(), color)
        .size()
        .x
        <= max_w
    {
        return texto.to_string();
    }
    let chars: Vec<char> = texto.chars().collect();
    let mut lo = 0usize;
    let mut hi = chars.len();
    let mut best = String::from("...");
    while lo <= hi {
        let mid = (lo + hi) / 2;
        let mut cand: String = chars[..mid].iter().collect();
        cand.push_str("...");
        if painter
            .layout_no_wrap(cand.clone(), font.clone(), color)
            .size()
            .x
            <= max_w
        {
            best = cand;
            lo = mid + 1;
        } else {
            if mid == 0 {
                break;
            }
            hi = mid - 1;
        }
    }
    best
}

pub fn render_ajustes(ui: &mut Ui, app: &mut LunaGlassApp, pal: &Paleta, tiempo: f64) {
    // 1. Perfil (foto interactiva, nombre editable al tocar, correo decorado y colores de aro)
    glass_card(ui, pal, |ui| {
        ui.label(rich_bold("Perfil", 18.0_f32, pal.text_primary));
        ui.add_space(12.0_f32);

        ui.horizontal(|ui| {
            let (rect, resp) = ui.allocate_exact_size(Vec2::splat(68.0_f32), Sense::click());
            if resp.clicked() {
                app.modal_recorte = true;
            }

            let center = rect.center();
            let aro = avatar_tone(app.data.ajustes.avatar_aro_idx);

            ui.painter().circle_stroke(
                center,
                32.5_f32,
                Stroke::new(
                    3.0_f32,
                    Color32::from_rgba_unmultiplied(aro.r(), aro.g(), aro.b(), 54),
                ),
            );

            let mut pinto_foto = false;
            if let Some(b64) = &app.data.ajustes.avatar_png_base64 {
                if let Some(tex) = storage::cargar_textura_avatar(ui.ctx(), b64) {
                    let img_rect = Rect::from_center_size(center, Vec2::splat(60.0_f32));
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
                    .circle_filled(center, 30.0_f32, pal.accent_soft);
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
                    font_bold(24.0_f32),
                    pal.text_primary,
                );
            }

            ui.painter()
                .circle_stroke(center, 30.5_f32, Stroke::new(2.5_f32, aro));

            // Indicador visual sutil para cambiar la foto al tocar
            let badge_c = center + Vec2::new(21.0_f32, 21.0_f32);
            ui.painter().circle_filled(badge_c, 10.0_f32, pal.bg_top);
            ui.painter().circle_filled(badge_c, 8.2_f32, pal.accent);
            ui.painter().text(
                badge_c,
                Align2::CENTER_CENTER,
                "+",
                font_bold(12.0_f32),
                pal.on_accent,
            );

            ui.add_space(12.0_f32);

            ui.vertical(|ui| {
                ui.add_space(4.0_f32);
                let avail_w = ui.available_width().max(120.0_f32);

                let edit_key = Id::new("ajustes_edit_nombre_state");
                let (mut editando, mut foco_ticks): (bool, u8) = ui
                    .ctx()
                    .data(|d| d.get_temp(edit_key))
                    .unwrap_or((false, 0));

                if editando {
                    let btn_w = 34.0_f32;
                    let gap = 6.0_f32;
                    let field_w = (avail_w - btn_w - gap).max(80.0_f32);

                    let mut cerrar_edicion = false;
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = gap;
                        let resp_edit = ui.add_sized(
                            Vec2::new(field_w, 34.0_f32),
                            TextEdit::singleline(&mut app.data.usuario.nombre_usuario)
                                .font(font_bold(16.0_f32))
                                .hint_text("Tu nombre")
                                .margin(Margin::symmetric(10.0_f32, 7.0_f32)),
                        );
                        if foco_ticks > 0 {
                            resp_edit.request_focus();
                            foco_ticks -= 1;
                        }
                        asegurar_campo_visible(ui, &resp_edit, 22.0_f32);
                        if resp_edit.changed() {
                            app.marcar_cambio();
                        }

                        // Botón circular ✓ para confirmar
                        let (ok_rect, ok_resp) =
                            ui.allocate_exact_size(Vec2::splat(btn_w), Sense::click());
                        let oc = ok_rect.center();
                        ui.painter().circle_filled(oc, 15.0_f32, pal.accent);
                        let chk_st = Stroke::new(2.1_f32, pal.on_accent);
                        ui.painter().line_segment(
                            [oc + Vec2::new(-4.5_f32, 0.4_f32), oc + Vec2::new(-1.2_f32, 3.8_f32)],
                            chk_st,
                        );
                        ui.painter().line_segment(
                            [oc + Vec2::new(-1.2_f32, 3.8_f32), oc + Vec2::new(5.0_f32, -3.4_f32)],
                            chk_st,
                        );

                        if ok_resp.clicked()
                            || (foco_ticks == 0
                                && (resp_edit.lost_focus()
                                    || ui.input(|i| i.key_pressed(Key::Enter))))
                        {
                            cerrar_edicion = true;
                        }
                    });

                    if cerrar_edicion {
                        let limpio = app.data.usuario.nombre_usuario.trim().to_string();
                        if limpio != app.data.usuario.nombre_usuario {
                            app.data.usuario.nombre_usuario = limpio;
                            app.marcar_cambio();
                        }
                        editando = false;
                        foco_ticks = 0;
                    }
                } else {
                    let nombre_txt = if app.data.usuario.nombre_usuario.trim().is_empty() {
                        "Sin nombre"
                    } else {
                        app.data.usuario.nombre_usuario.trim()
                    };
                    let font_name = font_bold(20.0_f32);
                    let max_name_w = (avail_w - 30.0_f32).max(60.0_f32);
                    let nombre_vis = recortar_texto_ancho(
                        ui.painter(),
                        nombre_txt,
                        &font_name,
                        pal.text_primary,
                        max_name_w,
                    );
                    let galley = ui.painter().layout_no_wrap(
                        nombre_vis.clone(),
                        font_name.clone(),
                        pal.text_primary,
                    );
                    let row_w = (galley.size().x + 30.0_f32).min(avail_w);
                    let (name_rect, name_resp) =
                        ui.allocate_exact_size(Vec2::new(row_w, 30.0_f32), Sense::click());
                    if name_resp.clicked() {
                        editando = true;
                        foco_ticks = 2;
                    }

                    let painter = ui.painter();
                    painter.text(
                        Pos2::new(name_rect.left(), name_rect.center().y),
                        Align2::LEFT_CENTER,
                        nombre_vis,
                        font_name,
                        pal.text_primary,
                    );

                    // Icono de lápiz en cápsula sutil indicando que es editable al tocar
                    let icon_c = Pos2::new(
                        name_rect.left() + galley.size().x + 17.0_f32,
                        name_rect.center().y,
                    );
                    painter.circle_filled(
                        icon_c,
                        10.5_f32,
                        Color32::from_rgba_unmultiplied(
                            pal.accent.r(),
                            pal.accent.g(),
                            pal.accent.b(),
                            if pal.es_claro { 28 } else { 36 },
                        ),
                    );
                    painter.line_segment(
                        [
                            icon_c + Vec2::new(-3.0_f32, 3.0_f32),
                            icon_c + Vec2::new(3.2_f32, -3.2_f32),
                        ],
                        Stroke::new(2.5_f32, pal.accent),
                    );
                    painter.line_segment(
                        [
                            icon_c + Vec2::new(-4.4_f32, 4.4_f32),
                            icon_c + Vec2::new(-2.8_f32, 2.8_f32),
                        ],
                        Stroke::new(1.2_f32, pal.accent),
                    );
                    let cut_col = if pal.es_claro {
                        Color32::WHITE
                    } else {
                        pal.surface_strong
                    };
                    painter.line_segment(
                        [
                            icon_c + Vec2::new(1.1_f32, -2.7_f32),
                            icon_c + Vec2::new(2.7_f32, -1.1_f32),
                        ],
                        Stroke::new(0.9_f32, cut_col),
                    );
                }

                ui.ctx()
                    .data_mut(|d| d.insert_temp(edit_key, (editando, foco_ticks)));

                ui.add_space(6.0_f32);

                // Cápsula decorada del correo con icono de sobre vectorial
                let email_txt = if app.data.usuario.email.trim().is_empty() {
                    "Sin correo"
                } else {
                    app.data.usuario.email.trim()
                };
                let font_mail = font_reg(12.0_f32);
                let max_mail_w = (avail_w - 36.0_f32).max(60.0_f32);
                let email_vis = recortar_texto_ancho(
                    ui.painter(),
                    email_txt,
                    &font_mail,
                    pal.text_secondary,
                    max_mail_w,
                );
                let mail_galley = ui.painter().layout_no_wrap(
                    email_vis.clone(),
                    font_mail.clone(),
                    pal.text_secondary,
                );
                let pill_w = (30.0_f32 + mail_galley.size().x + 12.0_f32).min(avail_w);
                let (pill_rect, _) =
                    ui.allocate_exact_size(Vec2::new(pill_w, 26.0_f32), Sense::hover());

                let painter = ui.painter();
                let pill_bg = Color32::from_rgba_unmultiplied(
                    pal.accent.r(),
                    pal.accent.g(),
                    pal.accent.b(),
                    if pal.es_claro { 22 } else { 30 },
                );
                let pill_border = Color32::from_rgba_unmultiplied(
                    pal.accent.r(),
                    pal.accent.g(),
                    pal.accent.b(),
                    if pal.es_claro { 68 } else { 80 },
                );
                painter.rect_filled(pill_rect, Rounding::same(13.0_f32), pill_bg);
                painter.rect_stroke(
                    pill_rect,
                    Rounding::same(13.0_f32),
                    Stroke::new(1.0_f32, pill_border),
                );

                let env_c = Pos2::new(pill_rect.left() + 15.0_f32, pill_rect.center().y);
                let env_r = Rect::from_center_size(env_c, Vec2::new(12.6_f32, 9.0_f32));
                let env_st = Stroke::new(1.3_f32, pal.accent);
                painter.rect_stroke(env_r, Rounding::same(1.8_f32), env_st);
                painter.line_segment(
                    [
                        Pos2::new(env_r.left() + 1.0_f32, env_r.top() + 1.2_f32),
                        Pos2::new(env_c.x, env_c.y + 0.8_f32),
                    ],
                    env_st,
                );
                painter.line_segment(
                    [
                        Pos2::new(env_c.x, env_c.y + 0.8_f32),
                        Pos2::new(env_r.right() - 1.0_f32, env_r.top() + 1.2_f32),
                    ],
                    env_st,
                );

                painter.text(
                    Pos2::new(pill_rect.left() + 28.0_f32, pill_rect.center().y),
                    Align2::LEFT_CENTER,
                    email_vis,
                    font_mail,
                    pal.text_secondary,
                );
            });
        });

        ui.add_space(14.0_f32);
        ui.label(rich_reg("Color de aro", 12.0_f32, pal.text_secondary));
        ui.add_space(8.0_f32);
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = Vec2::new(6.0_f32, 6.0_f32);
            for (idx, col) in AVATAR_TONES.iter().enumerate() {
                let activo = app.data.ajustes.avatar_aro_idx == idx;
                let (rect, resp) = ui.allocate_exact_size(Vec2::splat(32.0_f32), Sense::click());
                if resp.clicked() {
                    app.data.ajustes.avatar_aro_idx = idx;
                    app.marcar_cambio();
                }

                let c = rect.center();
                let base_fill = if pal.es_claro {
                    Color32::from_rgba_unmultiplied(
                        col.r(),
                        col.g(),
                        col.b(),
                        if activo { 46 } else { 24 },
                    )
                } else {
                    Color32::from_rgba_unmultiplied(
                        col.r(),
                        col.g(),
                        col.b(),
                        if activo { 56 } else { 32 },
                    )
                };
                ui.painter().circle_filled(c, 12.5_f32, base_fill);
                ui.painter().circle_stroke(
                    c,
                    12.5_f32,
                    Stroke::new(if activo { 2.8_f32 } else { 2.0_f32 }, *col),
                );
                if activo {
                    ui.painter().circle_stroke(
                        c,
                        15.2_f32,
                        Stroke::new(
                            1.2_f32,
                            Color32::from_rgba_unmultiplied(col.r(), col.g(), col.b(), 120),
                        ),
                    );
                }
            }
        });
    });

    ui.add_space(12.0_f32);

    // 2. Tema y estilo (cuadrícula de 2 columnas con vista previa real)
    glass_card(ui, pal, |ui| {
        ui.label(rich_bold("Tema y estilo", 18.0_f32, pal.text_primary));
        ui.add_space(12.0_f32);

        let gap = 10.0_f32;
        for fila in ModoFondo::ALL.chunks(2) {
            ui.columns(2, |cols| {
                cols[0].spacing_mut().item_spacing.x = gap;
                for (i, &modo) in fila.iter().enumerate() {
                    let activo = app.data.ajustes.modo_fondo == modo;
                    if render_tarjeta_tema(
                        &mut cols[i],
                        pal,
                        modo,
                        app.data.ajustes.tema_acento,
                        activo,
                    )
                    .clicked()
                    {
                        app.data.ajustes.modo_fondo = modo;
                        app.marcar_cambio();
                    }
                }
            });
            ui.add_space(gap);
        }

        ui.add_space(6.0_f32);
        ui.label(rich_reg("Color de acento", 14.0_f32, pal.text_secondary));
        ui.add_space(8.0_f32);

        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = Vec2::new(8.0_f32, 8.0_f32);
            for acento in TemaAcento::ALL {
                let activo = app.data.ajustes.tema_acento == acento;
                if render_chip_acento(ui, pal, acento, activo).clicked() {
                    app.data.ajustes.tema_acento = acento;
                    app.marcar_cambio();
                }
            }
        });

        ui.add_space(14.0_f32);
        if render_toggle_fila(ui, pal, "Fondo animado", app.data.ajustes.fondo_animado) {
            app.data.ajustes.fondo_animado = !app.data.ajustes.fondo_animado;
            app.marcar_cambio();
        }
    });

    ui.add_space(12.0_f32);

    // 3. Controles `-` / `+` alineados con ancho fijo (64.0 px central)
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
            app.data.ajustes.contraste = (app.data.ajustes.contraste + d_contraste as f32 * 0.05_f32)
                .clamp(0.8_f32, 1.3_f32);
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

    // 4. Respaldo, sesión y reset
    glass_card(ui, pal, |ui| {
        if let Some(sync) = &app.data.ultima_sync {
            ui.label(rich_reg(
                format!("Última copia en nube: {}", sync),
                12.0_f32,
                pal.text_muted,
            ));
            ui.add_space(8.0_f32);
        }
        if boton_primario(ui, pal, "Guardar copia en mi correo", 46.0_f32).clicked() {
            app.sincronizar_nube(tiempo);
        }
        ui.add_space(8.0_f32);
        if boton_secundario(ui, pal, "Cerrar sesión", 44.0_f32).clicked() {
            app.cerrar_sesion(tiempo);
        }
        ui.add_space(8.0_f32);
        if ui
            .add_sized(
                Vec2::new(ui.available_width(), 44.0_f32),
                egui::Button::new(rich_bold("Restablecer todo", 14.0_f32, Color32::WHITE))
                    .fill(pal.danger)
                    .rounding(Rounding::same(22.0_f32)),
            )
            .clicked()
        {
            app.modal_reset = true;
        }
    });
}

fn render_tarjeta_tema(
    ui: &mut Ui,
    pal_actual: &Paleta,
    modo: ModoFondo,
    acento_actual: TemaAcento,
    activo: bool,
) -> egui::Response {
    let w = ui.available_width();
    let h = 86.0_f32;
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, h), Sense::click());

    let preview = Paleta::construir(modo, acento_actual, 1.0_f32);
    let painter = ui.painter_at(rect.expand(2.0_f32));
    let rounding = Rounding::same(16.0_f32);

    let bg_card = Color32::from_rgb(preview.bg_top.r(), preview.bg_top.g(), preview.bg_top.b());
    let border_col = if activo {
        pal_actual.accent
    } else if preview.es_claro {
        Color32::from_rgba_unmultiplied(24, 34, 48, 36)
    } else {
        preview.border
    };

    painter.rect_filled(rect, rounding, bg_card);
    painter.rect_stroke(
        rect,
        rounding,
        Stroke::new(if activo { 2.0_f32 } else { 1.0_f32 }, border_col),
    );

    // Mini barra superior de vista previa
    let bar_rect = Rect::from_min_max(
        Pos2::new(rect.left() + 10.0_f32, rect.top() + 10.0_f32),
        Pos2::new(rect.right() - 10.0_f32, rect.top() + 31.0_f32),
    );
    let bar_fill = if preview.es_claro {
        Color32::from_rgba_unmultiplied(255, 255, 255, 220)
    } else {
        Color32::from_rgba_unmultiplied(
            preview.surface_strong.r(),
            preview.surface_strong.g(),
            preview.surface_strong.b(),
            220,
        )
    };
    painter.rect_filled(bar_rect, Rounding::same(8.0_f32), bar_fill);
    painter.rect_stroke(
        bar_rect,
        Rounding::same(8.0_f32),
        Stroke::new(0.8_f32, preview.border),
    );

    let pill_col = if activo {
        pal_actual.accent
    } else {
        preview.accent
    };
    let pill_rect = Rect::from_min_size(
        Pos2::new(bar_rect.left() + 8.0_f32, bar_rect.center().y - 3.0_f32),
        Vec2::new(24.0_f32, 6.0_f32),
    );
    painter.rect_filled(pill_rect, Rounding::same(3.0_f32), pill_col);

    painter.circle_filled(
        Pos2::new(bar_rect.right() - 10.0_f32, bar_rect.center().y),
        3.8_f32,
        Color32::from_rgba_unmultiplied(
            preview.text_muted.r(),
            preview.text_muted.g(),
            preview.text_muted.b(),
            110,
        ),
    );

    painter.text(
        Pos2::new(rect.left() + 12.0_f32, rect.top() + 50.0_f32),
        Align2::LEFT_CENTER,
        modo.nombre(),
        font_bold(14.0_f32),
        preview.text_primary,
    );
    painter.text(
        Pos2::new(rect.left() + 12.0_f32, rect.top() + 69.0_f32),
        Align2::LEFT_CENTER,
        tema_descripcion(modo.nombre(), preview.es_claro),
        font_reg(12.0_f32),
        preview.text_secondary,
    );

    if activo {
        let cc = Pos2::new(rect.right() - 16.0_f32, rect.bottom() - 16.0_f32);
        painter.circle_filled(cc, 9.0_f32, pal_actual.accent);
        let st = Stroke::new(2.0_f32, pal_actual.on_accent);
        painter.line_segment(
            [
                cc + Vec2::new(-3.6_f32, 0.2_f32),
                cc + Vec2::new(-1.0_f32, 2.8_f32),
            ],
            st,
        );
        painter.line_segment(
            [
                cc + Vec2::new(-1.0_f32, 2.8_f32),
                cc + Vec2::new(4.0_f32, -2.5_f32),
            ],
            st,
        );
    }

    resp
}

fn render_chip_acento(ui: &mut Ui, pal: &Paleta, acento: TemaAcento, activo: bool) -> egui::Response {
    let col = color_acento(acento);
    let texto = acento.nombre();
    let font = if activo {
        font_bold(12.0_f32)
    } else {
        font_reg(12.0_f32)
    };
    let galley = ui
        .painter()
        .layout_no_wrap(texto.to_string(), font.clone(), pal.text_primary);
    let chip_w = (12.0_f32 + 12.0_f32 + 8.0_f32 + galley.size().x + 14.0_f32)
        .clamp(76.0_f32, ui.available_width());
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(chip_w, 38.0_f32), Sense::click());

    let painter = ui.painter();
    let rounding = Rounding::same(14.0_f32);
    let fill = if activo {
        Color32::from_rgba_unmultiplied(
            col.r(),
            col.g(),
            col.b(),
            if pal.es_claro { 38 } else { 52 },
        )
    } else {
        pal.surface_strong
    };
    let border = if activo { col } else { pal.border };

    painter.rect_filled(rect, rounding, fill);
    painter.rect_stroke(
        rect,
        rounding,
        Stroke::new(if activo { 1.8_f32 } else { 1.0_f32 }, border),
    );

    let dot_c = Pos2::new(rect.left() + 18.0_f32, rect.center().y);
    painter.circle_filled(dot_c, 6.0_f32, col);
    if activo {
        painter.circle_stroke(dot_c, 8.0_f32, Stroke::new(1.2_f32, col));
    }

    painter.text(
        Pos2::new(dot_c.x + 14.0_f32, rect.center().y),
        Align2::LEFT_CENTER,
        texto,
        font,
        pal.text_primary,
    );

    resp
}

fn render_toggle_fila(ui: &mut Ui, pal: &Paleta, etiqueta: &str, activo: bool) -> bool {
    let w = ui.available_width();
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, 40.0_f32), Sense::click());
    let anim = ui
        .ctx()
        .animate_bool_with_time(resp.id.with("toggle_anim"), activo, 0.16);

    let painter = ui.painter();
    painter.text(
        Pos2::new(rect.left(), rect.center().y),
        Align2::LEFT_CENTER,
        etiqueta,
        font_reg(14.0_f32),
        pal.text_primary,
    );

    let track_w = 48.0_f32;
    let track_h = 28.0_f32;
    let track_rect = Rect::from_center_size(
        Pos2::new(rect.right() - track_w * 0.5_f32, rect.center().y),
        Vec2::new(track_w, track_h),
    );
    let track_fill = if activo {
        pal.accent
    } else {
        pal.surface_strong
    };
    painter.rect_filled(track_rect, Rounding::same(track_h * 0.5_f32), track_fill);
    painter.rect_stroke(
        track_rect,
        Rounding::same(track_h * 0.5_f32),
        Stroke::new(1.0_f32, if activo { pal.accent } else { pal.border }),
    );

    let knob_x = egui::lerp(
        (track_rect.left() + 14.0_f32)..=(track_rect.right() - 14.0_f32),
        anim,
    );
    painter.circle_filled(
        Pos2::new(knob_x, track_rect.center().y),
        10.5_f32,
        if activo {
            pal.on_accent
        } else {
            pal.text_secondary
        },
    );

    resp.clicked()
}

fn tema_descripcion(nombre: &str, es_claro: bool) -> &'static str {
    let n = nombre.to_lowercase();
    if n.contains("glass") {
        "Carbón cálido"
    } else if n.contains("obsidiana") {
        "Carbón sólido"
    } else if n.contains("oled") || n.contains("negro") {
        "Negro puro"
    } else if n.contains("blanco") {
        "Claro limpio"
    } else if n.contains("arena") {
        "Marfil cálido"
    } else if n.contains("grafito") {
        "Gris titanio"
    } else if n.contains("medianoche") {
        "Azul profundo"
    } else if n.contains("bosque") {
        "Verde oscuro"
    } else if n.contains("amatista") {
        "Violeta oscuro"
    } else if n.contains("carmes") {
        "Vino oscuro"
    } else if n.contains("océan") || n.contains("ocean") {
        "Petróleo frío"
    } else if n.contains("crema") {
        "Beige claro"
    } else if n.contains("pizarra") {
        "Azul acero"
    } else if n.contains("rosa") {
        "Rosa suave"
    } else if n.contains("lavanda") {
        "Lila suave"
    } else if es_claro {
        "Tema claro"
    } else {
        "Tema oscuro"
    }
}
