#![forbid(unsafe_code)]

use eframe::egui;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use crate::arvore::ArvoreFicheiros;
use crate::avisos::{Avisos, Pendente, RespostaAviso, RespostaExterno};
use crate::barra::{self, IconCache};
use crate::config::{Config, Textos};
use crate::editar::{AcaoEditar, Historico};
use crate::estilo::{self, cor32};
use crate::ficheiro::{AcaoFicheiro, EstadoFicheiro};
use crate::preferencias::JanelaPreferencias;
use crate::procura::Procura;
use crate::ver;

pub struct Editor {
    config: Config,
    texto: String,
    ficheiro: EstadoFicheiro,
    historico: Historico,
    procura: Procura,
    preferencias: JanelaPreferencias,
    avisos: Avisos,
    arvore: ArvoreFicheiros,
    icones: IconCache,
    sair: bool,
    caminho_anterior: Option<std::path::PathBuf>,
    recente_pendente: Option<std::path::PathBuf>,
    pendente_apos_guardar: Option<Pendente>,
    ultimo_autosave: Instant,
    ultima_verificacao_externa: Instant,
}

impl Editor {
    pub fn novo(config: Config) -> Self {
        Self {
            config,
            texto: String::new(),
            ficheiro: EstadoFicheiro::default(),
            historico: Historico::default(),
            procura: Procura::default(),
            preferencias: JanelaPreferencias::default(),
            avisos: Avisos::default(),
            arvore: ArvoreFicheiros::default(),
            icones: IconCache::default(),
            sair: false,
            caminho_anterior: None,
            recente_pendente: None,
            pendente_apos_guardar: None,
            ultimo_autosave: Instant::now(),
            ultima_verificacao_externa: Instant::now(),
        }
    }

    /// Intercepta o pedido de fecho do gestor de janelas (botão ✕)
    /// quando há alterações não guardadas.
    fn processar_fecho_janela(&mut self, ctx: &egui::Context) {
        let fecho_pedida = ctx.input(|i| i.viewport().close_requested());
        if fecho_pedida && self.ficheiro.modificado && self.avisos.pendente.is_none() {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            self.avisos.pendente = Some(Pendente::Sair);
        }
    }

    fn processar_atalhos(&mut self, ctx: &egui::Context) {
        let (novo, abrir, guardar, procura, prefs, desfazer, refazer, sair) = ctx.input(|i| {
            let cmd = i.modifiers.command || i.modifiers.ctrl;
            (
                cmd && i.key_pressed(egui::Key::N),
                cmd && i.key_pressed(egui::Key::O),
                cmd && i.key_pressed(egui::Key::S),
                cmd && i.key_pressed(egui::Key::F),
                cmd && i.key_pressed(egui::Key::Comma),
                cmd && i.key_pressed(egui::Key::Z),
                cmd && i.key_pressed(egui::Key::Y),
                cmd && i.key_pressed(egui::Key::Q),
            )
        });

        if novo {
            self.pedir_novo();
        }
        if abrir {
            self.pedir_abrir();
        }
        if guardar {
            self.ficheiro
                .executar(AcaoFicheiro::Guardar, &mut self.texto);
        }
        if procura {
            self.procura.aberta = !self.procura.aberta;
        }
        if prefs {
            self.preferencias.aberta = !self.preferencias.aberta;
        }
        if desfazer {
            self.historico
                .executar(AcaoEditar::Desfazer, &mut self.texto);
        }
        if refazer {
            self.historico
                .executar(AcaoEditar::Refazer, &mut self.texto);
        }
        if sair {
            self.pedir_sair();
        }
    }

    /// Abre um caminho, pedindo confirmação se houver alterações não guardadas.
    fn abrir_caminho_seguro(&mut self, path: PathBuf) {
        if self.ficheiro.modificado {
            self.avisos.pendente = Some(Pendente::Abrir);
            self.recente_pendente = Some(path);
        } else {
            self.ficheiro.abrir_caminho(&path, &mut self.texto);
            self.historico.limpar(&self.texto);
        }
    }

