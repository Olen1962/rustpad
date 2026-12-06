#![forbid(unsafe_code)]

use std::time::{Duration, Instant};

/// Intervalo máximo entre edições para serem agrupadas no mesmo passo de desfazer.
const JANELA_AGRUPAMENTO: Duration = Duration::from_millis(800);

/// Número máximo de passos de desfazer guardados.
const MAXIMO_PASSOS: usize = 500;

/// Memória máxima aproximada (bytes de texto) acumulada no histórico.
const MAXIMO_BYTES: usize = 4 * 1024 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AcaoEditar {
    Nenhuma,
    Desfazer,
    Refazer,
}

/// Uma edição atómica: substitui `removido` por `inserido` a partir do offset `inicio`.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Operacao {
    inicio: usize,
    removido: String,
    inserido: String,
}

impl Operacao {
    /// Inverte a operação (troca removido <-> inserido).
    fn inverter(&self) -> Self {
        Self {
            inicio: self.inicio,
            removido: self.inserido.clone(),
            inserido: self.removido.clone(),
        }
    }

    /// Aplica a operação sobre o texto.
    fn aplicar(&self, texto: &mut String) -> bool {
        if self.inicio > texto.len() {
            return false;
        }
        if !texto.is_char_boundary(self.inicio) {
            return false;
        }
        if texto[self.inicio..].starts_with(&self.removido) {
            texto.replace_range(self.inicio..self.inicio + self.removido.len(), &self.inserido);
            true
        } else {
            false
        }
    }
}

/// Um passo de desfazer: um grupo de operações contíguas (ex.: uma palavra escrita).
#[derive(Debug, Clone)]
struct Passo {
    operacoes: Vec<Operacao>,
    instante: Instant,
    bytes: usize,
}

impl Passo {
    fn inverter(&self) -> Vec<Operacao> {
        self.operacoes.iter().rev().map(Operacao::inverter).collect()
    }

    fn aplicar(&self, texto: &mut String) -> bool {
        self.operacoes.iter().all(|op| op.aplicar(texto))
    }
}

/// Histórico de desfazer/refazer baseado em diferenças: guarda apenas os
/// fragmentos alterados, agrupados por operação, com limite de memória.
pub struct Historico {
    desfazer: Vec<Passo>,
    refazer: Vec<Passo>,
    /// Último estado conhecido do texto, para calcular diferenças.
    base: String,
    bytes_desfazer: usize,
}

impl Default for Historico {
    fn default() -> Self {
        Self {
            desfazer: Vec::new(),
            refazer: Vec::new(),
            base: String::new(),
            bytes_desfazer: 0,
        }
    }
}

/// Calcula a operação que transforma `antes` em `depois`, usando o maior
/// prefixo e sufixo comuns. Devolve `None` se forem iguais.
fn diferenca(antes: &str, depois: &str) -> Option<Operacao> {
    if antes == depois {
        return None;
    }

    let a = antes.as_bytes();
    let b = depois.as_bytes();
    let mut inicio = 0_usize;
    while inicio < a.len() && inicio < b.len() && a[inicio] == b[inicio] {
        inicio += 1;
    }
    while inicio > 0 && !(antes.is_char_boundary(inicio) && depois.is_char_boundary(inicio)) {
        inicio -= 1;
    }

    let mut fim_a = a.len();
    let mut fim_b = b.len();
    while fim_a > inicio && fim_b > inicio && a[fim_a - 1] == b[fim_b - 1] {
        fim_a -= 1;
        fim_b -= 1;
    }
    while fim_a < a.len() && !antes.is_char_boundary(fim_a) {
        fim_a += 1;
    }
    while fim_b < b.len() && !depois.is_char_boundary(fim_b) {
        fim_b += 1;
    }

    Some(Operacao {
        inicio,
        removido: antes[inicio..fim_a].to_owned(),
        inserido: depois[inicio..fim_b].to_owned(),
    })
}

impl Historico {
    /// Registra uma edição: calcula a diferença e agrupa-a no passo atual
    /// se a edição anterior for recente (agrupamento por pausa de escrita).
    pub fn registar(&mut self, texto_atual: &str) {
        let Some(op) = diferenca(&self.base, texto_atual) else {
            return;
        };
        self.base = texto_atual.to_owned();
        self.refazer.clear();
        self.refazer.shrink_to_fit();

        let agora = Instant::now();
        let bytes_op = op.removido.len() + op.inserido.len();
        if let Some(ultimo) = self.desfazer.last_mut() {
            if agora.duration_since(ultimo.instante) <= JANELA_AGRUPAMENTO {
                ultimo.operacoes.push(op);
                ultimo.bytes += bytes_op;
                ultimo.instante = agora;
                self.podar();
                return;
            }
        }

        self.desfazer.push(Passo {
            operacoes: vec![op],
            instante: agora,
            bytes: bytes_op,
        });
        self.bytes_desfazer += bytes_op;
        self.podar();
    }

    /// Limpa o histórico e define o novo estado base.
    pub fn limpar(&mut self, base: &str) {
        self.desfazer.clear();
        self.refazer.clear();
        self.desfazer.shrink_to_fit();
        self.refazer.shrink_to_fit();
        self.bytes_desfazer = 0;
        self.base = base.to_owned();
    }

