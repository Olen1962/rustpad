#![forbid(unsafe_code)]

use eframe::egui;
use rustpad::{CorExt, ModoTema, Rgb, Tema, texto_sobre};
use std::borrow::Cow;
use std::collections::HashMap;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Mutex, OnceLock};

use crate::config::Config;

#[inline]
pub fn cor32(rgb: Rgb) -> egui::Color32 {
    let (r, g, b) = rgb.para_rgb_u8();
    egui::Color32::from_rgb(r, g, b)
}

#[inline]
pub fn cor32_alfa(rgb: Rgb, alfa: u8) -> egui::Color32 {
    let (r, g, b, a) = rgb.para_rgba_u8(alfa);
    egui::Color32::from_rgba_unmultiplied(r, g, b, a)
}

fn dir_config() -> Option<PathBuf> {
    env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))
}

fn ler_xfconf(canal: &str, propriedade: &str) -> Option<String> {
    let saida = Command::new("xfconf-query")
        .args(["-c", canal, "-p", propriedade])
        .output()
        .ok()?;
    if !saida.status.success() {
        return None;
    }
    let val = String::from_utf8_lossy(&saida.stdout).trim().to_owned();
    if val.is_empty() { None } else { Some(val) }
}

fn ler_xsettings_xml(propriedade: &str) -> Option<String> {
    let caminho = dir_config()?.join("xfce4/xfconf/xfce-perchannel-xml/xsettings.xml");
    let conteudo = fs::read_to_string(caminho).ok()?;
    let marcador = format!("name=\"{propriedade}\"");
    let pos = conteudo.find(&marcador)?;
    let trecho = &conteudo[pos..];
    let fim = trecho.find("/>")?;
    let linha = &trecho[..fim];
    let chave_val = "value=\"";
    let v_ini = linha.find(chave_val)? + chave_val.len();
    let resto = &linha[v_ini..];
    let v_fim = resto.find('"')?;
    let valor = resto[..v_fim].trim();
    if valor.is_empty() {
        None
    } else {
        Some(valor.to_owned())
    }
}

fn ler_gtk_settings(chave: &str) -> Option<String> {
    let base = dir_config()?;
    for sub in ["gtk-3.0/settings.ini", "gtk-4.0/settings.ini"] {
        if let Ok(conteudo) = fs::read_to_string(base.join(sub)) {
            for linha in conteudo.lines() {
                if let Some((k, v)) = linha.trim().split_once('=')
                    && k.trim() == chave
                {
                    let val = v.trim();
                    if !val.is_empty() {
                        return Some(val.to_owned());
                    }
                }
            }
        }
    }
    None
}

/// Resolve o caminho de um ícone do tema de ícones do sistema (freedesktop),
/// com cache entre frames; devolve o PNG encontrado, se existir.
fn caminho_icone(nome: &str) -> Option<PathBuf> {
    static BASE: OnceLock<Option<String>> = OnceLock::new();
    static CACHE: OnceLock<Mutex<HashMap<String, Option<PathBuf>>>> = OnceLock::new();
    let base = BASE
        .get_or_init(detetar_pasta_icones_xfce)
        .as_ref()?
        .clone();
    let cache = CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    let mut mapa = cache.lock().ok()?;
    if let Some(res) = mapa.get(nome) {
        return res.clone();
    }
    let base = PathBuf::from(base);
    let ficheiro = format!("{nome}.png");
    let mut candidatos = vec![base.join(&ficheiro)];
    if let Some(raiz) = base.ancestors().nth(1) {
        for tamanho in ["16x16", "22x22", "24x24", "32x32"] {
            for categoria in ["actions", "places", "mimetypes"] {
                candidatos.push(raiz.join(tamanho).join(categoria).join(&ficheiro));
            }
        }
    }
    for raiz in [
        "/usr/share/icons/hicolor",
        "/usr/local/share/icons/hicolor",
        "/usr/share/pixmaps",
    ] {
        for tamanho in ["16x16", "22x22", "24x24", "32x32"] {
            candidatos.push(
                Path::new(raiz)
                    .join(tamanho)
                    .join("actions")
                    .join(&ficheiro),
            );
        }
        candidatos.push(Path::new(raiz).join(&ficheiro));
    }
    let resultado = candidatos.into_iter().find(|c| c.is_file());
    mapa.insert(nome.to_owned(), resultado.clone());
    resultado
}

