use crate::data::fecha_key;
use crate::models::{AppData, NivelFlujo};
use crate::theme::dibujar_glow_radial;
use crate::theme::palette::Paleta;
use crate::theme::typography::{rich_bold, rich_reg};
use chrono::NaiveDate;
use egui::{Color32, Margin, Pos2, Rounding, Sense, Shape, Stroke, Ui, Vec2};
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

#[derive(Debug, Clone, Copy)]
pub struct SenalPeriodo {
    pub flujo_activo: bool,
    pub probabilidad_pct: u8,
    pub etiqueta: &'static str,
}

/// Estima si hay flujo activo o señales de periodo según los síntomas registrados ese día.
pub fn estimar_senal_periodo(data: &AppData, fecha: NaiveDate) -> SenalPeriodo {
    let clave = fecha_key(fecha);
    let Some(reg) = data.registros_diarios.get(&clave) else {
        return SenalPeriodo {
            flujo_activo: false,
            probabilidad_pct: 0,
            etiqueta: "Sin señales registradas hoy",
        };
    };

    if matches!(
        reg.flujo,
        NivelFlujo::Ligero | NivelFlujo::Medio | NivelFlujo::Abundante
    ) {
        return SenalPeriodo {
            flujo_activo: true,
            probabilidad_pct: 100,
            etiqueta: "Flujo activo detectado",
        };
    }

    let mut puntos = 0i32;
    if reg.flujo == NivelFlujo::Manchado {
        puntos += 40;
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
            || nombre.contains("hinchaz")
            || nombre.contains("espalda")
            || nombre.contains("lumbar")
            || nombre.contains("vientre")
            || nombre.contains("calambre")
            || nombre.contains("pecho")
            || nombre.contains("seno")
        {
            puntos += 25;
        } else if nombre.contains("fatiga")
            || nombre.contains("cansan")
            || nombre.contains("migra")
            || nombre.contains("dolor")
            || nombre.contains("acné")
            || nombre.contains("acne")
            || nombre.contains("antoj")
            || nombre.contains("irrita")
            || nombre.contains("sensib")
            || nombre.contains("trist")
            || nombre.contains("náusea")
            || nombre.contains("nausea")
            || nombre.contains("cambios")
            || nombre.contains("ánimo")
            || nombre.contains("animo")
            || nombre.contains("insomnio")
        {
            puntos += 15;
        }
    }

    let pct = puntos.clamp(0, 95) as u8;
    let etiqueta = if pct >= 60 {
        "Señales altas según tus síntomas"
    } else if pct >= 30 {
        "Posibles señales según síntomas"
    } else if pct > 0 {
        "Señales leves hoy"
    } else {
        "Sin señales registradas hoy"
    };

    SenalPeriodo {
        flujo_activo: false,
        probabilidad_pct: pct,
        etiqueta,
    }
}

