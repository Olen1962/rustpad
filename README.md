# RustPad

Editor de texto de ficheiro único em **Rust**, com aparência **GTK4-like**, construído sobre [`eframe`/`egui`](https://github.com/emilk/egui).

O aspeto visual é centralizado em `src/libs.rs`, uma biblioteca própria GTK4 / Libadwaita para `egui`/`eframe` (paleta oficial Adwaita, sombras, cantos, métricas HIG GNOME, fontes Cantarell) — sem dependências externas. A ponte para a aplicação faz-se em `src/estilo.rs` (`aplicar_tema`).

## Estado do projeto

 Plataforma base concluída. A evolução é feita por fases — ver [PROJECT.md](PROJECT.md) (plano) e [CHECKLIST.md](CHECKLIST.md) (progresso).

## Funcionalidades atuais

- **Ficheiros**: novo, abrir, guardar, guardar como; indicador de modificações no título; erros reportados na barra de estado.
- **Edição**: desfazer/refazer; tabulação configurável (largura e espaços vs. tab); indentação automática.
- **Procura e substituição**: janela de procura/substituição com contador de ocorrências, substituir ocorrência atual e substituir todas.
- **Vista**: números de linha, quebra de linha, destacar linha atual, barra de estado, zoom (tamanho da fonte).
- **Temas**: modo Sistema / Claro / Escuro, com paleta GTK4-like (`src/lib.rs`).
- **Fontes**: seleção da família a partir das fontes do sistema; tamanhos independentes para editor e menus.
- **Preferências**: janela dedicada; configuração persistente em `~/.config/rustpad/config.txt` (respeita `XDG_CONFIG_HOME`).
- **Internacionalização**: Português, English, Español.
- **Ícones**: barra de menus com ícones SVG/PNG carregados de uma pasta configurável, com cache.

## Compilar e executar

Requisitos: Rust 1.85+ (edition 2024).

```sh
cargo run --release
```

Em Linux, o `eframe` com backend `glow` precisa das bibliotecas de desenvolvimento habituais (ex.: `libxkbcommon-dev`, `libwayland-dev` / `libx11-dev`, driver OpenGL).

## Estrutura do projeto

```
src/
├── main.rs          # Ponto de entrada: janela, tema, fontes, arranque do Editor
├── lib.rs           # Biblioteca de estilo GTK4-like (CorExt, Tema, paleta, utilitários)
├── app.rs           # Editor: ciclo de vida, atalhos de teclado, composição dos painéis
├── barra.rs         # Barra de menus, ícones (IconCache) e ações
├── config.rs        # Config persistente, idiomas (Textos) e validação
├── editar.rs        # Desfazer/refazer (Historico)
├── estilo.rs        # Ponte entre lib.rs e o tema do egui; fontes; widgets
├── ficheiro.rs      # Estado do ficheiro, operações e diálogos abrir/guardar
├── fontes.rs        # Listagem de fontes do sistema
├── preferencias.rs  # Janela de preferências
├── procura.rs       # Procura e substituição
└── ver.rs           # Ações de vista (zoom, guardar configuração)
```

Princípios do código: `#![forbid(unsafe_code)]`, identificadores e comentários em português, configuração persistida em texto simples, sem dependências além do necessário.

## Atalhos de teclado

| Atalho | Ação |
|---|---|
| `Ctrl+N` | Novo ficheiro |
| `Ctrl+O` | Abrir |
| `Ctrl+S` | Guardar |
| `Ctrl+F` | Procurar/substituir |
| `Ctrl+,` | Preferências |
| `Ctrl+Z` / `Ctrl+Y` | Desfazer / Refazer |
| `Ctrl+Q` | Sair |

## Documentação

- [PROJECT.md](PROJECT.md) — visão, arquitetura e roadmap por fases.
- [CHECKLIST.md](CHECKLIST.md) — checklist de implementação por fase.
