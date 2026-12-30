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
use egui::{CentralPanel, Context, Frame, Id, Margin, ScrollArea};

#[derive(Clone, Copy, Default)]
struct ScrollKbState {
    prev_kb: bool,
    prev_visual_kb: bool,
    max_screen_h: f32,
    last_screen_w: f32,
    saved_offset: f32,
    restore_target: f32,
    restore_frames: u8,
    last_scope: u8,
}

impl eframe::App for LunaGlassApp {
    fn update(&mut self, ctx: &Context, _frame: &mut eframe::Frame) {
        let tiempo = ctx.input(|i| i.time);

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
        let screen = ctx.screen_rect();
        let scope: u8 = if self.onboarding_activo {
            255
        } else {
            self.tab as u8
        };

        let kb_key = Id::new("scroll_kb_state");
        let mut kb_state: ScrollKbState = ctx
            .data(|d| d.get_temp(kb_key))
            .unwrap_or(ScrollKbState {
                max_screen_h: screen.height(),
                last_screen_w: screen.width(),
                last_scope: scope,
                ..Default::default()
            });

        if (screen.width() - kb_state.last_screen_w).abs() > 20.0_f32 {
            kb_state.max_screen_h = screen.height();
            kb_state.last_screen_w = screen.width();
            kb_state.prev_visual_kb = false;
            kb_state.restore_frames = 0;
        } else {
            kb_state.max_screen_h = kb_state.max_screen_h.max(screen.height());
        }

        if kb_state.last_scope != scope {
            kb_state.last_scope = scope;
            kb_state.saved_offset = 0.0_f32;
            kb_state.restore_frames = 0;
            kb_state.prev_kb = false;
            kb_state.prev_visual_kb = false;
        }

        let visual_kb = screen.height() < (kb_state.max_screen_h - 120.0_f32);
        let mut teclado_activo = ctx.wants_keyboard_input();

        if kb_state.prev_visual_kb && !visual_kb && teclado_activo {
            ctx.memory_mut(|m| {
                if let Some(id) = m.focused() {
                    m.surrender_focus(id);
                }
            });
            teclado_activo = false;
        }

        if kb_state.prev_kb && !teclado_activo {
            kb_state.restore_target = kb_state.saved_offset.max(0.0_f32);
            kb_state.restore_frames = 5;
            ctx.data_mut(|d| d.insert_temp(Id::new("ultimo_campo_enfocado"), None::<Id>));
        }

        if teclado_activo || (kb_state.restore_frames < 4 && ctx.input(|i| i.pointer.any_down())) {
            kb_state.restore_frames = 0;
        }

        let restore_y = if kb_state.restore_frames > 0 {
            kb_state.restore_frames -= 1;
            ctx.request_repaint();
            Some(kb_state.restore_target)
        } else {
            None
        };

        ctx.data_mut(|d| d.insert_temp(Id::new("kb_visual_activo"), visual_kb));

        CentralPanel::default()
            .frame(Frame::none())
            .show(ctx, |ui| {
                pintar_fondo_glass(ui, &pal, tiempo, self.data.ajustes.fondo_animado);

                if self.onboarding_activo {
                    let onb_bottom = if teclado_activo {
                        if visual_kb {
                            20.0_f32
                        } else {
                            340.0_f32
                        }
                    } else {
                        84.0_f32
                    };
                    let mut sa = ScrollArea::vertical()
                        .id_salt("onboarding_main_scroll")
                        .auto_shrink([false, false]);
                    if let Some(target_y) = restore_y {
                        sa = sa.vertical_scroll_offset(target_y);
                    }
                    let out = sa.show(ui, |ui| {
                        Frame::none()
                            .inner_margin(Margin {
                                left: 16.0_f32,
                                right: 16.0_f32,
                                top: if teclado_activo { 16.0_f32 } else { 40.0_f32 },
                                bottom: onb_bottom,
                            })
                            .show(ui, |ui| {
                                render_onboarding_inline(ui, self, &pal, tiempo);
                            });
                    });
                    if !teclado_activo && restore_y.is_none() {
                        kb_state.saved_offset = out.state.offset.y.max(0.0_f32);
                    }
                    return;
                }

                let dt_tab = ((tiempo - self.tab_cambio) / 0.18).clamp(0.0, 1.0) as f32;
                let slide_offset = (1.0_f32 - dt_tab) * 10.0_f32;
                let main_bottom = if teclado_activo {
                    if visual_kb {
                        18.0_f32
                    } else {
                        340.0_f32
                    }
                } else {
                    184.0_f32
                };

                let mut sa = ScrollArea::vertical()
                    .id_salt(("main_scroll", self.tab as u8))
                    .auto_shrink([false, false]);
                if let Some(target_y) = restore_y {
                    sa = sa.vertical_scroll_offset(target_y);
                }
                let out = sa.show(ui, |ui| {
                    Frame::none()
                        .inner_margin(Margin {
                            left: margin_x,
                            right: margin_x,
                            top: 36.0_f32 + slide_offset,
                            bottom: main_bottom,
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
                if !teclado_activo && restore_y.is_none() {
                    kb_state.saved_offset = out.state.offset.y.max(0.0_f32);
                }

                if !teclado_activo {
                    render_dock(ui, self, &pal, tiempo);
                }
            });

        kb_state.prev_kb = teclado_activo;
        kb_state.prev_visual_kb = visual_kb;
        ctx.data_mut(|d| d.insert_temp(kb_key, kb_state));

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