/// Calcula el estado de ánimo del día según los síntomas registrados y el nivel de flujo.
pub fn calcular_animo(data: &AppData, fecha: NaiveDate) -> (EstadoAnimo, usize) {
    let clave = fecha_key(fecha);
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
    let animo = if score_molesta >= 3
        && score_molesta >= score_cansada
        && score_molesta >= score_sensible
    {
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

/// Tarjeta de Estado de ánimo con carita vectorial animada e indicador por síntomas.
pub fn render_card_animo(ui: &mut Ui, data: &AppData, pal: &Paleta, fecha: NaiveDate, tiempo: f64) {
    let (animo, n_sintomas) = calcular_animo(data, fecha);
    let senal = estimar_senal_periodo(data, fecha);
    let col = animo.color(pal);

    ui.horizontal(|ui| {
        dibujar_carita_animada(ui, pal, animo, col, 66.0_f32, tiempo);
        ui.add_space(10.0_f32);
        ui.vertical(|ui| {
            ui.label(rich_reg("Estado de ánimo", 12.0_f32, pal.text_muted));
            ui.label(rich_bold(animo.titulo(), 20.0_f32, col));
            ui.label(rich_reg(animo.mensaje(), 12.0_f32, pal.text_secondary));
            if n_sintomas > 0 || senal.flujo_activo {
                ui.add_space(6.0_f32);
                let badge_txt = if senal.flujo_activo {
                    "Flujo activo · cálculo en vivo".to_string()
                } else {
                    format!("Basado en {} síntoma(s)", n_sintomas)
                };
                egui::Frame::none()
                    .fill(Color32::from_rgba_unmultiplied(
                        col.r(),
                        col.g(),
                        col.b(),
                        if pal.es_claro { 28 } else { 36 },
                    ))
                    .rounding(Rounding::same(99.0_f32))
                    .inner_margin(Margin::symmetric(10.0_f32, 3.0_f32))
                    .show(ui, |ui| {
                        ui.label(rich_bold(badge_txt, 12.0_f32, col));
                    });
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

    let bob = (t * 2.3_f32).sin() * 2.2_f32;
    let breath = 1.0_f32 + (t * 1.8_f32).sin() * 0.035_f32;
    let center = rect.center() + Vec2::new(0.0_f32, bob);
    let r = (size * 0.41_f32) * breath;
    let painter = ui.painter();

    dibujar_glow_radial(
        painter,
        center,
        r * 1.48_f32,
        Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 52),
    );

    // Anillo orbital sutil
    if matches!(animo, EstadoAnimo::Radiante | EstadoAnimo::Tranquila) {
        let ang = t * 1.4_f32;
        let orb = center + Vec2::new(ang.cos() * (r + 5.0_f32), ang.sin() * (r + 5.0_f32));
        painter.circle_filled(orb, 2.6_f32, color);
    }

    painter.circle_filled(center, r, pal.surface_strong);
    painter.circle_stroke(center, r, Stroke::new(2.2_f32, color));

    // Parpadeo natural cada ~4s
    let ciclo = t % 4.0_f32;
    let parpadeando = ciclo > 3.82_f32 && ciclo < 3.96_f32;

    let ojo_dx = r * 0.34_f32;
    let ojo_y = center.y - r * 0.14_f32;
    let ojo_col = pal.text_primary;
    let stroke_fino = Stroke::new(2.2_f32, ojo_col);

    for dir in [-1.0_f32, 1.0_f32] {
        let p = Pos2::new(center.x + dir * ojo_dx, ojo_y);
        if parpadeando || animo == EstadoAnimo::Cansada {
            painter.line_segment(
                [
                    p - Vec2::new(r * 0.14_f32, 0.0_f32),
                    p + Vec2::new(r * 0.14_f32, 0.0_f32),
                ],
                stroke_fino,
            );
        } else if animo == EstadoAnimo::Radiante {
            let arco: Vec<Pos2> = (0..=8)
                .map(|i| {
                    let a = PI + (i as f32 / 8.0_f32) * PI;
                    Pos2::new(p.x + a.cos() * r * 0.14_f32, p.y + a.sin() * r * 0.11_f32)
                })
                .collect();
            painter.add(Shape::line(arco, stroke_fino));
        } else {
            painter.circle_filled(p, (r * 0.11_f32).max(2.6_f32), ojo_col);
        }
    }

    // Mejillas suaves
    if matches!(
        animo,
        EstadoAnimo::Radiante | EstadoAnimo::Tranquila | EstadoAnimo::Sensible
    ) {
        let cheek_col = Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 68);
        painter.circle_filled(
            center + Vec2::new(-r * 0.48_f32, r * 0.16_f32),
            r * 0.14_f32,
            cheek_col,
        );
        painter.circle_filled(
            center + Vec2::new(r * 0.48_f32, r * 0.16_f32),
            r * 0.14_f32,
            cheek_col,
        );
    }

    // Boca reactiva
    let boca_y = center.y + r * 0.28_f32;
    match animo {
        EstadoAnimo::Radiante => {
            let pts: Vec<Pos2> = (0..=12)
                .map(|i| {
                    let a = (i as f32 / 12.0_f32) * PI;
                    Pos2::new(
                        center.x + a.cos() * r * 0.35_f32,
                        boca_y - 2.0_f32 + a.sin() * r * 0.25_f32,
                    )
                })
                .collect();
            painter.add(Shape::line(pts, Stroke::new(2.4_f32, color)));
        }
        EstadoAnimo::Tranquila => {
            let pts: Vec<Pos2> = (0..=10)
                .map(|i| {
                    let a = (i as f32 / 10.0_f32) * PI;
                    Pos2::new(
                        center.x + a.cos() * r * 0.28_f32,
                        boca_y - 1.0_f32 + a.sin() * r * 0.15_f32,
                    )
                })
                .collect();
            painter.add(Shape::line(pts, Stroke::new(2.2_f32, color)));
        }
        EstadoAnimo::Sensible => {
            let pts: Vec<Pos2> = (0..=12)
                .map(|i| {
                    let f = i as f32 / 12.0_f32;
                    let x = center.x - r * 0.27_f32 + f * r * 0.54_f32;
                    let y = boca_y + (f * PI * 2.0_f32 + t * 1.6_f32).sin() * 2.0_f32;
                    Pos2::new(x, y)
                })
                .collect();
            painter.add(Shape::line(pts, Stroke::new(2.2_f32, color)));
        }
        EstadoAnimo::Cansada => {
            painter.circle_stroke(
                Pos2::new(center.x, boca_y + 1.0_f32),
                r * 0.12_f32,
                Stroke::new(2.0_f32, color),
            );
        }
        EstadoAnimo::Molesta => {
            let pts: Vec<Pos2> = (0..=10)
                .map(|i| {
                    let a = PI + (i as f32 / 10.0_f32) * PI;
                    Pos2::new(
                        center.x + a.cos() * r * 0.29_f32,
                        boca_y + r * 0.18_f32 + a.sin() * r * 0.15_f32,
                    )
                })
                .collect();
            painter.add(Shape::line(pts, Stroke::new(2.2_f32, color)));
        }
    }
}
