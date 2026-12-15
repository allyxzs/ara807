//! ARA 807 · Roteiros — estrutura, diálogos e revisão, 100% local.
//!
//! Parser de roteiro em formato Fountain simplificado, estatísticas
//! (cenas, falas por personagem, % de diálogo, páginas ≈ minutos),
//! mapa de estrutura em 3 atos, revisão automática e exportação HTML
//! formatado como roteiro. Só stdlib: nenhuma crate externa, nenhuma
//! rede (o servidor escuta apenas em 127.0.0.1).

pub mod exemplo;
pub mod grafico;
pub mod json;
pub mod nucleo;
pub mod web;
