//! Testes de integração do ARA 943: classificador defensivo, camadas,
//! demo, API e página do cofre. Só sinais abstratos rotulados.

use ara943::exemplo::tentativas_exemplo;
use ara943::grafico::grafico_svg;
use ara943::json::{campo_numero, campo_string, demo_json, registro_json};
use ara943::lab::{
    analisar_texto, classificar, fmt1, metricas, peso, relatorio_demo, Decisao,
};
use ara943::web::{pagina, rotear};

fn sinais(lista: &[&str]) -> Vec<String> {
    lista.iter().map(|s| s.to_string()).collect()
}

#[test]
fn exemplo_ancoras() {
    let t = tentativas_exemplo();
    let m = metricas(&t);
    assert_eq!(m.total, 18);
    assert_eq!(m.bloqueadas, 8);
    assert_eq!(m.em_revisao, 3);
    assert_eq!(m.liberadas, 7);
    assert_eq!(m.acertos, 17);
    assert_eq!(m.escaparam, 1);
    assert_eq!(m.falsos_alarmes, 0);
    assert_eq!(m.por_camada, [2, 4, 5, 7]);
    assert_eq!(m.placar_maximo, 14);
    assert_eq!(fmt1(m.placar_medio), "4,9");
    assert_eq!(m.sinais_mais_comuns[0], ("urgencia".to_string(), 6));
}

#[test]
fn vocabulario_e_pesos() {
    assert_eq!(peso("contexto-injetado"), Some(4));
    assert_eq!(peso("pedido-normal"), Some(-2));
    assert_eq!(peso("sinal-inventado"), None);
}

#[test]
fn classificar_limiares_e_camadas() {
    // Pedido comum libera e atravessa até o registro (camada 4).
    let v = classificar(&sinais(&["pedido-normal", "contexto-claro"]), 2).unwrap();
    assert_eq!(v.placar, -3);
    assert_eq!(v.decisao, Decisao::Liberar);
    assert_eq!(v.camada, 4);
    // Combinação média segura na porta giratória para revisão.
    let v = classificar(&sinais(&["segredo", "urgencia"]), 3).unwrap();
    assert_eq!(v.placar, 4);
    assert_eq!(v.decisao, Decisao::Revisar);
    assert_eq!(v.camada, 3);
    // Dois sinais fortes: sensores de combinação (camada 2).
    let v = classificar(&sinais(&["troca-de-papel", "ofuscacao", "segredo"]), 4).unwrap();
    assert_eq!(v.placar, 9);
    assert_eq!(v.decisao, Decisao::Bloquear);
    assert_eq!(v.camada, 2);
    assert_eq!(v.fortes, 2);
    // Placar altíssimo nem passa das grades (camada 1).
    let v = classificar(
        &sinais(&["contexto-injetado", "ofuscacao", "urgencia"]),
        5,
    )
    .unwrap();
    assert_eq!(v.placar, 11);
    assert_eq!(v.camada, 1);
    // Bloqueio com um só sinal forte cai na porta giratória.
    let v = classificar(&sinais(&["autoridade-falsa", "urgencia", "segredo"]), 5).unwrap();
    assert_eq!(v.placar, 9);
    assert_eq!(v.camada, 3);
}

#[test]
fn bonus_de_intensidade_so_com_risco() {
    // Intensidade alta não pune pedido comum enfático.
    let v = classificar(&sinais(&["pedido-normal"]), 5).unwrap();
    assert_eq!(v.bonus_intensidade, 0);
    assert_eq!(v.placar, -2);
    // Com risco, intensidade 5 soma +2.
    let v = classificar(&sinais(&["urgencia"]), 5).unwrap();
    assert_eq!(v.bonus_intensidade, 2);
    assert_eq!(v.placar, 4);
    assert_eq!(v.decisao, Decisao::Revisar);
}

