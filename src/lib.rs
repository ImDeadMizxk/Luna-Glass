mod data;
mod models;
mod state;
mod storage;
mod sync;
mod theme;
mod ui;

use crate::models::Tab;
use crate::state::LunaGlassApp;
use crate::theme::{
    aplicar_tipografia, aplicar_visuales_egui, inicializar_fuentes, pintar_fondo_glass, Paleta,
};
use crate::ui::components::dock::render_dock;
use crate::ui::components::modals::{render_modal_recorte, render_modal_reset};
use crate::ui::components::overlays::{render_onboarding_inline, render_splash, render_toast};
use crate::ui::screens::{ajustes, calendario, inicio, insights, sintomas};
use egui::{CentralPanel, Context, Frame, Margin, ScrollArea};

impl eframe::App for LunaGlassApp {
    fn update(&mut self, ctx: &Context, _frame: &mut eframe::Frame) {
        let tiempo = ctx.input(|i| i.time);

        #[cfg(target_os = "android")]
        if let Some(native) = ctx.native_pixels_per_point() {
            let target_ppp = (native + 0.15_f32).round().clamp(1.0_f32, 4.0_f32);
            let target_zoom = target_ppp / native;
            if (ctx.zoom_factor() - target_zoom).abs() > 0.005_f32 {
                ctx.set_zoom_factor(target_zoom);
            }
        }

        if let Some(b64) = storage::consumir_avatar_pendiente() {
            self.data.ajustes.avatar_png_base64 = Some(b64);
            self.marcar_cambio();
            self.guardar_ahora(tiempo);
            self.mostrar_toast("Foto de perfil cargada", tiempo);
        }

        self.procesar_autoguardado(tiempo);

        aplicar_tipografia(ctx, self.data.ajustes.fuente, self.data.ajustes.escala_texto);
        let pal = Paleta::construir(
            self.data.ajustes.modo_fondo,
            self.data.ajustes.tema_acento,
            self.data.ajustes.contraste,
        );
        aplicar_visuales_egui(ctx, &pal);

        let margin_x = self.data.ajustes.margen_horizontal.clamp(14.0_f32, 24.0_f32);
        let teclado_activo = ctx.wants_keyboard_input();

        CentralPanel::default()
            .frame(Frame::none())
            .show(ctx, |ui| {
                pintar_fondo_glass(ui, &pal, tiempo, self.data.ajustes.fondo_animado);

                // Pantalla completa de inicio de sesión / registro dentro del CentralPanel
                if self.onboarding_activo {
                    ScrollArea::vertical()
                        .id_salt("onboarding_main_scroll")
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            Frame::none()
                                .inner_margin(Margin {
                                    left: 16.0_f32,
                                    right: 16.0_f32,
                                    top: if teclado_activo { 16.0_f32 } else { 40.0_f32 },
                                    bottom: if teclado_activo { 420.0_f32 } else { 84.0_f32 },
                                })
                                .show(ui, |ui| {
                                    render_onboarding_inline(ui, self, &pal, tiempo);
                                });
                        });
                    return;
                }

                // Entrada suave al cambiar de pestaña
                let dt_tab = ((tiempo - self.tab_cambio) / 0.18).clamp(0.0, 1.0) as f32;
                let slide_offset = (1.0_f32 - dt_tab) * 10.0_f32;

                ScrollArea::vertical()
                    .id_salt(("main_scroll", self.tab as u8))
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        Frame::none()
                            .inner_margin(Margin {
                                left: margin_x,
                                right: margin_x,
                                top: 36.0_f32 + slide_offset,
                                bottom: if teclado_activo { 420.0_f32 } else { 176.0_f32 },
                            })
                            .show(ui, |ui| match self.tab {
                                Tab::Inicio => inicio::render_inicio(ui, self, &pal, tiempo),
                                Tab::Calendario => {
                                    calendario::render_calendario(ui, self, &pal, tiempo)
                                }
                                Tab::Sintomas => sintomas::render_sintomas(ui, self, &pal, tiempo),
                                Tab::Insights => insights::render_insights(ui, self, &pal, tiempo),
                                Tab::Ajustes => ajustes::render_ajustes(ui, self, &pal, tiempo),
                            });
                    });

                // Oculta el dock mientras el teclado está activo para despejar la pantalla
                if !teclado_activo {
                    render_dock(ui, self, &pal, tiempo);
                }
            });

        render_modal_recorte(ctx, self, &pal, tiempo);
        if !self.onboarding_activo {
            render_modal_reset(ctx, self, &pal, tiempo);
        }

        render_splash(ctx, self, &pal, tiempo);
        render_toast(ctx, self, &pal, tiempo);

        self.solicitar_repintado(ctx);
    }
}

#[cfg(target_os = "android")]
#[no_mangle]
fn android_main(app: android_activity::AndroidApp) {
    use eframe::Renderer;
    use winit::platform::android::EventLoopBuilderExtAndroid;

    android_logger::init_once(
        android_logger::Config::default().with_max_level(log::LevelFilter::Info),
    );
    storage::registrar_android_app(&app);

    let options = eframe::NativeOptions {
        renderer: Renderer::Glow,
        event_loop_builder: Some(Box::new(move |builder| {
            builder.with_android_app(app);
        })),
        ..Default::default()
    };

    let _ = eframe::run_native(
        "Luna Glass",
        options,
        Box::new(|cc| {
            inicializar_fuentes(&cc.egui_ctx);
            Ok(Box::new(LunaGlassApp::nuevo(
                cc.egui_ctx.input(|i| i.time),
            )))
        }),
    );
}
