use crate::models::{ModoFondo, TemaAcento, AVATAR_TONES_COUNT};
use egui::{Color32, Context, Rounding, Stroke};

#[inline]
pub fn contrast_on(c: Color32) -> Color32 {
    let lum = 0.299 * c.r() as f32 + 0.587 * c.g() as f32 + 0.114 * c.b() as f32;
    if lum > 152.0 {
        Color32::from_rgb(20, 22, 27)
    } else {
        Color32::from_rgb(248, 250, 255)
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Paleta {
    pub bg_top: Color32,
    pub bg_bottom: Color32,
    pub surface: Color32,
    pub surface_strong: Color32,
    pub border: Color32,
    pub text_primary: Color32,
    pub text_secondary: Color32,
    pub text_muted: Color32,
    pub accent: Color32,
    pub accent_soft: Color32,
    pub on_accent: Color32,
    pub periodo: Color32,
    pub periodo_estimado: Color32,
    pub fertil: Color32,
    pub ovulacion: Color32,
    pub ok: Color32,
    pub danger: Color32,
    pub es_claro: bool,
}

impl Paleta {
    pub fn construir(modo: ModoFondo, acento: TemaAcento, contraste: f32) -> Self {
        let c = contraste.clamp(0.8, 1.3);
        let alpha_surf =
            (if modo.es_claro() { 232.0 } else { 230.0 } * c).clamp(160.0, 250.0) as u8;
        let alpha_strong =
            (if modo.es_claro() { 248.0 } else { 244.0 } * c).clamp(195.0, 255.0) as u8;
        let alpha_border =
            (if modo.es_claro() { 220.0 } else { 190.0 } * c).clamp(120.0, 240.0) as u8;

        let accent = color_acento(acento);
        let on_accent = contrast_on(accent);
        let accent_soft = Color32::from_rgba_unmultiplied(
            accent.r(),
            accent.g(),
            accent.b(),
            if modo.es_claro() { 32 } else { 44 },
        );

        let (
            bg_top,
            bg_bottom,
            base_surf,
            base_strong,
            text_primary,
            text_secondary,
            text_muted,
            border_rgb,
        ) = match modo {
            ModoFondo::GlassOscure => (
                Color32::from_rgb(30, 32, 37),
                Color32::from_rgb(24, 26, 31),
                (44, 47, 55),
                (52, 56, 65),
                Color32::from_rgb(242, 243, 246),
                Color32::from_rgb(174, 179, 190),
                Color32::from_rgb(126, 132, 145),
                (66, 70, 80),
            ),
            ModoFondo::RoseQuartz => (
                Color32::from_rgb(241, 243, 247),
                Color32::from_rgb(248, 232, 238),
                (255, 255, 255),
                (252, 247, 250),
                Color32::from_rgb(22, 25, 32),
                Color32::from_rgb(76, 84, 98),
                Color32::from_rgb(116, 124, 140),
                (212, 218, 229),
            ),
            ModoFondo::LavandaNocturna => (
                Color32::from_rgb(20, 14, 29),
                Color32::from_rgb(28, 20, 42),
                (33, 24, 48),
                (42, 31, 60),
                Color32::from_rgb(242, 243, 246),
                Color32::from_rgb(186, 178, 204),
                Color32::from_rgb(134, 126, 156),
                (66, 48, 92),
            ),
            ModoFondo::TerracotaSuave => (
                Color32::from_rgb(27, 13, 18),
                Color32::from_rgb(38, 19, 24),
                (44, 22, 30),
                (56, 28, 38),
                Color32::from_rgb(246, 240, 238),
                Color32::from_rgb(206, 184, 180),
                Color32::from_rgb(154, 130, 128),
                (84, 42, 56),
            ),
            ModoFondo::MentaCalma => (
                Color32::from_rgb(235, 244, 241),
                Color32::from_rgb(222, 238, 233),
                (255, 255, 255),
                (246, 252, 250),
                Color32::from_rgb(22, 42, 38),
                Color32::from_rgb(66, 98, 92),
                Color32::from_rgb(112, 140, 134),
                (198, 220, 214),
            ),
            ModoFondo::OceanoProfundo => (
                Color32::from_rgb(9, 21, 27),
                Color32::from_rgb(12, 28, 36),
                (17, 35, 44),
                (24, 46, 58),
                Color32::from_rgb(240, 246, 250),
                Color32::from_rgb(172, 198, 212),
                Color32::from_rgb(116, 148, 166),
                (39, 69, 84),
            ),
            ModoFondo::AmbarCalido => (
                Color32::from_rgb(26, 21, 15),
                Color32::from_rgb(36, 28, 19),
                (44, 34, 23),
                (56, 44, 30),
                Color32::from_rgb(248, 243, 234),
                Color32::from_rgb(208, 190, 162),
                Color32::from_rgb(158, 138, 112),
                (82, 64, 42),
            ),
            ModoFondo::GrafitoMinimal => (
                Color32::from_rgb(24, 27, 32),
                Color32::from_rgb(18, 20, 24),
                (38, 42, 50),
                (48, 53, 62),
                Color32::from_rgb(242, 243, 246),
                Color32::from_rgb(174, 179, 190),
                Color32::from_rgb(126, 132, 145),
                (66, 73, 86),
            ),
            ModoFondo::CerezoPastel => (
                Color32::from_rgb(245, 241, 238),
                Color32::from_rgb(250, 232, 238),
                (255, 253, 252),
                (255, 246, 249),
                Color32::from_rgb(34, 24, 30),
                Color32::from_rgb(98, 76, 86),
                Color32::from_rgb(142, 118, 128),
                (224, 206, 214),
            ),
            ModoFondo::BosqueOscuro => (
                Color32::from_rgb(10, 21, 18),
                Color32::from_rgb(14, 29, 25),
                (18, 36, 31),
                (25, 48, 42),
                Color32::from_rgb(240, 248, 244),
                Color32::from_rgb(172, 206, 194),
                Color32::from_rgb(116, 152, 138),
                (40, 70, 60),
            ),
            ModoFondo::MedianocheAzulada => (
                Color32::from_rgb(10, 18, 32),
                Color32::from_rgb(14, 24, 42),
                (19, 31, 52),
                (26, 41, 68),
                Color32::from_rgb(242, 245, 250),
                Color32::from_rgb(176, 192, 218),
                Color32::from_rgb(120, 138, 168),
                (42, 62, 98),
            ),
            ModoFondo::PerlaSuave => (
                Color32::from_rgb(245, 241, 232),
                Color32::from_rgb(239, 232, 220),
                (255, 253, 248),
                (252, 248, 241),
                Color32::from_rgb(28, 26, 24),
                Color32::from_rgb(88, 82, 74),
                Color32::from_rgb(132, 126, 118),
                (222, 213, 196),
            ),
        };

        Self {
            bg_top,
            bg_bottom,
            surface: Color32::from_rgba_unmultiplied(
                base_surf.0,
                base_surf.1,
                base_surf.2,
                alpha_surf,
            ),
            surface_strong: Color32::from_rgba_unmultiplied(
                base_strong.0,
                base_strong.1,
                base_strong.2,
                alpha_strong,
            ),
            border: Color32::from_rgba_unmultiplied(
                border_rgb.0,
                border_rgb.1,
                border_rgb.2,
                alpha_border,
            ),
            text_primary,
            text_secondary,
            text_muted,
            accent,
            accent_soft,
            on_accent,
            periodo: Color32::from_rgb(232, 98, 120),
            periodo_estimado: Color32::from_rgba_unmultiplied(232, 98, 120, 110),
            fertil: Color32::from_rgb(72, 204, 148),
            ovulacion: Color32::from_rgb(236, 174, 82),
            ok: Color32::from_rgb(92, 206, 152),
            danger: Color32::from_rgb(234, 104, 118),
            es_claro: modo.es_claro(),
        }
    }
}

/// Sincroniza `Visuals` de egui con la paleta activa (estilo exacto Fitness Glass).
pub fn aplicar_visuales_egui(ctx: &Context, pal: &Paleta) {
    let mut visuals = if pal.es_claro {
        egui::Visuals::light()
    } else {
        egui::Visuals::dark()
    };

    visuals.panel_fill = Color32::TRANSPARENT;
    visuals.window_fill = pal.surface_strong;
    visuals.window_stroke = Stroke::new(1.0, pal.border);
    visuals.window_rounding = Rounding::same(20.0);
    visuals.override_text_color = Some(pal.text_primary);
    visuals.selection.bg_fill = pal.accent_soft;
    visuals.selection.stroke = Stroke::new(1.0, pal.accent);
    visuals.extreme_bg_color = if pal.es_claro {
        Color32::WHITE
    } else {
        pal.surface_strong
    };

    visuals.widgets.noninteractive.bg_fill = pal.surface;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, pal.border);

    visuals.widgets.inactive.bg_fill = if pal.es_claro {
        Color32::WHITE
    } else {
        pal.surface_strong
    };
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, pal.border);
    visuals.widgets.inactive.rounding = Rounding::same(99.0);
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0, pal.text_primary);

    visuals.widgets.hovered.bg_fill = pal.surface_strong;
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, pal.accent);
    visuals.widgets.hovered.rounding = Rounding::same(99.0);

    visuals.widgets.active.bg_fill = pal.accent_soft;
    visuals.widgets.active.bg_stroke = Stroke::new(1.2, pal.accent);
    visuals.widgets.active.rounding = Rounding::same(99.0);

    ctx.set_visuals(visuals);
}

