use ara807::exemplo::{roteiro_demo, ROTEIRO_DEMO};
use ara807::grafico::grafico_svg;
use ara807::json::resumo_json;
use ara807::nucleo::{
    analisar_fonte, estatisticas, exportar_html, revisao, Tipo,
};
use ara807::web::rotear;

#[test]
fn demo_valores_fixos() {
    let r = roteiro_demo();
    let e = estatisticas(&r);
    assert_eq!(r.titulo, "O Farol da Maré Baixa");
    assert_eq!(e.cenas, 9);
    assert_eq!(e.falas, 35);
    assert_eq!(e.palavras_dialogo, 410);
    assert_eq!(e.palavras_acao, 198);
    assert!((e.pct_dialogo - 67.4).abs() < 0.1);
    assert!((e.paginas - 3.8).abs() < 0.1);
    assert_eq!(e.falas_por_personagem[0].0, "MARINA");
    assert_eq!(e.falas_por_personagem[0].1, 15);
    assert_eq!(e.cenas_por_ato, [2, 4, 3]);
    assert_eq!(e.virada_1, Some(2));
    assert_eq!(e.virada_2, Some(6));
}

#[test]
fn parser_reconhece_elementos() {
    let fonte = "Title: Teste\nAuthor: Alguém\n\nINT. COZINHA - DIA\n\nMARINA (V.O.)\n(baixinho)\nAlguém viu meu roteiro?\nContinua na linha seguinte.\n\nCORTE PARA:\n\nEXT. RUA - NOITE\n\nChove.\n";
    let r = analisar_fonte(fonte);
    assert_eq!(r.titulo, "Teste");
    assert_eq!(r.autor, "Alguém");
    assert_eq!(r.cenas.len(), 2);
    let tipos: Vec<&Tipo> = r.elementos.iter().map(|e| &e.tipo).collect();
    assert!(tipos.contains(&&Tipo::Cabecalho));
    assert!(tipos.contains(&&Tipo::Parentetico));
    assert!(tipos.contains(&&Tipo::Transicao));
    let dialogo = r
        .elementos
        .iter()
        .find(|e| e.tipo == Tipo::Dialogo)
        .unwrap();
    assert_eq!(dialogo.personagem.as_deref(), Some("MARINA"));
    assert!(dialogo.texto.contains("linha seguinte"));
}

#[test]
fn acao_em_caixa_alta_nao_vira_personagem() {
    // linha em caixa alta seguida de branco não é personagem
    let fonte = "INT. SALA - DIA\n\nSILÊNCIO TOTAL.\n\nMARINA\nOi.\n";
    let r = analisar_fonte(fonte);
    let e = estatisticas(&r);
    assert_eq!(e.falas, 1);
    assert_eq!(e.falas_por_personagem[0].0, "MARINA");
}

#[test]
fn revisao_da_demo_aponta_os_cinco_casos() {
    let notas = revisao(&roteiro_demo());
    let tudo = notas.join("\n");
    assert!(tudo.contains("Cena 5 longa demais"), "{}", tudo);
    assert!(tudo.contains("Cena 6 sem diálogo"), "{}", tudo);
    assert!(tudo.contains("CARTEIRO some"), "{}", tudo);
    assert!(tudo.contains("VELHO PESCADOR tem uma única fala"), "{}", tudo);
    assert!(tudo.contains("Diálogo repetido 2x (cenas 1, 7)"), "{}", tudo);
}

#[test]
fn revisao_limpa_sem_apontamentos() {
    let fonte = "INT. A - DIA\n\nMARINA\nVamos embora agora mesmo.\n\nINT. B - DIA\n\nMARINA\nChegamos, finalmente em casa.\n";
    let notas = revisao(&analisar_fonte(fonte));
    assert_eq!(notas.len(), 1);
    assert!(notas[0].contains("Nenhum apontamento"));
}

#[test]
fn atos_por_posicao() {
    let r = roteiro_demo();
    assert_eq!(r.cenas[0].ato, 1);
    assert_eq!(r.cenas[4].ato, 2);
    assert_eq!(r.cenas[8].ato, 3);
}

#[test]
fn exportar_html_formatado() {
    let html = exportar_html(&roteiro_demo());
    assert!(html.contains("O FAROL DA MARÉ BAIXA"));
    assert!(html.contains("class=\"cabecalho\""));
    assert!(html.contains("class=\"personagem\""));
    assert!(html.contains("class=\"dialogo\""));
    assert!(html.contains("Courier New"));
}

#[test]
fn exportar_escapa_html() {
    let fonte = "INT. A - DIA\n\nMARINA\n<script>alert(1)</script>\n";
    let html = exportar_html(&analisar_fonte(fonte));
    assert!(!html.contains("<script>alert"));
    assert!(html.contains("&lt;script&gt;"));
}

#[test]
fn grafico_deterministico() {
    assert_eq!(grafico_svg(), grafico_svg());
    assert!(grafico_svg().contains("ATO 2"));
    assert!(grafico_svg().contains("cena 9"));
}

#[test]
fn json_resumo() {
    let json = resumo_json(&roteiro_demo());
    assert!(json.contains("\"cenas\":9"));
    assert!(json.contains("\"falas\":35"));
    assert!(json.contains("MARINA"));
    assert!(json.contains("\"lista_cenas\""));
}

#[test]
fn exemplo_embutido_igual_ao_arquivo() {
    assert!(ROTEIRO_DEMO.contains("INT. CASA DA VÓ LIA"));
    assert_eq!(estatisticas(&analisar_fonte(ROTEIRO_DEMO)).cenas, 9);
}

#[test]
fn servidor_rotas() {
    let (codigo, _, corpo) = rotear("GET", "/api/health", "");
    assert_eq!(codigo, 200);
    assert!(corpo.contains("\"ok\":true"));
    let (codigo, _, pagina) = rotear("GET", "/", "");
    assert_eq!(codigo, 200);
    assert!(pagina.contains("cortiça"));
    let (codigo, _, demo) = rotear("GET", "/api/demo", "");
    assert_eq!(codigo, 200);
    assert!(demo.contains("\"cenas\":9"));
    let (codigo, _, analise) = rotear(
        "POST",
        "/api/analisar",
        "INT. A - DIA\n\nMARINA\nOi, tudo bem?\n",
    );
    assert_eq!(codigo, 200);
    assert!(analise.contains("\"cenas\":1"));
    assert_eq!(rotear("POST", "/api/analisar", "  ").0, 400);
    assert_eq!(rotear("GET", "/nada", "").0, 404);
    assert_eq!(rotear("DELETE", "/", "").0, 405);
}
