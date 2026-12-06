# PROJECT.md — Visão, Arquitetura e Roadmap

Este documento é a referência para a evolução do RustPad. Cada fase acrescenta funcionalidades sem quebrar as anteriores; o estado de execução é acompanhado no [CHECKLIST.md](CHECKLIST.md).

## 1. Visão

Um editor de texto **de ficheiro único**, leve e rápido, com aparência e comportamento **GTK4-like** (estilo GNOME: barras, popovers, cartões, cores Adwaita), escrito em Rust puro sobre `eframe`/`egui`. Destina-se a desktops Linux leves (ex.: XFCE) e deve compilar também noutros sistemas suportados pelo `egui`.

**Não é objetivo** (por decisão de âmbito): IDE, suporte a projetos, plugins, LSP, edição de ficheiros múltiplos em paralelo (exceto se decidido numa fase futura de separadores).

## 2. Princípios

1. **`#![forbid(unsafe_code)]`** em todos os ficheiros.
2. **Aparência centralizada em `src/lib.rs`** — nenhuma cor ou métrica de estilo "sola" no resto do código; os módulos usam `rustpad::{Rgb, CorExt, Tema, ModoTema}` e o conversor `estilo::cor32`.
3. **Nomes em português** (tipos, funções, campos, comentários), coerentes com a base existente.
4. **Configuração persistente e legível** em `~/.config/rustpad/config.txt`; novos campos entram sempre em `Config` com valor por omissão em `Default` e leitura tolerante a ficheiros antigos.
5. **Dependências mínimas** — só acrescentar crates quando a funcionalidade o exigir.
6. **Compilar limpo** — `cargo build` sem avisos é critério de fecho de cada fase.

## 3. Arquitetura

### 3.1 Módulos e responsabilidades

| Módulo | Responsabilidade |
|---|---|
| `main.rs` | Arranque da aplicação, viewport, instalação de tema/fontes |
| `lib.rs` | Biblioteca de estilo GTK4-like: `Rgb`, `CorExt`, `Tema`, `ModoTema`, `paleta`, `texto_sobre`, `para_hex_css` |
| `app.rs` | Estrutura `Editor`, atalhos, composição dos painéis e coordenação dos módulos |
| `barra.rs` | Barra de menus, ícones (`IconCache`), devolve `ResultadoBarra` com as ações escolhidas |
| `config.rs` | `Config`, `Idioma`, `Textos` (i18n), leitura/escrita em disco |
| `estilo.rs` | Aplicação de `Tema` ao contexto do egui; fontes; widgets reutilizáveis (ex.: `botao_primario`) |
| `ficheiro.rs` | `EstadoFicheiro`, `AcaoFicheiro`, diálogos abrir/guardar |
| `editar.rs` | `Historico` de desfazer/refazer |
| `procura.rs` | `Procura` — procura, substituição, contagem e navegação |
| `preferencias.rs` | `JanelaPreferencias` — edita `Config` e persiste |
| `ver.rs` | `AcaoVer` — zoom e guardar configuração |
| `fontes.rs` | `listar_fontes_sistema()` |

### 3.2 Fluxo de interação

```
input/atalhos ──► app.rs ──► barra.rs (menus) ──► ResultadoBarra ──► app.rs
                                 │
              ficheiro.rs ◄──────┼──────► procura.rs / preferencias.rs / ver.rs
                                 │
                          editar.rs (Historico)
                                 │
                        config.rs (persistência)
```

Padrão a manter: **cada módulo devolve ações** (enums `Acao*` / structs `Resultado*`) e o `app.rs` decide e coordena — evita acoplamento direto entre submódulos.

## 4. Roadmap por fases

Cada fase é independente e terminada quando os respetivos itens do [CHECKLIST.md](CHECKLIST.md) estiverem fechados e `cargo build` compilar sem avisos.

### Fase 0 — Base funcional ✅ (concluída)
Janela com decorações configuráveis; barra de menus com ícones; novo/abrir/guardar/guardar como; desfazer/refazer; procura e substituição; números de linha, quebra de linha, linha atual destacada, barra de estado; temas Sistema/Claro/Escuro com paleta GTK4-like em `lib.rs`; preferências com i18n (PT/EN/ES); configuração persistente; zoom.

### Fase 1 — Edição e ficheiros robustos
Tornar a manipulação de ficheiros e o histórico dignos de uso diário:
- `Historico` com cursor, agrupamento por operação (palavra/linha) e limite de memória;
- aviso de alterações não guardadas ao sair/abrir/novo (dialogo Guardar? Descartar? Cancelar);
- ficheiros recentes (menu + persistência na `Config`);
- guardar automático funcional (temporizador ou ao perder foco);
- deteção de alterações externas ao ficheiro aberto;
- codificação: deteção e conversão UTF-8 / Latin-1 na abertura.

### Fase 2 — Procura e substituição avançadas
- substituir com pré-visualização e navegação ocorrência a ocorrência (anterior/seguinte);
- opções: sensível a maiúsculas, palavra inteira, expressões regulares;
- realce de todas as ocorrências no texto;
- "Ir para linha" (`Ctrl+G`);
- pesquisa incremental enquanto se escreve.

### Fase 3 — Conforto de escrita
- ecrã inteiro (`F11`);
- painel/linha de estatísticas: linhas, palavras, carateres, seleção;
- conversões de texto: maiúsculas, minúsculas, capitalizar (na seleção);
- inserir data/hora (`Ctrl+D`);
- duplicar/mover linhas; ordenar linhas da seleção;
- status bar com posição do cursor (linha:coluna) e tab size efetivo.

### Fase 4 — Documentos múltiplos (separadores)
- bar strip de separadores; um `EstadoFicheiro` + `Historico` por documento;
- fechar separador com aviso de não guardado;
- restauração da sessão (abrir os ficheiros da última sessão);
- arrastar para reordenar.

### Fase 5 — Qualidade e distribuição
- testes unitários para `config`, `editar`, `procura`, `lib.rs` (cores/temas);
- CI em GitHub Actions (build + testes + clippy em Linux);
- ícone da aplicação e ficheiro `.desktop`;
- empacotamento: `tar.gz` de release; avaliar Flatpak;
- `README` com capturas de ecrã; etiqueta `v1.0`.

## 5. Convenções de trabalho

- Uma fase por ciclo de trabalho; commits pequenos e descritivos (estilo existente: `feat:`, `chore:`, `fix:` — em português).
- Novos campos de `Config` ⇒ atualizar `Default`, `carregar`, `guardar`, `Textos` (PT/EN/ES) e `JanelaPreferencias`.
- Novos itens de menu ⇒ estender o menu em `barra.rs` + `Acao*` respetiva + atalho em `app.rs::processar_atalhos`.
- Estilos só via `lib.rs`/`estilo.rs`; nunca cores literalmente nos widgets.
