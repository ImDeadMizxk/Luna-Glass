use crate::models::{AppData, UsuarioAuth};
use serde_json::{json, Value};

pub const FIREBASE_API_KEY: &str = "AIzaSyD2QfFQ5z2tx84iq32NxQbi5jpzWMHotFQ";
pub const FIREBASE_PROJECT_ID: &str = "luna-glass";

pub fn firebase_configurado() -> bool {
    !FIREBASE_API_KEY.contains("TU_WEB_API_KEY")
        && !FIREBASE_PROJECT_ID.contains("TU_PROJECT_ID")
}

fn extraer_error_firebase(e: ureq::Error) -> String {
    match e {
        ureq::Error::Status(code, resp) => {
            if let Ok(texto) = resp.into_string() {
                if let Ok(v) = serde_json::from_str::<Value>(&texto) {
                    if let Some(msg) = v["error"]["message"].as_str() {
                        return match msg {
                            "EMAIL_EXISTS" => "Ese correo ya está registrado. Inicia sesión.".into(),
                            "OPERATION_NOT_ALLOWED" => {
                                "Activa 'Correo electrónico/contraseña' en Firebase Authentication."
                                    .into()
                            }
                            "INVALID_EMAIL" => "El correo no es válido.".into(),
                            "WEAK_PASSWORD" => "La contraseña debe tener al menos 6 caracteres.".into(),
                            "TOO_MANY_ATTEMPTS_TRY_LATER" => {
                                "Demasiados intentos. Espera un momento e intenta de nuevo.".into()
                            }
                            _ => format!("Firebase ({}): {}", code, msg),
                        };
                    }
                }
                return format!("HTTP {}: {}", code, texto);
            }
            format!("Error HTTP {}", code)
        }
        ureq::Error::Transport(t) => format!("Error de red: {}", t),
    }
}

/// 1. Registra la cuenta en Firebase Auth (usuario + correo Gmail + contraseña)
/// y automáticamente solicita el envío del correo de verificación al Gmail.
pub fn registrar_con_gmail(
    nombre_usuario: &str,
    email: &str,
    password: &str,
) -> Result<UsuarioAuth, String> {
    if !firebase_configurado() {
        return Ok(UsuarioAuth {
            nombre_usuario: nombre_usuario.trim().to_string(),
            email: email.trim().to_string(),
            verificado: true,
            token_sesion: Some("local_token".into()),
            user_id: Some("local_user".into()),
        });
    }

    let signup_url = format!(
        "https://identitytoolkit.googleapis.com/v1/accounts:signUp?key={}",
        FIREBASE_API_KEY
    );
    let body = json!({
        "email": email.trim(),
        "password": password,
        "returnSecureToken": true
    });

    let resp = ureq::post(&signup_url)
        .set("Content-Type", "application/json")
        .send_json(body)
        .map_err(extraer_error_firebase)?;

    let v: Value = resp
        .into_json()
        .map_err(|e| format!("Error leyendo respuesta de Firebase: {}", e))?;

    let id_token = v["idToken"]
        .as_str()
        .ok_or_else(|| "No se recibió idToken de Firebase.".to_string())?
        .to_string();
    let local_id = v["localId"]
        .as_str()
        .ok_or_else(|| "No se recibió localId de Firebase.".to_string())?
        .to_string();

    let update_url = format!(
        "https://identitytoolkit.googleapis.com/v1/accounts:update?key={}",
        FIREBASE_API_KEY
    );
    let _ = ureq::post(&update_url)
        .set("Content-Type", "application/json")
        .send_json(json!({
            "idToken": id_token,
            "displayName": nombre_usuario.trim(),
            "returnSecureToken": false
        }));

    enviar_verificacion_gmail(&id_token)?;

    Ok(UsuarioAuth {
        nombre_usuario: nombre_usuario.trim().to_string(),
        email: email.trim().to_string(),
        verificado: false,
        token_sesion: Some(id_token),
        user_id: Some(local_id),
    })
}

/// 2. Envía o reenvía el correo de verificación a Gmail usando el token de sesión.
pub fn enviar_verificacion_gmail(id_token: &str) -> Result<(), String> {
    if !firebase_configurado() {
        return Ok(());
    }

    let url = format!(
        "https://identitytoolkit.googleapis.com/v1/accounts:sendOobCode?key={}",
        FIREBASE_API_KEY
    );
    ureq::post(&url)
        .set("Content-Type", "application/json")
        .send_json(json!({
            "requestType": "VERIFY_EMAIL",
            "idToken": id_token
        }))
        .map_err(extraer_error_firebase)?;

    Ok(())
}

