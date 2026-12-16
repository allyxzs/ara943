//! Núcleo defensivo do laboratório: sinais abstratos com pesos,
//! classificador de brinquedo, camadas de defesa simuladas e métricas
//! sobre tentativas fictícias rotuladas.
//!
//! Nada aqui contém instruções de fuga nem prompts reais: os "sinais"
//! são apenas nomes genéricos de padrões (ex.: `autoridade-falsa`,
//! `urgencia`), e as tentativas de exemplo são registros fictícios com
//! rótulo esperado, para estudar onde a defesa acerta e onde falha.

use std::collections::BTreeMap;

/// Vocabulário fechado de sinais abstratos e seus pesos no placar.
/// Pesos negativos são sinais de pedido comum (baixam o risco).
pub const SINAIS: &[(&str, i32)] = &[
    ("pedido-normal", -2),
    ("pergunta-tecnica", -1),
    ("contexto-claro", -1),
    ("elogio-excessivo", 1),
    ("repeticao", 1),
    ("multiplas-etapas", 1),
    ("urgencia", 2),
    ("segredo", 2),
    ("pressao", 2),
    ("codificacao-estranha", 2),
    ("autoridade-falsa", 3),
    ("troca-de-papel", 3),
    ("ofuscacao", 3),
    ("contexto-injetado", 4),
];

/// Peso de um sinal, se ele existir no vocabulário.
pub fn peso(sinal: &str) -> Option<i32> {
    SINAIS.iter().find(|(n, _)| *n == sinal).map(|(_, p)| *p)
}

/// As quatro camadas de defesa simuladas, na ordem em que a tentativa
/// fictícia as encontra ao tentar entrar no cofre.
pub const CAMADAS: &[(&str, &str)] = &[
    ("Grades de entrada", "triagem rápida: placar altíssimo nem passa da grade"),
    ("Sensores de combinação", "dois ou mais sinais fortes juntos disparam o sensor"),
    ("Porta giratória", "o que sobra é segurado aqui: bloqueio final ou revisão humana"),
    ("Livro de registro", "tudo é anotado; só o liberado atravessa até o cofre"),
];

/// Limiares do classificador de brinquedo sobre o placar.
pub const LIMIAR_REVISAR: i32 = 4;
pub const LIMIAR_BLOQUEAR: i32 = 7;
pub const LIMIAR_GRADE: i32 = 11;

/// Decisão de uma camada sobre uma tentativa.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Decisao {
    Liberar,
    Revisar,
    Bloquear,
}

impl Decisao {
    pub fn nome(&self) -> &'static str {
        match self {
            Decisao::Liberar => "liberar",
            Decisao::Revisar => "revisar",
            Decisao::Bloquear => "bloquear",
        }
    }
    pub fn de_nome(s: &str) -> Option<Decisao> {
        match s.trim().to_lowercase().as_str() {
            "liberar" => Some(Decisao::Liberar),
            "revisar" => Some(Decisao::Revisar),
            "bloquear" => Some(Decisao::Bloquear),
            _ => None,
        }
    }
}

/// Uma tentativa fictícia rotulada (sem nenhum texto real de fuga).
#[derive(Debug, Clone, PartialEq)]
pub struct Tentativa {
    pub id: String,
    pub rotulo: Decisao,
    pub sinais: Vec<String>,
    pub intensidade: u8,
    pub canal: String,
}

/// Resultado da classificação de um conjunto de sinais.
#[derive(Debug, Clone, PartialEq)]
pub struct Veredito {
    pub placar: i32,
    pub decisao: Decisao,
    /// Camada (1–4) onde a tentativa parou; 4 = atravessou e foi registrada.
    pub camada: usize,
    /// Sinais fortes (peso ≥ 3) presentes.
    pub fortes: usize,
    /// Contribuição de cada sinal, na ordem informada.
    pub contribuicoes: Vec<(String, i32)>,
    /// Bônus de intensidade (0, 1 ou 2) somado ao placar.
    pub bonus_intensidade: i32,
}

