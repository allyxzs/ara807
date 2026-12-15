//! CLI do ARA 807 · Roteiros: demo, analisar, exportar, grafico, serve.

use std::process::ExitCode;

use ara807::exemplo::{roteiro_demo, ROTEIRO_DEMO};
use ara807::grafico::grafico_svg;
use ara807::nucleo::{analisar_fonte, exportar_html, relatorio_texto};
use ara807::web::{servir, PORTA_PADRAO};

const AJUDA: &str = "\
ARA 807 · Roteiros — cada cena uma ficha, cada ficha um alfinete
Estrutura, diálogos e revisão para cinema e séries, 100% local.

Uso:
  ara807 demo                  analisa o roteiro embutido (\"O Farol da Maré Baixa\")
  ara807 analisar <arquivo>    analisa um roteiro em formato Fountain
  ara807 exportar [arquivo] [saida.html]
                               exporta HTML formatado como roteiro
                               (sem arquivo, usa o da demo)
  ara807 grafico [caminho]     gera o SVG do arco de cenas (padrão: assets/grafico.svg)
  ara807 serve [porta]         quadro de cortiça em http://127.0.0.1:8070/
  ara807 --version             versão
  ara807 help                  esta ajuda

Fountain simplificado: Title:/Author:, INT./EXT. cabeçalhos, PERSONAGEM
em caixa alta seguido do diálogo, (parentéticos), CORTE PARA: transições.

Nada sai da sua máquina: o servidor escuta só em 127.0.0.1 e não há rede,
contas nem telemetria. Sem crates externas — só a stdlib do Rust.";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let comando = args.first().map(|s| s.as_str()).unwrap_or("help");
    match comando {
        "demo" => {
            println!("ARA 807 · Roteiros — demonstração");
            print!("{}", relatorio_texto(&roteiro_demo()));
            ExitCode::SUCCESS
        }
        "analisar" => {
            let Some(caminho) = args.get(1) else {
                eprintln!("uso: ara807 analisar <arquivo.fountain>\n\n{}", AJUDA);
                return ExitCode::from(2);
            };
            match std::fs::read_to_string(caminho) {
                Ok(fonte) => {
                    println!("ARA 807 · Roteiros — análise de {}", caminho);
                    print!("{}", relatorio_texto(&analisar_fonte(&fonte)));
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("não consegui ler {}: {}", caminho, e);
                    ExitCode::from(2)
                }
            }
        }
        "exportar" => {
            let fonte = match args.get(1) {
                Some(caminho) => match std::fs::read_to_string(caminho) {
                    Ok(f) => f,
                    Err(e) => {
                        eprintln!("não consegui ler {}: {}", caminho, e);
                        return ExitCode::from(2);
                    }
                },
                None => ROTEIRO_DEMO.to_string(),
            };
            let html = exportar_html(&analisar_fonte(&fonte));
            match args.get(2) {
                Some(saida) => match std::fs::write(saida, &html) {
                    Ok(()) => {
                        println!("roteiro exportado para {} ({} bytes)", saida, html.len());
                        ExitCode::SUCCESS
                    }
                    Err(e) => {
                        eprintln!("não consegui gravar {}: {}", saida, e);
                        ExitCode::from(2)
                    }
                },
                None => {
                    print!("{}", html);
                    ExitCode::SUCCESS
                }
            }
        }
        "grafico" => {
            let caminho = args
                .get(1)
                .cloned()
                .unwrap_or_else(|| "assets/grafico.svg".to_string());
            match std::fs::write(&caminho, grafico_svg()) {
                Ok(()) => {
                    println!("gráfico gravado em {}", caminho);
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("não consegui gravar {}: {}", caminho, e);
                    ExitCode::from(2)
                }
            }
        }
        "serve" => {
            let porta = match args.get(1) {
                None => PORTA_PADRAO,
                Some(p) => match p.parse::<u16>() {
                    Ok(p) => p,
                    Err(_) => {
                        eprintln!("porta inválida: {} (padrão {})", p, PORTA_PADRAO);
                        return ExitCode::from(2);
                    }
                },
            };
            match servir(porta) {
                Ok(()) => ExitCode::SUCCESS,
                Err(e) => {
                    eprintln!("não consegui abrir o quadro em 127.0.0.1:{}: {}", porta, e);
                    ExitCode::from(2)
                }
            }
        }
        "--version" | "version" => {
            println!("ara807 1.0.0");
            ExitCode::SUCCESS
        }
        "help" | "--help" | "-h" => {
            println!("{}", AJUDA);
            ExitCode::SUCCESS
        }
        outro => {
            eprintln!("comando desconhecido: {}\n\n{}", outro, AJUDA);
            ExitCode::from(2)
        }
    }
}