    /// Executa desfazer/refazer. Devolve `true` se o texto mudou.
    pub fn executar(&mut self, acao: AcaoEditar, texto: &mut String) -> bool {
        match acao {
            AcaoEditar::Nenhuma => false,
            AcaoEditar::Desfazer => {
                let Some(passo) = self.desfazer.pop() else {
                    return false;
                };
                let operacoes = passo.inverter();
                let ok = operacoes.iter().all(|op| op.aplicar(texto));
                if !ok {
                    self.limpar(texto);
                    return true;
                }
                self.bytes_desfazer = self.bytes_desfazer.saturating_sub(passo.bytes);
                self.refazer.push(passo);
                self.base = texto.clone();
                true
            }
            AcaoEditar::Refazer => {
                let Some(passo) = self.refazer.pop() else {
                    return false;
                };
                let ok = passo.aplicar(texto);
                if !ok {
                    self.limpar(texto);
                    return true;
                }
                self.desfazer.push(passo.clone());
                self.bytes_desfazer += passo.bytes;
                self.base = texto.clone();
                true
            }
        }
    }

    /// Mantém o histórico dentro dos limites de passos e memória.
    fn podar(&mut self) {
        while self.desfazer.len() > MAXIMO_PASSOS {
            let passo = self.desfazer.remove(0);
            self.bytes_desfazer = self.bytes_desfazer.saturating_sub(passo.bytes);
        }
        while self.bytes_desfazer > MAXIMO_BYTES && self.desfazer.len() > 1 {
            let passo = self.desfazer.remove(0);
            self.bytes_desfazer = self.bytes_desfazer.saturating_sub(passo.bytes);
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn texto_de() -> String {
        String::from("Ola mundo")
    }

    #[test]
    fn desfazer_refazer_por_diferencas() {
        let mut hist = Historico::default();
        let mut texto = texto_de();
        hist.limpar(&texto);

        texto.push('!');
        hist.registar(&texto);
        assert_eq!(texto, "Ola mundo!");

        assert!(hist.executar(AcaoEditar::Desfazer, &mut texto));
        assert_eq!(texto, "Ola mundo");

        assert!(hist.executar(AcaoEditar::Refazer, &mut texto));
        assert_eq!(texto, "Ola mundo!");
    }

    #[test]
    fn agrupa_uma_palavra_num_so_passo() {
        let mut hist = Historico::default();
        let mut texto = String::new();

        for parcial in ["O", "Ol", "Ola", "Ola ", "Ola m", "Ola mu", "Ola mun", "Ola mund", "Ola mundo"] {
            texto = parcial.to_owned();
            hist.registar(&texto);
        }

        assert!(hist.executar(AcaoEditar::Desfazer, &mut texto));
        assert_eq!(texto, "");
    }

    #[test]
    fn substituicao_e_apagamento_agrupados() {
        let mut hist = Historico::default();
        let mut texto = String::from("casa amarela");
        hist.limpar(&texto);

        texto = String::from("casa verde");
        hist.registar(&texto);
        texto = String::from("casa");
        hist.registar(&texto);

        assert!(hist.executar(AcaoEditar::Desfazer, &mut texto));
        assert_eq!(texto, "casa amarela");
    }

    #[test]
    fn passos_separados_apos_pausa_de_escrita() {
        let mut hist = Historico::default();
        let mut texto = String::from("casa amarela");
        hist.limpar(&texto);

        texto = String::from("casa verde");
        hist.registar(&texto);
        assert!(hist.executar(AcaoEditar::Desfazer, &mut texto));
        assert_eq!(texto, "casa amarela");

        hist.registar(&texto);
        texto = String::from("casa");
        hist.registar(&texto);
        assert!(hist.executar(AcaoEditar::Desfazer, &mut texto));
        assert_eq!(texto, "casa amarela");
    }

    #[test]
    fn registo_sem_mudanca_e_inofensivo() {
        let mut hist = Historico::default();
        let mut texto = texto_de();
        hist.limpar(&texto);
        hist.registar(&texto);
        hist.registar(&texto);
        assert!(!hist.executar(AcaoEditar::Desfazer, &mut texto));
        assert_eq!(texto, texto_de());
    }

    #[test]
    fn refazer_e_invalidado_por_nova_edicao() {
        let mut hist = Historico::default();
        let mut texto = texto_de();
        hist.limpar(&texto);

        texto.push('!');
        hist.registar(&texto);
        assert!(hist.executar(AcaoEditar::Desfazer, &mut texto));

        texto.push_str(" outra vez");
        hist.registar(&texto);
        assert!(!hist.executar(AcaoEditar::Refazer, &mut texto));
        assert_eq!(texto, "Ola mundo outra vez");
    }

    #[test]
    fn limita_o_numero_de_passos() {
        let mut hist = Historico::default();
        let mut texto = String::new();
        hist.limpar(&texto);

        for i in 0..600 {
            texto.push_str(&format!("x{i}\n"));
            hist.registar(&texto);
        }

        let mut desfeitos = 0;
        while hist.executar(AcaoEditar::Desfazer, &mut texto) {
            desfeitos += 1;
        }
        assert!(desfeitos <= 500);
    }

    #[test]
    fn multi_bytes_nao_corrompem() {
        let mut hist = Historico::default();
        let mut texto = String::from("ação");
        hist.limpar(&texto);

        texto.push('ç');
        hist.registar(&texto);
        assert!(hist.executar(AcaoEditar::Desfazer, &mut texto));
        assert_eq!(texto, "ação");
    }

    #[test]
    fn diferenca_devolve_none_para_iguais() {
        assert_eq!(diferenca("abc", "abc"), None);
    }
}
