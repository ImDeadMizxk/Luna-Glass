use crate::theme::palette::Paleta;
use egui::{
    Align2, Color32, FontId, Painter, Pos2, Rect, Response, Rounding, Sense, Stroke, Ui, Vec2,
};
use std::f32::consts::{FRAC_PI_2, TAU};

/// Fondo liquid-glass animado suave con halos de color sin banding.
pub fn pintar_fondo_glass(ui: &Ui, pal: &Paleta, tiempo: f64, animado: bool) {
    let rect = ui.ctx().screen_rect();
    let painter = ui.painter_at(rect);

    let pasos = 36;
    for i in 0..pasos {
        let t0 = i as f32 / pasos as f32;
        let t1 = (i + 1) as f32 / pasos as f32;
        let col = lerp_color(pal.bg_top, pal.bg_bottom, t0);
        let y0 = rect.top() + rect.height() * t0;
        let y1 = rect.top() + rect.height() * t1 + 1.0;
        painter.rect_filled(
            Rect::from_min_max(Pos2::new(rect.left(), y0), Pos2::new(rect.right(), y1)),
            Rounding::ZERO,
            col,
        );
    }

    let t = if animado { tiempo as f32 * 0.25 } else { 0.0 };
    let w = rect.width();
    let h = rect.height();
    let base_r = w.max(h);

    let c1 = Pos2::new(
        rect.left() + w * (0.20 + 0.05 * t.sin()),
        rect.top() + h * (0.14 + 0.04 * (t * 0.8).cos()),
    );
    pintar_halo(
        &painter,
        c1,
        base_r * 0.46,
        pal.accent,
        if pal.es_claro { 20 } else { 28 },
    );

    let c2 = Pos2::new(
        rect.left() + w * (0.82 + 0.05 * (t * 0.7).cos()),
        rect.top() + h * (0.76 + 0.04 * t.sin()),
    );
    pintar_halo(
        &painter,
        c2,
        base_r * 0.44,
        pal.periodo,
        if pal.es_claro { 14 } else { 20 },
    );
}

fn pintar_halo(painter: &Painter, center: Pos2, radius: f32, color: Color32, max_alpha: u8) {
    let capas = 10;
    for i in 0..capas {
        let frac = 1.0 - (i as f32 / capas as f32) * 0.82;
        let t = (i + 1) as f32 / capas as f32;
        let a = (max_alpha as f32 * t * t * 0.42).min(255.0) as u8;
        let c = Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), a);
        painter.circle_filled(center, radius * frac, c);
    }
}

pub fn lerp_color(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let r = (a.r() as f32 + (b.r() as f32 - a.r() as f32) * t) as u8;
    let g = (a.g() as f32 + (b.g() as f32 - a.g() as f32) * t) as u8;
    let bl = (a.b() as f32 + (b.b() as f32 - a.b() as f32) * t) as u8;
    Color32::from_rgb(r, g, bl)
}

/// Tarjeta translúcida estilo Fitness Glass con borde fino y brillo superior.
pub fn glass_card(ui: &mut Ui, pal: &Paleta, add_contents: impl FnOnce(&mut Ui)) {
    let rounding = Rounding::same(22.0);
    let inner = egui::Frame::none()
        .fill(pal.surface)
        .stroke(Stroke::new(1.0, pal.border))
        .rounding(rounding)
        .inner_margin(egui::Margin::same(16.0))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            add_contents(ui);
        });

    let rect = inner.response.rect;
    let painter = ui.painter();
    let spec_alpha = if pal.es_claro { 140 } else { 48 };
    painter.line_segment(
        [
            Pos2::new(rect.left() + 18.0, rect.top() + 1.0),
            Pos2::new(rect.right() - 18.0, rect.top() + 1.0),
        ],
        Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, spec_alpha)),
    );
}

/// Botón primario pill estilo Fitness Glass con alto contraste.
pub fn boton_primario(ui: &mut Ui, pal: &Paleta, texto: &str, alto: f32) -> Response {
    let desired = Vec2::new(ui.available_width(), alto.max(44.0));
    let (rect, resp) = ui.allocate_exact_size(desired, Sense::click());
    let rounding = Rounding::same(alto.max(44.0) * 0.5);
    let painter = ui.painter();

    let pressed = resp.is_pointer_button_down_on();
    let fill = if pressed {
        Color32::from_rgba_unmultiplied(pal.accent.r(), pal.accent.g(), pal.accent.b(), 205)
    } else {
        pal.accent
    };

    painter.rect_filled(rect, rounding, fill);

    // Texto oscuro sobre acentos luminosos (como en Fitness Glass) o blanco si es oscuro
    let luma = (pal.accent.r() as u32 * 299 + pal.accent.g() as u32 * 587 + pal.accent.b() as u32 * 114) / 1000;
    let text_col = if luma > 155 {
        Color32::from_rgb(20, 14, 24)
    } else {
        Color32::WHITE
    };

    painter.text(
        rect.center(),
        Align2::CENTER_CENTER,
        texto,
        FontId::proportional(15.0),
        text_col,
    );
    resp
}

