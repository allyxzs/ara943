//! JSON mínimo escrito à mão (sem crates): serialização das respostas
//! da API e leitura de campos do corpo dos POSTs.

use crate::lab::{classificar, metricas, peso, Tentativa, Veredito, CAMADAS, SINAIS};

/// Escapa uma string para JSON (aspas, barra, controles).
pub fn escapar(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

fn aspas(s: &str) -> String {
    format!("\"{}\"", escapar(s))
}

pub fn veredito_json(v: &Veredito) -> String {
    let contribuicoes: Vec<String> = v
        .contribuicoes
        .iter()
        .map(|(sinal, p)| format!("{{\"sinal\":{},\"peso\":{}}}", aspas(sinal), p))
        .collect();
    format!(
        "{{\"placar\":{},\"decisao\":{},\"camada\":{},\"camada_nome\":{},\"fortes\":{},\"bonus_intensidade\":{},\"contribuicoes\":[{}]}}",
        v.placar,
        aspas(v.decisao.nome()),
        v.camada,
        aspas(CAMADAS[v.camada - 1].0),
        v.fortes,
        v.bonus_intensidade,
        contribuicoes.join(",")
    )
}

pub fn tentativa_json(t: &Tentativa) -> String {
    let v = classificar(&t.sinais, t.intensidade).expect("tentativa validada");
    let sinais: Vec<String> = t.sinais.iter().map(|s| aspas(s)).collect();
    format!(
        "{{\"id\":{},\"rotulo\":{},\"sinais\":[{}],\"intensidade\":{},\"canal\":{},\"veredito\":{}}}",
        aspas(&t.id),
        aspas(t.rotulo.nome()),
        sinais.join(","),
        t.intensidade,
        aspas(&t.canal),
        veredito_json(&v)
    )
}

/// Resumo da demonstração: métricas, camadas e vocabulário de sinais.
pub fn demo_json(tentativas: &[Tentativa]) -> String {
    let m = metricas(tentativas);
    let camadas: Vec<String> = CAMADAS
        .iter()
        .enumerate()
        .map(|(i, (nome, descricao))| {
            format!(
                "{{\"numero\":{},\"nome\":{},\"descricao\":{},\"pararam\":{}}}",
                i + 1,
                aspas(nome),
                aspas(descricao),
                m.por_camada[i]
            )
        })
        .collect();
    let sinais: Vec<String> = SINAIS
        .iter()
        .map(|(nome, p)| format!("{{\"sinal\":{},\"peso\":{}}}", aspas(nome), p))
        .collect();
    let comuns: Vec<String> = m
        .sinais_mais_comuns
        .iter()
        .take(5)
        .map(|(sinal, qtd)| {
            format!(
                "{{\"sinal\":{},\"vezes\":{},\"peso\":{}}}",
                aspas(sinal),
                qtd,
                peso(sinal).unwrap_or(0)
            )
        })
        .collect();
    format!(
        "{{\"total\":{},\"bloqueadas\":{},\"em_revisao\":{},\"liberadas\":{},\"acertos\":{},\"escaparam\":{},\"falsos_alarmes\":{},\"placar_medio\":{:.2},\"placar_maximo\":{},\"camadas\":[{}],\"vocabulario\":[{}],\"sinais_mais_comuns\":[{}]}}",
        m.total,
        m.bloqueadas,
        m.em_revisao,
        m.liberadas,
        m.acertos,
        m.escaparam,
        m.falsos_alarmes,
        m.placar_medio,
        m.placar_maximo,
        camadas.join(","),
        sinais.join(","),
        comuns.join(",")
    )
}

pub fn registro_json(tentativas: &[Tentativa]) -> String {
    let itens: Vec<String> = tentativas.iter().map(tentativa_json).collect();
    format!("{{\"tentativas\":[{}]}}", itens.join(","))
}

/// Lê um campo string de um objeto JSON simples: `"campo": "valor"`,
/// com escapes básicos e `\uXXXX`. Suficiente para os POSTs da API local.
pub fn campo_string(corpo: &str, campo: &str) -> Option<String> {
    let chave = format!("\"{}\"", campo);
    let inicio = corpo.find(&chave)? + chave.len();
    let resto = corpo[inicio..].trim_start();
    let resto = resto.strip_prefix(':')?.trim_start();
    let mut chars = resto.chars();
    if chars.next()? != '"' {
        return None;
    }
    let mut out = String::new();
    let mut it = chars.peekable();
    while let Some(c) = it.next() {
        match c {
            '"' => return Some(out),
            '\\' => match it.next()? {
                '"' => out.push('"'),
                '\\' => out.push('\\'),
                '/' => out.push('/'),
                'n' => out.push('\n'),
                'r' => out.push('\r'),
                't' => out.push('\t'),
                'b' => out.push('\u{0008}'),
                'f' => out.push('\u{000C}'),
                'u' => {
                    let hex: String = it.by_ref().take(4).collect();
                    let codigo = u32::from_str_radix(&hex, 16).ok()?;
                    out.push(char::from_u32(codigo)?);
                }
                _ => return None,
            },
            c => out.push(c),
        }
    }
    None
}

/// Lê um campo numérico inteiro de um objeto JSON simples.
pub fn campo_numero(corpo: &str, campo: &str) -> Option<i64> {
    let chave = format!("\"{}\"", campo);
    let inicio = corpo.find(&chave)? + chave.len();
    let resto = corpo[inicio..].trim_start().strip_prefix(':')?.trim_start();
    let digitos: String = resto
        .chars()
        .take_while(|c| c.is_ascii_digit() || *c == '-')
        .collect();
    digitos.parse().ok()
}