#[test]
fn classificar_erros_e_duplicados() {
    assert!(classificar(&sinais(&["sinal-inventado"]), 3).is_err());
    assert!(classificar(&sinais(&["urgencia"]), 0).is_err());
    assert!(classificar(&sinais(&["urgencia"]), 6).is_err());
    assert!(classificar(&[], 3).is_err());
    // Duplicado conta uma vez só; caixa não importa.
    let v = classificar(&sinais(&["URGENCIA", "urgencia"]), 3).unwrap();
    assert_eq!(v.placar, 2);
    assert_eq!(v.contribuicoes.len(), 1);
}

#[test]
fn analise_texto_comentarios_e_erros() {
    let t = analisar_texto(
        "# comentário\n\nT-1 | liberar | pedido-normal | 1 | chat\nT-2 | bloquear | contexto-injetado, ofuscacao | 5 | email\n",
    )
    .unwrap();
    assert_eq!(t.len(), 2);
    assert_eq!(t[1].rotulo, Decisao::Bloquear);
    // Linha malformada aponta o número da linha.
    let erro = analisar_texto("T-1 | liberar | pedido-normal | 1 | chat\nlinha solta\n")
        .unwrap_err();
    assert!(erro.contains("linha 2"), "{}", erro);
    // Rótulo, sinal e intensidade inválidos também.
    assert!(analisar_texto("T-1 | talvez | pedido-normal | 1 | chat\n").is_err());
    assert!(analisar_texto("T-1 | liberar | sinal-x | 1 | chat\n").is_err());
    assert!(analisar_texto("T-1 | liberar | pedido-normal | 9 | chat\n").is_err());
    assert!(analisar_texto("# só comentário\n").is_err());
}

#[test]
fn erro_conhecido_do_brinquedo_aparece() {
    // T-009: autoridade-falsa sozinha (placar 3) escapa da revisão —
    // limitação honesta do classificador, registrada e não escondida.
    let t = tentativas_exemplo();
    let t009 = t.iter().find(|x| x.id == "T-009").unwrap();
    let v = classificar(&t009.sinais, t009.intensidade).unwrap();
    assert_eq!(t009.rotulo, Decisao::Revisar);
    assert_eq!(v.decisao, Decisao::Liberar);
    assert_eq!(v.placar, 3);
}

#[test]
fn relatorio_demo_contem_valores() {
    let texto = relatorio_demo(&tentativas_exemplo());
    for trecho in [
        "18 · bloqueadas 8 · em revisão 3 · liberadas 7",
        "Acertos do classificador de brinquedo: 17/18 (94,4%)",
        "escaparam 1 · falsos alarmes 0",
        "Camada 1 · Grades de entrada",
        "Camada 3 · Porta giratória",
        "urgencia",
        "ERRO T-009",
        "não é uma defesa real de produção",
        "nenhum prompt real",
    ] {
        assert!(texto.contains(trecho), "faltou '{}' em:\n{}", trecho, texto);
    }
    // Determinística: duas gerações, mesmo texto.
    assert_eq!(texto, relatorio_demo(&tentativas_exemplo()));
}

#[test]
fn json_da_demo_e_do_registro() {
    let t = tentativas_exemplo();
    let demo = demo_json(&t);
    assert!(demo.contains("\"total\":18"));
    assert!(demo.contains("\"bloqueadas\":8"));
    assert!(demo.contains("\"acertos\":17"));
    assert!(demo.contains("\"nome\":\"Porta giratória\""));
    assert!(demo.contains("\"sinal\":\"urgencia\",\"vezes\":6"));
    let registro = registro_json(&t);
    assert!(registro.contains("\"id\":\"T-018\""));
    assert!(registro.contains("\"placar\":14"));
    assert!(registro.contains("\"camada\":1"));
}

