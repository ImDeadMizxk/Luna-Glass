use crate::models::{ModoFondo, TemaAcento, AVATAR_TONES_COUNT};
use egui::{Color32, Context, Rounding, Stroke};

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
            (if modo.es_claro() { 215.0 } else { 196.0 } * c).clamp(140.0, 245.0) as u8;
        let alpha_strong =
            (if modo.es_claro() { 242.0 } else { 236.0 } * c).clamp(185.0, 252.0) as u8;
        let alpha_border =
            (if modo.es_claro() { 105.0 } else { 62.0 } * c).clamp(36.0, 150.0) as u8;

        let accent = color_acento(acento);
        let accent_soft = Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), 44);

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
                Color32::from_rgb(17, 11, 23),
                Color32::from_rgb(33, 19, 38),
                (34, 24, 44),
                (44, 30, 56),
                Color32::from_rgb(248, 246, 252),
                Color32::from_rgb(202, 194, 214),
                Color32::from_rgb(146, 136, 162),
                (238, 190, 220),
            ),
            ModoFondo::RoseQuartz => (
                Color32::from_rgb(252, 236, 242),
                Color32::from_rgb(245, 218, 232),
                (255, 250, 252),
                (255, 245, 249),
                Color32::from_rgb(56, 28, 44),
                Color32::from_rgb(112, 68, 92),
                Color32::from_rgb(154, 112, 134),
                (214, 152, 182),
            ),
            ModoFondo::LavandaNocturna => (
                Color32::from_rgb(18, 14, 34),
                Color32::from_rgb(38, 24, 62),
                (42, 30, 68),
                (54, 38, 84),
                Color32::from_rgb(246, 240, 255),
                Color32::from_rgb(204, 190, 232),
                Color32::from_rgb(148, 132, 186),
                (224, 202, 255),
            ),
            ModoFondo::TerracotaSuave => (
                Color32::from_rgb(32, 18, 18),
                Color32::from_rgb(58, 32, 26),
                (56, 32, 28),
                (72, 42, 36),
                Color32::from_rgb(254, 242, 236),
                Color32::from_rgb(228, 198, 188),
                Color32::from_rgb(176, 140, 128),
                (255, 208, 188),
            ),
            ModoFondo::MentaCalma => (
                Color32::from_rgb(228, 247, 242),
                Color32::from_rgb(206, 238, 230),
                (248, 255, 253),
                (240, 252, 249),
                Color32::from_rgb(22, 54, 48),
                Color32::from_rgb(58, 102, 94),
                Color32::from_rgb(104, 144, 136),
                (118, 194, 178),
            ),
            ModoFondo::OceanoProfundo => (
                Color32::from_rgb(8, 20, 34),
                Color32::from_rgb(14, 42, 64),
                (18, 42, 66),
                (24, 54, 82),
                Color32::from_rgb(236, 248, 255),
                Color32::from_rgb(178, 214, 234),
                Color32::from_rgb(116, 158, 186),
                (164, 224, 255),
            ),
            ModoFondo::AmbarCalido => (
                Color32::from_rgb(28, 20, 12),
                Color32::from_rgb(52, 34, 18),
                (54, 38, 22),
                (70, 48, 28),
                Color32::from_rgb(255, 246, 230),
                Color32::from_rgb(232, 206, 170),
                Color32::from_rgb(178, 150, 114),
                (255, 218, 156),
            ),
            ModoFondo::GrafitoMinimal => (
                Color32::from_rgb(16, 16, 18),
                Color32::from_rgb(28, 28, 32),
                (34, 34, 40),
                (44, 44, 52),
                Color32::from_rgb(245, 245, 248),
                Color32::from_rgb(190, 190, 200),
                Color32::from_rgb(132, 132, 144),
                (255, 255, 255),
            ),
            ModoFondo::CerezoPastel => (
                Color32::from_rgb(255, 238, 244),
                Color32::from_rgb(255, 220, 232),
                (255, 252, 253),
                (255, 246, 250),
                Color32::from_rgb(66, 26, 42),
                Color32::from_rgb(122, 68, 88),
                Color32::from_rgb(166, 112, 132),
                (238, 160, 188),
            ),
            ModoFondo::BosqueOscuro => (
                Color32::from_rgb(10, 22, 18),
                Color32::from_rgb(18, 40, 32),
                (22, 46, 38),
                (30, 58, 48),
                Color32::from_rgb(236, 250, 244),
                Color32::from_rgb(180, 216, 200),
                Color32::from_rgb(118, 160, 142),
                (172, 236, 206),
            ),
            ModoFondo::MedianocheAzulada => (
                Color32::from_rgb(6, 10, 26),
                Color32::from_rgb(16, 24, 58),
                (20, 30, 66),
                (28, 40, 82),
                Color32::from_rgb(240, 244, 255),
                Color32::from_rgb(188, 200, 236),
                Color32::from_rgb(124, 140, 188),
                (182, 204, 255),
            ),
            ModoFondo::PerlaSuave => (
                Color32::from_rgb(246, 244, 248),
                Color32::from_rgb(234, 230, 240),
                (255, 255, 255),
                (250, 248, 253),
                Color32::from_rgb(38, 34, 48),
                Color32::from_rgb(92, 86, 108),
                Color32::from_rgb(138, 132, 154),
                (188, 180, 206),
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
            periodo: Color32::from_rgb(242, 92, 128),
            periodo_estimado: Color32::from_rgba_unmultiplied(242, 92, 128, 110),
            fertil: Color32::from_rgb(78, 206, 186),
            ovulacion: Color32::from_rgb(255, 198, 92),
            ok: Color32::from_rgb(82, 214, 146),
            danger: Color32::from_rgb(244, 88, 98),
            es_claro: modo.es_claro(),
        }
    }
}