/// Ícone do tema de sistema, para usar em botões e listas; `None` se não existir.
pub fn icone_sistema(nome: &str) -> Option<egui::Image<'static>> {
    let caminho = caminho_icone(nome)?;
    let uri = format!("file://{}", caminho.display());
    Some(
        egui::Image::new(egui::ImageSource::Uri(Cow::Owned(uri)))
            .max_size(egui::vec2(16.0_f32, 16.0_f32)),
    )
}

pub fn detetar_pasta_icones_xfce() -> Option<String> {
    let nome_tema = ler_xfconf("xsettings", "/Net/IconThemeName")
        .or_else(|| ler_xsettings_xml("IconThemeName"))
        .or_else(|| ler_gtk_settings("gtk-icon-theme-name"));

    if let Some(nome) = nome_tema {
        let mut bases = vec![
            PathBuf::from("/usr/local/share/icons"),
            PathBuf::from("/usr/share/icons"),
        ];
        if let Some(home) = env::var_os("HOME") {
            let h = PathBuf::from(home);
            bases.push(h.join(".icons"));
            bases.push(h.join(".local/share/icons"));
        }
        for base in bases {
            let candidato = base.join(&nome);
            if candidato.is_dir() {
                let acoes_24 = candidato.join("24x24/actions");
                if acoes_24.is_dir() {
                    return Some(acoes_24.display().to_string());
                }
                return Some(candidato.display().to_string());
            }
        }
    }

    for padrao in [
        "/usr/local/share/icons/GartoonRedux/24x24/actions",
        "/usr/local/share/icons/GartoonRedux",
    ] {
        let p = Path::new(padrao);
        if p.is_dir() {
            return Some(p.display().to_string());
        }
    }
    None
}

pub fn detetar_tamanho_menu_xfce() -> Option<f32> {
    let fonte = ler_xfconf("xsettings", "/Gtk/FontName")
        .or_else(|| ler_xsettings_xml("FontName"))
        .or_else(|| ler_gtk_settings("gtk-font-name"))?;
    let ultimo = fonte.split_whitespace().last()?;
    let tam = ultimo.parse::<f32>().ok()?;
    if tam.is_finite() {
        Some((tam + 2.0_f32).clamp(10.0_f32, 26.0_f32))
    } else {
        None
    }
}

fn rgb32(cor: egui::Color32) -> Rgb {
    (cor.r(), cor.g(), cor.b())
}

fn achatada(cor: egui::Color32, fundo: Rgb) -> Rgb {
    let (fr, fg, fb) = fundo.para_rgb_u8();
    let alfa = f32::from(cor.a()) / 255.0_f32;
    let r = (f32::from(cor.r()) * alfa + fr as f32 * (1.0_f32 - alfa)) as u8;
    let g = (f32::from(cor.g()) * alfa + fg as f32 * (1.0_f32 - alfa)) as u8;
    let b = (f32::from(cor.b()) * alfa + fb as f32 * (1.0_f32 - alfa)) as u8;
    (r, g, b)
}

pub fn gtk4_config(modo: ModoTema) -> crate::libs::Gtk4Config {
    match modo {
        ModoTema::Claro => crate::libs::Gtk4Config::adwaita_light(),
        ModoTema::Escuro => crate::libs::Gtk4Config::adwaita_dark(),
        ModoTema::Sistema => crate::libs::Gtk4Config::adwaita_light().with_system_dark_preference(),
    }
}

fn tema_de_paleta(modo: ModoTema, p: &crate::libs::Gtk4Palette) -> Tema {
    let mut tema = match p.scheme {
        crate::libs::ColorScheme::Light => Tema::CLARO,
        crate::libs::ColorScheme::Dark => Tema::ESCURO,
    };
    tema.modo = modo;
    let fundo = rgb32(p.window_bg);
    tema.fundo_janela = fundo;
    tema.fundo_cartao = rgb32(p.card_bg);
    tema.fundo_texto = rgb32(p.view_bg);
    tema.barra_titulo = rgb32(p.headerbar_bg);
    tema.popover = rgb32(p.popover_bg);
    tema.borda = achatada(p.border_color, fundo);
    tema.separador = achatada(p.divider_color, fundo);
    tema.texto_principal = rgb32(p.window_fg);
    tema.texto_secundario = rgb32(p.muted_fg);
    tema.texto_desativado = rgb32(p.muted_fg).misturar(fundo, 0.5_f32);
    tema.destaque = rgb32(p.accent_bg);
    tema.destaque_hover = rgb32(p.accent_bg).misturar(rgb32(p.window_fg), 0.15_f32);
    tema.destaque_clique = rgb32(p.accent_bg).misturar((0, 0, 0), 0.18_f32);
    tema.sucesso = rgb32(p.success_bg);
    tema.aviso = rgb32(p.warning_bg);
    tema.perigo = rgb32(p.destructive_bg);
    tema
}

