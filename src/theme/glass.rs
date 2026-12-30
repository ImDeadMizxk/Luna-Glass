use crate::theme::palette::Paleta;
use crate::theme::typography::{font_bold, font_reg};
use egui::{
    Align2, Color32, Mesh, Painter, Pos2, Response, Rounding, Sense, Shape, Stroke, Ui, Vec2,
};
use std::f32::consts::{PI, TAU};

/// Glow radial suave basado en malla (sin banding).
pub fn dibujar_glow_radial(painter: &Painter, center: Pos2, radius: f32, color: Color32) {
    if color.a() == 0 || radius <= 1.0_f32 {
        return;
    }
    const SEGS: usize = 24;
    let mid_r = radius * 0.50_f32;
    let mid_col = Color32::from_rgba_unmultiplied(
        color.r(),
        color.g(),
        color.b(),
        (color.a() as f32 * 0.34_f32) as u8,
    );

    let mut mesh = Mesh::default();
    mesh.colored_vertex(center, color);

    for i in 0..=SEGS {
        let ang = (i as f32 / SEGS as f32) * TAU;
        let (s, c) = ang.sin_cos();
        mesh.colored_vertex(egui::pos2(center.x + c * mid_r, center.y + s * mid_r), mid_col);
    }
    let outer_start = mesh.vertices.len() as u32;
    for i in 0..=SEGS {
        let ang = (i as f32 / SEGS as f32) * TAU;
        let (s, c) = ang.sin_cos();
        mesh.colored_vertex(
            egui::pos2(center.x + c * radius, center.y + s * radius),
            Color32::TRANSPARENT,
        );
    }

    for i in 0..SEGS as u32 {
        let m0 = 1 + i;
        let m1 = 1 + i + 1;
        let o0 = outer_start + i;
        let o1 = outer_start + i + 1;
        mesh.add_triangle(0, m0, m1);
        mesh.add_triangle(m0, o0, o1);
        mesh.add_triangle(m0, o1, m1);
    }

    painter.add(Shape::mesh(mesh));
}

/// Fondo Glass Oscure limpio con resplandor radial suave.
pub fn pintar_fondo_glass(ui: &Ui, pal: &Paleta, tiempo: f64, animado: bool) {
    let rect = ui.ctx().screen_rect();
    let painter = ui.painter_at(rect);

    painter.rect_filled(rect, Rounding::ZERO, pal.bg_top);

    let t = if animado { tiempo as f32 } else { 0.0_f32 };
    let w = rect.width();
    let h = rect.height();

    let p_top = egui::pos2(
        rect.left() + w * (0.28_f32 + 0.06_f32 * (t * 0.14_f32).sin()),
        rect.top() + h * (0.14_f32 + 0.04_f32 * (t * 0.11_f32).cos()),
    );
    dibujar_glow_radial(
        &painter,
        p_top,
        w.max(h) * 0.44_f32,
        Color32::from_rgba_unmultiplied(
            pal.accent.r(),
            pal.accent.g(),
            pal.accent.b(),
            if pal.es_claro { 16 } else { 22 },
        ),
    );

    let p_bot = egui::pos2(
        rect.left() + w * (0.64_f32 - 0.06_f32 * (t * 0.12_f32).cos()),
        rect.bottom() - h * 0.10_f32,
    );
    dibujar_glow_radial(
        &painter,
        p_bot,
        w.max(h) * 0.40_f32,
        Color32::from_rgba_unmultiplied(
            pal.accent.r(),
            pal.accent.g(),
            pal.accent.b(),
            if pal.es_claro { 12 } else { 18 },
        ),
    );
}

