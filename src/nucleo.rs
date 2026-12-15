//! Núcleo do ARA 807 · Roteiros: parser Fountain simplificado, estatísticas,
//! estrutura em 3 atos, revisão e exportação HTML. Só stdlib.

use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq)]
pub enum Tipo {
    Cabecalho,
    Acao,
    Personagem,
    Dialogo,
    Parentetico,
    Transicao,
}

#[derive(Debug, Clone)]
pub struct Elemento {
    pub tipo: Tipo,
    pub texto: String,
    pub personagem: Option<String>,
    pub cena: usize, // índice da cena (0-based); usize::MAX antes da 1ª cena
}

#[derive(Debug, Clone)]
pub struct Cena {
    pub numero: usize,
    pub cabecalho: String,
    pub falas: usize,
    pub palavras_dialogo: usize,
    pub palavras_acao: usize,
    pub personagens: Vec<String>,
    pub paginas: f64,
    pub ato: usize,
}

#[derive(Debug, Clone)]
pub struct Roteiro {
    pub titulo: String,
    pub autor: String,
    pub elementos: Vec<Elemento>,
    pub cenas: Vec<Cena>,
}

fn eh_cabecalho(linha: &str) -> bool {
    let mai = linha.to_uppercase();
    ["INT.", "EXT.", "INT/EXT", "INT ", "EXT ", "EST.", "I/E"]
        .iter()
        .any(|p| mai.starts_with(p))
        || (linha.starts_with('.') && linha.len() > 1 && !linha.starts_with(".."))
}

fn eh_transicao(linha: &str) -> bool {
    let mai = linha.to_uppercase();
    (mai.ends_with("TO:") || mai.ends_with("PARA:") || mai == "FADE OUT."
        || mai == "FADE IN:")
        && linha == mai
}

fn eh_personagem(linha: &str) -> bool {
    // Caixa alta (com acentos), sem ponto final de frase, curta.
    let letras: Vec<char> = linha.chars().filter(|c| c.is_alphabetic()).collect();
    !letras.is_empty()
        && letras.iter().all(|c| c.is_uppercase())
        && linha.chars().count() <= 40
        && !linha.ends_with('.')
        && !linha.ends_with(':')
        && !linha.ends_with('!')
        && !linha.ends_with('?')
}

fn nome_personagem(linha: &str) -> String {
    // "MARINA (V.O.)" -> "MARINA"; "JOÃO ^" (diálogo simultâneo) -> "JOÃO"
    let base = linha.split('(').next().unwrap_or(linha);
    base.trim().trim_end_matches('^').trim().to_string()
}

pub fn palavras(texto: &str) -> usize {
    texto.split_whitespace().count()
}

/// Linhas formatadas estimadas de um elemento (padrão de roteiro:
/// ação ~60 caracteres/linha, diálogo ~33, personagem 1 linha + respiro).
fn linhas_formatadas(e: &Elemento) -> f64 {
    let n = e.texto.chars().count() as f64;
    match e.tipo {
        Tipo::Cabecalho => 2.0,
        Tipo::Acao => (n / 60.0).ceil() + 1.0,
        Tipo::Personagem => 2.0,
        Tipo::Dialogo => (n / 33.0).ceil(),
        Tipo::Parentetico => 1.0,
        Tipo::Transicao => 2.0,
    }
}

/// 55 linhas formatadas ≈ 1 página ≈ 1 minuto de tela.
pub const LINHAS_POR_PAGINA: f64 = 55.0;