pub fn resolver_tema(modo: ModoTema) -> Tema {
    let gtk = gtk4_config(modo);
    tema_de_paleta(modo, &gtk.palette)
}

pub fn aplicar_fontes(ctx: &egui::Context, config: &Config) {
    let mut estilo = (*ctx.style()).clone();
    let corpo = config.tamanho_fonte.clamp(9.0_f32, 32.0_f32);
    // Respeita sempre o tamanho configurado pelo utilizador, mesmo no Tema do Sistema.
    let menu = config.tamanho_menu.clamp(10.0_f32, 26.0_f32);

    estilo.text_styles.insert(
        egui::TextStyle::Small,
        egui::FontId::new(
            (menu * 0.85_f32).max(9.0_f32),
            egui::FontFamily::Proportional,
        ),
    );
    estilo.text_styles.insert(
        egui::TextStyle::Body,
        egui::FontId::new(menu, egui::FontFamily::Proportional),
    );
    estilo.text_styles.insert(
        egui::TextStyle::Button,
        egui::FontId::new(menu, egui::FontFamily::Proportional),
    );
    estilo.text_styles.insert(
        egui::TextStyle::Heading,
        egui::FontId::new(menu * 1.2_f32, egui::FontFamily::Proportional),
    );
    estilo.text_styles.insert(
        egui::TextStyle::Monospace,
        egui::FontId::new(corpo, egui::FontFamily::Monospace),
    );

    ctx.set_style(estilo);
}

pub fn aplicar_tema(ctx: &egui::Context, config: &Config) {
    let gtk = gtk4_config(config.modo_tema);
    gtk.install_fonts(ctx);
    gtk.apply_to_ctx(ctx);
    aplicar_fontes(ctx, config);

    let mut estilo = (*ctx.style()).clone();
    // Zonas de redimensionamento mais generosas (o gesto Alt+botão direito
    // pertence ao gestor de janelas e não chega à aplicação).
    estilo.interaction.resize_grab_radius_side = 8.0_f32;
    estilo.interaction.resize_grab_radius_corner = 14.0_f32;
    ctx.set_style(estilo);
}

#[derive(Clone, Copy)]
pub enum IconeCabecalho {
    Preferencias,
    Procura,
    Ficheiro,
    Aviso,
    Erro,
}

pub fn frame_dialogo(tema: &Tema) -> egui::Frame {
    egui::Frame {
        inner_margin: egui::Margin::ZERO,
        outer_margin: egui::Margin::ZERO,
        corner_radius: egui::CornerRadius::same(tema.raio_janela),
        shadow: egui::epaint::Shadow {
            offset: [0, 8],
            blur: 24,
            spread: 0,
            color: cor32_alfa((0, 0, 0), 96),
        },
        fill: cor32(tema.fundo_janela),
        stroke: egui::Stroke::new(1.0_f32, cor32(tema.borda)),
    }
}

