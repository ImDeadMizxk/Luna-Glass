use crate::models::Tab;
use crate::state::LunaGlassApp;
use crate::theme::typography::{font_bold, font_reg};
use crate::theme::Paleta;
use egui::{Align2, Color32, Mesh, Painter, Pos2, Rect, Rounding, Sense, Shape, Stroke, Ui, Vec2};

const TABS: [(Tab, &str); 5] = [
    (Tab::Inicio, "Inicio"),
    (Tab::Calendario, "Cal."),
    (Tab::Sintomas, "Sínt."),
    (Tab::Insights, "Stats"),
    (Tab::Ajustes, "Ajustes"),
];

pub fn render_dock(ui: &mut Ui, app: &mut LunaGlassApp, pal: &Paleta, tiempo: f64) {
    let screen = ui.ctx().screen_rect();
    let dock_h = 74.0_f32;
    let margin_x = app.data.ajustes.margen_horizontal.clamp(12.0_f32, 20.0_f32);
    let bottom_pad = 50.0_f32;
    let dock_rect = Rect::from_min_max(
        Pos2::new(
            screen.left() + margin_x,
            screen.bottom() - dock_h - bottom_pad,
        ),
        Pos2::new(screen.right() - margin_x, screen.bottom() - bottom_pad),
    );

    let fade_y0 = dock_rect.top() - 26.0_f32;
    let fade_y1 = dock_rect.top() + 8.0_f32;
    let fade_y2 = dock_rect.center().y;

    // Bloquea toques en la zona cubierta fuera del dock (sin solapar los botones)
    let bottom_blocker = Rect::from_min_max(
        Pos2::new(screen.left(), dock_rect.bottom()),
        screen.max,
    );
    let left_blocker = Rect::from_min_max(
        Pos2::new(screen.left(), fade_y2),
        Pos2::new(dock_rect.left(), dock_rect.bottom()),
    );
    let right_blocker = Rect::from_min_max(
        Pos2::new(dock_rect.right(), fade_y2),
        Pos2::new(screen.right(), dock_rect.bottom()),
    );
    ui.interact(
        bottom_blocker,
        ui.make_persistent_id("dock_blocker_bottom"),
        Sense::click(),
    );
    ui.interact(
        left_blocker,
        ui.make_persistent_id("dock_blocker_left"),
        Sense::click(),
    );
    ui.interact(
        right_blocker,
        ui.make_persistent_id("dock_blocker_right"),
        Sense::click(),
    );

    let painter = ui.painter();

    // Difuminado vertical suave hasta color sólido desde la mitad del dock hacia abajo
    let c_solid = Color32::from_rgb(pal.bg_top.r(), pal.bg_top.g(), pal.bg_top.b());
    let c_mid = Color32::from_rgba_unmultiplied(pal.bg_top.r(), pal.bg_top.g(), pal.bg_top.b(), 175);

    let mut mesh = Mesh::default();
    mesh.colored_vertex(Pos2::new(screen.left(), fade_y0), Color32::TRANSPARENT);
    mesh.colored_vertex(Pos2::new(screen.right(), fade_y0), Color32::TRANSPARENT);
    mesh.colored_vertex(Pos2::new(screen.left(), fade_y1), c_mid);
    mesh.colored_vertex(Pos2::new(screen.right(), fade_y1), c_mid);
    mesh.colored_vertex(Pos2::new(screen.left(), fade_y2), c_solid);
    mesh.colored_vertex(Pos2::new(screen.right(), fade_y2), c_solid);
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(1, 3, 2);
    mesh.add_triangle(2, 3, 4);
    mesh.add_triangle(3, 5, 4);
    painter.add(Shape::mesh(mesh));

    let solid_rect = Rect::from_min_max(
        Pos2::new(screen.left(), fade_y2 - 1.0_f32),
        screen.max,
    );
    painter.rect_filled(solid_rect, Rounding::ZERO, c_solid);

    let rounding = Rounding::same(32.0_f32);

    // Sombra suave en dos capas
    painter.rect_filled(
        dock_rect.translate(Vec2::new(0.0_f32, 8.0_f32)).expand(2.0_f32),
        Rounding::same(34.0_f32),
        Color32::from_rgba_unmultiplied(0, 0, 0, if pal.es_claro { 14 } else { 44 }),
    );
    painter.rect_filled(
        dock_rect.translate(Vec2::new(0.0_f32, 3.0_f32)),
        rounding,
        Color32::from_rgba_unmultiplied(0, 0, 0, if pal.es_claro { 16 } else { 52 }),
    );

    // Fondo completamente opaco del dock con borde redondeado limpio
    let bg = if pal.es_claro {
        Color32::from_rgb(255, 255, 255)
    } else {
        color_opaco_sobre(pal.bg_top, pal.surface_strong)
    };
    painter.rect_filled(dock_rect, rounding, bg);
    painter.rect_stroke(dock_rect, rounding, Stroke::new(1.0_f32, pal.border));

    let slot_w = dock_rect.width() / TABS.len() as f32;

    let t_anim = ((tiempo - app.tab_cambio) / 0.22).clamp(0.0, 1.0) as f32;
    if t_anim < 1.0_f32 {
        ui.ctx().request_repaint();
    }
    let ease = 1.0_f32 - (1.0_f32 - t_anim).powi(3);
    let idx_from = app.tab_anterior as usize as f32;
    let idx_to = app.tab as usize as f32;
    let idx_interp = idx_from + (idx_to - idx_from) * ease;

    // Único indicador seleccionado: círculo claro que envuelve el icono activo
    let icon_row_y = dock_rect.top() + 27.0_f32;
    let active_circle_center = Pos2::new(
        dock_rect.left() + slot_w * (idx_interp + 0.5_f32),
        icon_row_y,
    );
    painter.circle_filled(active_circle_center, 19.5_f32, pal.accent);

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
        let icon_center = Pos2::new(item_rect.center().x, icon_row_y);
        let icon_bg = if activo { pal.accent } else { bg };
        let icon_col = if activo {
            pal.on_accent
        } else {
            pal.text_secondary
        };

        dibujar_icono_tab(painter, *tab, icon_center, icon_col, icon_bg);

        painter.text(
            Pos2::new(item_rect.center().x, dock_rect.bottom() - 14.0_f32),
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

fn color_opaco_sobre(base: Color32, top: Color32) -> Color32 {
    let a = if top.a() < 235 {
        1.0_f32
    } else {
        top.a() as f32 / 255.0_f32
    };
    let inv = 1.0_f32 - a;
    Color32::from_rgb(
        (top.r() as f32 * a + base.r() as f32 * inv)
            .round()
            .clamp(0.0_f32, 255.0_f32) as u8,
        (top.g() as f32 * a + base.g() as f32 * inv)
            .round()
            .clamp(0.0_f32, 255.0_f32) as u8,
        (top.b() as f32 * a + base.b() as f32 * inv)
            .round()
            .clamp(0.0_f32, 255.0_f32) as u8,
    )
}

fn dibujar_icono_tab(painter: &Painter, tab: Tab, c: Pos2, color: Color32, bg: Color32) {
    let st = Stroke::new(2.1_f32, color);
    match tab {
        Tab::Inicio => {
            let pts = vec![
                Pos2::new(c.x - 8.2_f32, c.y - 0.2_f32),
                Pos2::new(c.x, c.y - 7.8_f32),
                Pos2::new(c.x + 8.2_f32, c.y - 0.2_f32),
            ];
            painter.add(Shape::line(pts, st));

            let body = vec![
                Pos2::new(c.x - 6.0_f32, c.y - 1.5_f32),
                Pos2::new(c.x - 6.0_f32, c.y + 6.8_f32),
                Pos2::new(c.x + 6.0_f32, c.y + 6.8_f32),
                Pos2::new(c.x + 6.0_f32, c.y - 1.5_f32),
            ];
            painter.add(Shape::line(body, st));

            let door = Rect::from_center_size(
                Pos2::new(c.x, c.y + 3.8_f32),
                Vec2::new(4.2_f32, 5.6_f32),
            );
            painter.rect_filled(door, Rounding::same(1.5_f32), color);
        }
        Tab::Calendario => {
            let r = Rect::from_center_size(
                c + Vec2::new(0.0_f32, 1.0_f32),
                Vec2::new(16.8_f32, 14.8_f32),
            );
            painter.rect_stroke(r, Rounding::same(3.6_f32), st);

            let hdr = Rect::from_min_max(r.min, Pos2::new(r.right(), r.top() + 5.2_f32));
            painter.rect_filled(
                hdr,
                Rounding {
                    nw: 3.6_f32,
                    ne: 3.6_f32,
                    sw: 0.0_f32,
                    se: 0.0_f32,
                },
                color,
            );

            for dx in [-4.0_f32, 4.0_f32] {
                painter.line_segment(
                    [
                        Pos2::new(c.x + dx, r.top() - 2.6_f32),
                        Pos2::new(c.x + dx, r.top() + 1.2_f32),
                    ],
                    Stroke::new(2.2_f32, color),
                );
            }

            for (dx, dy) in [
                (-3.5_f32, 2.2_f32),
                (0.0_f32, 2.2_f32),
                (3.5_f32, 2.2_f32),
                (-3.5_f32, 5.4_f32),
                (0.0_f32, 5.4_f32),
            ] {
                painter.circle_filled(Pos2::new(c.x + dx, c.y + dy), 1.3_f32, color);
            }
        }
        Tab::Sintomas => {
            let r = Rect::from_center_size(c, Vec2::splat(16.4_f32));
            painter.rect_stroke(r, Rounding::same(5.0_f32), st);
            painter.rect_filled(
                Rect::from_center_size(c, Vec2::new(8.6_f32, 2.3_f32)),
                Rounding::same(1.1_f32),
                color,
            );
            painter.rect_filled(
                Rect::from_center_size(c, Vec2::new(2.3_f32, 8.6_f32)),
                Rounding::same(1.1_f32),
                color,
            );
        }
        Tab::Insights => {
            let base_y = c.y + 7.4_f32;
            for (dx, h) in [(-5.8_f32, 8.8_f32), (0.0_f32, 15.2_f32), (5.8_f32, 11.4_f32)] {
                let bar = Rect::from_min_max(
                    Pos2::new(c.x + dx - 2.1_f32, base_y - h),
                    Pos2::new(c.x + dx + 2.1_f32, base_y),
                );
                painter.rect_filled(bar, Rounding::same(2.0_f32), color);
            }
        }
        Tab::Ajustes => {
            let y1 = c.y - 4.0_f32;
            let y2 = c.y + 4.0_f32;
            for y in [y1, y2] {
                let track = Rect::from_center_size(Pos2::new(c.x, y), Vec2::new(16.6_f32, 2.4_f32));
                painter.rect_filled(track, Rounding::same(1.2_f32), color);
            }
            for (kx, ky) in [(c.x + 3.4_f32, y1), (c.x - 3.4_f32, y2)] {
                let kp = Pos2::new(kx, ky);
                painter.circle_filled(kp, 3.6_f32, bg);
                painter.circle_stroke(kp, 3.4_f32, Stroke::new(2.2_f32, color));
            }
        }
    }
}
