use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const AVATAR_TONES_COUNT: usize = 16;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Tab {
    Inicio = 0,
    Calendario = 1,
    Sintomas = 2,
    Insights = 3,
    Ajustes = 4,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ModoFondo {
    GlassOscure,
    RoseQuartz,
    LavandaNocturna,
    TerracotaSuave,
    MentaCalma,
    OceanoProfundo,
    AmbarCalido,
    GrafitoMinimal,
    CerezoPastel,
    BosqueOscuro,
    MedianocheAzulada,
    PerlaSuave,
}

impl Default for ModoFondo {
    fn default() -> Self {
        Self::GlassOscure
    }
}

impl ModoFondo {
    pub const ALL: [ModoFondo; 12] = [
        Self::GlassOscure,
        Self::RoseQuartz,
        Self::LavandaNocturna,
        Self::TerracotaSuave,
        Self::MentaCalma,
        Self::OceanoProfundo,
        Self::AmbarCalido,
        Self::GrafitoMinimal,
        Self::CerezoPastel,
        Self::BosqueOscuro,
        Self::MedianocheAzulada,
        Self::PerlaSuave,
    ];

    pub fn nombre(self) -> &'static str {
        match self {
            Self::GlassOscure => "Glass Oscure",
            Self::RoseQuartz => "Rose Quartz",
            Self::LavandaNocturna => "Lavanda Nocturna",
            Self::TerracotaSuave => "Terracota Suave",
            Self::MentaCalma => "Menta Calma",
            Self::OceanoProfundo => "Océano Profundo",
            Self::AmbarCalido => "Ámbar Cálido",
            Self::GrafitoMinimal => "Grafito Minimal",
            Self::CerezoPastel => "Cerezo Pastel",
            Self::BosqueOscuro => "Bosque Oscuro",
            Self::MedianocheAzulada => "Medianoche Azulada",
            Self::PerlaSuave => "Perla Suave",
        }
    }

    pub fn es_claro(self) -> bool {
        matches!(
            self,
            Self::RoseQuartz | Self::CerezoPastel | Self::PerlaSuave | Self::MentaCalma
        )
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TemaAcento {
    RosaLuna,
    CoralVivo,
    Lavanda,
    Amatista,
    Turquesa,
    Menta,
    Durazno,
    Dorado,
    Cian,
    Frambuesa,
}

impl Default for TemaAcento {
    fn default() -> Self {
        Self::RosaLuna
    }
}

impl TemaAcento {
    pub const ALL: [TemaAcento; 10] = [
        Self::RosaLuna,
        Self::CoralVivo,
        Self::Lavanda,
        Self::Amatista,
        Self::Turquesa,
        Self::Menta,
        Self::Durazno,
        Self::Dorado,
        Self::Cian,
        Self::Frambuesa,
    ];

    pub fn nombre(self) -> &'static str {
        match self {
            Self::RosaLuna => "Rosa Luna",
            Self::CoralVivo => "Coral Vivo",
            Self::Lavanda => "Lavanda",
            Self::Amatista => "Amatista",
            Self::Turquesa => "Turquesa",
            Self::Menta => "Menta",
            Self::Durazno => "Durazno",
            Self::Dorado => "Dorado",
            Self::Cian => "Cian",
            Self::Frambuesa => "Frambuesa",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum FuenteApp {
    ModernaSans,
    Redondeada,
    EditorialSerif,
    MonoLimpia,
}

impl Default for FuenteApp {
    fn default() -> Self {
        Self::ModernaSans
    }
}

impl FuenteApp {
    pub const ALL: [FuenteApp; 4] = [
        Self::ModernaSans,
        Self::Redondeada,
        Self::EditorialSerif,
        Self::MonoLimpia,
    ];

    pub fn nombre(self) -> &'static str {
        match self {
            Self::ModernaSans => "Moderna Sans",
            Self::Redondeada => "Suave Redonda",
            Self::EditorialSerif => "Editorial Serif",
            Self::MonoLimpia => "Mono Limpia",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum NivelFlujo {
    Ninguno,
    Manchado,
    Ligero,
    Medio,
    Abundante,
}

impl Default for NivelFlujo {
    fn default() -> Self {
        Self::Ninguno
    }
}

impl NivelFlujo {
    pub const ALL: [NivelFlujo; 5] = [
        Self::Ninguno,
        Self::Manchado,
        Self::Ligero,
        Self::Medio,
        Self::Abundante,
    ];

    pub fn nombre(self) -> &'static str {
        match self {
            Self::Ninguno => "Sin flujo",
            Self::Manchado => "Manchado",
            Self::Ligero => "Ligero",
            Self::Medio => "Medio",
            Self::Abundante => "Abundante",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum CategoriaSintoma {
    Fisico,
    Emocional,
    SuenoEnergia,
    PielDigestivo,
    Personalizado,
}

impl CategoriaSintoma {
    pub fn nombre(&self) -> &'static str {
        match self {
            Self::Fisico => "Físicos",
            Self::Emocional => "Emocionales",
            Self::SuenoEnergia => "Sueño y Energía",
            Self::PielDigestivo => "Piel y Digestivo",
            Self::Personalizado => "Propios",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SintomaCatalogo {
    pub id: String,
    pub nombre: String,
    pub categoria: CategoriaSintoma,
    pub personalizado: bool,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RegistroDia {
    pub flujo: NivelFlujo,
    pub sintomas_ids: Vec<String>,
    pub notas: String,
    pub temperatura_basal: Option<f32>,
    pub intimidad: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RegistroCiclo {
    pub inicio: NaiveDate,
    pub fin: Option<NaiveDate>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UsuarioAuth {
    pub nombre_usuario: String,
    pub email: String,
    pub verificado: bool,
    pub token_sesion: Option<String>,
    pub user_id: Option<String>,
}

impl Default for UsuarioAuth {
    fn default() -> Self {
        Self {
            nombre_usuario: String::new(),
            email: String::new(),
            verificado: false,
            token_sesion: None,
            user_id: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AjustesApp {
    pub modo_fondo: ModoFondo,
    pub tema_acento: TemaAcento,
    pub fuente: FuenteApp,
    pub fondo_animado: bool,
    pub escala_texto: f32,
    pub contraste: f32,
    pub margen_horizontal: f32,
    pub avatar_aro_idx: usize,
    pub avatar_png_base64: Option<String>,
    pub duracion_ciclo_base: i64,
    pub duracion_periodo_base: i64,
    pub fase_lutea_dias: i64,
    pub recordatorios_activos: bool,
}

impl Default for AjustesApp {
    fn default() -> Self {
        Self {
            modo_fondo: ModoFondo::GlassOscure,
            tema_acento: TemaAcento::RosaLuna,
            fuente: FuenteApp::ModernaSans,
            fondo_animado: true,
            escala_texto: 1.0,
            contraste: 1.0,
            margen_horizontal: 16.0,
            avatar_aro_idx: 0,
            avatar_png_base64: None,
            duracion_ciclo_base: 28,
            duracion_periodo_base: 5,
            fase_lutea_dias: 14,
            recordatorios_activos: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PrediccionCiclo {
    pub dia_actual_ciclo: i64,
    pub ciclo_promedio_dias: i64,
    pub periodo_promedio_dias: i64,
    pub proximo_periodo: NaiveDate,
    pub dias_para_periodo: i64,
    pub dia_ovulacion: NaiveDate,
    pub fertil_inicio: NaiveDate,
    pub fertil_fin: NaiveDate,
    pub en_periodo_hoy: bool,
    pub en_ventana_fertil_hoy: bool,
    pub fase_nombre: &'static str,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppData {
    pub usuario: UsuarioAuth,
    pub ajustes: AjustesApp,
    pub ciclos: Vec<RegistroCiclo>,
    /// Clave en formato "YYYY-MM-DD"
    pub registros_diarios: BTreeMap<String, RegistroDia>,
    pub catalogo_sintomas: Vec<SintomaCatalogo>,
    pub ultima_sync: Option<String>,
}

impl Default for AppData {
    fn default() -> Self {
        Self {
            usuario: UsuarioAuth::default(),
            ajustes: AjustesApp::default(),
            ciclos: Vec::new(),
            registros_diarios: BTreeMap::new(),
            catalogo_sintomas: crate::data::catalogo_sintomas_inicial(),
            ultima_sync: None,
        }
    }
}