    fn pedir_novo(&mut self) {
        if self.ficheiro.modificado {
            self.avisos.pendente = Some(Pendente::Novo);
        } else {
            self.executar_novo();
        }
    }

    fn pedir_abrir(&mut self) {
        if self.ficheiro.modificado {
            self.avisos.pendente = Some(Pendente::Abrir);
        } else {
            self.ficheiro
                .executar(AcaoFicheiro::PedirAbrir, &mut self.texto);
        }
    }

    fn pedir_sair(&mut self) {
        if self.ficheiro.modificado {
            self.avisos.pendente = Some(Pendente::Sair);
        } else {
            self.sair = true;
        }
    }

    fn executar_novo(&mut self) {
        self.ficheiro.executar(AcaoFicheiro::Novo, &mut self.texto);
        self.historico.limpar(&self.texto);
    }

    fn fechar_documento(&mut self) {
        self.ficheiro.executar(AcaoFicheiro::Novo, &mut self.texto);
        self.historico.limpar(&self.texto);
    }

    /// Executa a ação interrompida depois de resolver as alterações pendentes.
    fn concluir_pendente(&mut self, pendente: Pendente) {
        match pendente {
            Pendente::Novo => self.executar_novo(),
            Pendente::Abrir => {
                if let Some(path) = self.recente_pendente.take() {
                    self.ficheiro.abrir_caminho(&path, &mut self.texto);
                    self.historico.limpar(&self.texto);
                } else {
                    self.ficheiro
                        .executar(AcaoFicheiro::PedirAbrir, &mut self.texto);
                }
            }
            Pendente::Fechar => self.fechar_documento(),
            Pendente::Sair => self.sair = true,
        }
    }

    fn responder_aviso(&mut self, resposta: RespostaAviso) {
        let Some(pendente) = self.avisos.pendente else {
            return;
        };
        match resposta {
            RespostaAviso::Cancelar => {}
            RespostaAviso::Descartar => {
                self.ficheiro.modificado = false;
                self.concluir_pendente(pendente);
            }
            RespostaAviso::Guardar => {
                if self.ficheiro.caminho.is_some() {
                    self.ficheiro.guardar_se_possivel(&self.texto);
                    if !self.ficheiro.modificado {
                        self.concluir_pendente(pendente);
                    } else {
                        self.avisos.pendente = Some(pendente);
                    }
                } else {
                    self.pendente_apos_guardar = Some(pendente);
                    self.ficheiro
                        .executar(AcaoFicheiro::PedirGuardarComo, &mut self.texto);
                }
            }
        }
    }

    fn responder_externo(&mut self, resposta: RespostaExterno) {
        match resposta {
            RespostaExterno::Recarregar => {
                let caminho = self.ficheiro.caminho.clone();
                if let Some(path) = caminho {
                    self.ficheiro.abrir_caminho(&path, &mut self.texto);
                    self.historico.limpar(&self.texto);
                }
            }
            RespostaExterno::Ignorar => {
                self.ficheiro.ignorar_externo();
            }
        }
    }

    /// Regista novos caminhos na lista de ficheiros recentes.
    fn acompanhar_caminho(&mut self) {
        if self.ficheiro.caminho != self.caminho_anterior {
            if let Some(ref path) = self.ficheiro.caminho {
                self.config.registar_ficheiro_recente(path);
                let _ = self.config.guardar();
            }
            self.caminho_anterior = self.ficheiro.caminho.clone();
        }
    }

    /// Guarda automaticamente quando o intervalo expira.
    /// Fica suspenso enquanto houver avisos à espera de resposta,
    /// para não sobrescrever o ficheiro sem decisão do utilizador.
    fn processar_autosave(&mut self) {
        if !self.config.guardar_automatico
            || !self.ficheiro.modificado
            || self.ficheiro.caminho.is_none()
            || self.avisos.pendente.is_some()
            || self.avisos.externo
        {
            return;
        }
        let intervalo = Duration::from_secs(u64::from(self.config.autosave_segundos));
        if self.ultimo_autosave.elapsed() >= intervalo {
            self.ficheiro.guardar_se_possivel(&self.texto);
            self.ultimo_autosave = Instant::now();
        }
    }