pub fn cabecalho_dialogo(
    ui: &mut egui::Ui,
    icone: IconeCabecalho,
    titulo: &str,
    tema: &Tema,
    largura: f32,
) -> bool {
    let mut clicou_fechar = false;
    let resp_frame = egui::Frame {
        inner_margin: egui::Margin::symmetric(14, 10),
        outer_margin: egui::Margin::ZERO,
        corner_radius: egui::CornerRadius {
            nw: tema.raio_janela,
            ne: tema.raio_janela,
            sw: 0,
            se: 0,
        },
        shadow: egui::epaint::Shadow::NONE,
        fill: cor32(tema.barra_titulo),
        stroke: egui::Stroke::NONE,
    }
    .show(ui, |ui| {
        ui.set_min_width(largura);
        ui.horizontal(|ui| {
            ui.set_min_width(largura - 28.0_f32);
            let (rect_ic, _) =
                ui.allocate_exact_size(egui::vec2(16.0_f32, 16.0_f32), egui::Sense::hover());
            if ui.is_rect_visible(rect_ic) {
                let cor_ic = match icone {
                    IconeCabecalho::Erro => cor32(tema.perigo),
                    _ => cor32(tema.destaque),
                };
                let s = egui::Stroke::new(1.6_f32, cor_ic);
                let c = rect_ic.center();
                let area = rect_ic.shrink(1.5_f32);
                let p = ui.painter();
                match icone {
                    IconeCabecalho::Preferencias => {
                        p.circle_stroke(c, 4.8_f32, s);
                        p.circle_stroke(c, 1.8_f32, s);
                        for (dx, dy) in [
                            (0.0_f32, -6.5_f32),
                            (0.0_f32, 6.5_f32),
                            (-6.5_f32, 0.0_f32),
                            (6.5_f32, 0.0_f32),
                        ] {
                            p.line_segment(
                                [
                                    egui::pos2(c.x + dx * 0.72_f32, c.y + dy * 0.72_f32),
                                    egui::pos2(c.x + dx, c.y + dy),
                                ],
                                s,
                            );
                        }
                    }
                    IconeCabecalho::Procura => {
                        p.circle_stroke(egui::pos2(c.x - 1.5_f32, c.y - 1.5_f32), 4.5_f32, s);
                        p.line_segment(
                            [
                                egui::pos2(c.x + 1.8_f32, c.y + 1.8_f32),
                                egui::pos2(area.right(), area.bottom()),
                            ],
                            s,
                        );
                    }
                    IconeCabecalho::Ficheiro => {
                        let pasta = egui::Rect::from_min_max(
                            egui::pos2(area.left(), area.top() + 2.5_f32),
                            area.max,
                        );
                        p.rect_stroke(pasta, 1.5_f32, s, egui::StrokeKind::Inside);
                        p.line_segment([area.left_top(), egui::pos2(c.x, area.top())], s);
                    }
                    IconeCabecalho::Aviso => {
                        p.line_segment(
                            [
                                egui::pos2(c.x, c.y - 5.5_f32),
                                egui::pos2(c.x - 5.5_f32, c.y + 4.5_f32),
                            ],
                            s,
                        );
                        p.line_segment(
                            [
                                egui::pos2(c.x, c.y - 5.5_f32),
                                egui::pos2(c.x + 5.5_f32, c.y + 4.5_f32),
                            ],
                            s,
                        );
                        p.line_segment(
                            [
                                egui::pos2(c.x - 5.5_f32, c.y + 4.5_f32),
                                egui::pos2(c.x + 5.5_f32, c.y + 4.5_f32),
                            ],
                            s,
                        );
                        p.line_segment(
                            [
                                egui::pos2(c.x, c.y - 1.5_f32),
                                egui::pos2(c.x, c.y + 1.0_f32),
                            ],
                            s,
                        );
                        p.circle_filled(egui::pos2(c.x, c.y + 3.0_f32), 1.0_f32, cor_ic);
                    }
                    IconeCabecalho::Erro => {
                        p.circle_stroke(c, 6.0_f32, s);
                        p.line_segment(
                            [
                                egui::pos2(c.x, c.y - 3.2_f32),
                                egui::pos2(c.x, c.y + 0.8_f32),
                            ],
                            s,
                        );
                        p.circle_filled(egui::pos2(c.x, c.y + 3.2_f32), 1.0_f32, cor_ic);
                    }
                }
            }

            let cor_titulo = cor32(texto_sobre(tema.barra_titulo));
            ui.label(egui::RichText::new(titulo).strong().color(cor_titulo));

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let btn =
                    egui::Button::new(egui::RichText::new("✕").color(cor_titulo)).frame(false);
                if ui.add(btn).clicked() {
                    clicou_fechar = true;
                }
            });
        });
    });

    let rect = resp_frame.response.rect;
    ui.painter().line_segment(
        [rect.left_bottom(), rect.right_bottom()],
        egui::Stroke::new(1.0_f32, cor32(tema.separador)),
    );

    // Zona de arrasto: o cabeçalho (menos o botão ✕) move a janela.
    let zona_arrasto = egui::Rect::from_min_max(
        rect.left_top(),
        egui::pos2(rect.right() - 24.0_f32, rect.bottom()),
    );
    let resposta_arrasto = ui.interact(
        zona_arrasto,
        ui.id().with("zona_arrasto_cabecalho"),
        egui::Sense::hover(),
    );
    if resposta_arrasto.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::Grab);
    }

    clicou_fechar
}