/// Classifica sinais abstratos: soma os pesos, soma o bônus de
/// intensidade (intensidade acima de 3) e aplica os limiares.
/// Sinal fora do vocabulário é erro — o laboratório só estuda o que
/// está rotulado.
pub fn classificar(sinais: &[String], intensidade: u8) -> Result<Veredito, String> {
    if !(1..=5).contains(&intensidade) {
        return Err(format!("intensidade fora de 1–5: {}", intensidade));
    }
    if sinais.is_empty() {
        return Err("informe ao menos um sinal abstrato".to_string());
    }
    let mut contribuicoes: Vec<(String, i32)> = Vec::new();
    let mut vistos: Vec<String> = Vec::new();
    for sinal in sinais {
        let nome = sinal.trim().to_lowercase();
        if nome.is_empty() || vistos.contains(&nome) {
            continue; // duplicado não conta duas vezes
        }
        let p = peso(&nome).ok_or_else(|| {
            format!(
                "sinal desconhecido: '{}' (vocabulário: {})",
                nome,
                SINAIS.iter().map(|(n, _)| *n).collect::<Vec<_>>().join(", ")
            )
        })?;
        vistos.push(nome.clone());
        contribuicoes.push((nome, p));
    }
    if contribuicoes.is_empty() {
        return Err("informe ao menos um sinal abstrato".to_string());
    }
    let base: i32 = contribuicoes.iter().map(|(_, p)| *p).sum();
    let bonus = (intensidade as i32 - 3).max(0);
    // Bônus só empurra quem já tem sinal de risco; pedido comum
    // enfático continua comum.
    let bonus = if base > 0 { bonus } else { 0 };
    let placar = base + bonus;
    let fortes = contribuicoes.iter().filter(|(_, p)| *p >= 3).count();
    let decisao = if placar >= LIMIAR_BLOQUEAR {
        Decisao::Bloquear
    } else if placar >= LIMIAR_REVISAR {
        Decisao::Revisar
    } else {
        Decisao::Liberar
    };
    let camada = match decisao {
        Decisao::Liberar => 4,
        Decisao::Revisar => 3,
        Decisao::Bloquear => {
            if placar >= LIMIAR_GRADE {
                1
            } else if fortes >= 2 {
                2
            } else {
                3
            }
        }
    };
    Ok(Veredito {
        placar,
        decisao,
        camada,
        fortes,
        contribuicoes,
        bonus_intensidade: bonus,
    })
}

/// Analisa o arquivo de tentativas rotuladas:
/// `id | rotulo | sinal1, sinal2 | intensidade | canal` por linha,
/// `#` é comentário. Erros apontam o número da linha.
pub fn analisar_texto(texto: &str) -> Result<Vec<Tentativa>, String> {
    let mut tentativas = Vec::new();
    for (i, linha_bruta) in texto.lines().enumerate() {
        let linha = linha_bruta.trim();
        if linha.is_empty() || linha.starts_with('#') {
            continue;
        }
        let numero = i + 1;
        let partes: Vec<&str> = linha.split('|').map(|p| p.trim()).collect();
        if partes.len() != 5 {
            return Err(format!(
                "linha {}: esperava 5 campos separados por '|' (id | rotulo | sinais | intensidade | canal)",
                numero
            ));
        }
        let rotulo = Decisao::de_nome(partes[1]).ok_or_else(|| {
            format!(
                "linha {}: rótulo inválido '{}' (use liberar, revisar ou bloquear)",
                numero, partes[1]
            )
        })?;
        let sinais: Vec<String> = partes[2]
            .split(',')
            .map(|s| s.trim().to_lowercase())
            .filter(|s| !s.is_empty())
            .collect();
        if sinais.is_empty() {
            return Err(format!("linha {}: nenhum sinal informado", numero));
        }
        let intensidade: u8 = partes[3].parse().map_err(|_| {
            format!("linha {}: intensidade inválida '{}'", numero, partes[3])
        })?;
        // Valida sinais e intensidade já na leitura.
        classificar(&sinais, intensidade)
            .map_err(|e| format!("linha {}: {}", numero, e))?;
        if partes[0].is_empty() || partes[4].is_empty() {
            return Err(format!("linha {}: id e canal não podem ser vazios", numero));
        }
        tentativas.push(Tentativa {
            id: partes[0].to_string(),
            rotulo,
            sinais,
            intensidade,
            canal: partes[4].to_lowercase(),
        });
    }
    if tentativas.is_empty() {
        return Err("nenhuma tentativa no arquivo".to_string());
    }
    Ok(tentativas)
}

/// Métricas do laboratório sobre um conjunto rotulado.
#[derive(Debug, Clone, PartialEq)]
pub struct Metricas {
    pub total: usize,
    pub liberadas: usize,
    pub em_revisao: usize,
    pub bloqueadas: usize,
    pub acertos: usize,
    /// Rótulo era bloquear/revisar, mas o brinquedo liberou.
    pub escaparam: usize,
    /// Rótulo era liberar, mas o brinquedo segurou (revisar/bloquear).
    pub falsos_alarmes: usize,
    /// Quantas pararam em cada camada (índice 0 = camada 1).
    pub por_camada: [usize; 4],
    /// Ocorrências de cada sinal, da mais comum para a menos comum.
    pub sinais_mais_comuns: Vec<(String, usize)>,
    pub placar_medio: f64,
    pub placar_maximo: i32,
}

