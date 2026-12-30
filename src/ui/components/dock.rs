use crate::models::Tab;
use crate::state::LunaGlassApp;
use crate::theme::Paleta;
use egui::{Align2, Color32, FontId, Pos2, Rect, Rounding, Sense, Stroke, Ui, Vec2};

const TABS: [(Tab, &str, &str); 5] = [
    (Tab::Inicio, "O", "Hoy"),
    (Tab::Calendario, "#", "Cal."),
    (Tab::Sintomas, "+", "Sínt."),
    (Tab::Insights, "%", "Stats"),
    (Tab::Ajustes, "*", "Ajust."),
];

pub fn render_dock(ui: &mut Ui, app: &mut LunaGlassApp, pal: &Paleta, tiempo: f64) {
    let screen = ui.ctx().screen_rect();
    let dock_h = 66.0;
    let margin_x = app.data.ajustes.margen_horizontal.clamp(10.0, 28.0);
    let dock_rect = Rect::from_min_max(
        Pos2::new(screen.left() + margin_x, screen.bottom() - dock_h - 14.0),
        Pos2::new(screen.right() - margin_x, screen.bottom() - 14.0),
    );

    let painter = ui.painter();
    painter.rect_filled(dock_rect, Rounding::same(24.0), pal.surface_strong);
    painter.rect_stroke(dock_rect, Rounding::same(24.0), Stroke::new(1.0, pal.border));

    let slot_w = dock_rect.width() / TABS.len() as f32;

    // Animación suave de la píldora activa
    let t_anim = ((tiempo - app.tab_cambio) / 0.22).clamp(0.0, 1.0) as f32;
    let ease = 1.0 - (1.0 - t_anim).powi(3);
    let idx_from = app.tab_anterior as usize as f32;
    let idx_to = app.tab as usize as f32;
    let idx_interp = idx_from + (idx_to - idx_from) * ease;

    let pill_center_x = dock_rect.left() + slot_w * (idx_interp + 0.5);
    let pill_rect = Rect::from_center_size(
        Pos2::new(pill_center_x, dock_rect.center().y),
        Vec2::new(slot_w - 8.0, dock_h - 10.0),
    );
    painter.rect_filled(pill_rect, Rounding::same(18.0), pal.accent_soft);

    for (i, (tab, simbolo, etiqueta)) in TABS.iter().enumerate() {
        let x0 = dock_rect.left() + slot_w * i as f32;
        let item_rect = Rect::from_min_max(
            Pos2::new(x0, dock_rect.top()),
            Pos2::new(x0 + slot_w, dock_rect.bottom()),
        );
        let resp = ui.interact(
            item_rect,
            ui.make_persistent_id(("dock_tab", i)),
            Sense::click(),
        );
        if resp.clicked() {
            app.cambiar_tab(*tab, tiempo);
        }

        let activo = app.tab == *tab;
        let icon_center = Pos2::new(item_rect.center().x, item_rect.top() + 23.0);

        if activo {
            painter.circle_filled(icon_center, 12.0, pal.accent);
        }

        painter.text(
            icon_center,
            Align2::CENTER_CENTER,
            *simbolo,
            FontId::proportional(if activo { 14.5 } else { 13.5 }),
            if activo {
                Color32::WHITE
            } else {
                pal.text_secondary
            },
        );

        painter.text(
            Pos2::new(item_rect.center().x, item_rect.bottom() - 12.0),
            Align2::CENTER_CENTER,
            *etiqueta,
            FontId::proportional(11.0),
            if activo {
                pal.text_primary
            } else {
                pal.text_muted
            },
        );
    }
}