/// Sincroniza `Visuals` de egui con la paleta activa para que los TextEdit,
/// checkboxes, ventanas y popups siempre tengan alto contraste.
pub fn aplicar_visuales_egui(ctx: &Context, pal: &Paleta) {
    let mut visuals = if pal.es_claro {
        egui::Visuals::light()
    } else {
        egui::Visuals::dark()
    };

    visuals.override_text_color = Some(pal.text_primary);
    visuals.panel_fill = pal.bg_top;
    visuals.window_fill = pal.surface_strong;
    visuals.window_stroke = Stroke::new(1.0, pal.border);
    visuals.window_rounding = Rounding::same(22.0);
    visuals.extreme_bg_color = if pal.es_claro {
        Color32::from_rgb(244, 238, 244)
    } else {
        Color32::from_rgb(24, 17, 32)
    };
    visuals.faint_bg_color = pal.surface;
    visuals.code_bg_color = pal.surface_strong;
    visuals.selection.bg_fill =
        Color32::from_rgba_unmultiplied(pal.accent.r(), pal.accent.g(), pal.accent.b(), 120);
    visuals.selection.stroke = Stroke::new(1.0, pal.accent);

    visuals.widgets.noninteractive.bg_fill = pal.surface;
    visuals.widgets.noninteractive.weak_bg_fill = pal.surface;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, pal.border);
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0, pal.text_primary);
    visuals.widgets.noninteractive.rounding = Rounding::same(12.0);

    visuals.widgets.inactive.bg_fill = pal.surface_strong;
    visuals.widgets.inactive.weak_bg_fill = pal.surface_strong;
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, pal.border);
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0, pal.text_primary);
    visuals.widgets.inactive.rounding = Rounding::same(12.0);

    visuals.widgets.hovered.bg_fill = pal.accent_soft;
    visuals.widgets.hovered.weak_bg_fill = pal.accent_soft;
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.2, pal.accent);
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0, pal.text_primary);
    visuals.widgets.hovered.rounding = Rounding::same(12.0);

    visuals.widgets.active.bg_fill = pal.accent;
    visuals.widgets.active.weak_bg_fill = pal.accent;
    visuals.widgets.active.bg_stroke = Stroke::new(1.2, pal.accent);
    visuals.widgets.active.fg_stroke = Stroke::new(1.0, Color32::WHITE);
    visuals.widgets.active.rounding = Rounding::same(12.0);

    ctx.set_visuals(visuals);
}

pub fn color_acento(acento: TemaAcento) -> Color32 {
    match acento {
        TemaAcento::RosaLuna => Color32::from_rgb(240, 148, 190),
        TemaAcento::CoralVivo => Color32::from_rgb(255, 118, 108),
        TemaAcento::Lavanda => Color32::from_rgb(186, 148, 255),
        TemaAcento::Amatista => Color32::from_rgb(164, 108, 248),
        TemaAcento::Turquesa => Color32::from_rgb(64, 212, 206),
        TemaAcento::Menta => Color32::from_rgb(88, 224, 168),
        TemaAcento::Durazno => Color32::from_rgb(255, 168, 126),
        TemaAcento::Dorado => Color32::from_rgb(244, 196, 84),
        TemaAcento::Cian => Color32::from_rgb(86, 194, 255),
        TemaAcento::Frambuesa => Color32::from_rgb(232, 72, 124),
    }
}

/// 16 colores de aro para personalizar la foto de perfil.
pub const AVATAR_TONES: [Color32; AVATAR_TONES_COUNT] = [
    Color32::from_rgb(244, 114, 158), // 0 Rosa Luna
    Color32::from_rgb(255, 118, 108), // 1 Coral
    Color32::from_rgb(255, 168, 126), // 2 Durazno
    Color32::from_rgb(244, 196, 84),  // 3 Dorado
    Color32::from_rgb(174, 224, 104), // 4 Lima suave
    Color32::from_rgb(88, 224, 168),  // 5 Menta
    Color32::from_rgb(64, 212, 206),  // 6 Turquesa
    Color32::from_rgb(86, 194, 255),  // 7 Cian
    Color32::from_rgb(112, 148, 255), // 8 Azul cielo
    Color32::from_rgb(154, 128, 255), // 9 Índigo
    Color32::from_rgb(186, 148, 255), // 10 Lavanda
    Color32::from_rgb(228, 124, 246), // 11 Orquídea
    Color32::from_rgb(232, 72, 124),  // 12 Frambuesa
    Color32::from_rgb(248, 204, 218), // 13 Perla rosa
    Color32::from_rgb(214, 222, 236), // 14 Plata
    Color32::from_rgb(140, 146, 168), // 15 Grafito
];

pub fn avatar_tone(idx: usize) -> Color32 {
    AVATAR_TONES[idx % AVATAR_TONES_COUNT]
}