/// 3. Comprueba en Firebase si la usuaria ya verificó su correo Gmail.
pub fn comprobar_verificacion(id_token: &str) -> Result<bool, String> {
    if !firebase_configurado() {
        return Ok(true);
    }

    let url = format!(
        "https://identitytoolkit.googleapis.com/v1/accounts:lookup?key={}",
        FIREBASE_API_KEY
    );
    let resp = ureq::post(&url)
        .set("Content-Type", "application/json")
        .send_json(json!({ "idToken": id_token }))
        .map_err(extraer_error_firebase)?;

    let v: Value = resp
        .into_json()
        .map_err(|e| format!("Error leyendo estado: {}", e))?;

    let verificado = v["users"][0]["emailVerified"].as_bool().unwrap_or(false);
    Ok(verificado)
}

/// 4. Inicia sesión con correo Gmail y contraseña en Firebase Auth.
pub fn iniciar_sesion(email: &str, password: &str) -> Result<UsuarioAuth, String> {
    if !firebase_configurado() {
        return Ok(UsuarioAuth {
            nombre_usuario: email.split('@').next().unwrap_or("Usuaria").to_string(),
            email: email.trim().to_string(),
            verificado: true,
            token_sesion: Some("local_token".into()),
            user_id: Some("local_user".into()),
        });
    }

    let url = format!(
        "https://identitytoolkit.googleapis.com/v1/accounts:signInWithPassword?key={}",
        FIREBASE_API_KEY
    );
    let resp = ureq::post(&url)
        .set("Content-Type", "application/json")
        .send_json(json!({
            "email": email.trim(),
            "password": password,
            "returnSecureToken": true
        }))
        .map_err(extraer_error_firebase)?;

    let v: Value = resp
        .into_json()
        .map_err(|e| format!("Error leyendo sesión: {}", e))?;

    let id_token = v["idToken"].as_str().map(|s| s.to_string());
    let local_id = v["localId"].as_str().map(|s| s.to_string());
    let display_name = v["displayName"].as_str().unwrap_or("Usuaria").to_string();

    let verificado = if let Some(ref t) = id_token {
        comprobar_verificacion(t).unwrap_or(false)
    } else {
        false
    };

    Ok(UsuarioAuth {
        nombre_usuario: display_name,
        email: email.trim().to_string(),
        verificado,
        token_sesion: id_token,
        user_id: local_id,
    })
}

/// 5. Guarda todo el AppData en Cloud Firestore.
pub fn guardar_datos_nube(data: &AppData) -> Result<(), String> {
    if !firebase_configurado() {
        return Ok(());
    }
    let (Some(token), Some(uid)) = (&data.usuario.token_sesion, &data.usuario.user_id) else {
        return Ok(());
    };

    let url = format!(
        "https://firestore.googleapis.com/v1/projects/{}/databases/(default)/documents/luna_glass_users/{}",
        FIREBASE_PROJECT_ID, uid
    );

    let json_texto =
        serde_json::to_string(data).map_err(|e| format!("Error serializando datos: {}", e))?;

    let body = json!({
        "fields": {
            "email": { "stringValue": data.usuario.email },
            "nombre_usuario": { "stringValue": data.usuario.nombre_usuario },
            "app_data_json": { "stringValue": json_texto }
        }
    });

    ureq::patch(&url)
        .set("Authorization", &format!("Bearer {}", token))
        .set("Content-Type", "application/json")
        .send_json(body)
        .map_err(extraer_error_firebase)?;

    Ok(())
}

/// 6. Recupera los datos de Cloud Firestore.
pub fn cargar_datos_nube(token: &str, uid: &str) -> Result<Option<AppData>, String> {
    if !firebase_configurado() {
        return Ok(None);
    }

    let url = format!(
        "https://firestore.googleapis.com/v1/projects/{}/databases/(default)/documents/luna_glass_users/{}",
        FIREBASE_PROJECT_ID, uid
    );

    let resp = match ureq::get(&url)
        .set("Authorization", &format!("Bearer {}", token))
        .call()
    {
        Ok(r) => r,
        Err(_) => return Ok(None),
    };

    let v: Value = resp
        .into_json()
        .map_err(|e| format!("Error leyendo Firestore: {}", e))?;

    if let Some(json_str) = v["fields"]["app_data_json"]["stringValue"].as_str() {
        let data: AppData = serde_json::from_str(json_str)
            .map_err(|e| format!("Error deserializando datos: {}", e))?;
        return Ok(Some(data));
    }

    Ok(None)
}
