use crate::models::{AppData, NivelFlujo};
use crate::theme::dibujar_glow_radial;
use crate::theme::palette::Paleta;
use crate::theme::typography::{rich_bold, rich_reg};
use chrono::NaiveDate;
use egui::{Color32, Pos2, Sense, Shape, Stroke, Ui, Vec2};
use std::f32::consts::PI;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EstadoAnimo {
    Radiante,
    Tranquila,
    Sensible,
    Cansada,
    Molesta,
}

impl EstadoAnimo {
    pub fn titulo(self) -> &'static str {
        match self {
            Self::Radiante => "Radiante",
            Self::Tranquila => "Tranquila",
            Self::Sensible => "Sensible",
            Self::Cansada => "Cansada",
            Self::Molesta => "Molesta",
        }
    }

    pub fn mensaje(self) -> &'static str {
        match self {
            Self::Radiante => "Tu día luce ligero y con buena energía.",
            Self::Tranquila => "Equilibrio suave. Ideal para mantener tu ritmo.",
            Self::Sensible => "Un poco más sensible hoy. Date calma y cariño.",
            Self::Cansada => "Tu cuerpo pide descanso, agua y pausa.",
            Self::Molesta => "Día intenso según tus síntomas. Prioriza tu confort.",
        }
    }

    pub fn color(self, pal: &Paleta) -> Color32 {
        match self {
            Self::Radiante => pal.ok,
            Self::Tranquila => pal.fertil,
            Self::Sensible => pal.accent,
            Self::Cansada => pal.ovulacion,
            Self::Molesta => pal.danger,
        }
    }
}

/// Calcula el estado de ánimo del día según los síntomas registrados y el nivel de flujo.
pub fn calcular_animo(data: &AppData, fecha: NaiveDate) -> (EstadoAnimo, usize) {
    let clave = fecha.format("%Y-%m-%d").to_string();
    let Some(reg) = data.registros_diarios.get(&clave) else {
        return (EstadoAnimo::Tranquila, 0);
    };

    let mut score_molesta = 0i32;
    let mut score_cansada = 0i32;
    let mut score_sensible = 0i32;
    let mut score_radiante = 0i32;

    match reg.flujo {
        NivelFlujo::Abundante => score_molesta += 3,
        NivelFlujo::Medio => score_cansada += 1,
        NivelFlujo::Ligero => score_sensible += 1,
        NivelFlujo::Manchado => {}
        NivelFlujo::Ninguno => {}
    }

    for id in &reg.sintomas_ids {
        let nombre = data
            .catalogo_sintomas
            .iter()
            .find(|s| &s.id == id)
            .map(|s| s.nombre.to_lowercase())
            .unwrap_or_else(|| id.to_lowercase());

        if nombre.contains("cólico")
            || nombre.contains("colico")
            || nombre.contains("dolor")
            || nombre.contains("migra")
            || nombre.contains("irrita")
            || nombre.contains("molest")
            || nombre.contains("náusea")
            || nombre.contains("nausea")
            || nombre.contains("hinchaz")
            || nombre.contains("acné")
            || nombre.contains("acne")
        {
            score_molesta += 2;
        } else if nombre.contains("fatiga")
            || nombre.contains("cansan")
            || nombre.contains("sueño")
            || nombre.contains("sueno")
            || nombre.contains("insomnio")
            || nombre.contains("energía baja")
            || nombre.contains("baja energía")
            || nombre.contains("pesadez")
        {
            score_cansada += 2;
        } else if nombre.contains("sensib")
            || nombre.contains("ansie")
            || nombre.contains("trist")
            || nombre.contains("estrés")
            || nombre.contains("estres")
            || nombre.contains("antoj")
            || nombre.contains("cambios")
            || nombre.contains("ánimo")
            || nombre.contains("animo")
        {
            score_sensible += 2;
        } else if nombre.contains("feliz")
            || nombre.contains("calm")
            || nombre.contains("energ")
            || nombre.contains("bien")
            || nombre.contains("motiv")
            || nombre.contains("creativ")
        {
            score_radiante += 2;
        } else {
            score_sensible += 1;
        }
    }

    let total_sintomas = reg.sintomas_ids.len();
    let animo = if score_molesta >= 3 && score_molesta >= score_cansada && score_molesta >= score_sensible {
        EstadoAnimo::Molesta
    } else if score_cansada >= 2 && score_cansada >= score_sensible {
        EstadoAnimo::Cansada
    } else if score_sensible >= 2 {
        EstadoAnimo::Sensible
    } else if score_radiante >= 2 {
        EstadoAnimo::Radiante
    } else if total_sintomas == 0 && reg.flujo == NivelFlujo::Ninguno {
        EstadoAnimo::Tranquila
    } else {
        EstadoAnimo::Sensible
    };

    (animo, total_sintomas)
}