/// Botón secundario oscuro/translúcido con borde fino luminoso.
pub fn boton_secundario(ui: &mut Ui, pal: &Paleta, texto: &str, alto: f32) -> Response {
    let desired = Vec2::new(ui.available_width(), alto.max(40.0));
    let (rect, resp) = ui.allocate_exact_size(desired, Sense::click());
    let rounding = Rounding::same(16.0);
    let painter = ui.painter();

    let fill = if resp.is_pointer_button_down_on() {
        pal.accent_soft
    } else {
        pal.surface_strong
    };
    painter.rect_filled(rect, rounding, fill);
    painter.rect_stroke(rect, rounding, Stroke::new(1.0, pal.border));
    painter.text(
        rect.center(),
        Align2::CENTER_CENTER,
        texto,
        FontId::proportional(14.0),
        pal.text_primary,
    );
    resp
}

/// Anillo visual con pista circular completa, glow suave y puntas redondeadas.
pub fn pintar_anillo_ciclo(
    ui: &mut Ui,
    pal: &Paleta,
    progreso: f32,
    titulo_centro: &str,
    subtitulo_centro: &str,
    color_anillo: Color32,
    radio: f32,
) {
    let size = Vec2::splat(radio * 2.0 + 34.0);
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    let center = rect.center();
    let painter = ui.painter();
    let stroke_w = 13.0;

    // Pista circular completa siempre visible
    let track_col = if pal.es_claro {
        Color32::from_rgba_unmultiplied(60, 40, 56, 36)
    } else {
        Color32::from_rgba_unmultiplied(255, 255, 255, 34)
    };
    painter.circle_stroke(center, radio, Stroke::new(stroke_w, track_col));

    // Arco de progreso con glow y extremos redondeados
    let frac = progreso.clamp(0.03, 1.0);
    let segmentos = 72;
    let hasta = (segmentos as f32 * frac).ceil().max(2.0) as usize;
    let mut puntos = Vec::with_capacity(hasta + 1);
    for i in 0..=hasta {
        let ang = -FRAC_PI_2 + (TAU * frac) * (i as f32 / hasta as f32);
        puntos.push(Pos2::new(
            center.x + ang.cos() * radio,
            center.y + ang.sin() * radio,
        ));
    }

    if puntos.len() >= 2 {
        let glow_col = Color32::from_rgba_unmultiplied(
            color_anillo.r(),
            color_anillo.g(),
            color_anillo.b(),
            54,
        );
        painter.add(egui::Shape::line(
            puntos.clone(),
            Stroke::new(stroke_w + 8.0, glow_col),
        ));
        painter.add(egui::Shape::line(
            puntos.clone(),
            Stroke::new(stroke_w, color_anillo),
        ));
        let cap_r = stroke_w * 0.5;
        painter.circle_filled(puntos[0], cap_r, color_anillo);
        painter.circle_filled(*puntos.last().unwrap(), cap_r, color_anillo);
    }

    painter.text(
        center - Vec2::new(0.0, 12.0),
        Align2::CENTER_CENTER,
        titulo_centro,
        FontId::proportional(32.0),
        pal.text_primary,
    );
    painter.text(
        center + Vec2::new(0.0, 20.0),
        Align2::CENTER_CENTER,
        subtitulo_centro,
        FontId::proportional(13.5),
        pal.text_secondary,
    );
}

/// Control alineado `-` / `+` con valor central de ancho fijo (`64.0 px`).
pub fn slider_rustify(
    ui: &mut Ui,
    pal: &Paleta,
    etiqueta: &str,
    valor_texto: &str,
) -> i32 {
    let mut delta = 0;
    ui.horizontal(|ui| {
        ui.label(egui::RichText::new(etiqueta).color(pal.text_primary));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let btn_size = Vec2::new(36.0, 34.0);
            if ui
                .add_sized(
                    btn_size,
                    egui::Button::new(egui::RichText::new("+").strong().color(pal.text_primary))
                        .fill(pal.surface_strong)
                        .stroke(Stroke::new(1.0, pal.border))
                        .rounding(Rounding::same(11.0)),
                )
                .clicked()
            {
                delta = 1;
            }

            ui.allocate_ui_with_layout(
                Vec2::new(64.0, 34.0),
                egui::Layout::centered_and_justified(egui::Direction::LeftToRight),
                |ui| {
                    ui.label(egui::RichText::new(valor_texto).strong().color(pal.accent));
                },
            );

            if ui
                .add_sized(
                    btn_size,
                    egui::Button::new(egui::RichText::new("-").strong().color(pal.text_primary))
                        .fill(pal.surface_strong)
                        .stroke(Stroke::new(1.0, pal.border))
                        .rounding(Rounding::same(11.0)),
                )
                .clicked()
            {
                delta = -1;
            }
        });
    });
    delta
}
