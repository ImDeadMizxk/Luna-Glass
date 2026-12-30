mod android_media;
mod data;
mod models;
mod state;
mod sync;
mod theme;
mod ui;

use crate::models::Tab;
use crate::state::LunaGlassApp;
use crate::theme::{aplicar_tipografia, pintar_fondo_glass, Paleta};
use crate::ui::components::dock::render_dock;
use crate::ui::components::modals::{render_modal_recorte, render_modal_reset};
use crate::ui::components::overlays::{render_onboarding, render_splash, render_toast};
use crate::ui::screens::{ajustes, calendario, inicio, insights, sintomas};
use egui::{CentralPanel, Context, Frame, Margin, ScrollArea};

impl eframe::App for LunaGlassApp {
    fn update(&mut self, ctx: &Context, _frame: &mut eframe::Frame) {
        let tiempo = ctx.input(|i| i.time);
        self.procesar_autoguardado(tiempo);

        aplicar_tipografia(ctx, self.data.ajustes.fuente, self.data.ajustes.escala_texto);
        let pal = Paleta::construir(
            self.data.ajustes.modo_fondo,
            self.data.ajustes.tema_acento,
            self.data.ajustes.contraste,
        );

        let margin_x = self.data.ajustes.margen_horizontal.clamp(10.0, 28.0);

        CentralPanel::default()
            .frame(Frame::none())
            .show(ctx, |ui| {
                pintar_fondo_glass(ui, &pal, tiempo, self.data.ajustes.fondo_animado);

                // Scroll independiente por pestaña
                ScrollArea::vertical()
                    .id_source(("main_scroll", self.tab as u8))
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        Frame::none()
                            .inner_margin(Margin {
                                left: margin_x,
                                right: margin_x,
                                top: 28.0,
                                bottom: 108.0,
                            })
                            .show(ui, |ui| {
                                match self.tab {
                                    Tab::Inicio => inicio::render_inicio(ui, self, &pal, tiempo),
                                    Tab::Calendario => {
                                        calendario::render_calendario(ui, self, &pal, tiempo)
                                    }
                                    Tab::Sintomas => {
                                        sintomas::render_sintomas(ui, self, &pal, tiempo)
                                    }
                                    Tab::Insights => {
                                        insights::render_insights(ui, self, &pal, tiempo)
                                    }
                                    Tab::Ajustes => ajustes::render_ajustes(ui, self, &pal, tiempo),
                                }
                            });
                    });

                // Barra inferior flotante
                if !self.onboarding_activo {
                    render_dock(ui, self, &pal, tiempo);
                }
            });

        // Capas superiores en orden exacto
        render_onboarding(ctx, self, &pal, tiempo);
        render_modal_recorte(ctx, self, &pal, tiempo);
        render_modal_reset(ctx, self, &pal, tiempo);
        render_splash(ctx, self, &pal, tiempo);
        render_toast(ctx, self, &pal, tiempo);

        self.solicitar_repintado(ctx);
    }
}

#[cfg(target_os = "android")]
#[no_mangle]
fn android_main(app: android_activity::AndroidApp) {
    use eframe::Renderer;
    android_logger::init_once(
        android_logger::Config::default().with_max_level(log::LevelFilter::Info),
    );
    android_media::registrar_android_app(&app);

    let options = eframe::NativeOptions {
        android_app: Some(app),
        renderer: Renderer::Glow,
        ..Default::default()
    };

    let _ = eframe::run_native(
        "Luna Glass",
        options,
        Box::new(|cc| Ok(Box::new(LunaGlassApp::nuevo(cc.egui_ctx.input(|i| i.time))))),
    );
}
