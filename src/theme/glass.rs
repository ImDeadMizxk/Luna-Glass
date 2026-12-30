use crate::theme::palette::Paleta;
use egui::{
    Align2, Color32, FontId, Painter, Pos2, Rect, Response, Rounding, Sense, Stroke, Ui, Vec2,
};
use std::f32::consts::{FRAC_PI_2, TAU};

/// Fondo liquid-glass animado suave con halos de color sin banding.
pub fn pintar_fondo_glass(ui: &Ui, pal: &Paleta, tiempo: f64, animado: bool) {
    let rect = ui.ctx().screen_rect();
    let painter = ui.painter_at(rect);

    // Base degradada vertical suave (36 bandas para pantallas OLED)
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

    let t = if animado { tiempo as f32 * 0.30 } else { 0.0 };
    let w = rect.width();
    let h = rect.height();
    let base_r = w.max(h);

    // Halo principal (acento) superior izquierdo
    let c1 = Pos2::new(
        rect.left() + w * (0.20 + 0.05 * t.sin()),
        rect.top() + h * (0.14 + 0.04 * (t * 0.8).cos()),
    );
    pintar_halo(
        &painter,
        c1,
        base_r * 0.48,
        pal.accent,
        if pal.es_claro { 24 } else { 32 },
    );

    // Halo secundario (fértil) inferior derecho
    let c2 = Pos2::new(
        rect.left() + w * (0.84 + 0.05 * (t * 0.7).cos()),
        rect.top() + h * (0.76 + 0.04 * t.sin()),
    );
    pintar_halo(
        &painter,
        c2,
        base_r * 0.50,
        pal.fertil,
        if pal.es_claro { 16 } else { 22 },
    );

    // Halo sutil central de profundidad
    let c3 = Pos2::new(
        rect.left() + w * (0.50 + 0.04 * (t * 0.5).cos()),
        rect.top() + h * (0.45 + 0.03 * (t * 0.6).sin()),
    );
    pintar_halo(
        &painter,
        c3,
        base_r * 0.36,
        pal.periodo,
        if pal.es_claro { 10 } else { 14 },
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

/// Tarjeta translúcida estilo Liquid Glass con sombra suave y brillo especular superior.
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

    // Sombra suave inferior (solo fuera de la tarjeta)
    if !pal.es_claro {
        painter.rect_stroke(
            rect.translate(Vec2::new(0.0, 3.0)),
            rounding,
            Stroke::new(2.0, Color32::from_rgba_unmultiplied(0, 0, 0, 46)),
        );
    }

    // Reflejo especular fino en el borde superior
    let spec_alpha = if pal.es_claro { 140 } else { 52 };
    let spec_col = Color32::from_rgba_unmultiplied(255, 255, 255, spec_alpha);
    painter.line_segment(
        [
            Pos2::new(rect.left() + 18.0, rect.top() + 1.0),
            Pos2::new(rect.right() - 18.0, rect.top() + 1.0),
        ],
        Stroke::new(1.0, spec_col),
    );
}

/// Botón primario Liquid Glass con el color de acento activo y brillo superior.
pub fn boton_primario(ui: &mut Ui, pal: &Paleta, texto: &str, alto: f32) -> Response {
    let desired = Vec2::new(ui.available_width(), alto.max(42.0));
    let (rect, resp) = ui.allocate_exact_size(desired, Sense::click());
    let rounding = Rounding::same(16.0);
    let painter = ui.painter();

    let pressed = resp.is_pointer_button_down_on();
    let fill = if pressed {
        Color32::from_rgba_unmultiplied(pal.accent.r(), pal.accent.g(), pal.accent.b(), 205)
    } else {
        pal.accent
    };

    // Halo/sombra sutil del botón primario
    if !pressed {
        painter.rect_filled(
            rect.translate(Vec2::new(0.0, 3.0)),
            rounding,
            Color32::from_rgba_unmultiplied(pal.accent.r(), pal.accent.g(), pal.accent.b(), 52),
        );
    }

    painter.rect_filled(rect, rounding, fill);
    painter.rect_stroke(
        rect,
        rounding,
        Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 55)),
    );
    painter.line_segment(
        [
            Pos2::new(rect.left() + 16.0, rect.top() + 1.5),
            Pos2::new(rect.right() - 16.0, rect.top() + 1.5),
        ],
        Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 90)),
    );
    painter.text(
        rect.center(),
        Align2::CENTER_CENTER,
        texto,
        FontId::proportional(15.0),
        Color32::WHITE,
    );
    resp
}

/// Botón secundario translúcido estilo Glass.
pub fn boton_secundario(ui: &mut Ui, pal: &Paleta, texto: &str, alto: f32) -> Response {
    let desired = Vec2::new(ui.available_width(), alto.max(38.0));
    let (rect, resp) = ui.allocate_exact_size(desired, Sense::click());
    let rounding = Rounding::same(14.0);
    let painter = ui.painter();

    let fill = if resp.is_pointer_button_down_on() {
        pal.surface_strong
    } else {
        pal.accent_soft
    };
    painter.rect_filled(rect, rounding, fill);
    painter.rect_stroke(rect, rounding, Stroke::new(1.0, pal.border));
    painter.line_segment(
        [
            Pos2::new(rect.left() + 14.0, rect.top() + 1.0),
            Pos2::new(rect.right() - 14.0, rect.top() + 1.0),
        ],
        Stroke::new(
            1.0,
            Color32::from_rgba_unmultiplied(255, 255, 255, if pal.es_claro { 110 } else { 38 }),
        ),
    );
    painter.text(
        rect.center(),
        Align2::CENTER_CENTER,
        texto,
        FontId::proportional(14.0),
        pal.text_primary,
    );
    resp
}

/// Anillo visual con glow suave y puntas redondeadas para el día del ciclo menstrual.
pub fn pintar_anillo_ciclo(
    ui: &mut Ui,
    pal: &Paleta,
    progreso: f32,
    titulo_centro: &str,
    subtitulo_centro: &str,
    color_anillo: Color32,
    radio: f32,
) {
    let size = Vec2::splat(radio * 2.0 + 30.0);
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    let center = rect.center();
    let painter = ui.painter();
    let stroke_w = 13.0;

    // Pista de fondo
    painter.circle_stroke(center, radio, Stroke::new(stroke_w, pal.border));

    // Arco de progreso con glow y extremos redondeados
    let frac = progreso.clamp(0.02, 1.0);
    let segmentos = 72;
    let hasta = (segmentos as f32 * frac).ceil() as usize;
    let mut puntos = Vec::with_capacity(hasta + 1);
    for i in 0..=hasta {
        let ang = -FRAC_PI_2 + (TAU * frac) * (i as f32 / hasta.max(1) as f32);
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
            48,
        );
        painter.add(egui::Shape::line(
            puntos.clone(),
            Stroke::new(stroke_w + 8.0, glow_col),
        ));
        painter.add(egui::Shape::line(
            puntos.clone(),
            Stroke::new(stroke_w, color_anillo),
        ));
        // Puntas redondeadas
        let cap_r = stroke_w * 0.5;
        painter.circle_filled(puntos[0], cap_r, color_anillo);
        painter.circle_filled(*puntos.last().unwrap(), cap_r, color_anillo);
    }

    // Textos centrales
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

/// Control alineado `-` / `+` con valor central de ancho fijo (`64.0 px`)
/// para evitar cambios accidentales al deslizar en Ajustes.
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
