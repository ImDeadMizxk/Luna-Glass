#[cfg(target_os = "android")]
use jni::objects::{JObject, JValue};
#[cfg(target_os = "android")]
use jni::JavaVM;

/// Solicita en tiempo de ejecución el permiso correcto según la versión de Android
/// (`READ_MEDIA_IMAGES` en Android 13+, `READ_EXTERNAL_STORAGE` en Android 12 o menos).
#[cfg(target_os = "android")]
pub fn solicitar_permiso_imagenes() -> Result<(), String> {
    let ctx = ndk_context_from_activity()?;
    let vm = unsafe { JavaVM::from_raw(ctx.vm as _) }
        .map_err(|e| format!("Error obteniendo JavaVM: {}", e))?;
    let mut env = vm
        .attach_current_thread()
        .map_err(|e| format!("Error adjuntando hilo JNI: {}", e))?;
    let activity = unsafe { JObject::from_raw(ctx.activity as _) };

    let sdk_int = env
        .get_static_field("android/os/Build$VERSION", "SDK_INT", "I")
        .map_err(|e| format!("Error leyendo SDK_INT: {}", e))?
        .i()
        .unwrap_or(30);

    let permiso_nombre = if sdk_int >= 33 {
        "android.permission.READ_MEDIA_IMAGES"
    } else {
        "android.permission.READ_EXTERNAL_STORAGE"
    };

    let perm_jstr = env
        .new_string(permiso_nombre)
        .map_err(|e| format!("Error creando string JNI: {}", e))?;

    let string_class = env
        .find_class("java/lang/String")
        .map_err(|e| format!("Error buscando String class: {}", e))?;
    let array = env
        .new_object_array(1, string_class, perm_jstr)
        .map_err(|e| format!("Error creando array de permisos: {}", e))?;

    let _ = env.call_method(
        &activity,
        "requestPermissions",
        "([Ljava/lang/String;I)V",
        &[JValue::Object(&array), JValue::Int(1001)],
    );

    Ok(())
}

/// Abre la galería nativa de Android (`Intent.ACTION_GET_CONTENT`, `image/*`).
#[cfg(target_os = "android")]
pub fn abrir_galeria_nativa() -> Result<(), String> {
    let _ = solicitar_permiso_imagenes();

    let ctx = ndk_context_from_activity()?;
    let vm = unsafe { JavaVM::from_raw(ctx.vm as _) }
        .map_err(|e| format!("Error obteniendo JavaVM: {}", e))?;
    let mut env = vm
        .attach_current_thread()
        .map_err(|e| format!("Error adjuntando hilo JNI: {}", e))?;
    let activity = unsafe { JObject::from_raw(ctx.activity as _) };

    let action = env
        .new_string("android.intent.action.GET_CONTENT")
        .map_err(|e| format!("Error creando acción Intent: {}", e))?;
    let intent = env
        .new_object(
            "android/content/Intent",
            "(Ljava/lang/String;)V",
            &[JValue::Object(&action)],
        )
        .map_err(|e| format!("Error creando Intent: {}", e))?;

    let mime = env
        .new_string("image/*")
        .map_err(|e| format!("Error creando MIME: {}", e))?;
    let _ = env.call_method(
        &intent,
        "setType",
        "(Ljava/lang/String;)Landroid/content/Intent;",
        &[JValue::Object(&mime)],
    );

    let titulo = env
        .new_string("Selecciona tu foto de perfil")
        .map_err(|e| format!("Error creando título: {}", e))?;
    let chooser = env
        .call_static_method(
            "android/content/Intent",
            "createChooser",
            "(Landroid/content/Intent;Ljava/lang/CharSequence;)Landroid/content/Intent;",
            &[JValue::Object(&intent), JValue::Object(&titulo)],
        )
        .map_err(|e| format!("Error creando chooser: {}", e))?
        .l()
        .map_err(|e| format!("Error obteniendo chooser: {}", e))?;

    env.call_method(
        &activity,
        "startActivityForResult",
        "(Landroid/content/Intent;I)V",
        &[JValue::Object(&chooser), JValue::Int(1002)],
    )
    .map_err(|e| format!("No se pudo abrir la galería: {}", e))?;

    Ok(())
}

#[cfg(target_os = "android")]
struct RawAndroidCtx {
    vm: *mut std::ffi::c_void,
    activity: *mut std::ffi::c_void,
}

#[cfg(target_os = "android")]
static mut ANDROID_CTX: Option<RawAndroidCtx> = None;

#[cfg(target_os = "android")]
pub fn registrar_android_app(app: &android_activity::AndroidApp) {
    unsafe {
        ANDROID_CTX = Some(RawAndroidCtx {
            vm: app.vm_as_ptr(),
            activity: app.activity_as_ptr(),
        });
    }
}

#[cfg(target_os = "android")]
fn ndk_context_from_activity() -> Result<&'static RawAndroidCtx, String> {
    unsafe { ANDROID_CTX.as_ref().ok_or_else(|| "Contexto Android no inicializado".into()) }
}

#[cfg(not(target_os = "android"))]
pub fn solicitar_permiso_imagenes() -> Result<(), String> {
    Ok(())
}

#[cfg(not(target_os = "android"))]
pub fn abrir_galeria_nativa() -> Result<(), String> {
    Ok(())
}