    /// Deteta alterações externas ao ficheiro (verificação por segundo).
    fn verificar_externo(&mut self, ctx: &egui::Context) {
        let Some(ref _caminho) = self.ficheiro.caminho else {
            return;
        };
        ctx.request_repaint_after(Duration::from_secs(1));
        if self.avisos.externo || self.avisos.pendente.is_some() {
            return;
        }
        if self.ultima_verificacao_externa.elapsed() < Duration::from_secs(1) {
            return;
        }
        self.ultima_verificacao_externa = Instant::now();
        if self.ficheiro.verificar_externo() {
            self.avisos.externo = true;
        }
    }
}

impl eframe::App for Editor {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.processar_fecho_janela(ctx);
        self.processar_atalhos(ctx);

        let tela = ctx.screen_rect();
        if !tela.is_positive() || tela.width() < 40.0_f32 || tela.height() < 40.0_f32 {
            egui::CentralPanel::default().show(ctx, |_| {});
            ctx.request_repaint();
            return;
        }

        let t = Textos::de(self.config.idioma);
        let titulo = self.ficheiro.titulo_janela(t.sem_nome);
        ctx.send_viewport_cmd(egui::ViewportCommand::Title(titulo.clone()));

        let res = barra::desenhar(ctx, &mut self.icones, &titulo, &mut self.config);
        if res.sair {
            self.pedir_sair();
        }
        if res.fechar_documento {
            if self.ficheiro.modificado {
                self.avisos.pendente = Some(Pendente::Fechar);
            } else {
                self.fechar_documento();
            }
        }
        if res.alternar_procura {
            self.procura.aberta = !self.procura.aberta;
        }
        if res.abrir_preferencias {
            self.preferencias.aberta = true;
        }
        if let Some(indice) = res.recente
            && let Some(path) = self
                .config
                .ficheiros_recentes
                .get(indice)
                .cloned()
                .map(std::path::PathBuf::from)
        {
            self.abrir_caminho_seguro(path);
        }
        if res.limpar_recentes {
            self.config.limpar_ficheiros_recentes();
            let _ = self.config.guardar();
        }

        match res.ficheiro {
            AcaoFicheiro::Novo => self.pedir_novo(),
            AcaoFicheiro::PedirAbrir => self.pedir_abrir(),
            outro => self.ficheiro.executar(outro, &mut self.texto),
        }

        if self.historico.executar(res.editar, &mut self.texto) {
            self.ficheiro.modificado = true;
        }

        if ver::aplicar_acao(res.ver, &mut self.config) {
            estilo::aplicar_fontes(ctx, &self.config);
        }

        if let Some(resposta) = self
            .avisos
            .desenhar_pendente(ctx, self.config.modo_tema, &t)
        {
            self.responder_aviso(resposta);
        }

        self.verificar_externo(ctx);
        if let Some(resposta) = self.avisos.desenhar_externo(ctx, self.config.modo_tema, &t) {
            self.responder_externo(resposta);
        }

        self.acompanhar_caminho();
        self.processar_autosave();

        if self.sair {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            return;
        }

        let tema = estilo::resolver_tema(self.config.modo_tema);

        if self.config.mostrar_arvore {
            let pasta_atual = self
                .ficheiro
                .caminho
                .as_ref()
                .and_then(|c| c.parent())
                .map(std::path::Path::to_path_buf);
            if let Some(escolhido) = self.arvore.desenhar(ctx, pasta_atual.as_deref(), &tema, &t) {
                self.abrir_caminho_seguro(escolhido);
            }
        }