pub fn color_acento(acento: TemaAcento) -> Color32 {
    match acento {
        TemaAcento::RosaLuna => Color32::from_rgb(236, 134, 176),
        TemaAcento::CoralVivo => Color32::from_rgb(245, 126, 104),
        TemaAcento::Lavanda => Color32::from_rgb(164, 128, 250),
        TemaAcento::Amatista => Color32::from_rgb(174, 142, 246),
        TemaAcento::Turquesa => Color32::from_rgb(72, 208, 228),
        TemaAcento::Menta => Color32::from_rgb(94, 216, 186),
        TemaAcento::Durazno => Color32::from_rgb(240, 166, 125),
        TemaAcento::Dorado => Color32::from_rgb(236, 174, 82),
        TemaAcento::Cian => Color32::from_rgb(126, 189, 245),
        TemaAcento::Frambuesa => Color32::from_rgb(232, 98, 120),
    }
}

/// 16 colores de aro para personalizar la foto de perfil.
pub const AVATAR_TONES: [Color32; AVATAR_TONES_COUNT] = [
    Color32::from_rgb(240, 166, 125), // 0 Durazno
    Color32::from_rgb(126, 189, 245), // 1 Titanio hielo
    Color32::from_rgb(174, 142, 246), // 2 Lavanda
    Color32::from_rgb(84, 202, 154),  // 3 Esmeralda
    Color32::from_rgb(200, 208, 222), // 4 Plata
    Color32::from_rgb(234, 110, 132), // 5 Rubí
    Color32::from_rgb(86, 204, 224),  // 6 Cian
    Color32::from_rgb(234, 188, 102), // 7 Ámbar
    Color32::from_rgb(246, 122, 98),  // 8 Coral
    Color32::from_rgb(240, 134, 186), // 9 Rosa cuarzo
    Color32::from_rgb(104, 142, 255), // 10 Cobalto
    Color32::from_rgb(92, 218, 192),  // 11 Menta
    Color32::from_rgb(162, 224, 96),  // 12 Lima
    Color32::from_rgb(228, 198, 118), // 13 Oro champán
    Color32::from_rgb(198, 126, 246), // 14 Orquídea
    Color32::from_rgb(244, 246, 250), // 15 Platino
];

pub fn avatar_tone(idx: usize) -> Color32 {
    AVATAR_TONES[idx % AVATAR_TONES_COUNT]
}
