use crate::data::fecha_key;
use crate::models::{
    AppData, CategoriaSintoma, NivelFlujo, RegistroCiclo, RegistroDia, SintomaCatalogo, Tab,
};
use crate::sync;
use chrono::{Datelike, Local, NaiveDate};
use egui::Context;
use std::path::PathBuf;

pub struct LunaGlassApp {
    pub data: AppData,
    pub tab: Tab,
    pub tab_anterior: Tab,
    pub tab_cambio: f64,

    // Onboarding / Auth con Firebase
    pub onboarding_activo: bool,
    pub onboarding_paso: u8, // 0 = registro/login, 1 = esperar verificación Gmail, 2 = foto opcional
    pub onboarding_nombre: String,
    pub auth_modo_login: bool,
    pub auth_email: String,
    pub auth_password: String,
    pub mostrar_password: bool,
    pub auth_error: Option<String>,
    pub auth_cargando: bool,

    // Calendario y síntomas
    pub cal_anio: i32,
    pub cal_mes: u32,
    pub dia_seleccionado: NaiveDate,
    pub nuevo_sintoma_nombre: String,

    // Modales y overlays
    pub modal_reset: bool,
    pub modal_recorte: bool,
    pub modal_sintoma_rapido: bool,
    pub toast_msg: Option<String>,
    pub toast_hasta: f64,
    pub splash_inicio: f64,
    pub splash_activo: bool,

    // Autoguardado silencioso
    pub sucio: bool,
    pub ultimo_guardado: f64,
    pub ruta_local: PathBuf,
}

impl LunaGlassApp {
    pub fn nuevo(tiempo_inicial: f64) -> Self {
        let hoy = Local::now().date_naive();
        let ruta_local = obtener_ruta_guardado();
        let data = cargar_local(&ruta_local).unwrap_or_default();

        let onboarding_activo = data.usuario.email.is_empty() || !data.usuario.verificado;
        let onboarding_paso = if !data.usuario.email.is_empty() && !data.usuario.verificado {
            1
        } else {
            0
        };

        let onboarding_nombre = String::new();

        Self {
            data,
            tab: Tab::Inicio,
            tab_anterior: Tab::Inicio,
            tab_cambio: tiempo_inicial,
            onboarding_activo,
            onboarding_paso,
            onboarding_nombre,
            auth_modo_login: false,
            auth_email: String::new(),
            auth_password: String::new(),
            mostrar_password: false,
            auth_error: None,
            auth_cargando: false,
            cal_anio: hoy.year(),
            cal_mes: hoy.month(),
            dia_seleccionado: hoy,
            nuevo_sintoma_nombre: String::new(),
            modal_reset: false,
            modal_recorte: false,
            modal_sintoma_rapido: false,
            toast_msg: None,
            toast_hasta: 0.0,
            splash_inicio: tiempo_inicial,
            splash_activo: true,
            sucio: false,
            ultimo_guardado: tiempo_inicial,
            ruta_local,
        }
    }

    pub fn cambiar_tab(&mut self, nueva: Tab, tiempo: f64) {
        if self.tab != nueva {
            self.tab_anterior = self.tab;
            self.tab = nueva;
            self.tab_cambio = tiempo;
        }
    }

    pub fn mostrar_toast(&mut self, msg: impl Into<String>, tiempo: f64) {
        self.toast_msg = Some(msg.into());
        self.toast_hasta = tiempo + 2.8;
    }

    pub fn marcar_cambio(&mut self) {
        self.sucio = true;
    }

    /// Autoguardado silencioso en local cada ~1.5s si hubo cambios.
    pub fn procesar_autoguardado(&mut self, tiempo: f64) {
        if self.sucio && (tiempo - self.ultimo_guardado) >= 1.5 {
            let _ = guardar_local(&self.ruta_local, &self.data);
            self.ultimo_guardado = tiempo;
            self.sucio = false;
        }
    }

    pub fn guardar_ahora(&mut self, tiempo: f64) {
        let _ = guardar_local(&self.ruta_local, &self.data);
        self.ultimo_guardado = tiempo;
        self.sucio = false;
    }

    pub fn sincronizar_nube(&mut self, tiempo: f64) {
        match sync::guardar_datos_nube(&self.data) {
            Ok(()) => {
                self.data.ultima_sync = Some(Local::now().format("%d/%m %H:%M").to_string());
                self.guardar_ahora(tiempo);
                self.mostrar_toast("Datos guardados en tu correo", tiempo);
            }
            Err(e) => self.mostrar_toast(e, tiempo),
        }
    }