pub fn analisar_fonte(fonte: &str) -> Roteiro {
    let linhas: Vec<&str> = fonte.lines().collect();
    let mut titulo = String::new();
    let mut autor = String::new();
    let mut elementos: Vec<Elemento> = Vec::new();
    let mut i = 0usize;
    // página de título: "Chave: valor" até a primeira linha em branco
    while i < linhas.len() {
        let l = linhas[i].trim();
        if l.is_empty() {
            i += 1;
            break;
        }
        if let Some((chave, valor)) = l.split_once(':') {
            match chave.trim().to_lowercase().as_str() {
                "title" | "título" | "titulo" => titulo = valor.trim().to_string(),
                "author" | "autor" | "authors" | "autores" => {
                    autor = valor.trim().to_string()
                }
                _ => {}
            }
            i += 1;
        } else {
            break;
        }
    }
    let mut cena_atual: Option<usize> = None;
    let mut falante: Option<String> = None;
    let mut anterior_branco = true;
    while i < linhas.len() {
        let bruto = linhas[i];
        let linha = bruto.trim();
        i += 1;
        if linha.is_empty() {
            anterior_branco = true;
            falante = None;
            continue;
        }
        let cena_idx = cena_atual.unwrap_or(usize::MAX);
        if eh_cabecalho(linha) {
            let cab = linha.trim_start_matches('.').trim().to_string();
            elementos.push(Elemento {
                tipo: Tipo::Cabecalho,
                texto: cab,
                personagem: None,
                cena: cena_atual.map(|c| c + 1).unwrap_or(0),
            });
            cena_atual = Some(cena_atual.map(|c| c + 1).unwrap_or(0));
            falante = None;
        } else if eh_transicao(linha) {
            elementos.push(Elemento {
                tipo: Tipo::Transicao,
                texto: linha.to_string(),
                personagem: None,
                cena: cena_idx,
            });
            falante = None;
        } else if anterior_branco
            && eh_personagem(linha)
            && linhas.get(i).map(|l| !l.trim().is_empty()).unwrap_or(false)
        {
            let nome = nome_personagem(linha);
            elementos.push(Elemento {
                tipo: Tipo::Personagem,
                texto: linha.to_string(),
                personagem: Some(nome.clone()),
                cena: cena_idx,
            });
            falante = Some(nome);
        } else if falante.is_some() && linha.starts_with('(') && linha.ends_with(')') {
            elementos.push(Elemento {
                tipo: Tipo::Parentetico,
                texto: linha.to_string(),
                personagem: falante.clone(),
                cena: cena_idx,
            });
        } else if let Some(nome) = &falante {
            // continua o diálogo (junta linhas seguidas do mesmo bloco)
            if let Some(ultimo) = elementos.last_mut() {
                if ultimo.tipo == Tipo::Dialogo
                    && ultimo.personagem.as_deref() == Some(nome.as_str())
                    && !anterior_branco
                {
                    ultimo.texto.push(' ');
                    ultimo.texto.push_str(linha);
                    anterior_branco = false;
                    continue;
                }
            }
            elementos.push(Elemento {
                tipo: Tipo::Dialogo,
                texto: linha.to_string(),
                personagem: Some(nome.clone()),
                cena: cena_idx,
            });
        } else {
            elementos.push(Elemento {
                tipo: Tipo::Acao,
                texto: linha.to_string(),
                personagem: None,
                cena: cena_idx,
            });
        }
        anterior_branco = false;
    }
    if titulo.is_empty() {
        titulo = "Sem título".to_string();
    }
    let mut roteiro = Roteiro {
        titulo,
        autor,
        elementos,
        cenas: Vec::new(),
    };
    roteiro.cenas = montar_cenas(&roteiro.elementos);
    roteiro
}

fn montar_cenas(elementos: &[Elemento]) -> Vec<Cena> {
    let mut cenas: Vec<Cena> = Vec::new();
    for e in elementos {
        if e.tipo == Tipo::Cabecalho {
            cenas.push(Cena {
                numero: cenas.len() + 1,
                cabecalho: e.texto.clone(),
                falas: 0,
                palavras_dialogo: 0,
                palavras_acao: 0,
                personagens: Vec::new(),
                paginas: 0.0,
                ato: 1,
            });
        }
        if let Some(cena) = cenas.last_mut() {
            cena.paginas += linhas_formatadas(e) / LINHAS_POR_PAGINA;
            match e.tipo {
                Tipo::Dialogo => {
                    cena.falas += 1;
                    cena.palavras_dialogo += palavras(&e.texto);
                    if let Some(p) = &e.personagem {
                        if !cena.personagens.contains(p) {
                            cena.personagens.push(p.clone());
                        }
                    }
                }
                Tipo::Acao => cena.palavras_acao += palavras(&e.texto),
                _ => {}
            }
        }
    }
    // ato pelo ponto médio da cena na paginação total: 1 até 25%, 2 até 75%
    let total: f64 = cenas.iter().map(|c| c.paginas).sum();
    let mut acumulado = 0.0;
    for cena in cenas.iter_mut() {
        let meio = if total > 0.0 {
            (acumulado + cena.paginas / 2.0) / total
        } else {
            0.0
        };
        cena.ato = if meio < 0.25 {
            1
        } else if meio < 0.75 {
            2
        } else {
            3
        };
        acumulado += cena.paginas;
    }
    cenas
}

