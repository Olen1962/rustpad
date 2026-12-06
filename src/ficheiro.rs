#![forbid(unsafe_code)]

use eframe::egui;
use rustpad::ModoTema;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use crate::arvore::ArvoreFicheiros;
use crate::config::Textos;
use crate::estilo::{self, cor32};

/// Codificação detetada do ficheiro aberto.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Codificacao {
    Utf8,
    Latin1,
}

impl Codificacao {
    pub fn nome(self) -> &'static str {
        match self {
            Self::Utf8 => "UTF-8",
            Self::Latin1 => "Latin-1",
        }
    }

    /// Converte bytes em texto, detetando a codificação.
    fn decodificar(bytes: &[u8]) -> (Codificacao, String) {
        match String::from_utf8(bytes.to_vec()) {
            Ok(texto) => (Self::Utf8, texto),
            Err(_) => (Self::Latin1, bytes.iter().map(|&b| b as char).collect()),
        }
    }

    /// Codifica o texto de volta para os bytes do ficheiro.
    /// Em Latin-1, carateres fora do intervalo são substituídos por `?`.
    fn codificar(&self, texto: &str) -> Vec<u8> {
        match self {
            Self::Utf8 => texto.as_bytes().to_vec(),
            Self::Latin1 => texto
                .chars()
                .map(|c| if (c as u32) <= 0xFF { c as u8 } else { b'?' })
                .collect(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AcaoFicheiro {
    Nenhuma,
    Novo,
    PedirAbrir,
    Guardar,
    PedirGuardarComo,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ModoDialogo {
    Abrir,
    GuardarComo,
}

#[derive(Clone)]
struct EntradaDialogo {
    nome: String,
    caminho: PathBuf,
    pasta: bool,
}

fn pasta_inicial() -> PathBuf {
    std::env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."))
}

pub struct EstadoFicheiro {
    pub caminho: Option<PathBuf>,
    pub modificado: bool,
    pub erro: Option<String>,
    pub codificacao: Codificacao,
    pub externo_alterado: bool,
    mtime: Option<SystemTime>,
    dialogo: Option<ModoDialogo>,
    entrada_caminho: String,
    pasta: PathBuf,
    pasta_entrada: String,
    nome_ficheiro: String,
    entradas: Vec<EntradaDialogo>,
    arvore: ArvoreFicheiros,
    instantaneo: Option<String>,
}

impl Default for EstadoFicheiro {
    fn default() -> Self {
        Self {
            caminho: None,
            modificado: false,
            erro: None,
            codificacao: Codificacao::Utf8,
            externo_alterado: false,
            mtime: None,
            dialogo: None,
            entrada_caminho: String::new(),
            pasta: pasta_inicial(),
            pasta_entrada: String::new(),
            nome_ficheiro: String::new(),
            entradas: Vec::new(),
            arvore: ArvoreFicheiros::default(),
            instantaneo: None,
        }
    }
}

impl EstadoFicheiro {
    pub fn titulo_janela(&self, sem_nome: &str) -> String {
        let nome = self
            .caminho
            .as_ref()
            .and_then(|c| c.file_name())
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| sem_nome.to_owned());
        if self.modificado {
            format!("*{nome} — RustPad")
        } else {
            format!("{nome} — RustPad")
        }
    }

    pub fn executar(&mut self, acao: AcaoFicheiro, texto: &mut String) {
        match acao {
            AcaoFicheiro::Nenhuma => {}
            AcaoFicheiro::Novo => {
                texto.clear();
                self.caminho = None;
                self.modificado = false;
                self.erro = None;
                self.codificacao = Codificacao::Utf8;
                self.mtime = None;
                self.externo_alterado = false;
                self.instantaneo = None;
            }
            AcaoFicheiro::PedirAbrir => {
                let inicial = self
                    .caminho
                    .as_ref()
                    .and_then(|p| p.parent())
                    .map(Path::to_path_buf)
                    .unwrap_or_else(pasta_inicial);
                self.entrada_caminho = self
                    .caminho
                    .as_ref()
                    .map(|p| p.display().to_string())
                    .unwrap_or_default();
                self.entrar_pasta(&inicial);
                self.dialogo = Some(ModoDialogo::Abrir);
            }
            AcaoFicheiro::Guardar => {
                if let Some(ref path) = self.caminho.clone() {
                    self.gravar(path, texto);
                } else {
                    self.dialogo = Some(ModoDialogo::GuardarComo);
                }
            }
            AcaoFicheiro::PedirGuardarComo => {
                let inicial = self
                    .caminho
                    .as_ref()
                    .and_then(|p| p.parent())
                    .map(Path::to_path_buf)
                    .unwrap_or_else(pasta_inicial);
                self.entrada_caminho = self
                    .caminho
                    .as_ref()
                    .map(|p| p.display().to_string())
                    .unwrap_or_else(|| String::from("sem_nome.txt"));
                self.nome_ficheiro = self
                    .caminho
                    .as_ref()
                    .and_then(|p| p.file_name())
                    .map(|n| n.to_string_lossy().into_owned())
                    .unwrap_or_else(|| String::from("sem_nome.txt"));
                self.entrar_pasta(&inicial);
                self.dialogo = Some(ModoDialogo::GuardarComo);
            }
        }
    }

    pub fn guardar_se_possivel(&mut self, texto: &str) {
        if self.modificado
            && let Some(path) = self.caminho.clone()
        {
            self.gravar(&path, texto);
        }
    }

    /// Abre diretamente um caminho (usado pelos ficheiros recentes).
    pub fn abrir_caminho(&mut self, path: &PathBuf, texto: &mut String) {
        self.ler(path, texto);
    }

    /// Entra numa pasta do diálogo de ficheiros e recarrega a listagem.
    fn entrar_pasta(&mut self, pasta: &Path) {
        self.pasta = pasta.to_path_buf();
        self.pasta_entrada = self.pasta.display().to_string();
        self.recarregar_entradas();
    }

    /// Lista a pasta atual: subpastas e ficheiros, pastas primeiro, sem ocultos.
    fn recarregar_entradas(&mut self) {
        let mut v: Vec<EntradaDialogo> = Vec::new();
        if let Ok(leituras) = fs::read_dir(&self.pasta) {
            for leitura in leituras.flatten() {
                let caminho = leitura.path();
                let Some(nome) = caminho.file_name().and_then(|n| n.to_str()) else {
                    continue;
                };
                if nome.starts_with('.') {
                    continue;
                }
                let pasta = caminho.is_dir();
                v.push(EntradaDialogo {
                    nome: nome.to_owned(),
                    caminho,
                    pasta,
                });
            }
            v.sort_by(|a, b| {
                b.pasta
                    .cmp(&a.pasta)
                    .then_with(|| a.nome.to_lowercase().cmp(&b.nome.to_lowercase()))
            });
        }
        self.entradas = v;
    }

    /// Indica se o texto atual difere do último conteúdo lido/gravado.
    /// Sem ficheiro associado, considera-se modificado sempre que houver texto.
    pub fn esta_modificado(&self, texto: &str) -> bool {
        match &self.instantaneo {
            Some(base) => base != texto,
            None => !texto.is_empty(),
        }
    }

    /// Verifica se o ficheiro foi alterado externamente (comparando mtime).
    /// Devolve `true` se o diálogo de alteração externa deve ser mostrado.
    pub fn verificar_externo(&mut self) -> bool {
        if self.caminho.is_none() || self.externo_alterado {
            return false;
        }
        let Some(ref path) = self.caminho else {
            return false;
        };
        let atual = fs::metadata(path).ok().and_then(|m| m.modified().ok());
        if atual.is_some() && atual != self.mtime {
            self.externo_alterado = true;
            return true;
        }
        false
    }

    /// Ignora a alteração externa detetada: atualiza o mtime de referência.
    pub fn ignorar_externo(&mut self) {
        if let Some(ref path) = self.caminho {
            self.mtime = fs::metadata(path).ok().and_then(|m| m.modified().ok());
        }
        self.externo_alterado = false;
    }

    pub fn desenhar_dialogos(
        &mut self,
        ctx: &egui::Context,
        texto: &mut String,
        modo_tema: ModoTema,
        t: &Textos,
    ) {
        let tema = estilo::resolver_tema(modo_tema);

        if let Some(modo) = self.dialogo {
            let titulo = match modo {
                ModoDialogo::Abrir => t.dialogo_abrir_titulo,
                ModoDialogo::GuardarComo => t.dialogo_guardar_titulo,
            };
            let mut confirmar = false;
            let mut cancelar = ctx.input(|i| i.key_pressed(egui::Key::Escape));

            egui::Window::new(titulo)
                .id(egui::Id::new("dialogo_ficheiro_rustpad"))
                .title_bar(false)
                .collapsible(false)
                .movable(true)
                .resizable(true)
                .default_size(egui::vec2(620.0_f32, 440.0_f32))
                .min_width(480.0_f32)
                .frame(estilo::frame_dialogo(&tema))
                .show(ctx, |ui| {
                    ui.set_min_width(560.0_f32);
                    if estilo::cabecalho_dialogo(
                        ui,
                        estilo::IconeCabecalho::Ficheiro,
                        titulo,
                        &tema,
                        560.0_f32,
                    ) {
                        cancelar = true;
                    }

                    estilo::corpo_dialogo().show(ui, |ui| {
                        ui.spacing_mut().item_spacing = egui::vec2(8.0_f32, 10.0_f32);

                        // Barra de navegação: subir, caminho, atualizar
                        estilo::cartao_grupo(&tema).show(ui, |ui| {
                            ui.set_min_width(500.0_f32);
                            ui.horizontal(|ui| {
                                if ui
                                    .add(match estilo::icone_sistema("go-up") {
                                        Some(imagem) => egui::Button::image(imagem),
                                        None => egui::Button::new(".."),
                                    })
                                    .on_hover_text(t.arvore_subir)
                                    .clicked()
                                    && let Some(pai) = self.pasta.parent().map(Path::to_path_buf)
                                {
                                    self.arvore.definir_raiz(&pai);
                                    self.entrar_pasta(&pai);
                                }
                                let resp = ui.add(
                                    egui::TextEdit::singleline(&mut self.pasta_entrada)
                                        .desired_width(420.0_f32)
                                        .hint_text("/home/utilizador"),
                                );
                                if resp.lost_focus()
                                    && ui.input(|i| i.key_pressed(egui::Key::Enter))
                                {
                                    let destino = PathBuf::from(self.pasta_entrada.trim());
                                    self.entrar_pasta(&destino);
                                }
                                if ui
                                    .add(match estilo::icone_sistema("view-refresh") {
                                        Some(imagem) => egui::Button::image(imagem),
                                        None => egui::Button::new("\u{27f3}"),
                                    })
                                    .on_hover_text(t.arvore_refrescar)
                                    .clicked()
                                {
                                    self.arvore.refrescar();
                                    self.recarregar_entradas();
                                }
                            });
                        });

                        // Árvore de pastas (esquerda) e ficheiros (direita), em duas colunas fixas
                        self.arvore.sincronizar(&self.pasta);
                        ui.columns(2, |colunas| {
                            egui::ScrollArea::vertical()
                                .id_salt("arvore_dialogo")
                                .max_height(240.0_f32)
                                .show(&mut colunas[0], |ui| {
                                    ui.set_min_width(240.0_f32);
                                    estilo::titulo_seccao(ui, t.dialogo_pastas, &tema);
                                    let navegou = self.arvore.desenhar(ui);
                                    if let Some(pasta) = navegou {
                                        self.entrar_pasta(&pasta);
                                    }
                                });

                            egui::ScrollArea::vertical()
                                .id_salt("ficheiros_dialogo")
                                .max_height(240.0_f32)
                                .show(&mut colunas[1], |ui| {
                                    ui.set_min_width(280.0_f32);
                                    estilo::titulo_seccao(ui, t.dialogo_ficheiros, &tema);
                                    let ficheiros: Vec<EntradaDialogo> = self
                                        .entradas
                                        .iter()
                                        .filter(|e| !e.pasta)
                                        .cloned()
                                        .collect();
                                    for entrada in ficheiros {
                                        let clicado = ui
                                            .horizontal(|ui| {
                                                match estilo::icone_sistema("text-x-generic") {
                                                    Some(imagem) => {
                                                        ui.add(imagem);
                                                    }
                                                    None => {
                                                        ui.label("\u{1f4c4}");
                                                    }
                                                }
                                                ui.selectable_label(false, &entrada.nome).clicked()
                                            })
                                            .inner;
                                        if clicado {
                                            match modo {
                                                ModoDialogo::Abrir => {
                                                    self.entrada_caminho =
                                                        entrada.caminho.display().to_string();
                                                }
                                                ModoDialogo::GuardarComo => {
                                                    self.nome_ficheiro = entrada.nome.clone();
                                                }
                                            }
                                        }
                                    }
                                });
                        });

                        // Campo de destino conforme o modo
                        estilo::cartao_grupo(&tema).show(ui, |ui| {
                            ui.set_min_width(500.0_f32);
                            match modo {
                                ModoDialogo::Abrir => {
                                    estilo::titulo_seccao(ui, t.dialogo_caminho, &tema);
                                    let resp = ui.add(
                                        egui::TextEdit::singleline(&mut self.entrada_caminho)
                                            .desired_width(460.0_f32)
                                            .hint_text("/home/utilizador/documento.txt"),
                                    );
                                    if resp.lost_focus()
                                        && ui.input(|i| i.key_pressed(egui::Key::Enter))
                                    {
                                        confirmar = true;
                                    }
                                }
                                ModoDialogo::GuardarComo => {
                                    estilo::titulo_seccao(ui, t.dialogo_nome, &tema);
                                    let resp = ui.add(
                                        egui::TextEdit::singleline(&mut self.nome_ficheiro)
                                            .desired_width(460.0_f32)
                                            .hint_text("documento.txt"),
                                    );
                                    if resp.lost_focus()
                                        && ui.input(|i| i.key_pressed(egui::Key::Enter))
                                    {
                                        confirmar = true;
                                    }
                                    ui.label(
                                        egui::RichText::new(format!(
                                            "{}\u{2192} {}",
                                            t.dialogo_caminho,
                                            self.pasta.join(self.nome_ficheiro.trim()).display()
                                        ))
                                        .small()
                                        .color(cor32(tema.texto_secundario)),
                                    );
                                }
                            }
                        });
                    });

                    let rodape = estilo::frame_rodape_dialogo(&tema).show(ui, |ui| {
                        ui.set_min_width(560.0_f32);
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            let pode = match modo {
                                ModoDialogo::Abrir => !self.entrada_caminho.trim().is_empty(),
                                ModoDialogo::GuardarComo => !self.nome_ficheiro.trim().is_empty(),
                            };
                            if ui
                                .add_enabled(pode, estilo::botao_primario(t.confirmar, &tema))
                                .clicked()
                            {
                                confirmar = true;
                            }
                            if ui.button(t.cancelar).clicked() {
                                cancelar = true;
                            }
                        });
                    });
                    estilo::linha_separadora_topo(ui, rodape.response.rect, &tema);
                });

            if cancelar {
                self.dialogo = None;
            } else if confirmar {
                match modo {
                    ModoDialogo::Abrir => {
                        if !self.entrada_caminho.trim().is_empty() {
                            let path = PathBuf::from(self.entrada_caminho.trim());
                            self.ler(&path, texto);
                            self.dialogo = None;
                        }
                    }
                    ModoDialogo::GuardarComo => {
                        let nome = self.nome_ficheiro.trim().to_owned();
                        if !nome.is_empty() {
                            let path = self.pasta.join(nome);
                            self.gravar(&path, texto);
                            self.dialogo = None;
                        }
                    }
                }
            }
        }

        if let Some(ref msg) = self.erro.clone() {
            let mut fechar_erro = ctx.input(|i| i.key_pressed(egui::Key::Escape));
            egui::Window::new(t.dialogo_erro_titulo)
                .id(egui::Id::new("dialogo_erro_rustpad"))
                .title_bar(false)
                .collapsible(false)
                .movable(true)
                .resizable(true)
                .default_size(egui::vec2(380.0_f32, 0.0_f32))
                .min_width(320.0_f32)
                .frame(estilo::frame_dialogo(&tema))
                .show(ctx, |ui| {
                    ui.set_min_width(380.0_f32);
                    if estilo::cabecalho_dialogo(
                        ui,
                        estilo::IconeCabecalho::Erro,
                        t.dialogo_erro_titulo,
                        &tema,
                        380.0_f32,
                    ) {
                        fechar_erro = true;
                    }

                    estilo::corpo_dialogo().show(ui, |ui| {
                        estilo::cartao_grupo(&tema).show(ui, |ui| {
                            ui.set_min_width(328.0_f32);
                            ui.label(egui::RichText::new(msg).color(cor32(tema.perigo)).strong());
                        });
                    });

                    let rodape = estilo::frame_rodape_dialogo(&tema).show(ui, |ui| {
                        ui.set_min_width(380.0_f32);
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.add(estilo::botao_primario(t.fechar, &tema)).clicked() {
                                fechar_erro = true;
                            }
                        });
                    });
                    estilo::linha_separadora_topo(ui, rodape.response.rect, &tema);
                });
            if fechar_erro {
                self.erro = None;
            }
        }
    }

    fn ler(&mut self, path: &PathBuf, texto: &mut String) {
        match fs::read(path) {
            Ok(bytes) => {
                let (cod, conteudo) = Codificacao::decodificar(&bytes);
                *texto = conteudo;
                self.caminho = Some(path.clone());
                self.modificado = false;
                self.erro = None;
                self.codificacao = cod;
                self.mtime = fs::metadata(path).ok().and_then(|m| m.modified().ok());
                self.externo_alterado = false;
                self.instantaneo = Some(texto.clone());
            }
            Err(e) => {
                self.erro = Some(format!("Não foi possível abrir o ficheiro: {e}"));
            }
        }
    }

    fn gravar(&mut self, path: &PathBuf, texto: &str) {
        let bytes = self.codificacao.codificar(texto);
        match fs::write(path, bytes) {
            Ok(()) => {
                self.caminho = Some(path.clone());
                self.modificado = false;
                self.erro = None;
                self.mtime = fs::metadata(path).ok().and_then(|m| m.modified().ok());
                self.externo_alterado = false;
                self.instantaneo = Some(texto.to_owned());
            }
            Err(e) => {
                self.erro = Some(format!("Não foi possível guardar o ficheiro: {e}"));
            }
        }
    }
}
