use crate::models::{AppData, UsuarioAuth};
use serde_json::{json, Value};

// Reemplaza estos 2 valores con los de tu proyecto gratuito en Supabase (Project Settings -> API)
pub const SUPABASE_URL: &str = "https://TU-PROYECTO.supabase.co";
pub const SUPABASE_ANON_KEY: &str = "TU-ANON-KEY-DE-SUPABASE";

pub fn supabase_configurado() -> bool {
    !SUPABASE_URL.contains("TU-PROYECTO") && !SUPABASE_ANON_KEY.contains("TU-ANON-KEY")
}

/// Registra el usuario con nombre, correo Gmail y contraseña.
/// Supabase enviará automáticamente el código OTP de verificación al Gmail.
pub fn registrar_con_gmail(
    nombre_usuario: &str,
    email: &str,
    password: &str,
) -> Result<String, String> {
    if !supabase_configurado() {
        return Ok("MODO_LOCAL: Código simulado listo (configura Supabase para envío real).".into());
    }

    let url = format!("{}/auth/v1/signup", SUPABASE_URL.trim_end_matches('/'));
    let body = json!({
        "email": email.trim(),
        "password": password,
        "data": {
            "nombre_usuario": nombre_usuario.trim()
        }
    });

    let resp = ureq::post(&url)
        .set("apikey", SUPABASE_ANON_KEY)
        .set("Content-Type", "application/json")
        .send_json(body)
        .map_err(|e| format!("Error al registrar en Gmail: {}", e))?;

    if resp.status() >= 200 && resp.status() < 300 {
        Ok("Código de verificación enviado a tu Gmail.".into())
    } else {
        Err(format!("Respuesta inesperada del servidor: {}", resp.status()))
    }
}

/// Verifica el código OTP de 6 dígitos enviado al correo Gmail.
pub fn verificar_codigo_otp(
    email: &str,
    codigo_6_digitos: &str,
    nombre_usuario: &str,
) -> Result<UsuarioAuth, String> {
    if !supabase_configurado() {
        if codigo_6_digitos.trim().len() >= 4 {
            return Ok(UsuarioAuth {
                nombre_usuario: nombre_usuario.trim().to_string(),
                email: email.trim().to_string(),
                verificado: true,
                token_sesion: Some("local_token".into()),
                user_id: Some("local_user".into()),
            });
        }
        return Err("Ingresa un código válido.".into());
    }

    let url = format!("{}/auth/v1/verify", SUPABASE_URL.trim_end_matches('/'));
    let body = json!({
        "type": "signup",
        "email": email.trim(),
        "token": codigo_6_digitos.trim()
    });

    let resp = ureq::post(&url)
        .set("apikey", SUPABASE_ANON_KEY)
        .set("Content-Type", "application/json")
        .send_json(body)
        .map_err(|e| format!("Código inválido o expirado: {}", e))?;

    let v: Value = resp
        .into_json()
        .map_err(|e| format!("Error leyendo respuesta: {}", e))?;

    let token = v["access_token"].as_str().map(|s| s.to_string());
    let uid = v["user"]["id"].as_str().map(|s| s.to_string());

    Ok(UsuarioAuth {
        nombre_usuario: nombre_usuario.trim().to_string(),
        email: email.trim().to_string(),
        verificado: true,
        token_sesion: token,
        user_id: uid,
    })
}

/// Inicia sesión con un correo Gmail ya verificado.
pub fn iniciar_sesion(email: &str, password: &str) -> Result<UsuarioAuth, String> {
    if !supabase_configurado() {
        return Ok(UsuarioAuth {
            nombre_usuario: email.split('@').next().unwrap_or("Usuario").to_string(),
            email: email.trim().to_string(),
            verificado: true,
            token_sesion: Some("local_token".into()),
            user_id: Some("local_user".into()),
        });
    }

    let url = format!(
        "{}/auth/v1/token?grant_type=password",
        SUPABASE_URL.trim_end_matches('/')
    );
    let body = json!({
        "email": email.trim(),
        "password": password
    });

    let resp = ureq::post(&url)
        .set("apikey", SUPABASE_ANON_KEY)
        .set("Content-Type", "application/json")
        .send_json(body)
        .map_err(|e| format!("Correo o contraseña incorrectos: {}", e))?;

    let v: Value = resp
        .into_json()
        .map_err(|e| format!("Error leyendo sesión: {}", e))?;

    let token = v["access_token"].as_str().map(|s| s.to_string());
    let uid = v["user"]["id"].as_str().map(|s| s.to_string());
    let nombre = v["user"]["user_metadata"]["nombre_usuario"]
        .as_str()
        .unwrap_or("Usuaria")
        .to_string();

    Ok(UsuarioAuth {
        nombre_usuario: nombre,
        email: email.trim().to_string(),
        verificado: true,
        token_sesion: token,
        user_id: uid,
    })
}

/// Sube todo el progreso (ciclos, síntomas, tema, fuente, foto) asociado al correo.
pub fn guardar_datos_nube(data: &AppData) -> Result<(), String> {
    if !supabase_configurado() {
        return Ok(());
    }
    let (Some(token), Some(uid)) = (&data.usuario.token_sesion, &data.usuario.user_id) else {
        return Ok(());
    };

    let url = format!(
        "{}/rest/v1/luna_glass_data",
        SUPABASE_URL.trim_end_matches('/')
    );
    let payload = json!({
        "user_id": uid,
        "email": data.usuario.email,
        "data_json": serde_json::to_value(data).unwrap_or(Value::Null)
    });

    ureq::post(&url)
        .set("apikey", SUPABASE_ANON_KEY)
        .set("Authorization", &format!("Bearer {}", token))
        .set("Prefer", "resolution=merge-duplicates")
        .set("Content-Type", "application/json")
        .send_json(payload)
        .map_err(|e| format!("No se pudo sincronizar en la nube: {}", e))?;

    Ok(())
}