pub fn frame_rodape_dialogo(tema: &Tema) -> egui::Frame {
    egui::Frame {
        inner_margin: egui::Margin::symmetric(14, 10),
        outer_margin: egui::Margin::ZERO,
        corner_radius: egui::CornerRadius {
            nw: 0,
            ne: 0,
            sw: tema.raio_janela,
            se: tema.raio_janela,
        },
        shadow: egui::epaint::Shadow::NONE,
        fill: cor32(tema.fundo_janela),
        stroke: egui::Stroke::NONE,
    }
}

pub fn linha_separadora_topo(ui: &mut egui::Ui, rect: egui::Rect, tema: &Tema) {
    ui.painter().line_segment(
        [rect.left_top(), rect.right_top()],
        egui::Stroke::new(1.0_f32, cor32(tema.separador)),
    );
}

pub fn linha_separadora_base(ui: &mut egui::Ui, rect: egui::Rect, tema: &Tema) {
    ui.painter().line_segment(
        [rect.left_bottom(), rect.right_bottom()],
        egui::Stroke::new(1.0_f32, cor32(tema.separador)),
    );
}

pub fn corpo_dialogo() -> egui::Frame {
    egui::Frame {
        inner_margin: egui::Margin::same(14),
        outer_margin: egui::Margin::ZERO,
        corner_radius: egui::CornerRadius::ZERO,
        shadow: egui::epaint::Shadow::NONE,
        fill: egui::Color32::TRANSPARENT,
        stroke: egui::Stroke::NONE,
    }
}

pub fn cartao_grupo(tema: &Tema) -> egui::Frame {
    egui::Frame {
        inner_margin: egui::Margin::symmetric(12, 10),
        outer_margin: egui::Margin::ZERO,
        corner_radius: egui::CornerRadius::same(tema.raio_widget + 2),
        shadow: egui::epaint::Shadow::NONE,
        fill: cor32(tema.fundo_cartao),
        stroke: egui::Stroke::new(1.0_f32, cor32(tema.separador)),
    }
}

pub fn titulo_seccao(ui: &mut egui::Ui, texto: &str, tema: &Tema) {
    ui.label(
        egui::RichText::new(texto.to_uppercase())
            .small()
            .strong()
            .color(cor32(tema.texto_secundario)),
    );
}

pub fn botao_segmento(texto: &str, ativo: bool, tema: &Tema) -> egui::Button<'static> {
    let (bg, borda, cor_txt) = if ativo {
        (
            cor32(tema.destaque),
            cor32(tema.destaque),
            cor32(texto_sobre(tema.destaque)),
        )
    } else {
        (
            cor32(tema.fundo_janela),
            cor32(tema.borda),
            cor32(tema.texto_principal),
        )
    };
    let rt = if ativo {
        egui::RichText::new(texto.to_owned())
            .strong()
            .color(cor_txt)
    } else {
        egui::RichText::new(texto.to_owned()).color(cor_txt)
    };
    egui::Button::new(rt)
        .fill(bg)
        .stroke(egui::Stroke::new(1.0_f32, borda))
        .corner_radius(egui::CornerRadius::same(tema.raio_widget))
        .selected(ativo)
}

pub fn linha_checkbox(ui: &mut egui::Ui, texto: &str, valor: &mut bool, largura: f32) -> bool {
    let mut alterou = false;
    ui.allocate_ui_with_layout(
        egui::vec2(largura, 24.0_f32),
        egui::Layout::left_to_right(egui::Align::Center),
        |ui| {
            ui.set_min_width(largura);
            ui.label(texto);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.checkbox(valor, "").changed() {
                    alterou = true;
                }
            });
        },
    );
    alterou
}

pub fn botao_primario(texto: &str, tema: &Tema) -> egui::Button<'static> {
    egui::Button::new(
        egui::RichText::new(texto.to_owned())
            .strong()
            .color(cor32(texto_sobre(tema.destaque))),
    )
    .fill(cor32(tema.destaque))
    .stroke(egui::Stroke::new(1.0_f32, cor32(tema.destaque_clique)))
    .corner_radius(egui::CornerRadius::same(tema.raio_widget))
}
