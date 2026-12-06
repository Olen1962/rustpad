#![forbid(unsafe_code)]

use eframe::egui;
use std::collections::{BTreeSet, HashMap};
use std::fs;
use std::path::{Path, PathBuf};

/// Profundidade máxima de expansão da árvore.
const PROFUNDIDADE_MAXIMA: usize = 12;

#[derive(Clone)]
struct Entrada {
    caminho: PathBuf,
    pasta: bool,
}

/// Árvore de diretórios incorporável, usada dentro do diálogo de abrir/guardar.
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
    /// Sincroniza a árvore com a pasta corrente do diálogo, abrindo os antecessores.
    pub fn sincronizar(&mut self, pasta: &Path) {
        if self.pasta_anterior.as_deref() == Some(pasta) {
            return;
        }
        self.pasta_anterior = Some(pasta.to_path_buf());
        let mut atual = Some(pasta);
        while let Some(p) = atual {
            if p.starts_with(&self.raiz) || self.raiz.starts_with(p) {
                self.pastas_abertas.insert(p.to_path_buf());
                self.entradas(p);
            }
            atual = p.parent();
        }
        self.entradas(pasta);
    }

    /// Muda a raiz da árvore (botão subir).
    pub fn definir_raiz(&mut self, raiz: &Path) {
        self.raiz = raiz.to_path_buf();
        self.pastas_abertas.clear();
        self.conteudo.clear();
        self.pasta_anterior = None;
        let raiz = self.raiz.clone();
        self.pastas_abertas.insert(raiz.clone());
        self.entradas(&raiz);
    }

    /// Limpa a cache de listagens (botão refrescar).
    pub fn refrescar(&mut self) {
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

    /// Desenha a árvore de pastas; devolve a pasta sobre a qual o utilizador clicou.
    pub fn desenhar(&mut self, ui: &mut egui::Ui) -> Option<PathBuf> {
        let mut navegou: Option<PathBuf> = None;
        let raiz = self.raiz.clone();
        self.pastas_abertas.insert(raiz.clone());
        self.listar(ui, &raiz, 0, &mut navegou);
        navegou
    }

    fn listar(
        &mut self,
        ui: &mut egui::Ui,
        pasta: &Path,
        profundidade: usize,
        navegou: &mut Option<PathBuf>,
    ) {
        if profundidade >= PROFUNDIDADE_MAXIMA {
            return;
        }
        for entrada in self.entradas(pasta) {
            if !entrada.pasta {
                continue;
            }
            let nome = entrada
                .caminho
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default();
            let aberta = self.pastas_abertas.contains(&entrada.caminho);
            let seta = if aberta { "\u{25be}" } else { "\u{25b8}" };
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 2.0_f32;
                if ui
                    .selectable_label(false, seta)
                    .on_hover_text(nome.clone())
                    .clicked()
                {
                    if aberta {
                        self.pastas_abertas.remove(&entrada.caminho);
                    } else {
                        self.pastas_abertas.insert(entrada.caminho.clone());
                        self.entradas(&entrada.caminho);
                    }
                }
                match crate::estilo::icone_sistema("folder") {
                    Some(imagem) => {
                        ui.add(imagem);
                    }
                    None => {
                        ui.label("\u{1f4c1}");
                    }
                }
                if ui.selectable_label(false, &nome).clicked() {
                    self.pastas_abertas.insert(entrada.caminho.clone());
                    self.entradas(&entrada.caminho);
                    *navegou = Some(entrada.caminho.clone());
                }
            });
            if aberta {
                let id = egui::Id::new(&entrada.caminho);
                ui.indent(id, |ui| {
                    self.listar(ui, &entrada.caminho.clone(), profundidade + 1, navegou);
                });
            }
        }
    }
}
