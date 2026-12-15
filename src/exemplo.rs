//! Roteiro de demonstração (o mesmo arquivo de exemplo/, embutido).

use crate::nucleo::{analisar_fonte, Roteiro};

pub const ROTEIRO_DEMO: &str = include_str!("../exemplo/roteiro.fountain");

pub fn roteiro_demo() -> Roteiro {
    analisar_fonte(ROTEIRO_DEMO)
}