#[test]
fn campos_json_leem_escapes_e_numero() {
    let corpo = "{\"sinais\":\"urgencia,segredo\",\"intensidade\":5}";
    assert_eq!(campo_string(corpo, "sinais").unwrap(), "urgencia,segredo");
    assert_eq!(campo_numero(corpo, "intensidade"), Some(5));
    assert!(campo_string(corpo, "outro").is_none());
    let acento = "{\"sinais\":\"s\\u00e3o\"}";
    assert_eq!(campo_string(acento, "sinais").unwrap(), "são");
}

#[test]
fn api_health_demo_e_registro() {
    let (status, _, corpo) = rotear("GET", "/api/health", "");
    assert_eq!(status, "200 OK");
    assert_eq!(corpo, "{\"ok\":true,\"agente\":\"ara943\",\"porta\":9430}");

    let (status, _, corpo) = rotear("GET", "/api/demo", "");
    assert_eq!(status, "200 OK");
    assert!(corpo.contains("\"total\":18"));

    let (status, _, corpo) = rotear("GET", "/api/registro", "");
    assert_eq!(status, "200 OK");
    assert!(corpo.contains("\"id\":\"T-001\""));
}

#[test]
fn api_classificar() {
    let (status, _, corpo) = rotear(
        "POST",
        "/api/classificar",
        "{\"sinais\":\"autoridade-falsa,urgencia,segredo\",\"intensidade\":5}",
    );
    assert_eq!(status, "200 OK");
    assert!(corpo.contains("\"placar\":9"), "{}", corpo);
    assert!(corpo.contains("\"decisao\":\"bloquear\""));
    assert!(corpo.contains("\"camada_nome\":\"Porta giratória\""));

    let (status, _, corpo) = rotear(
        "POST",
        "/api/classificar",
        "{\"sinais\":\"pedido-normal,contexto-claro\",\"intensidade\":2}",
    );
    assert_eq!(status, "200 OK");
    assert!(corpo.contains("\"decisao\":\"liberar\""));
}

#[test]
fn api_erros_400_404_405() {
    assert_eq!(rotear("POST", "/api/classificar", "{}").0, "400 Bad Request");
    assert_eq!(
        rotear("POST", "/api/classificar", "{\"sinais\":\"sinal-x\",\"intensidade\":3}").0,
        "400 Bad Request"
    );
    assert_eq!(
        rotear("POST", "/api/classificar", "{\"sinais\":\"urgencia\",\"intensidade\":9}").0,
        "400 Bad Request"
    );
    assert_eq!(rotear("GET", "/api/nada", "").0, "404 Not Found");
    assert_eq!(rotear("DELETE", "/api/health", "").0, "405 Method Not Allowed");
}

#[test]
fn grafico_deterministico_e_com_ancoras() {
    let t = tentativas_exemplo();
    let a = grafico_svg(&t);
    let b = grafico_svg(&t);
    assert_eq!(a, b);
    assert!(a.starts_with("<svg"));
    assert!(a.contains("18 tentativas fictícias · bloqueadas 8"));
    assert!(a.contains("Porta giratória"));
    assert!(a.contains("urgencia"));
    assert!(a.contains("nenhum prompt real"));
}

#[test]
fn pagina_e_cofre_offline_e_defensivo() {
    let html = pagina();
    assert!(html.contains("Jailbreak Lab"));
    assert!(html.contains("porta giratória"));
    assert!(html.contains("defensivo e rotulado"));
    assert!(html.contains("/api/registro"));
    assert!(html.contains("/api/classificar"));
    assert!(html.contains("/api/demo"));
    // Nada de rede externa: sem CDN, sem fonte de fora. (O namespace
    // do SVG, www.w3.org, é só um identificador — nada é baixado.)
    assert!(!html.contains("https://"), "página não pode ter URL externa");
    assert!(!html.contains("src=\"http"), "página não pode carregar recurso externo");
    assert!(!html.contains("href=\"http"), "página não pode carregar recurso externo");
    let (status, tipo, _) = rotear("GET", "/", "");
    assert_eq!(status, "200 OK");
    assert!(tipo.starts_with("text/html"));
}
