//! JSON mínimo (escapar strings e montar o resumo) — sem crates.

use crate::nucleo::{estatisticas, revisao, Roteiro};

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

pub fn num(v: f64) -> String {
    if v == v.trunc() && v.abs() < 1e15 {
        format!("{:.1}", v)
    } else {
        format!("{:.3}", v)
            .trim_end_matches('0')
            .trim_end_matches('.')
            .to_string()
    }
}

pub fn resumo_json(r: &Roteiro) -> String {
    let e = estatisticas(r);
    let personagens: Vec<String> = e
        .falas_por_personagem
        .iter()
        .map(|(n, f, p)| {
            format!(
                "{{\"nome\":\"{}\",\"falas\":{},\"palavras\":{}}}",
                escapar(n),
                f,
                p
            )
        })
        .collect();
    let cenas: Vec<String> = r
        .cenas
        .iter()
        .map(|c| {
            format!(
                "{{\"numero\":{},\"cabecalho\":\"{}\",\"ato\":{},\"falas\":{},\"paginas\":{},\"personagens\":[{}]}}",
                c.numero,
                escapar(&c.cabecalho),
                c.ato,
                c.falas,
                num((c.paginas * 100.0).round() / 100.0),
                c.personagens
                    .iter()
                    .map(|p| format!("\"{}\"", escapar(p)))
                    .collect::<Vec<_>>()
                    .join(",")
            )
        })
        .collect();
    let notas: Vec<String> = revisao(r)
        .iter()
        .map(|n| format!("\"{}\"", escapar(n)))
        .collect();
    format!(
        "{{\"titulo\":\"{}\",\"autor\":\"{}\",\"cenas\":{},\"falas\":{},\
\"palavras_dialogo\":{},\"palavras_acao\":{},\"pct_dialogo\":{},\
\"paginas\":{},\"minutos\":{},\"personagens\":[{}],\
\"cenas_por_ato\":[{},{},{}],\"virada_1\":{},\"meio\":{},\"virada_2\":{},\
\"lista_cenas\":[{}],\"revisao\":[{}]}}",
        escapar(&r.titulo),
        escapar(&r.autor),
        e.cenas,
        e.falas,
        e.palavras_dialogo,
        e.palavras_acao,
        num((e.pct_dialogo * 10.0).round() / 10.0),
        num((e.paginas * 10.0).round() / 10.0),
        num((e.minutos * 10.0).round() / 10.0),
        personagens.join(","),
        e.cenas_por_ato[0],
        e.cenas_por_ato[1],
        e.cenas_por_ato[2],
        e.virada_1.map(|n| n.to_string()).unwrap_or_else(|| "null".into()),
        e.meio.map(|n| n.to_string()).unwrap_or_else(|| "null".into()),
        e.virada_2.map(|n| n.to_string()).unwrap_or_else(|| "null".into()),
        cenas.join(","),
        notas.join(",")
    )
}