/// Dibuja la tarjeta compacta de Estado de ánimo con una carita vectorial animada.
pub fn render_card_animo(ui: &mut Ui, data: &AppData, pal: &Paleta, fecha: NaiveDate, tiempo: f64) {
    let (animo, n_sintomas) = calcular_animo(data, fecha);
    let col = animo.color(pal);

    ui.horizontal(|ui| {
        dibujar_carita_animada(ui, pal, animo, col, 56.0, tiempo);
        ui.add_space(8.0);
        ui.vertical(|ui| {
            ui.label(rich_reg("Estado de ánimo", 11.0, pal.text_muted));
            ui.label(rich_bold(animo.titulo(), 18.0, col));
            ui.label(rich_reg(animo.mensaje(), 12.0, pal.text_secondary));
            if n_sintomas > 0 {
                ui.add_space(2.0);
                ui.label(rich_reg(
                    format!("Basado en {} síntoma(s) de hoy", n_sintomas),
                    11.0,
                    pal.text_muted,
                ));
            }
        });
    });
}

fn dibujar_carita_animada(
    ui: &mut Ui,
    pal: &Paleta,
    animo: EstadoAnimo,
    color: Color32,
    size: f32,
    tiempo: f64,
) {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
    let t = tiempo as f32;

    // Respiración y flotación suave
    let bob = (t * 2.2).sin() * 2.0;
    let breath = 1.0 + (t * 1.8).sin() * 0.03;
    let center = rect.center() + Vec2::new(0.0, bob);
    let r = (size * 0.42) * breath;
    let painter = ui.painter();

    // Glow reactivo al estado de ánimo
    dibujar_glow_radial(
        painter,
        center,
        r * 1.45,
        Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 46),
    );

    // Rostro circular
    painter.circle_filled(center, r, pal.surface_strong);
    painter.circle_stroke(center, r, Stroke::new(2.0, color));

    // Parpadeo natural cada ~4s
    let ciclo = t % 4.0;
    let parpadeando = ciclo > 3.82 && ciclo < 3.96;

    let ojo_dx = r * 0.34;
    let ojo_y = center.y - r * 0.14;
    let ojo_col = pal.text_primary;
    let stroke_fino = Stroke::new(2.0, ojo_col);

    // Ojos
    for dir in [-1.0_f32, 1.0_f32] {
        let p = Pos2::new(center.x + dir * ojo_dx, ojo_y);
        if parpadeando || animo == EstadoAnimo::Cansada {
            painter.line_segment(
                [p - Vec2::new(r * 0.14, 0.0), p + Vec2::new(r * 0.14, 0.0)],
                stroke_fino,
            );
        } else if animo == EstadoAnimo::Radiante {
            let arco: Vec<Pos2> = (0..=8)
                .map(|i| {
                    let a = PI + (i as f32 / 8.0) * PI;
                    Pos2::new(p.x + a.cos() * r * 0.13, p.y + a.sin() * r * 0.10)
                })
                .collect();
            painter.add(Shape::line(arco, stroke_fino));
        } else {
            painter.circle_filled(p, (r * 0.11).max(2.2), ojo_col);
        }
    }

    // Mejillas suaves en Radiante / Tranquila / Sensible
    if matches!(
        animo,
        EstadoAnimo::Radiante | EstadoAnimo::Tranquila | EstadoAnimo::Sensible
    ) {
        let cheek_col = Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 65);
        painter.circle_filled(center + Vec2::new(-r * 0.48, r * 0.16), r * 0.14, cheek_col);
        painter.circle_filled(center + Vec2::new(r * 0.48, r * 0.16), r * 0.14, cheek_col);
    }

    // Boca según el ánimo
    let boca_y = center.y + r * 0.28;
    match animo {
        EstadoAnimo::Radiante => {
            let pts: Vec<Pos2> = (0..=12)
                .map(|i| {
                    let a = (i as f32 / 12.0) * PI;
                    Pos2::new(center.x + a.cos() * r * 0.34, boca_y - 2.0 + a.sin() * r * 0.24)
                })
                .collect();
            painter.add(Shape::line(pts, Stroke::new(2.2, color)));
        }
        EstadoAnimo::Tranquila => {
            let pts: Vec<Pos2> = (0..=10)
                .map(|i| {
                    let a = (i as f32 / 10.0) * PI;
                    Pos2::new(center.x + a.cos() * r * 0.28, boca_y - 1.0 + a.sin() * r * 0.14)
                })
                .collect();
            painter.add(Shape::line(pts, Stroke::new(2.0, color)));
        }
        EstadoAnimo::Sensible => {
            let pts: Vec<Pos2> = (0..=12)
                .map(|i| {
                    let f = i as f32 / 12.0;
                    let x = center.x - r * 0.26 + f * r * 0.52;
                    let y = boca_y + (f * PI * 2.0 + t * 1.4).sin() * 1.8;
                    Pos2::new(x, y)
                })
                .collect();
            painter.add(Shape::line(pts, Stroke::new(2.0, color)));
        }
        EstadoAnimo::Cansada => {
            painter.circle_stroke(Pos2::new(center.x, boca_y + 1.0), r * 0.12, Stroke::new(1.8, color));
        }
        EstadoAnimo::Molesta => {
            let pts: Vec<Pos2> = (0..=10)
                .map(|i| {
                    let a = PI + (i as f32 / 10.0) * PI;
                    Pos2::new(center.x + a.cos() * r * 0.28, boca_y + r * 0.18 + a.sin() * r * 0.15)
                })
                .collect();
            painter.add(Shape::line(pts, Stroke::new(2.0, color)));
        }
    }
}