#[derive(Debug, Clone)]
pub struct Estatisticas {
    pub cenas: usize,
    pub falas: usize,
    pub palavras_dialogo: usize,
    pub palavras_acao: usize,
    pub pct_dialogo: f64,
    pub paginas: f64,
    pub minutos: f64,
    pub falas_por_personagem: Vec<(String, usize, usize)>, // nome, falas, palavras
    pub cenas_por_ato: [usize; 3],
    pub paginas_por_ato: [f64; 3],
    pub virada_1: Option<usize>,
    pub meio: Option<usize>,
    pub virada_2: Option<usize>,
}

pub fn estatisticas(r: &Roteiro) -> Estatisticas {
    let mut por_personagem: BTreeMap<String, (usize, usize)> = BTreeMap::new();
    let mut falas = 0;
    let mut palavras_dialogo = 0;
    let mut palavras_acao = 0;
    for e in &r.elementos {
        match e.tipo {
            Tipo::Dialogo => {
                falas += 1;
                let p = palavras(&e.texto);
                palavras_dialogo += p;
                if let Some(nome) = &e.personagem {
                    let entrada = por_personagem.entry(nome.clone()).or_default();
                    entrada.0 += 1;
                    entrada.1 += p;
                }
            }
            Tipo::Acao => palavras_acao += palavras(&e.texto),
            _ => {}
        }
    }
    let total_palavras = palavras_dialogo + palavras_acao;
    let pct_dialogo = if total_palavras > 0 {
        palavras_dialogo as f64 / total_palavras as f64 * 100.0
    } else {
        0.0
    };
    let paginas: f64 = r
        .elementos
        .iter()
        .map(|e| linhas_formatadas(e) / LINHAS_POR_PAGINA)
        .sum();
    let mut falas_por_personagem: Vec<(String, usize, usize)> = por_personagem
        .into_iter()
        .map(|(n, (f, p))| (n, f, p))
        .collect();
    falas_por_personagem.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    let mut cenas_por_ato = [0usize; 3];
    let mut paginas_por_ato = [0.0f64; 3];
    for c in &r.cenas {
        cenas_por_ato[c.ato - 1] += 1;
        paginas_por_ato[c.ato - 1] += c.paginas;
    }
    // cena cujo fim fica mais perto de 25% / 50% / 75% da paginação
    let perto = |alvo: f64| -> Option<usize> {
        if r.cenas.is_empty() || paginas <= 0.0 {
            return None;
        }
        let mut acumulado = 0.0;
        let mut melhor: Option<(usize, f64)> = None;
        for c in &r.cenas {
            acumulado += c.paginas;
            let distancia = (acumulado / paginas - alvo).abs();
            if melhor.map(|(_, d)| distancia < d).unwrap_or(true) {
                melhor = Some((c.numero, distancia));
            }
        }
        melhor.map(|(n, _)| n)
    };
    Estatisticas {
        cenas: r.cenas.len(),
        falas,
        palavras_dialogo,
        palavras_acao,
        pct_dialogo,
        paginas,
        minutos: paginas, // 1 página ≈ 1 minuto
        falas_por_personagem,
        cenas_por_ato,
        paginas_por_ato,
        virada_1: perto(0.25),
        meio: perto(0.50),
        virada_2: perto(0.75),
    }
}