    // --- Acciones de Auth con Firebase ---

    pub fn accion_registrar(&mut self, tiempo: f64) {
        self.auth_error = None;
        let nombre = self.onboarding_nombre.trim().to_string();
        let email = self.auth_email.trim().to_string();
        let pass = self.auth_password.clone();

        if nombre.is_empty() {
            self.auth_error = Some("Escribe tu nombre de usuario.".into());
            return;
        }
        if !email.contains('@') || !email.contains('.') {
            self.auth_error = Some("Ingresa un correo Gmail válido.".into());
            return;
        }
        if pass.len() < 6 {
            self.auth_error = Some("La contraseña debe tener al menos 6 caracteres.".into());
            return;
        }

        self.auth_cargando = true;
        match sync::registrar_con_gmail(&nombre, &email, &pass) {
            Ok(usuario) => {
                self.data.usuario = usuario;
                self.guardar_ahora(tiempo);
                if self.data.usuario.verificado {
                    self.onboarding_paso = 2;
                } else {
                    self.onboarding_paso = 1;
                    self.mostrar_toast("Revisa tu Gmail y confirma el enlace", tiempo);
                }
            }
            Err(e) => {
                self.auth_error = Some(e);
            }
        }
        self.auth_cargando = false;
    }

    pub fn accion_iniciar_sesion(&mut self, tiempo: f64) {
        self.auth_error = None;
        let email = self.auth_email.trim().to_string();
        let pass = self.auth_password.clone();

        if !email.contains('@') {
            self.auth_error = Some("Ingresa tu correo registrado.".into());
            return;
        }
        if pass.is_empty() {
            self.auth_error = Some("Ingresa tu contraseña.".into());
            return;
        }

        self.auth_cargando = true;
        match sync::iniciar_sesion(&email, &pass) {
            Ok(usuario) => {
                if let (Some(tok), Some(uid)) = (&usuario.token_sesion, &usuario.user_id) {
                    if let Ok(Some(remoto)) = sync::cargar_datos_nube(tok, uid) {
                        self.data = remoto;
                    }
                }
                self.data.usuario = usuario;
                self.guardar_ahora(tiempo);

                if self.data.usuario.verificado {
                    self.onboarding_activo = false;
                    self.splash_inicio = tiempo;
                    self.splash_activo = true;
                    self.mostrar_toast("Sesión iniciada correctamente", tiempo);
                } else {
                    self.onboarding_paso = 1;
                    self.mostrar_toast("Aún falta verificar tu Gmail", tiempo);
                }
            }
            Err(e) => {
                self.auth_error = Some(e);
            }
        }
        self.auth_cargando = false;
    }

    pub fn accion_comprobar_verificacion(&mut self, tiempo: f64) {
        self.auth_error = None;
        if let Some(tok) = self.data.usuario.token_sesion.clone() {
            match sync::comprobar_verificacion(&tok) {
                Ok(true) => {
                    self.data.usuario.verificado = true;
                    self.onboarding_paso = 2;
                    self.guardar_ahora(tiempo);
                    let _ = sync::guardar_datos_nube(&self.data);
                    self.mostrar_toast("Correo verificado", tiempo);
                }
                Ok(false) => {
                    self.auth_error =
                        Some("Todavía no aparece verificado. Abre el enlace en tu Gmail.".into());
                }
                Err(e) => self.auth_error = Some(e),
            }
        }
    }

    pub fn accion_reenviar_verificacion(&mut self, tiempo: f64) {
        if let Some(tok) = self.data.usuario.token_sesion.clone() {
            match sync::enviar_verificacion_gmail(&tok) {
                Ok(()) => self.mostrar_toast("Correo de verificación reenviado", tiempo),
                Err(e) => self.auth_error = Some(e),
            }
        }
    }

    pub fn cerrar_sesion(&mut self, tiempo: f64) {
        self.data.usuario.token_sesion = None;
        self.data.usuario.verificado = false;
        self.auth_password.clear();
        self.onboarding_activo = true;
        self.onboarding_paso = 0;
        self.auth_modo_login = true;
        self.guardar_ahora(tiempo);
        self.mostrar_toast("Sesión cerrada", tiempo);
    }

