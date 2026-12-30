use crate::models::Tab;
use crate::state::LunaGlassApp;
use crate::theme::typography::{font_bold, font_reg};
use crate::theme::Paleta;
use egui::{Align2, Color32, Painter, Pos2, Rect, Rounding, Sense, Stroke, Ui, Vec2};
use std::f32::consts::TAU;

const TABS: [(Tab, &str); 5] = [
    (Tab::Inicio, "Inicio"),
    (Tab::Calendario, "Cal."),
    (Tab::Sintomas, "Sínt."),
    (Tab::Insights, "Stats"),
    (Tab::Ajustes, "Ajustes"),
];

pub fn render_dock(ui: &mut Ui, app: &mut LunaGlassApp, pal: &Paleta, tiempo: f64) {
    let screen = ui.ctx().screen_rect();
    let dock_h = 70.0_f32;
    let margin_x = app.data.ajustes.margen_horizontal.clamp(12.0_f32, 20.0_f32);
    let bottom_pad = 50.0_f32;
    let dock_rect = Rect::from_min_max(
        Pos2::new(
            screen.left() + margin_x,
            screen.bottom() - dock_h - bottom_pad,
        ),
        Pos2::new(screen.right() - margin_x, screen.bottom() - bottom_pad),
    );

    let painter = ui.painter();
    let rounding = Rounding::same(32.0_f32);

    painter.rect_filled(
        dock_rect.translate(Vec2::new(0.0_f32, 6.0_f32)),
        rounding,
        Color32::from_rgba_unmultiplied(0, 0, 0, if pal.es_claro { 32 } else { 130 }),
    );

    let bg = if pal.es_claro {
        Color32::from_rgba_unmultiplied(255, 255, 255, 246)
    } else {
        Color32::from_rgba_unmultiplied(24, 26, 32, 244)
    };
    painter.rect_filled(dock_rect, rounding, bg);
    painter.rect_stroke(dock_rect, rounding, Stroke::new(1.0_f32, pal.border));

    let spec_alpha = if pal.es_claro { 160 } else { 46 };
    painter.line_segment(
        [
            Pos2::new(dock_rect.left() + 26.0_f32, dock_rect.top() + 1.0_f32),
            Pos2::new(dock_rect.right() - 26.0_f32, dock_rect.top() + 1.0_f32),
        ],
        Stroke::new(
            1.0_f32,
            Color32::from_rgba_unmultiplied(255, 255, 255, spec_alpha),
        ),
    );

    let slot_w = dock_rect.width() / TABS.len() as f32;

    let t_anim = ((tiempo - app.tab_cambio) / 0.22).clamp(0.0, 1.0) as f32;
    let ease = 1.0_f32 - (1.0_f32 - t_anim).powi(3);
    let idx_from = app.tab_anterior as usize as f32;
    let idx_to = app.tab as usize as f32;
    let idx_interp = idx_from + (idx_to - idx_from) * ease;

    let pill_center_x = dock_rect.left() + slot_w * (idx_interp + 0.5_f32);
    let pill_rect = Rect::from_center_size(
        Pos2::new(pill_center_x, dock_rect.center().y),
        Vec2::new((slot_w - 8.0_f32).max(46.0_f32), dock_h - 10.0_f32),
    );
    painter.rect_filled(
        pill_rect,
        Rounding::same(24.0_f32),
        Color32::from_rgba_unmultiplied(
            pal.accent.r(),
            pal.accent.g(),
            pal.accent.b(),
            if pal.es_claro { 34 } else { 44 },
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
        let icon_center = Pos2::new(item_rect.center().x, item_rect.top() + 25.0_f32);

        if activo {
            painter.circle_filled(icon_center, 15.5_f32, pal.accent);
        }

        let icon_col = if activo {
            pal.on_accent
        } else {
            pal.text_secondary
        };
        dibujar_icono_tab(painter, *tab, icon_center, icon_col);

        painter.text(
            Pos2::new(item_rect.center().x, item_rect.bottom() - 14.0_f32),
            Align2::CENTER_CENTER,
            *etiqueta,
            if activo {
                font_bold(12.0_f32)
            } else {
                font_reg(12.0_f32)
            },
            if activo {
                pal.text_primary
            } else {
                pal.text_muted
            },
        );
    }
}

fn dibujar_icono_tab(painter: &Painter, tab: Tab, c: Pos2, color: Color32) {
    let st = Stroke::new(1.8_f32, color);
    match tab {
        Tab::Inicio => {
            painter.circle_stroke(c, 5.5_f32, st);
            painter.circle_filled(c, 2.0_f32, color);
        }
        Tab::Calendario => {
            let r = Rect::from_center_size(
                c + Vec2::new(0.0_f32, 0.8_f32),
                Vec2::new(11.5_f32, 10.0_f32),
            );
            painter.rect_stroke(r, Rounding::same(2.2_f32), st);
            painter.line_segment(
                [
                    Pos2::new(r.left() + 1.0_f32, r.top() + 3.2_f32),
                    Pos2::new(r.right() - 1.0_f32, r.top() + 3.2_f32),
                ],
                Stroke::new(1.4_f32, color),
            );
        }
        Tab::Sintomas => {
            painter.line_segment(
                [
                    Pos2::new(c.x - 5.2_f32, c.y),
                    Pos2::new(c.x + 5.2_f32, c.y),
                ],
                Stroke::new(2.0_f32, color),
            );
            painter.line_segment(
                [
                    Pos2::new(c.x, c.y - 5.2_f32),
                    Pos2::new(c.x, c.y + 5.2_f32),
                ],
                Stroke::new(2.0_f32, color),
            );
        }
        Tab::Insights => {
            painter.line_segment(
                [
                    Pos2::new(c.x - 4.2_f32, c.y + 5.0_f32),
                    Pos2::new(c.x - 4.2_f32, c.y - 0.5_f32),
                ],
                Stroke::new(2.1_f32, color),
            );
            painter.line_segment(
                [
                    Pos2::new(c.x, c.y + 5.0_f32),
                    Pos2::new(c.x, c.y - 5.2_f32),
                ],
                Stroke::new(2.1_f32, color),
            );
            painter.line_segment(
                [
                    Pos2::new(c.x + 4.2_f32, c.y + 5.0_f32),
                    Pos2::new(c.x + 4.2_f32, c.y - 2.6_f32),
                ],
                Stroke::new(2.1_f32, color),
            );
        }
        Tab::Ajustes => {
            painter.circle_stroke(c, 3.8_f32, st);
            for i in 0..6 {
                let ang = (i as f32 / 6.0_f32) * TAU;
                let p0 = Pos2::new(c.x + ang.cos() * 4.5_f32, c.y + ang.sin() * 4.5_f32);
                let p1 = Pos2::new(c.x + ang.cos() * 6.4_f32, c.y + ang.sin() * 6.4_f32);
                painter.line_segment([p0, p1], Stroke::new(1.7_f32, color));
            }
        }
    }
}
