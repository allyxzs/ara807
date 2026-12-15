//! grafico.svg gerado pelo próprio código: arco de cenas por ato.

use crate::exemplo::roteiro_demo;
use crate::nucleo::{escapar_html, estatisticas, fmt1};

pub fn grafico_svg() -> String {
    let r = roteiro_demo();
    let e = estatisticas(&r);
    let cores = ["#e9c46a", "#f4a261", "#90be6d"]; // ato 1, 2, 3
    let mut s = String::new();
    s.push_str("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 820 460\" width=\"820\" height=\"460\">\n");
    s.push_str("<rect width=\"820\" height=\"460\" fill=\"#f7ead0\"/>\n");
    s.push_str("<text x=\"36\" y=\"42\" font-family=\"Georgia,serif\" font-size=\"24\" fill=\"#4a3220\">ARA 807 · Roteiros — arco de cenas por ato</text>\n");
    s.push_str(&format!(
        "<text x=\"36\" y=\"68\" font-family=\"monospace\" font-size=\"14\" fill=\"#6b4a2f\">{} — {} cenas · {} falas · {} páginas ≈ {} min</text>\n",
        escapar_html(&r.titulo),
        e.cenas,
        e.falas,
        fmt1(e.paginas),
        fmt1(e.minutos)
    ));
    // barras das cenas (altura = páginas estimadas)
    let (x0, base, w_total, h_max) = (56.0f64, 360.0f64, 708.0f64, 230.0f64);
    let maior = r.cenas.iter().map(|c| c.paginas).fold(0.1f64, f64::max);
    let largura = w_total / r.cenas.len() as f64;
    // faixas dos atos ao fundo
    let mut acumulado_x = x0;
    for ato in 1..=3usize {
        let n = e.cenas_por_ato[ato - 1] as f64;
        if n > 0.0 {
            s.push_str(&format!(
                "<rect x=\"{:.1}\" y=\"92\" width=\"{:.1}\" height=\"{:.1}\" fill=\"{}\" fill-opacity=\"0.22\"/>\n",
                acumulado_x,
                n * largura,
                base - 92.0,
                cores[ato - 1]
            ));
            s.push_str(&format!(
                "<text x=\"{:.1}\" y=\"112\" text-anchor=\"middle\" font-family=\"Georgia,serif\" font-size=\"16\" fill=\"#4a3220\">ATO {}</text>\n",
                acumulado_x + n * largura / 2.0,
                ato
            ));
            acumulado_x += n * largura;
        }
    }
    for (i, cena) in r.cenas.iter().enumerate() {
        let h = cena.paginas / maior * h_max;
        let x = x0 + i as f64 * largura + 7.0;
        let w = largura - 14.0;
        s.push_str(&format!(
            "<rect x=\"{:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"{:.1}\" rx=\"4\" fill=\"{}\" stroke=\"#4a3220\" stroke-width=\"1.5\"/>\n",
            x,
            base - h,
            w,
            h,
            cores[cena.ato - 1]
        ));
        // alfinete no topo da ficha
        s.push_str(&format!(
            "<circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"6\" fill=\"#c0392b\" stroke=\"#7b241c\"/>\n",
            x + w / 2.0,
            base - h + 2.0
        ));
        s.push_str(&format!(
            "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\" font-family=\"monospace\" font-size=\"13\" fill=\"#4a3220\">{}</text>\n",
            x + w / 2.0,
            base - h - 12.0,
            fmt1(cena.paginas)
        ));
        s.push_str(&format!(
            "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\" font-family=\"Georgia,serif\" font-size=\"15\" fill=\"#4a3220\">cena {}</text>\n",
            x + w / 2.0,
            base + 22.0,
            cena.numero
        ));
        s.push_str(&format!(
            "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\" font-family=\"monospace\" font-size=\"11\" fill=\"#6b4a2f\">{} falas</text>\n",
            x + w / 2.0,
            base + 40.0,
            cena.falas
        ));
    }
    s.push_str(&format!(
        "<line x1=\"{}\" y1=\"{}\" x2=\"{}\" y2=\"{}\" stroke=\"#4a3220\" stroke-width=\"2\"/>\n",
        x0,
        base,
        x0 + w_total,
        base
    ));
    s.push_str(&format!(
        "<text x=\"36\" y=\"438\" font-family=\"monospace\" font-size=\"12\" fill=\"#8a6d4b\">altura = páginas estimadas da cena · viradas por volta das cenas {} e {} · 127.0.0.1:8070 · 100% local</text>\n",
        e.virada_1.unwrap_or(0),
        e.virada_2.unwrap_or(0)
    ));
    s.push_str("</svg>\n");
    s
}