/// Revisão automática: apontamentos determinísticos, em ordem estável.
pub fn revisao(r: &Roteiro) -> Vec<String> {
    let mut notas = Vec::new();
    let media = if r.cenas.is_empty() {
        0.0
    } else {
        r.cenas.iter().map(|c| c.paginas).sum::<f64>() / r.cenas.len() as f64
    };
    for cena in &r.cenas {
        if cena.paginas > 2.5 || (r.cenas.len() >= 6 && cena.paginas > 2.0 * media) {
            notas.push(format!(
                "Cena {} longa demais: {} páginas estimadas (média das cenas: {}) — considere dividir.",
                cena.numero,
                fmt1(cena.paginas),
                fmt1(media)
            ));
        }
        if cena.falas == 0 {
            notas.push(format!(
                "Cena {} sem diálogo: só ação — é respiro ou esquecimento?",
                cena.numero
            ));
        }
    }
    // personagem que some: última aparição antes de 60% das cenas
    let total = r.cenas.len();
    let mut ultima: BTreeMap<String, usize> = BTreeMap::new();
    let mut primeira: BTreeMap<String, usize> = BTreeMap::new();
    let mut contagem: BTreeMap<String, usize> = BTreeMap::new();
    for cena in &r.cenas {
        for p in &cena.personagens {
            primeira.entry(p.clone()).or_insert(cena.numero);
            ultima.insert(p.clone(), cena.numero);
        }
    }
    for e in &r.elementos {
        if e.tipo == Tipo::Dialogo {
            if let Some(p) = &e.personagem {
                *contagem.entry(p.clone()).or_default() += 1;
            }
        }
    }
    if total >= 4 {
        for (nome, &ult) in &ultima {
            let falas = contagem.get(nome).copied().unwrap_or(0);
            if falas >= 2 && (ult as f64) < total as f64 * 0.6 {
                notas.push(format!(
                    "{} some depois da cena {} (de {}): personagem esquecido ou saída definitiva?",
                    nome, ult, total
                ));
            }
            if falas == 1 {
                notas.push(format!(
                    "{} tem uma única fala (cena {}): vale dar nome a quem fala uma vez?",
                    nome,
                    primeira.get(nome).copied().unwrap_or(0)
                ));
            }
        }
    }
    // diálogos repetidos (texto normalizado idêntico)
    let mut vistos: BTreeMap<String, Vec<usize>> = BTreeMap::new();
    for e in &r.elementos {
        if e.tipo == Tipo::Dialogo {
            let chave = e
                .texto
                .to_lowercase()
                .chars()
                .filter(|c| c.is_alphanumeric() || c.is_whitespace())
                .collect::<String>()
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" ");
            if chave.split_whitespace().count() >= 3 {
                vistos.entry(chave).or_default().push(e.cena + 1);
            }
        }
    }
    for (texto, cenas) in &vistos {
        if cenas.len() > 1 {
            notas.push(format!(
                "Diálogo repetido {}x (cenas {}): “{}” — bordão intencional ou cópia?",
                cenas.len(),
                cenas
                    .iter()
                    .map(|c| c.to_string())
                    .collect::<Vec<_>>()
                    .join(", "),
                texto
            ));
        }
    }
    if notas.is_empty() {
        notas.push("Nenhum apontamento: estrutura limpa nesta passada.".to_string());
    }
    notas
}

