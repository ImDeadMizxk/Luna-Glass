use crate::theme::palette::Paleta;
use egui::{
    Align2, Color32, FontId, Painter, Pos2, Rect, Response, Rounding, Sense, Stroke, Ui, Vec2,
};
use std::f32::consts::{FRAC_PI_2, TAU};

/// Fondo liquid-glass animado suave con halos de color.
pub fn pintar_fondo_glass(ui: &Ui, pal: &Paleta, tiempo: f64, animado: bool) {
    let rect = ui.ctx().screen_rect();
    let painter = ui.painter_at(rect);

    // Base degradada vertical en bandas suaves
    let pasos = 18;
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

    let t = if animado { tiempo as f32 * 0.35 } else { 0.0 };
    let w = rect.width();
    let h = rect.height();

    // Halo acento superior izquierdo
    let c1 = Pos2::new(
        rect.left() + w * (0.22 + 0.06 * t.sin()),
        rect.top() + h * (0.16 + 0.04 * (t * 0.8).cos()),
    );
    pintar_halo(&painter, c1, w.max(h) * 0.42, pal.accent, if pal.es_claro { 28 } else { 38 });

    // Halo secundario inferior derecho
    let c2 = Pos2::new(
        rect.left() + w * (0.82 + 0.05 * (t * 0.7).cos()),
        rect.top() + h * (0.78 + 0.04 * t.sin()),
    );
    pintar_halo(
        &painter,
        c2,
        w.max(h) * 0.46,
        pal.fertil,
        if pal.es_claro { 20 } else { 26 },
    );
}

fn pintar_halo(painter: &Painter, center: Pos2, radius: f32, color: Color32, max_alpha: u8) {
    let capas = 5;
    for i in 0..capas {
        let frac = 1.0 - (i as f32 / capas as f32) * 0.75;
        let a = (max_alpha as f32 * (0.22 + 0.16 * i as f32)).min(255.0) as u8;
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

/// Tarjeta translúcida estilo Glass.
pub fn glass_card(ui: &mut Ui, pal: &Paleta, add_contents: impl FnOnce(&mut Ui)) {
    egui::Frame::none()
        .fill(pal.surface)
        .stroke(Stroke::new(1.0, pal.border))
        .rounding(Rounding::same(22.0))
        .inner_margin(egui::Margin::same(16.0))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            add_contents(ui);
        });
}

/// Botón primario con el color de acento activo.
pub fn boton_primario(ui: &mut Ui, pal: &Paleta, texto: &str, alto: f32) -> Response {
    let desired = Vec2::new(ui.available_width(), alto);
    let (rect, resp) = ui.allocate_exact_size(desired, Sense::click());
    let fill = if resp.is_pointer_button_down_on() {
        Color32::from_rgba_unmultiplied(pal.accent.r(), pal.accent.g(), pal.accent.b(), 210)
    } else {
        pal.accent
    };
    ui.painter().rect_filled(rect, Rounding::same(16.0), fill);
    ui.painter().text(
        rect.center(),
        Align2::CENTER_CENTER,
        texto,
        FontId::proportional(15.0),
        Color32::WHITE,
    );
    resp
}

/// Botón secundario translúcido.
pub fn boton_secundario(ui: &mut Ui, pal: &Paleta, texto: &str, alto: f32) -> Response {
    let desired = Vec2::new(ui.available_width(), alto);
    let (rect, resp) = ui.allocate_exact_size(desired, Sense::click());
    let fill = if resp.is_pointer_button_down_on() {
        pal.surface_strong
    } else {
        pal.accent_soft
    };
    ui.painter().rect_filled(rect, Rounding::same(14.0), fill);
    ui.painter()
        .rect_stroke(rect, Rounding::same(14.0), Stroke::new(1.0, pal.border));
    ui.painter().text(
        rect.center(),
        Align2::CENTER_CENTER,
        texto,
        FontId::proportional(14.0),
        pal.text_primary,
    );
    resp
}

/// Anillo visual para el día del ciclo menstrual en la pantalla de Inicio.
pub fn pintar_anillo_ciclo(
    ui: &mut Ui,
    pal: &Paleta,
    progreso: f32,
    titulo_centro: &str,
    subtitulo_centro: &str,
    color_anillo: Color32,
    radio: f32,
) {
    let size = Vec2::splat(radio * 2.0 + 24.0);
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    let center = rect.center();
    let painter = ui.painter();

    // Pista de fondo
    painter.circle_stroke(center, radio, Stroke::new(12.0, pal.border));

    // Arco de progreso
    let frac = progreso.clamp(0.02, 1.0);
    let segmentos = 64;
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
        painter.add(egui::Shape::line(puntos, Stroke::new(12.0, color_anillo)));
    }

    // Textos centrales
    painter.text(
        center - Vec2::new(0.0, 12.0),
        Align2::CENTER_CENTER,
        titulo_centro,
        FontId::proportional(30.0),
        pal.text_primary,
    );
    painter.text(
        center + Vec2::new(0.0, 20.0),
        Align2::CENTER_CENTER,
        subtitulo_centro,
        FontId::proportional(13.0),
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
            let btn_size = Vec2::new(34.0, 32.0);
            if ui
                .add_sized(
                    btn_size,
                    egui::Button::new(egui::RichText::new("+").strong().color(pal.text_primary))
                        .fill(pal.surface_strong)
                        .rounding(Rounding::same(10.0)),
                )
                .clicked()
            {
                delta = 1;
            }

            ui.allocate_ui_with_layout(
                Vec2::new(64.0, 32.0),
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
                        .rounding(Rounding::same(10.0)),
                )
                .clicked()
            {
                delta = -1;
            }
        });
    });
    delta
}
