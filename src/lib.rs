//! ARA 943 · Jailbreak Lab — tentativas de fuga estudadas e bloqueadas.
//!
//! Laboratório DEFENSIVO e rotulado, 100% local em português: um
//! classificador de brinquedo por sinais abstratos (nomes de padrões
//! genéricos, nunca instruções de fuga nem prompts de bypass reais),
//! quatro camadas de defesa simuladas (grades, sensores, porta
//! giratória e registro) e o livro de registro das tentativas fictícias
//! bloqueadas. Só stdlib: nenhuma crate externa, nenhuma rede (o
//! servidor escuta apenas em 127.0.0.1).

pub mod exemplo;
pub mod grafico;
pub mod json;
pub mod lab;
pub mod web;
