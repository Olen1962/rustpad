# CHECKLIST.md — Progresso por Fases

Marca os itens concluídos. O âmbito detalhado de cada fase está em [PROJECT.md](PROJECT.md). Uma fase só se considera fechada quando todos os itens estiverem `[x]` e `cargo build` compilar sem avisos.

## Fase 0 — Base funcional ✅

- [x] Janela `eframe` com tamanho mínimo e decorações do sistema configuráveis
- [x] Barra de menus com ícones (SVG/PNG) e cache (`IconCache`)
- [x] Novo, abrir, guardar, guardar como (`AcaoFicheiro`)
- [x] Indicador de modificações no título da janela
- [x] Desfazer / refazer (`Historico`)
- [x] Procura e substituição (ocorrência atual / todas) com contador
- [x] Números de linha, quebra de linha, destacar linha atual
- [x] Barra de estado com mensagens e erros
- [x] Zoom (tamanho da fonte) via menu Ver
- [x] Temas Sistema / Claro / Escuro com paleta GTK4-like em `lib.rs`
- [x] Seleção de fonte a partir das fontes do sistema
- [x] Tabulação: largura e espaços vs. tab; indentação automática
- [x] Janela de preferências
- [x] i18n: Português, English, Español (`Textos`)
- [x] Configuração persistente em `~/.config/rustpad/config.txt` (respeita `XDG_CONFIG_HOME`)
- [x] `#![forbid(unsafe_code)]` em toda a base de código

## Fase 1 — Edição e ficheiros robustos

- [x] `Historico` por diferenças (desfazer/refazer sem copiar o texto completo)
- [ ] Restaurar posição do cursor ao desfazer/refazer
- [x] Agrupamento de operações no histórico (por pausa de escrita)
- [x] Limite de memória do histórico (500 passos / 4 MB)
- [x] Aviso de alterações não guardadas ao sair (atalho, menu e botão ✕ do gestor de janelas)
- [x] Aviso de alterações não guardadas ao abrir/novo/fechar documento
- [x] Menu "Ficheiros recentes" com persistência na `Config`
- [x] Guardar automático funcional (temporizador configurável nas preferências)
- [x] Deteção de alterações externas ao ficheiro aberto (recarregar / ignorar)
- [x] Codificação: deteção e suporte a UTF-8 / Latin-1 (indicada na barra de estado)
- [x] Testes unitários do histórico

## Fase 2 — Procura e substituição avançadas

- [ ] Substituir ocorrência a ocorrência com anterior/seguinte
- [ ] Opção "sensível a maiúsculas"
- [ ] Opção "palavra inteira"
- [ ] Expressões regulares
- [ ] Realce de todas as ocorrências no editor
- [ ] Pesquisa incremental durante a escrita
- [ ] "Ir para linha" (`Ctrl+G`)

## Fase 3 — Conforto de escrita

- [x] Árvore de diretórios incorporada no diálogo Abrir/Guardar (pastas expansíveis à esquerda, ficheiros à direita)
- [x] Zonas de redimensionamento dos diálogos mais generosas (raio de captura aumentado)
- [ ] Ecrã inteiro (`F11`)
- [ ] Estatísticas: linhas, palavras, carateres e seleção
- [ ] Conversões de texto na seleção: maiúsculas, minúsculas, capitalizar
- [ ] Inserir data/hora (`Ctrl+D`)
- [ ] Duplicar linha; mover linha para cima/baixo
- [ ] Ordenar linhas da seleção
- [ ] Posição do cursor (linha:coluna) na barra de estado

## Fase 4 — Documentos múltiplos (separadores)

- [ ] Barra de separadores; um `EstadoFicheiro` + `Historico` por documento
- [ ] Abrir ficheiro em novo separador
- [ ] Fechar separador com aviso de não guardado
- [ ] Arrastar para reordenar separadores
- [ ] Restauração da sessão (últimos documentos abertos)

## Fase 5 — Qualidade e distribuição

- [ ] Testes unitários: `config` (carregar/guardar/validação)
- [ ] Testes unitários: `editar` (histórico)
- [ ] Testes unitários: `procura` (contagem/substituição)
- [ ] Testes unitários: `lib.rs` (cores, contraste, conversões)
- [ ] CI: GitHub Actions com build + testes + clippy (Linux)
- [ ] Ícone da aplicação e ficheiro `.desktop`
- [ ] Empacotamento `tar.gz` de release; avaliar Flatpak
- [ ] Capturas de ecrã no README
- [ ] Etiqueta `v1.0`
