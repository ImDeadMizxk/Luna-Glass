use base64::{engine::general_purpose::STANDARD as BASE64, Engine as _};
use egui::{ColorImage, Context, TextureHandle, TextureOptions};
use image::imageops::FilterType;
use std::path::PathBuf;

#[cfg(target_os = "android")]
use std::sync::{Mutex, OnceLock};

#[cfg(target_os = "android")]
struct AndroidBridge {
    vm_ptr: usize,
    activity_ptr: usize,
}

#[cfg(target_os = "android")]
static ANDROID_BRIDGE: OnceLock<Mutex<AndroidBridge>> = OnceLock::new();

#[cfg(target_os = "android")]
pub fn registrar_android_app(app: &android_activity::AndroidApp) {
    let bridge = AndroidBridge {
        vm_ptr: app.vm_as_ptr() as usize,
        activity_ptr: app.activity_as_ptr() as usize,
    };
    if let Some(cell) = ANDROID_BRIDGE.get() {
        if let Ok(mut guard) = cell.lock() {
            *guard = bridge;
        }
    } else {
        let _ = ANDROID_BRIDGE.set(Mutex::new(bridge));
    }
}

pub fn ruta_avatar_pendiente() -> PathBuf {
    #[cfg(target_os = "android")]
    {
        PathBuf::from("/data/data/com.lunaglass.app/files/pending_avatar.img")
    }
    #[cfg(not(target_os = "android"))]
    {
        PathBuf::from("pending_avatar.img")
    }
}

/// Abre el selector nativo de fotos en `android/MainActivity.java`.
pub fn abrir_galeria() -> Result<(), String> {
    #[cfg(target_os = "android")]
    {
        let cell = ANDROID_BRIDGE
            .get()
            .ok_or_else(|| "Puente Android no inicializado.".to_string())?;
        let guard = cell
            .lock()
            .map_err(|_| "No se pudo bloquear el puente Android.".to_string())?;

        if guard.vm_ptr == 0 || guard.activity_ptr == 0 {
            return Err("Punteros Android no disponibles.".into());
        }

        let vm = unsafe { jni::JavaVM::from_raw(guard.vm_ptr as *mut jni::sys::JavaVM) }
            .map_err(|e| format!("Error JavaVM: {e}"))?;
        let mut env = vm
            .attach_current_thread()
            .map_err(|e| format!("Error al adjuntar hilo JNI: {e}"))?;

        let activity = unsafe { jni::objects::JObject::from_raw(guard.activity_ptr as jni::sys::jobject) };
        let cls_obj = env
            .call_method(&activity, "getClass", "()Ljava/lang/Class;", &[])
            .map_err(|e| format!("No se pudo obtener la clase Activity: {e}"))?
            .l()
            .map_err(|e| format!("Error convirtiendo clase: {e}"))?;
        let cls = jni::objects::JClass::from(cls_obj);

        env.call_static_method(cls, "abrirSelectorImagen", "()V", &[])
            .map_err(|e| format!("Error llamando abrirSelectorImagen: {e}"))?;

        // Evita que Drop libere la referencia global prestada por android-activity
        let _ = activity.into_raw();
        Ok(())
    }
    #[cfg(not(target_os = "android"))]
    {
        Err("La galería nativa solo está disponible en Android.".into())
    }
}

/// Revisa si `MainActivity.java` dejó una foto recién elegida, la recorta a cuadrado,
/// la codifica en PNG base64 y borra el archivo temporal.
pub fn consumir_avatar_pendiente() -> Option<String> {
    let ruta = ruta_avatar_pendiente();
    let bytes = std::fs::read(&ruta).ok()?;
    let img = image::load_from_memory(&bytes).ok()?;
    let _ = std::fs::remove_file(&ruta);

    let (w, h) = (img.width(), img.height());
    let lado = w.min(h);
    let x = (w - lado) / 2;
    let y = (h - lado) / 2;
    let cuadrada = img.crop_imm(x, y, lado, lado).resize_exact(256, 256, FilterType::Triangle);

    let mut png_bytes = Vec::new();
    cuadrada
        .write_to(&mut std::io::Cursor::new(&mut png_bytes), image::ImageFormat::Png)
        .ok()?;
    Some(BASE64.encode(png_bytes))
}

/// Decodifica `avatar_png_base64` y crea una textura circular lista para pintar en `egui`.
pub fn cargar_textura_avatar(ctx: &Context, b64: &str) -> Option<TextureHandle> {
    let png_bytes = BASE64.decode(b64).ok()?;
    let img = image::load_from_memory(&png_bytes).ok()?.to_rgba8();
    let (w, h) = (img.width() as usize, img.height() as usize);
    let mut pixels = img.into_raw();

    // Máscara circular suave (anti-aliasing)
    let cx = (w as f32 - 1.0) * 0.5;
    let cy = (h as f32 - 1.0) * 0.5;
    let r = cx.min(cy);
    for y in 0..h {
        for x in 0..w {
            let dx = x as f32 - cx;
            let dy = y as f32 - cy;
            let dist = (dx * dx + dy * dy).sqrt();
            let idx = (y * w + x) * 4;
            if dist > r {
                pixels[idx + 3] = 0;
            } else if dist > r - 1.5 {
                let factor = ((r - dist) / 1.5).clamp(0.0, 1.0);
                pixels[idx + 3] = (pixels[idx + 3] as f32 * factor) as u8;
            }
        }
    }

    let color_img = ColorImage::from_rgba_unmultiplied([w, h], &pixels);
    Some(ctx.load_texture("user_avatar", color_img, TextureOptions::LINEAR))
}
