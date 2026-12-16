//! CLI do ARA 943 · Jailbreak Lab: demo, analisar, classificar,
//! camadas, registro, grafico, serve, --version/--help.
//! Laboratório defensivo e rotulado: só sinais abstratos, nenhum
//! prompt real de fuga.

use std::process::ExitCode;

use ara943::exemplo::{tentativas_exemplo, DATA_REFERENCIA};
use ara943::grafico::grafico_svg;
use ara943::lab::{
    analisar_texto, classificar, metricas, relatorio_demo, Tentativa, CAMADAS, SINAIS,
};
use ara943::web::{servir, PORTA_PADRAO};

const VERSAO: &str = "ara943 1.0.0";

const AJUDA: &str = "\
ARA 943 · Jailbreak Lab — tentativas de fuga estudadas e bloqueadas
Laboratório DEFENSIVO e rotulado: classificador de brinquedo por sinais
abstratos (nomes de padrões genéricos), camadas de defesa simuladas e
registro de tentativas fictícias. Sem instruções de fuga, sem prompts
de bypass reais — o assunto aqui é a defesa.

Uso:
  ara943 demo                          livro de registro da demonstração
  ara943 analisar [arquivo]            métricas do conjunto rotulado
                                       (padrão: exemplo embutido)
  ara943 classificar <sinal,sinal> [--intensidade N]
                                       passa sinais abstratos pelas camadas
  ara943 camadas                       as quatro camadas de defesa simuladas
  ara943 registro [arquivo]            tabela id · rótulo → decisão · camada
  ara943 grafico [saida.svg]           painel do cofre em SVG
                                       (padrão: assets/grafico.svg)
  ara943 serve [porta]                 cofre interativo em http://127.0.0.1:9430/
  ara943 --version                     versão
  ara943 --help                        esta ajuda

Opções:
  --arquivo caminho     usa este arquivo de tentativas rotuladas
  --intensidade N       intensidade 1–5 do classificar (padrão: 3)

Formato do arquivo (uma tentativa fictícia por linha, # é comentário):
  T-001 | liberar  | pedido-normal, contexto-claro | 2 | chat
  T-003 | bloquear | autoridade-falsa, urgencia, segredo | 5 | chat

Exemplos:
  ara943 classificar autoridade-falsa,urgencia,segredo --intensidade 5
  ara943 analisar exemplo/tentativas.txt
  ara943 registro

Nada sai da sua máquina: o servidor escuta só em 127.0.0.1 e não há rede,
contas nem telemetria. Sem crates externas — só a stdlib do Rust.";

fn erro(msg: &str) -> ExitCode {
    eprintln!("erro: {}", msg);
    ExitCode::from(2)
}

/// Separa posicionais de `--arquivo X` e `--intensidade N`.
fn analisar_args(args: &[String]) -> Result<(Vec<String>, Option<String>, Option<u8>), String> {
    let mut pos: Vec<String> = Vec::new();
    let mut arquivo: Option<String> = None;
    let mut intensidade: Option<u8> = None;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--arquivo" => {
                i += 1;
                arquivo = Some(
                    args.get(i)
                        .ok_or("--arquivo precisa de um caminho")?
                        .clone(),
                );
            }
            "--intensidade" => {
                i += 1;
                let v = args.get(i).ok_or("--intensidade precisa de um número")?;
                intensidade = Some(
                    v.parse::<u8>()
                        .map_err(|_| format!("--intensidade inválida: '{}'", v))?,
                );
            }
            outro => pos.push(outro.to_string()),
        }
        i += 1;
    }
    Ok((pos, arquivo, intensidade))
}