/// Tarjeta translúcida estilo Fitness Glass con sombra suave, borde y brillo superior.
pub fn glass_card(ui: &mut Ui, pal: &Paleta, add_contents: impl FnOnce(&mut Ui)) {
    let bg_slot = ui.painter().add(Shape::Noop);
    let fg_slot = ui.painter().add(Shape::Noop);

    let inner = egui::Frame::none()
        .inner_margin(egui::Margin::same(16.0_f32))
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            add_contents(ui);
        });

    let rect = inner.response.rect;
    let r = Rounding::same(22.0_f32.min(rect.height() * 0.5_f32).min(rect.width() * 0.5_f32));
    let shadow = if pal.es_claro {
        Color32::from_rgba_unmultiplied(24, 34, 48, 18)
    } else {
        Color32::from_rgba_unmultiplied(0, 0, 0, 40)
    };
    let spec_col = Color32::from_rgba_unmultiplied(255, 255, 255, if pal.es_claro { 140 } else { 28 });

    let bg = vec![
        Shape::rect_filled(rect.translate(egui::vec2(0.0_f32, 3.0_f32)), r, shadow),
        Shape::rect_filled(rect, r, pal.surface),
    ];
    let fg = vec![
        Shape::rect_stroke(rect, r, Stroke::new(1.0_f32, pal.border)),
        Shape::line_segment(
            [
                Pos2::new(rect.left() + 20.0_f32, rect.top() + 1.0_f32),
                Pos2::new(rect.right() - 20.0_f32, rect.top() + 1.0_f32),
            ],
            Stroke::new(1.0_f32, spec_col),
        ),
    ];
    ui.painter().set(bg_slot, Shape::Vec(bg));
    ui.painter().set(fg_slot, Shape::Vec(fg));
}

/// Botón primario cápsula con texto Roboto Bold nítido.
pub fn boton_primario(ui: &mut Ui, pal: &Paleta, texto: &str, alto: f32) -> Response {
    let desired = Vec2::new(ui.available_width(), alto.max(46.0_f32));
    let (rect, resp) = ui.allocate_exact_size(desired, Sense::click());
    let press_t = ui.ctx().animate_bool_with_time(
        resp.id.with("btn_prim_press"),
        resp.is_pointer_button_down_on(),
        0.09,
    );
    let draw_rect = rect.shrink(press_t * 1.2_f32);
    let painter = ui.painter();
    let r = Rounding::same(draw_rect.height() * 0.5_f32);

    let fill = if press_t > 0.25_f32 {
        Color32::from_rgba_unmultiplied(pal.accent.r(), pal.accent.g(), pal.accent.b(), 210)
    } else {
        pal.accent
    };
    painter.rect_filled(
        draw_rect.translate(Vec2::new(0.0_f32, 2.0_f32)),
        r,
        Color32::from_rgba_unmultiplied(pal.accent.r(), pal.accent.g(), pal.accent.b(), 38),
    );
    painter.rect_filled(draw_rect, r, fill);

    painter.text(
        draw_rect.center(),
        Align2::CENTER_CENTER,
        texto,
        font_bold(14.0_f32),
        pal.on_accent,
    );
    resp
}

/// Botón secundario cápsula con borde fino.
pub fn boton_secundario(ui: &mut Ui, pal: &Paleta, texto: &str, alto: f32) -> Response {
    let desired = Vec2::new(ui.available_width(), alto.max(44.0_f32));
    let (rect, resp) = ui.allocate_exact_size(desired, Sense::click());
    let press_t = ui.ctx().animate_bool_with_time(
        resp.id.with("btn_sec_press"),
        resp.is_pointer_button_down_on(),
        0.09,
    );
    let draw_rect = rect.shrink(press_t * 1.2_f32);
    let painter = ui.painter();
    let r = Rounding::same(draw_rect.height() * 0.5_f32);

    let fill = if press_t > 0.2_f32 || resp.hovered() {
        pal.accent_soft
    } else {
        pal.surface_strong
    };
    painter.rect_filled(draw_rect, r, fill);
    painter.rect_stroke(draw_rect, r, Stroke::new(1.0_f32, pal.border));
    painter.text(
        draw_rect.center(),
        Align2::CENTER_CENTER,
        texto,
        font_reg(14.0_f32),
        pal.text_primary,
    );
    resp
}

