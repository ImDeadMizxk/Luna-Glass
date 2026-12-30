use crate::models::Tab;
use crate::state::LunaGlassApp;
use crate::theme::Paleta;
use egui::{Align2, Color32, FontId, Painter, Pos2, Rect, Rounding, Sense, Stroke, Ui, Vec2};
use std::f32::consts::TAU;

const TABS: [(Tab, &str); 5] = [
    (Tab::Inicio, "Hoy"),
    (Tab::Calendario, "Cal."),
    (Tab::Sintomas, "Sínt."),
    (Tab::Insights, "Stats"),
    (Tab::Ajustes, "Ajust."),
];

pub fn render_dock(ui: &mut Ui, app: &mut LunaGlassApp, pal: &Paleta, tiempo: f64) {
    let screen = ui.ctx().screen_rect();
    let dock_h = 70.0;
    let margin_x = app.data.ajustes.margen_horizontal.clamp(10.0, 28.0);
    let bottom_pad = 14.0;
    let dock_rect = Rect::from_min_max(
        Pos2::new(
            screen.left() + margin_x,
            screen.bottom() - dock_h - bottom_pad,
        ),
        Pos2::new(screen.right() - margin_x, screen.bottom() - bottom_pad),
    );

    let painter = ui.painter();
    let rounding = Rounding::same(26.0);

    // Sombra suave exterior
    if !pal.es_claro {
        painter.rect_filled(
            dock_rect.translate(Vec2::new(0.0, 5.0)),
            rounding,
            Color32::from_rgba_unmultiplied(0, 0, 0, 72),
        );
    }

    // Cuerpo principal Glass
    painter.rect_filled(dock_rect, rounding, pal.surface_strong);
    painter.rect_stroke(dock_rect, rounding, Stroke::new(1.0, pal.border));

    // Reflejo especular superior
    let spec_alpha = if pal.es_claro { 140 } else { 58 };
    painter.line_segment(
        [
            Pos2::new(dock_rect.left() + 22.0, dock_rect.top() + 1.0),
            Pos2::new(dock_rect.right() - 22.0, dock_rect.top() + 1.0),
        ],
        Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, spec_alpha)),
    );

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
        Vec2::new((slot_w - 8.0).max(40.0), dock_h - 10.0),
    );
    painter.rect_filled(pill_rect, Rounding::same(20.0), pal.accent_soft);
    painter.rect_stroke(
        pill_rect,
        Rounding::same(20.0),
        Stroke::new(
            1.0,
            Color32::from_rgba_unmultiplied(pal.accent.r(), pal.accent.g(), pal.accent.b(), 65),
        ),
    );

    for (i, (tab, etiqueta)) in TABS.iter().enumerate() {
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
        let icon_center = Pos2::new(item_rect.center().x, item_rect.top() + 26.0);

        if activo {
            painter.circle_filled(
                icon_center,
                16.0,
                Color32::from_rgba_unmultiplied(pal.accent.r(), pal.accent.g(), pal.accent.b(), 44),
            );
            painter.circle_filled(icon_center, 13.0, pal.accent);
        }

        let icon_col = if activo {
            Color32::WHITE
        } else {
            pal.text_secondary
        };
        dibujar_icono_tab(painter, *tab, icon_center, icon_col);

        painter.text(
            Pos2::new(item_rect.center().x, item_rect.bottom() - 13.0),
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

fn dibujar_icono_tab(painter: &Painter, tab: Tab, c: Pos2, color: Color32) {
    let st = Stroke::new(1.7, color);
    match tab {
        Tab::Inicio => {
            // Anillo limpio (ciclo / hoy)
            painter.circle_stroke(c, 5.5, st);
            painter.circle_filled(c, 1.8, color);
        }
        Tab::Calendario => {
            let r = Rect::from_center_size(c + Vec2::new(0.0, 0.8), Vec2::new(11.5, 10.0));
            painter.rect_stroke(r, Rounding::same(2.2), st);
            painter.line_segment(
                [Pos2::new(r.left() + 1.0, r.top() + 3.2), Pos2::new(r.right() - 1.0, r.top() + 3.2)],
                Stroke::new(1.3, color),
            );
            painter.line_segment(
                [Pos2::new(r.left() + 3.2, r.top() - 1.6), Pos2::new(r.left() + 3.2, r.top() + 1.0)],
                st,
            );
            painter.line_segment(
                [Pos2::new(r.right() - 3.2, r.top() - 1.6), Pos2::new(r.right() - 3.2, r.top() + 1.0)],
                st,
            );
        }
        Tab::Sintomas => {
            // Cruz redondeada de registro
            painter.line_segment(
                [Pos2::new(c.x - 5.2, c.y), Pos2::new(c.x + 5.2, c.y)],
                Stroke::new(2.0, color),
            );
            painter.line_segment(
                [Pos2::new(c.x, c.y - 5.2), Pos2::new(c.x, c.y + 5.2)],
                Stroke::new(2.0, color),
            );
        }
        Tab::Insights => {
            // Tres barras verticales minimalistas
            painter.line_segment(
                [Pos2::new(c.x - 4.2, c.y + 5.0), Pos2::new(c.x - 4.2, c.y - 0.5)],
                Stroke::new(2.1, color),
            );
            painter.line_segment(
                [Pos2::new(c.x, c.y + 5.0), Pos2::new(c.x, c.y - 5.2)],
                Stroke::new(2.1, color),
            );
            painter.line_segment(
                [Pos2::new(c.x + 4.2, c.y + 5.0), Pos2::new(c.x + 4.2, c.y - 2.6)],
                Stroke::new(2.1, color),
            );
        }
        Tab::Ajustes => {
            // Engranaje minimalista
            painter.circle_stroke(c, 3.8, st);
            for i in 0..6 {
                let ang = (i as f32 / 6.0) * TAU;
                let p0 = Pos2::new(c.x + ang.cos() * 4.5, c.y + ang.sin() * 4.5);
                let p1 = Pos2::new(c.x + ang.cos() * 6.4, c.y + ang.sin() * 6.4);
                painter.line_segment([p0, p1], Stroke::new(1.7, color));
            }
        }
    }
}
