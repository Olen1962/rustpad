#![forbid(unsafe_code)]

use eframe::egui;
use rustpad::ModoTema;

use crate::config::Textos;
use crate::estilo::{self, cor32};

/// Ação interrompida que aguarda decisão sobre alterações não guardadas.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pendente {
    Sair,
    Novo,
    Abrir,
    Fechar,
}

/// Resposta do utilizador ao aviso de alterações não guardadas.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RespostaAviso {
    Guardar,
    Descartar,
    Cancelar,
}

/// Resposta do utilizador ao aviso de ficheiro alterado externamente.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RespostaExterno {
    Recarregar,
    Ignorar,
}

#[derive(Default)]
pub struct Avisos {
    pub pendente: Option<Pendente>,
    pub externo: bool,
}

impl Avisos {
    /// Desenha o diálogo de alterações não guardadas e devolve a resposta.
    pub fn desenhar_pendente(
        &mut self,
        ctx: &egui::Context,
        modo_tema: ModoTema,
        t: &Textos,
    ) -> Option<RespostaAviso> {
        self.pendente?;
        let tema = estilo::resolver_tema(modo_tema);
        let mut resposta: Option<RespostaAviso> = None;
        let mut cancelar = ctx.input(|i| i.key_pressed(egui::Key::Escape));

        egui::Window::new(t.dialogo_aviso_titulo)
            .id(egui::Id::new("dialogo_aviso_rustpad"))
            .title_bar(false)
            .collapsible(false)
            .movable(true)
            .resizable(true)
            .default_size(egui::vec2(400.0_f32, 0.0_f32))
            .min_width(340.0_f32)
            .frame(estilo::frame_dialogo(&tema))
            .show(ctx, |ui| {
                ui.set_min_width(400.0_f32);
                if estilo::cabecalho_dialogo(
                    ui,
                    estilo::IconeCabecalho::Aviso,
                    t.dialogo_aviso_titulo,
                    &tema,
                ) {
                    cancelar = true;
                }

                estilo::corpo_dialogo().show(ui, |ui| {
                    estilo::cartao_grupo(&tema).show(ui, |ui| {
                        ui.set_min_width(344.0_f32);
                        ui.label(
                            egui::RichText::new(t.aviso_nao_guardado)
                                .color(cor32(tema.texto_principal)),
                        );
                    });
                });

                let rodape = estilo::frame_rodape_dialogo(&tema).show(ui, |ui| {
                    ui.set_min_width(ui.available_width());
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.add(estilo::botao_primario(t.guardar, &tema)).clicked() {
                            resposta = Some(RespostaAviso::Guardar);
                        }
                        if ui.button(t.descartar).clicked() {
                            resposta = Some(RespostaAviso::Descartar);
                        }
                        if ui.button(t.cancelar).clicked() {
                            cancelar = true;
                        }
                    });
                });
                estilo::linha_separadora_topo(ui, rodape.response.rect, &tema);
            });

        if cancelar {
            resposta = Some(RespostaAviso::Cancelar);
        }
        if resposta.is_some() {
            self.pendente = None;
        }
        resposta
    }

    /// Desenha o diálogo de ficheiro alterado externamente e devolve a resposta.
    pub fn desenhar_externo(
        &mut self,
        ctx: &egui::Context,
        modo_tema: ModoTema,
        t: &Textos,
    ) -> Option<RespostaExterno> {
        if !self.externo {
            return None;
        }
        let tema = estilo::resolver_tema(modo_tema);
        let mut resposta: Option<RespostaExterno> = None;

        egui::Window::new(t.dialogo_externo_titulo)
            .id(egui::Id::new("dialogo_externo_rustpad"))
            .title_bar(false)
            .collapsible(false)
            .movable(true)
            .resizable(true)
            .default_size(egui::vec2(400.0_f32, 0.0_f32))
            .min_width(340.0_f32)
            .frame(estilo::frame_dialogo(&tema))
            .show(ctx, |ui| {
                ui.set_min_width(400.0_f32);
                if estilo::cabecalho_dialogo(
                    ui,
                    estilo::IconeCabecalho::Aviso,
                    t.dialogo_externo_titulo,
                    &tema,
                ) {
                    resposta = Some(RespostaExterno::Ignorar);
                }

                estilo::corpo_dialogo().show(ui, |ui| {
                    estilo::cartao_grupo(&tema).show(ui, |ui| {
                        ui.set_min_width(344.0_f32);
                        ui.label(
                            egui::RichText::new(t.aviso_externo).color(cor32(tema.texto_principal)),
                        );
                    });
                });

                let rodape = estilo::frame_rodape_dialogo(&tema).show(ui, |ui| {
                    ui.set_min_width(ui.available_width());
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui
                            .add(estilo::botao_primario(t.recarregar, &tema))
                            .clicked()
                        {
                            resposta = Some(RespostaExterno::Recarregar);
                        }
                        if ui.button(t.ignorar).clicked() {
                            resposta = Some(RespostaExterno::Ignorar);
                        }
                    });
                });
                estilo::linha_separadora_topo(ui, rodape.response.rect, &tema);
            });

        if resposta.is_some() {
            self.externo = false;
        }
        resposta
    }
}
