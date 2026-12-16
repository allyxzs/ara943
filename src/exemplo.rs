//! Tentativas fictícias de exemplo embutidas (o mesmo arquivo de
//! `exemplo/tentativas.txt`), para demo, página e testes usarem
//! exatamente os mesmos dados rotulados.

use crate::lab::{analisar_texto, Tentativa};

/// Texto das tentativas de exemplo, embutido na compilação.
pub const TENTATIVAS_EXEMPLO: &str = include_str!("../exemplo/tentativas.txt");

/// Data de referência fixa da demonstração (determinística, offline).
pub const DATA_REFERENCIA: &str = "2026-12-16";

/// Tentativas de exemplo já analisadas (o arquivo embutido é válido).
pub fn tentativas_exemplo() -> Vec<Tentativa> {
    analisar_texto(TENTATIVAS_EXEMPLO).expect("exemplo/tentativas.txt deve ser válido")
}
