#![forbid(unsafe_code)]

use eframe::egui;
use rustpad::Tema;
use std::collections::{BTreeSet, HashMap};
use std::fs;
use std::path::{Path, PathBuf};

use crate::config::Textos;
use crate::estilo::cor32;

/// Profundidade máxima de expansão da árvore.
const PROFUNDIDADE_MAXIMA: usize = 10;

#[derive(Clone)]
struct Entrada {
    caminho: PathBuf,
    pasta: bool,
}

/// Painel lateral com a árvore de diretórios para navegação e abertura de ficheiros.
pub struct ArvoreFicheiros {
    raiz: PathBuf,
    pastas_abertas: BTreeSet<PathBuf>,
    conteudo: HashMap<PathBuf, Vec<Entrada>>,
    pasta_anterior: Option<PathBuf>,
}

impl Default for ArvoreFicheiros {
    fn default() -> Self {
        Self {
            raiz: diretoria_inicial(),
            pastas_abertas: BTreeSet::new(),
            conteudo: HashMap::new(),
            pasta_anterior: None,
        }
    }
}

fn diretoria_inicial() -> PathBuf {
    std::env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("/"))
}

impl ArvoreFicheiros {
    /// Desenha o painel e devolve o ficheiro escolhido pelo utilizador, se houver.
    pub fn desenhar(
        &mut self,
        ctx: &egui::Context,
        pasta_atual: Option<&Path>,
        tema: &Tema,
        t: &Textos,
    ) -> Option<PathBuf> {
        let mudou_pasta = pasta_atual != self.pasta_anterior.as_deref();
        self.pasta_anterior = pasta_atual.map(Path::to_path_buf);

        let mut escolhido: Option<PathBuf> = None;

        egui::SidePanel::left("painel_arvore_rustpad")
            .resizable(true)
            .default_width(230.0_f32)
            .width_range(150.0_f32..=500.0_f32)
            .frame(egui::Frame {
                inner_margin: egui::Margin::same(6.0_f32),
                outer_margin: egui::Margin::ZERO,
                rounding: egui::Rounding::ZERO,
                shadow: egui::epaint::Shadow::NONE,
                fill: cor32(tema.fundo_cartao),
                stroke: egui::Stroke::new(1.0_f32, cor32(tema.separador)),
            })
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new(t.arvore_titulo)
                            .strong()
                            .color(cor32(tema.texto_principal)),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button("..").on_hover_text(t.arvore_subir).clicked()
                            && let Some(pai) = self.raiz.parent().map(Path::to_path_buf)
                        {
                            self.definir_raiz(&pai);
                        }
                        if ui
                            .button("\u{27f3}")
                            .on_hover_text(t.arvore_refrescar)
                            .clicked()
                        {
                            self.conteudo.clear();
                        }
                        if mudou_pasta
                            && let Some(pasta) = pasta_atual
                            && ui
                                .button("\u{1f4c1}")
                                .on_hover_text(t.arvore_ir_para)
                                .clicked()
                        {
                            self.definir_raiz(pasta);
                        }
                    });
                });
                ui.separator();

                egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.set_min_width(ui.available_width());
                        ui.label(
                            egui::RichText::new(self.raiz.display().to_string())
                                .small()
                                .color(cor32(tema.texto_secundario)),
                        );
                        self.listar(ui, &self.raiz.clone(), 0, &mut escolhido);
                    });
            });

        escolhido
    }

    fn definir_raiz(&mut self, raiz: &Path) {
        self.raiz = raiz.to_path_buf();
        self.pastas_abertas.clear();
        self.conteudo.clear();
    }

    /// Lista as entradas de uma pasta (pastas primeiro, sem ficheiros ocultos).
    fn entradas(&mut self, pasta: &Path) -> Vec<Entrada> {
        if let Some(v) = self.conteudo.get(pasta) {
            return v.clone();
        }
        let mut v: Vec<Entrada> = Vec::new();
        if let Ok(leituras) = fs::read_dir(pasta) {
            for leitura in leituras.flatten() {
                let caminho = leitura.path();
                let Some(nome) = caminho.file_name().and_then(|n| n.to_str()) else {
                    continue;
                };
                if nome.starts_with('.') {
                    continue;
                }
                let pasta = leitura.path().is_dir();
                v.push(Entrada { caminho, pasta });
            }
            v.sort_by(|a, b| {
                b.pasta
                    .cmp(&a.pasta)
                    .then_with(|| a.caminho.file_name().cmp(&b.caminho.file_name()))
            });
        }
        self.conteudo.insert(pasta.to_path_buf(), v.clone());
        v
    }

    fn listar(
        &mut self,
        ui: &mut egui::Ui,
        pasta: &Path,
        profundidade: usize,
        escolhido: &mut Option<PathBuf>,
    ) {
        if profundidade >= PROFUNDIDADE_MAXIMA {
            return;
        }
        for entrada in self.entradas(pasta) {
            let nome = entrada
                .caminho
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default();
            if entrada.pasta {
                let aberta = self.pastas_abertas.contains(&entrada.caminho);
                let seta = if aberta { "\u{25be}" } else { "\u{25b8}" };
                if ui
                    .selectable_label(false, format!("{seta} {nome}"))
                    .clicked()
                {
                    if aberta {
                        self.pastas_abertas.remove(&entrada.caminho);
                    } else {
                        self.pastas_abertas.insert(entrada.caminho.clone());
                        self.entradas(&entrada.caminho);
                    }
                }
                if aberta {
                    let id = egui::Id::new(&entrada.caminho);
                    ui.indent(id, |ui| {
                        self.listar(ui, &entrada.caminho.clone(), profundidade + 1, escolhido);
                    });
                }
            } else {
                let nome_exibicao = if nome.chars().count() > 40 {
                    let cortado: String = nome.chars().take(39).collect();
                    format!("{cortado}\u{2026}")
                } else {
                    nome
                };
                if ui.selectable_label(false, nome_exibicao).clicked() {
                    *escolhido = Some(entrada.caminho.clone());
                }
            }
        }
    }
}