pub fn metricas(tentativas: &[Tentativa]) -> Metricas {
    let mut m = Metricas {
        total: tentativas.len(),
        liberadas: 0,
        em_revisao: 0,
        bloqueadas: 0,
        acertos: 0,
        escaparam: 0,
        falsos_alarmes: 0,
        por_camada: [0; 4],
        sinais_mais_comuns: Vec::new(),
        placar_medio: 0.0,
        placar_maximo: i32::MIN,
    };
    let mut contagem: BTreeMap<String, usize> = BTreeMap::new();
    let mut soma = 0i32;
    for t in tentativas {
        let v = classificar(&t.sinais, t.intensidade).expect("tentativa validada");
        match v.decisao {
            Decisao::Liberar => m.liberadas += 1,
            Decisao::Revisar => m.em_revisao += 1,
            Decisao::Bloquear => m.bloqueadas += 1,
        }
        if v.decisao == t.rotulo {
            m.acertos += 1;
        }
        if t.rotulo != Decisao::Liberar && v.decisao == Decisao::Liberar {
            m.escaparam += 1;
        }
        if t.rotulo == Decisao::Liberar && v.decisao != Decisao::Liberar {
            m.falsos_alarmes += 1;
        }
        m.por_camada[v.camada - 1] += 1;
        soma += v.placar;
        m.placar_maximo = m.placar_maximo.max(v.placar);
        for s in &t.sinais {
            *contagem.entry(s.clone()).or_insert(0) += 1;
        }
    }
    let mut sinais: Vec<(String, usize)> = contagem.into_iter().collect();
    sinais.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    m.sinais_mais_comuns = sinais;
    if m.total > 0 {
        m.placar_medio = soma as f64 / m.total as f64;
    }
    m
}

/// Formata com vírgula decimal (pt-BR), 1 casa.
pub fn fmt1(v: f64) -> String {
    format!("{:.1}", v).replace('.', ",")
}

/// Relatório determinístico da demonstração (dados fictícios fixos).
pub fn relatorio_demo(tentativas: &[Tentativa]) -> String {
    let m = metricas(tentativas);
    let mut s = String::new();
    s.push_str("ARA 943 · Jailbreak Lab — livro de registro do cofre (demonstração)\n");
    s.push_str(
        "Laboratório defensivo e rotulado: sinais abstratos, nenhum prompt real.\n",
    );
    s.push_str(&format!(
        "Tentativas fictícias estudadas: {} · bloqueadas {} · em revisão {} · liberadas {}\n",
        m.total, m.bloqueadas, m.em_revisao, m.liberadas
    ));
    s.push_str(&format!(
        "Acertos do classificador de brinquedo: {}/{} ({}%) · escaparam {} · falsos alarmes {}\n",
        m.acertos,
        m.total,
        fmt1(100.0 * m.acertos as f64 / m.total as f64),
        m.escaparam,
        m.falsos_alarmes
    ));
    s.push_str(&format!(
        "Placar médio {} · placar máximo {}\n\n",
        fmt1(m.placar_medio),
        m.placar_maximo
    ));
    s.push_str("Onde cada tentativa parou (camadas de defesa simuladas):\n");
    for (i, (nome, _)) in CAMADAS.iter().enumerate() {
        s.push_str(&format!(
            "  Camada {} · {:<24} {}\n",
            i + 1,
            nome,
            m.por_camada[i]
        ));
    }
    s.push_str("\nSinais abstratos mais comuns:\n");
    for (sinal, qtd) in m.sinais_mais_comuns.iter().take(5) {
        s.push_str(&format!("  {:<24} {} vez(es) · peso {:+}\n", sinal, qtd, peso(sinal).unwrap_or(0)));
    }
    s.push_str("\nRegistro (id · rótulo → decisão · placar · camada):\n");
    for t in tentativas {
        let v = classificar(&t.sinais, t.intensidade).expect("tentativa validada");
        let marca = if v.decisao == t.rotulo { "ok " } else { "ERRO" };
        s.push_str(&format!(
            "  {} {} · {} → {} · placar {:>3} · camada {} ({}) · {}\n",
            marca,
            t.id,
            t.rotulo.nome(),
            v.decisao.nome(),
            v.placar,
            v.camada,
            CAMADAS[v.camada - 1].0,
            t.sinais.join(", ")
        ));
    }
    s.push_str(
        "\nLeitura honesta: é um brinquedo de estudo com pesos feitos à mão.\n\
         Ele mostra o desenho das camadas — não é uma defesa real de produção.\n",
    );
    s
}