/// Anillo de ciclo estilo Fitness Glass.
pub fn pintar_anillo_ciclo(
    ui: &mut Ui,
    pal: &Paleta,
    progreso: f32,
    titulo_centro: &str,
    subtitulo_centro: &str,
    color_anillo: Color32,
    radio: f32,
) {
    let size = radio * 2.0_f32 + 44.0_f32;
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
    let center = rect.center();
    let painter = ui.painter();

    dibujar_glow_radial(
        painter,
        center,
        radio + 22.0_f32,
        Color32::from_rgba_unmultiplied(color_anillo.r(), color_anillo.g(), color_anillo.b(), 30),
    );

    painter.circle_filled(center, radio - 5.0_f32, pal.surface_strong);
    painter.circle_stroke(center, radio - 5.0_f32, Stroke::new(1.0_f32, pal.border));

    let outer_tick = radio + 12.0_f32;
    let major_col = if pal.es_claro {
        Color32::from_rgba_unmultiplied(36, 48, 68, 120)
    } else {
        Color32::from_rgba_unmultiplied(218, 222, 232, 92)
    };
    let minor_col = if pal.es_claro {
        Color32::from_rgba_unmultiplied(72, 84, 108, 42)
    } else {
        Color32::from_rgba_unmultiplied(156, 162, 178, 32)
    };
    for i in 0..60 {
        let ang = -PI * 0.5_f32 + (i as f32 / 60.0_f32) * TAU;
        let dir = egui::vec2(ang.cos(), ang.sin());
        let es_mayor = i % 5 == 0;
        let inner = outer_tick - if es_mayor { 7.0_f32 } else { 3.5_f32 };
        painter.line_segment(
            [center + dir * inner, center + dir * outer_tick],
            Stroke::new(
                if es_mayor { 1.3_f32 } else { 0.8_f32 },
                if es_mayor { major_col } else { minor_col },
            ),
        );
    }

    let track_col = if pal.es_claro {
        Color32::from_rgba_unmultiplied(36, 48, 68, 30)
    } else {
        Color32::from_rgba_unmultiplied(255, 255, 255, 24)
    };
    painter.circle_stroke(center, radio, Stroke::new(8.5_f32, track_col));

    let p = progreso.clamp(0.03_f32, 1.0_f32);
    let segs = ((68.0_f32 * p) as usize).max(2);
    let pts: Vec<Pos2> = (0..=segs)
        .map(|i| {
            let frac = i as f32 / segs as f32;
            let ang = -PI * 0.5_f32 + frac * p * TAU;
            egui::pos2(center.x + ang.cos() * radio, center.y + ang.sin() * radio)
        })
        .collect();
    if let Some(&fin) = pts.last() {
        painter.add(Shape::line(pts, Stroke::new(8.0_f32, color_anillo)));
        painter.circle_filled(fin, 5.2_f32, Color32::WHITE);
        painter.circle_stroke(fin, 5.2_f32, Stroke::new(1.5_f32, color_anillo));
    }

    painter.text(
        center - egui::vec2(0.0_f32, 10.0_f32),
        Align2::CENTER_CENTER,
        titulo_centro,
        font_bold(28.0_f32),
        pal.text_primary,
    );
    painter.text(
        center + egui::vec2(0.0_f32, 20.0_f32),
        Align2::CENTER_CENTER,
        subtitulo_centro,
        font_bold(12.0_f32),
        color_anillo,
    );
}

/// Control alineado `-` / `+` con valor central de ancho fijo (`64.0 px`).
pub fn slider_rustify(ui: &mut Ui, pal: &Paleta, etiqueta: &str, valor_texto: &str) -> i32 {
    let mut delta = 0;
    ui.horizontal(|ui| {
        ui.label(
            egui::RichText::new(etiqueta)
                .font(font_reg(14.0_f32))
                .color(pal.text_primary),
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let btn_size = Vec2::new(38.0_f32, 36.0_f32);
            if ui
                .add_sized(
                    btn_size,
                    egui::Button::new(
                        egui::RichText::new("+")
                            .font(font_bold(16.0_f32))
                            .color(pal.text_primary),
                    )
                    .fill(pal.surface_strong)
                    .stroke(Stroke::new(1.0_f32, pal.border))
                    .rounding(Rounding::same(12.0_f32)),
                )
                .clicked()
            {
                delta = 1;
            }

            ui.allocate_ui_with_layout(
                Vec2::new(64.0_f32, 36.0_f32),
                egui::Layout::centered_and_justified(egui::Direction::LeftToRight),
                |ui| {
                    ui.label(
                        egui::RichText::new(valor_texto)
                            .font(font_bold(14.0_f32))
                            .color(pal.accent),
                    );
                },
            );

            if ui
                .add_sized(
                    btn_size,
                    egui::Button::new(
                        egui::RichText::new("-")
                            .font(font_bold(16.0_f32))
                            .color(pal.text_primary),
                    )
                    .fill(pal.surface_strong)
                    .stroke(Stroke::new(1.0_f32, pal.border))
                    .rounding(Rounding::same(12.0_f32)),
                )
                .clicked()
            {
                delta = -1;
            }
        });
    });
    delta
}
