# 🌙 Luna Glass

Aplicación móvil nativa para Android desarrollada en **Rust** con `eframe` / `egui` y estética **Liquid Glass / Glass Oscure** (heredada de **Fitness Glass**), diseñada para el seguimiento privado del ciclo menstrual, predicción de fases, registro de síntomas diarios e insights de salud femenina.

---

## Arquitectura del Proyecto

```text
Luna-Glass/
├── .github/workflows/
│   └── build-android.yml        # Compilación automática de APK (cargo-ndk + Gradle)
├── android/
│   └── MainActivity.java        # Puente nativo Android (permisos, selector de fotos y teclado)
├── Cargo.toml                   # Dependencias (eframe, egui, serde, chrono, image, jni, etc.)
├── icon.png                     # Ícono de la aplicación
├── README.md                    # Arquitectura, estándares UI/UX y reglas de desarrollo
└── src/
    ├── lib.rs                   # Punto de entrada Android (android_main), safe-areas y bucle principal
    ├── data.rs                  # Cálculos de predicción, catálogo inicial de síntomas y utilidades de fecha
    ├── models.rs                # Estructuras: AppData, AjustesApp, ModoFondo, TemaAcento, RegistroCiclo, etc.
    ├── state.rs                 # Estado global (LunaGlassApp), auth/sync y autoguardado silencioso
    ├── storage.rs               # Puente JNI con MainActivity.java, recorte y textura circular del avatar
    ├── sync.rs                  # Sincronización y verificación de cuenta con correo en la nube
    ├── theme/
    │   ├── mod.rs               # Reexportación del sistema de tema
    │   ├── glass.rs             # Fondo animado, glass_card, botones pill, anillo de ciclo y slider_rustify
    │   ├── palette.rs           # 12 temas, 10 acentos, 16 tonos de aro y aplicar_visuales_egui
    │   └── typography.rs        # Carga de Roboto/Noto con FontTweak para evitar recortes en Android
    └── ui/
        ├── mod.rs               # Orquestador de interfaz
        ├── components/
        │   ├── mod.rs           # Exportación de componentes
        │   ├── dock.rs          # Barra inferior flotante elevada con íconos vectoriales y píldora animada
        │   ├── modals.rs        # Modales de foto de perfil (galería real) y restablecimiento
        │   └── overlays.rs      # Onboarding de 3 pasos anclado arriba, splash y toasts
        └── screens/
            ├── mod.rs           # Exportación de las 5 vistas
            ├── inicio.rs        # Avatar real, tarjeta hero con anillo completo, 3 métricas y tira semanal
            ├── calendario.rs    # Calendario mensual interactivo (periodo, estimado, fértil y ovulación)
            ├── sintomas.rs      # Registro diario de flujo, síntomas por categoría, notas y síntomas propios
            ├── insights.rs      # Estadísticas de regularidad, síntomas frecuentes e historial de ciclos
            └── ajustes.rs       # Perfil, 16 tonos de aro, 12 temas, 10 acentos, fuentes y controles - / +