    pub fn restablecer_todo(&mut self, tiempo: f64) {
        self.data = AppData::default();
        self.onboarding_nombre.clear();
        self.auth_email.clear();
        self.auth_password.clear();
        self.onboarding_activo = true;
        self.onboarding_paso = 0;
        self.modal_reset = false;
        self.guardar_ahora(tiempo);
        self.mostrar_toast("Datos restablecidos", tiempo);
    }

    // --- Acciones de Ciclo y Síntomas ---

    pub fn registrar_inicio_periodo(&mut self, fecha: NaiveDate, tiempo: f64) {
        if let Some(c) = self.data.ciclos.iter_mut().find(|c| c.inicio == fecha) {
            c.fin = None;
        } else {
            self.data.ciclos.push(RegistroCiclo {
                inicio: fecha,
                fin: None,
            });
            self.data.ciclos.sort_by_key(|c| c.inicio);
        }
        let k = fecha_key(fecha);
        let reg = self.data.registros_diarios.entry(k).or_default();
        if reg.flujo == NivelFlujo::Ninguno {
            reg.flujo = NivelFlujo::Medio;
        }
        self.marcar_cambio();
        self.mostrar_toast("Inicio de periodo guardado", tiempo);
    }

    pub fn registrar_fin_periodo(&mut self, fecha: NaiveDate, tiempo: f64) {
        if let Some(c) = self
            .data
            .ciclos
            .iter_mut()
            .rev()
            .find(|c| c.inicio <= fecha && c.fin.is_none())
        {
            c.fin = Some(fecha);
            self.marcar_cambio();
            self.mostrar_toast("Fin de periodo guardado", tiempo);
        }
    }

    pub fn toggle_sintoma(&mut self, fecha: NaiveDate, sintoma_id: &str) {
        let k = fecha_key(fecha);
        let reg = self.data.registros_diarios.entry(k).or_default();
        if let Some(pos) = reg.sintomas_ids.iter().position(|id| id == sintoma_id) {
            reg.sintomas_ids.remove(pos);
        } else {
            reg.sintomas_ids.push(sintoma_id.to_string());
        }
        self.marcar_cambio();
    }

    pub fn registro_de(&mut self, fecha: NaiveDate) -> &mut RegistroDia {
        let k = fecha_key(fecha);
        self.data.registros_diarios.entry(k).or_default()
    }

    pub fn agregar_sintoma_propio(&mut self, tiempo: f64) {
        let nombre = self.nuevo_sintoma_nombre.trim().to_string();
        if nombre.is_empty() {
            return;
        }
        let id = format!(
            "custom_{}",
            nombre
                .to_lowercase()
                .replace(' ', "_")
                .chars()
                .filter(|c| c.is_alphanumeric() || *c == '_')
                .collect::<String>()
        );
        if !self.data.catalogo_sintomas.iter().any(|s| s.id == id) {
            self.data.catalogo_sintomas.push(SintomaCatalogo {
                id,
                nombre,
                categoria: CategoriaSintoma::Personalizado,
                personalizado: true,
            });
            self.nuevo_sintoma_nombre.clear();
            self.marcar_cambio();
            self.mostrar_toast("Síntoma propio añadido", tiempo);
        }
    }

    pub fn cambiar_mes(&mut self, delta: i32) {
        let mut m = self.cal_mes as i32 + delta;
        let mut a = self.cal_anio;
        while m < 1 {
            m += 12;
            a -= 1;
        }
        while m > 12 {
            m -= 12;
            a += 1;
        }
        self.cal_anio = a;
        self.cal_mes = m as u32;
    }

    pub fn solicitar_repintado(&self, ctx: &Context) {
        if self.data.ajustes.fondo_animado || self.splash_activo || self.toast_msg.is_some() {
            ctx.request_repaint();
        }
    }
}

fn obtener_ruta_guardado() -> PathBuf {
    #[cfg(target_os = "android")]
    {
        PathBuf::from("/data/data/com.lunaglass.app/files/luna_glass_data.json")
    }
    #[cfg(not(target_os = "android"))]
    {
        PathBuf::from("luna_glass_data.json")
    }
}

fn cargar_local(ruta: &PathBuf) -> Option<AppData> {
    let texto = std::fs::read_to_string(ruta).ok()?;
    serde_json::from_str(&texto).ok()
}

fn guardar_local(ruta: &PathBuf, data: &AppData) -> Result<(), std::io::Error> {
    if let Some(parent) = ruta.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let json = serde_json::to_string(data).unwrap_or_default();
    std::fs::write(ruta, json)
}