        if self.config.barra_estado {
            egui::TopBottomPanel::bottom("barra_estado")
                .frame(egui::Frame {
                    inner_margin: egui::Margin::symmetric(12.0_f32, 5.0_f32),
                    outer_margin: egui::Margin::ZERO,
                    rounding: egui::Rounding::ZERO,
                    shadow: egui::epaint::Shadow::NONE,
                    fill: cor32(tema.fundo_janela),
                    stroke: egui::Stroke::new(1.0_f32, cor32(tema.separador)),
                })
                .show(ctx, |ui| {
                    ui.horizontal(|ui| {
                        let linhas = self.texto.lines().count().max(1);
                        ui.label(
                            egui::RichText::new(format!(
                                "{linhas} \u{b7} {} car. \u{b7} Tab {} \u{b7} {}",
                                self.texto.chars().count(),
                                self.config.largura_tab,
                                self.ficheiro.codificacao.nome()
                            ))
                            .small()
                            .color(cor32(tema.texto_secundario)),
                        );
                        if ui.available_width() > 20.0_f32 {
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    ui.label(
                                        egui::RichText::new(format!(
                                            "{} \u{b7} {:?}",
                                            self.config.idioma.nome(),
                                            tema.modo
                                        ))
                                        .small()
                                        .color(cor32(tema.destaque)),
                                    );
                                },
                            );
                        }
                    });
                });
        }

        let quebra_linha = self.config.quebra_linha;
        let cor_texto = cor32(tema.texto_principal);

        egui::CentralPanel::default()
            .frame(egui::Frame {
                inner_margin: egui::Margin::same(0.0_f32),
                outer_margin: egui::Margin::ZERO,
                rounding: egui::Rounding::ZERO,
                shadow: egui::epaint::Shadow::NONE,
                fill: cor32(tema.fundo_texto),
                stroke: egui::Stroke::NONE,
            })
            .show(ctx, |ui| {
                let largura_painel = ui.available_width().max(40.0_f32);
                let altura_painel = ui.available_height().max(40.0_f32);
                let scroll = if quebra_linha {
                    egui::ScrollArea::vertical().auto_shrink([false, false])
                } else {
                    egui::ScrollArea::both().auto_shrink([false, false])
                };
                scroll.show(ui, |ui| {
                    ui.horizontal_top(|ui| {
                        let mut largura_editor = largura_painel;
                        if self.config.numeros_linha {
                            let total = self.texto.split('\n').count().max(1);
                            let mut coluna = String::new();
                            for idx in 1..=total {
                                coluna.push_str(&format!("{idx:>4}\n"));
                            }
                            let resp_num = ui.add(
                                egui::Label::new(
                                    egui::RichText::new(coluna)
                                        .monospace()
                                        .color(cor32(tema.texto_desativado)),
                                )
                                .selectable(false),
                            );
                            largura_editor = (largura_painel
                                - resp_num.rect.width()
                                - ui.spacing().item_spacing.x)
                                .max(40.0_f32);
                        }

                        let mut layouter = |ui: &egui::Ui, texto_buf: &str, wrap_width: f32| {
                            let fonte = egui::TextStyle::Monospace.resolve(ui.style());
                            let limite = if quebra_linha {
                                wrap_width.max(40.0_f32)
                            } else {
                                f32::INFINITY
                            };
                            let job = egui::text::LayoutJob::simple(
                                texto_buf.to_owned(),
                                fonte,
                                cor_texto,
                                limite,
                            );
                            ui.ctx().fonts(|f| f.layout_job(job))
                        };

                        let resp = ui.add(
                            egui::TextEdit::multiline(&mut self.texto)
                                .font(egui::TextStyle::Monospace)
                                .desired_width(largura_editor)
                                .min_size(egui::vec2(largura_editor, altura_painel))
                                .layouter(&mut layouter)
                                .frame(false),
                        );

                        if resp.changed() {
                            self.ficheiro.modificado = true;
                            self.historico.registar(&self.texto);
                            self.ultimo_autosave = Instant::now();
                        }
                    });
                });
            });

        if self
            .procura
            .desenhar(ctx, &mut self.texto, self.config.modo_tema, &t)
        {
            self.ficheiro.modificado = true;
            self.historico.registar(&self.texto);
        }

        self.ficheiro
            .desenhar_dialogos(ctx, &mut self.texto, self.config.modo_tema, &t);
        if self.preferencias.desenhar(ctx, &mut self.config) {
            self.icones.invalidar();
        }

        if let Some(pendente) = self.pendente_apos_guardar
            && self.ficheiro.caminho.is_some()
            && !self.ficheiro.modificado
        {
            self.pendente_apos_guardar = None;
            self.concluir_pendente(pendente);
        }
    }
}