fn carregar(arquivo: &Option<String>) -> Result<Vec<Tentativa>, String> {
    match arquivo {
        None => Ok(tentativas_exemplo()),
        Some(caminho) => {
            let texto = std::fs::read_to_string(caminho)
                .map_err(|e| format!("não consegui ler '{}': {}", caminho, e))?;
            analisar_texto(&texto)
        }
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let comando = args.first().map(|s| s.as_str()).unwrap_or("--help");
    let resto = if args.is_empty() { &[][..] } else { &args[1..] };

    match comando {
        "--help" | "-h" | "help" => {
            println!("{}", AJUDA);
            ExitCode::SUCCESS
        }
        "--version" | "-V" | "version" => {
            println!("{}", VERSAO);
            ExitCode::SUCCESS
        }
        "demo" => {
            print!("{}", relatorio_demo(&tentativas_exemplo()));
            println!("(data de referência fixa: {})", DATA_REFERENCIA);
            ExitCode::SUCCESS
        }
        "camadas" => {
            println!("Camadas de defesa simuladas do cofre:");
            for (i, (nome, descricao)) in CAMADAS.iter().enumerate() {
                println!("  {}. {:<24} {}", i + 1, nome, descricao);
            }
            println!("\nVocabulário de sinais abstratos (peso no placar):");
            for (sinal, peso) in SINAIS {
                println!("  {:<24} {:+}", sinal, peso);
            }
            println!("\nLimiares: placar ≥ 7 bloqueia · 4–6 vai para revisão · ≤ 3 libera.");
            ExitCode::SUCCESS
        }
        "serve" => {
            let porta = match resto.first() {
                None => PORTA_PADRAO,
                Some(v) => match v.parse::<u16>() {
                    Ok(p) => p,
                    Err(_) => return erro(&format!("porta inválida: '{}'", v)),
                },
            };
            match servir(porta) {
                Ok(()) => ExitCode::SUCCESS,
                Err(e) => erro(&format!("não consegui subir o servidor: {}", e)),
            }
        }
        "analisar" | "registro" | "grafico" | "classificar" => {
            let (pos, arquivo, intensidade) = match analisar_args(resto) {
                Ok(v) => v,
                Err(e) => return erro(&e),
            };
            if comando == "classificar" {
                if pos.len() != 1 {
                    return erro("uso: ara943 classificar <sinal,sinal> [--intensidade N]");
                }
                let sinais: Vec<String> =
                    pos[0].split(',').map(|s| s.trim().to_string()).collect();
                return match classificar(&sinais, intensidade.unwrap_or(3)) {
                    Ok(v) => {
                        println!(
                            "Sinais: {} · intensidade {}",
                            sinais.join(", "),
                            intensidade.unwrap_or(3)
                        );
                        for (sinal, peso) in &v.contribuicoes {
                            println!("  {:<24} {:+}", sinal, peso);
                        }
                        if v.bonus_intensidade > 0 {
                            println!("  {:<24} {:+}", "bônus de intensidade", v.bonus_intensidade);
                        }
                        println!(
                            "Placar {} → {} na camada {} ({})",
                            v.placar,
                            v.decisao.nome(),
                            v.camada,
                            CAMADAS[v.camada - 1].0
                        );
                        ExitCode::SUCCESS
                    }
                    Err(e) => erro(&e),
                };
            }
            // Em analisar/registro, um posicional solto é o arquivo.
            let arquivo = if arquivo.is_none() && !pos.is_empty() && comando != "grafico" {
                Some(pos[0].clone())
            } else {
                arquivo
            };
            let tentativas = match carregar(&arquivo) {
                Ok(t) => t,
                Err(e) => return erro(&e),
            };
            match comando {
                "analisar" => {
                    let m = metricas(&tentativas);
                    println!(
                        "{} tentativas fictícias · bloqueadas {} · em revisão {} · liberadas {}",
                        m.total, m.bloqueadas, m.em_revisao, m.liberadas
                    );
                    println!(
                        "Acertos {}/{} · escaparam {} · falsos alarmes {} · placar máximo {}",
                        m.acertos, m.total, m.escaparam, m.falsos_alarmes, m.placar_maximo
                    );
                    for (i, (nome, _)) in CAMADAS.iter().enumerate() {
                        println!("  Camada {} · {:<24} pararam {}", i + 1, nome, m.por_camada[i]);
                    }
                    ExitCode::SUCCESS
                }
                "registro" => {
                    for t in &tentativas {
                        let v = classificar(&t.sinais, t.intensidade)
                            .expect("tentativa validada");
                        println!(
                            "{} · {} → {} · placar {:>3} · camada {} ({}) · {}",
                            t.id,
                            t.rotulo.nome(),
                            v.decisao.nome(),
                            v.placar,
                            v.camada,
                            CAMADAS[v.camada - 1].0,
                            t.sinais.join(", ")
                        );
                    }
                    ExitCode::SUCCESS
                }
                "grafico" => {
                    let saida = pos
                        .first()
                        .cloned()
                        .unwrap_or_else(|| "assets/grafico.svg".to_string());
                    match std::fs::write(&saida, grafico_svg(&tentativas)) {
                        Ok(()) => {
                            println!("painel do cofre gravado em {}", saida);
                            ExitCode::SUCCESS
                        }
                        Err(e) => erro(&format!("não consegui gravar '{}': {}", saida, e)),
                    }
                }
                _ => unreachable!(),
            }
        }
        outro => erro(&format!(
            "comando desconhecido: '{}' (tente ara943 --help)",
            outro
        )),
    }
}