pub fn escapar_html(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// HTML formatado como roteiro impresso (Courier, margens clássicas).
pub fn exportar_html(r: &Roteiro) -> String {
    let mut s = String::new();
    s.push_str("<!DOCTYPE html>\n<html lang=\"pt-BR\"><head><meta charset=\"utf-8\">\n");
    s.push_str(&format!("<title>{}</title>\n", escapar_html(&r.titulo)));
    s.push_str("<style>body{background:#e8e2d4;margin:0;padding:32px 12px}\
.pagina{max-width:720px;margin:0 auto;background:#fffdf5;padding:72px 72px 72px 108px;\
font-family:'Courier New',Courier,monospace;font-size:15px;line-height:1.35;color:#1a1a1a;\
box-shadow:0 8px 30px rgba(0,0,0,.25)}\
h1{text-align:center;font-size:17px;text-decoration:underline;margin:90px 0 8px}\
.autor{text-align:center;margin-bottom:120px}\
.cabecalho{font-weight:bold;margin:26px 0 12px;text-transform:uppercase}\
.acao{margin:0 0 12px}\
.personagem{margin:16px 0 0 200px;text-transform:uppercase}\
.dialogo{margin:0 60px 0 110px}\
.parentetico{margin:0 0 0 150px}\
.transicao{text-align:right;margin:16px 0;text-transform:uppercase}\
.rodape{margin-top:60px;font-size:12px;color:#777;text-align:center}</style></head><body>\n");
    s.push_str("<div class=\"pagina\">\n");
    s.push_str(&format!("<h1>{}</h1>\n", escapar_html(&r.titulo.to_uppercase())));
    if !r.autor.is_empty() {
        s.push_str(&format!(
            "<p class=\"autor\">escrito por<br>{}</p>\n",
            escapar_html(&r.autor)
        ));
    }
    for e in &r.elementos {
        let (classe, texto) = match e.tipo {
            Tipo::Cabecalho => ("cabecalho", e.texto.clone()),
            Tipo::Acao => ("acao", e.texto.clone()),
            Tipo::Personagem => ("personagem", e.texto.clone()),
            Tipo::Dialogo => ("dialogo", e.texto.clone()),
            Tipo::Parentetico => ("parentetico", e.texto.clone()),
            Tipo::Transicao => ("transicao", e.texto.clone()),
        };
        s.push_str(&format!(
            "<p class=\"{}\">{}</p>\n",
            classe,
            escapar_html(&texto)
        ));
    }
    s.push_str("<p class=\"rodape\">exportado pelo ARA 807 · Roteiros — 100% local</p>\n");
    s.push_str("</div></body></html>\n");
    s
}

pub fn fmt1(v: f64) -> String {
    format!("{:.1}", v).replace('.', ",")
}

pub fn relatorio_texto(r: &Roteiro) -> String {
    let e = estatisticas(r);
    let mut s = String::new();
    s.push_str(&format!("Roteiro: {} ", r.titulo));
    if !r.autor.is_empty() {
        s.push_str(&format!("(de {}) ", r.autor));
    }
    s.push('\n');
    s.push_str(&format!(
        "Cenas: {} · falas: {} · palavras de diálogo: {} · de ação: {} ({}% diálogo)\n",
        e.cenas,
        e.falas,
        e.palavras_dialogo,
        e.palavras_acao,
        fmt1(e.pct_dialogo)
    ));
    s.push_str(&format!(
        "Páginas estimadas: {} (≈ {} min de tela, 1 pág. ≈ 1 min)\n",
        fmt1(e.paginas),
        fmt1(e.minutos)
    ));
    s.push_str("Falas por personagem: ");
    s.push_str(
        &e.falas_por_personagem
            .iter()
            .map(|(n, f, p)| format!("{} {} falas/{} palavras", n, f, p))
            .collect::<Vec<_>>()
            .join(" · "),
    );
    s.push('\n');
    s.push_str(&format!(
        "Estrutura em 3 atos: ato 1 = {} cenas ({} pág.) · ato 2 = {} cenas ({} pág.) · ato 3 = {} cenas ({} pág.)\n",
        e.cenas_por_ato[0],
        fmt1(e.paginas_por_ato[0]),
        e.cenas_por_ato[1],
        fmt1(e.paginas_por_ato[1]),
        e.cenas_por_ato[2],
        fmt1(e.paginas_por_ato[2])
    ));
    s.push_str(&format!(
        "Pontos de virada: 1º por volta da cena {} · meio na cena {} · 2º por volta da cena {}\n",
        e.virada_1.map(|n| n.to_string()).unwrap_or_else(|| "—".into()),
        e.meio.map(|n| n.to_string()).unwrap_or_else(|| "—".into()),
        e.virada_2.map(|n| n.to_string()).unwrap_or_else(|| "—".into())
    ));
    s.push_str("Revisão:\n");
    for nota in revisao(r) {
        s.push_str(&format!("  - {}\n", nota));
    }
    s
}
