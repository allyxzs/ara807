//! Servidor web local (só 127.0.0.1) e a página do quadro de cortiça.

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::thread;

use crate::exemplo::roteiro_demo;
use crate::json::resumo_json;
use crate::nucleo::{analisar_fonte, exportar_html};

pub const PORTA_PADRAO: u16 = 8070;

pub fn servir(porta: u16) -> std::io::Result<()> {
    let listener = TcpListener::bind(("127.0.0.1", porta))?;
    println!(
        "ARA 807 · Roteiros — quadro de cortiça em http://127.0.0.1:{}/ (Ctrl+C para fechar)",
        porta
    );
    for conexao in listener.incoming() {
        match conexao {
            Ok(stream) => {
                thread::spawn(move || {
                    let _ = atender(stream);
                });
            }
            Err(_) => continue,
        }
    }
    Ok(())
}

fn atender(mut stream: TcpStream) -> std::io::Result<()> {
    let mut buf = Vec::new();
    let mut pedaco = [0u8; 8192];
    // lê até o fim dos cabeçalhos e depois o corpo (Content-Length)
    let mut cabecalho_fim = None;
    let mut tamanho_corpo = 0usize;
    loop {
        let n = stream.read(&mut pedaco)?;
        if n == 0 {
            break;
        }
        buf.extend_from_slice(&pedaco[..n]);
        if cabecalho_fim.is_none() {
            if let Some(pos) = encontrar(&buf, b"\r\n\r\n") {
                cabecalho_fim = Some(pos + 4);
                let cab = String::from_utf8_lossy(&buf[..pos]).to_lowercase();
                for linha in cab.lines() {
                    if let Some(v) = linha.strip_prefix("content-length:") {
                        tamanho_corpo = v.trim().parse().unwrap_or(0);
                    }
                }
            }
        }
        if let Some(fim) = cabecalho_fim {
            if buf.len() >= fim + tamanho_corpo || buf.len() > 2_000_000 {
                break;
            }
        }
        if buf.len() > 2_000_000 {
            break;
        }
    }
    let texto = String::from_utf8_lossy(&buf).to_string();
    let mut partes = texto.splitn(2, "\r\n\r\n");
    let cabecalho = partes.next().unwrap_or("");
    let corpo = partes.next().unwrap_or("");
    let mut linha_req = cabecalho.lines().next().unwrap_or("").split_whitespace();
    let metodo = linha_req.next().unwrap_or("GET");
    let caminho = linha_req.next().unwrap_or("/").to_string();
    let (codigo, tipo, resposta) = rotear(metodo, &caminho, corpo);
    let status = match codigo {
        200 => "200 OK",
        400 => "400 Bad Request",
        404 => "404 Not Found",
        _ => "405 Method Not Allowed",
    };
    let resposta_http = format!(
        "HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        status,
        tipo,
        resposta.len(),
        resposta
    );
    stream.write_all(resposta_http.as_bytes())?;
    stream.flush()
}

fn encontrar(buf: &[u8], alvo: &[u8]) -> Option<usize> {
    buf.windows(alvo.len()).position(|j| j == alvo)
}

pub fn rotear(metodo: &str, caminho: &str, corpo: &str) -> (u16, &'static str, String) {
    let rota = caminho.split('?').next().unwrap_or("/");
    match (metodo, rota) {
        ("GET", "/") => (200, "text/html; charset=utf-8", PAGINA.to_string()),
        ("GET", "/api/health") => (
            200,
            "application/json; charset=utf-8",
            "{\"ok\":true,\"agente\":\"ARA 807 Roteiros\"}".to_string(),
        ),
        ("GET", "/api/demo") => (
            200,
            "application/json; charset=utf-8",
            resumo_json(&roteiro_demo()),
        ),
        ("GET", "/api/exportar") => (
            200,
            "text/html; charset=utf-8",
            exportar_html(&roteiro_demo()),
        ),
        ("POST", "/api/analisar") => {
            if corpo.trim().is_empty() {
                (
                    400,
                    "application/json; charset=utf-8",
                    "{\"erro\":\"cole o texto do roteiro (Fountain) no corpo\"}".to_string(),
                )
            } else {
                (
                    200,
                    "application/json; charset=utf-8",
                    resumo_json(&analisar_fonte(corpo)),
                )
            }
        }
        ("GET", _) | ("POST", _) => (
            404,
            "application/json; charset=utf-8",
            "{\"erro\":\"rota não encontrada\"}".to_string(),
        ),
        _ => (
            405,
            "application/json; charset=utf-8",
            "{\"erro\":\"método não permitido\"}".to_string(),
        ),
    }
}

pub const PAGINA: &str = r#"<!DOCTYPE html>
<html lang="pt-BR"><head><meta charset="utf-8">
<title>ARA 807 · Roteiros — o quadro de cortiça</title>
<style>
*{box-sizing:border-box}body{margin:0;background:#3a2a1c;color:#f3e5cf;
font-family:Georgia,'Times New Roman',serif;text-align:center;padding:16px 10px 28px}
h1{margin:2px 0 0;font-size:30px;letter-spacing:2px}
.sub{color:#d8b98a;font-style:italic;margin:2px 0 14px}
.moldura{max-width:900px;margin:0 auto;background:linear-gradient(#7a5a36,#54381f);
padding:16px;border-radius:10px;box-shadow:0 18px 40px rgba(0,0,0,.55)}
.cortica{position:relative;min-height:430px;border-radius:4px;padding:18px;
background:
 radial-gradient(circle at 20% 30%,rgba(0,0,0,.18) 0 3px,transparent 4px),
 radial-gradient(circle at 70% 60%,rgba(0,0,0,.15) 0 4px,transparent 5px),
 radial-gradient(circle at 45% 85%,rgba(255,235,200,.14) 0 3px,transparent 4px),
 radial-gradient(circle at 88% 18%,rgba(0,0,0,.16) 0 3px,transparent 4px),
 repeating-linear-gradient(37deg,#b08968 0 7px,#a37c5c 7px 13px,#bd9573 13px 19px);
box-shadow:inset 0 0 34px rgba(43,29,18,.65)}
.ficha{position:absolute;width:168px;padding:22px 10px 10px;cursor:grab;
font-family:'Courier New',monospace;font-size:12px;color:#333;text-align:left;
box-shadow:3px 5px 9px rgba(0,0,0,.4);border-radius:2px;user-select:none}
.ficha:active{cursor:grabbing}
.ficha.ato1{background:#fdf0b8}.ficha.ato2{background:#fbd9b8}.ficha.ato3{background:#d9ecc8}
.ficha b{display:block;font-size:12.5px;margin-bottom:5px}
.ficha .meta{color:#666;font-size:11px}
.alfinete{position:absolute;top:6px;left:50%;width:15px;height:15px;margin-left:-7px;
border-radius:50%;background:radial-gradient(circle at 35% 30%,#ff9d8a,#c0392b 60%,#7b241c);
box-shadow:2px 3px 4px rgba(0,0,0,.45)}
.legenda{display:flex;gap:16px;justify-content:center;margin:12px 0 4px;font-size:14px}
.legenda i{display:inline-block;width:14px;height:14px;margin-right:5px;border:1px solid #2b1d12}
.painel{max-width:900px;margin:14px auto 0;background:#fdf6e3;color:#4a3220;
border-radius:10px;padding:16px 20px;text-align:left;box-shadow:0 10px 24px rgba(0,0,0,.45)}
.painel h2{margin:0 0 6px;font-size:20px}
.painel .numeros{font-family:'Courier New',monospace;font-size:14px;line-height:1.6}
.painel ul{margin:8px 0 0;padding-left:20px}
textarea{width:100%;height:110px;font-family:'Courier New',monospace;font-size:13px;
background:#fffdf5;border:2px inset #b08968;border-radius:6px;padding:8px}
button{background:#7a5a36;color:#fdf6e3;border:2px solid #2b1d12;border-radius:20px;
padding:8px 18px;font-family:inherit;font-size:15px;cursor:pointer;margin-top:8px}
button:hover{background:#8a6238}
</style></head><body>
<h1>ARA 807 · ROTEIROS</h1>
<p class="sub">o quadro de cortiça da sala dos roteiristas — arraste as fichas, clique para ler</p>
<div class="moldura"><div class="cortica" id="cortica"></div></div>
<div class="legenda">
 <span><i style="background:#fdf0b8"></i>ato 1</span>
 <span><i style="background:#fbd9b8"></i>ato 2</span>
 <span><i style="background:#d9ecc8"></i>ato 3</span>
</div>
<div class="painel" id="painel"><h2>Carregando o roteiro da demo…</h2></div>
<div class="painel">
 <h2>Analisar o seu roteiro (Fountain)</h2>
 <textarea id="fonte" placeholder="Title: Meu filme&#10;&#10;INT. COZINHA - DIA&#10;&#10;MARINA&#10;Alguém viu meu roteiro?"></textarea>
 <br><button id="analisar">pregar no quadro</button>
</div>
<script>
const cortica=document.getElementById('cortica'),painel=document.getElementById('painel');
let dados=null;
function mostra(d){
 dados=d;cortica.innerHTML='';
 const cols=4;
 d.lista_cenas.forEach((c,i)=>{
  const f=document.createElement('div');
  f.className='ficha ato'+c.ato;
  f.style.left=(14+(i%cols)*24.2)+'%';
  f.style.top=(16+Math.floor(i/cols)*172)+'px';
  f.style.transform='rotate('+((i%3)-1)*1.6+'deg)';
  f.innerHTML='<span class="alfinete"></span><b>'+c.numero+'. '+c.cabecalho+'</b>'+
   '<span class="meta">ato '+c.ato+' · '+c.falas+' falas · '+
   String(c.paginas).replace('.',',')+' pág.<br>'+
   (c.personagens.join(', ')||'sem diálogo')+'</span>';
  f.title='arraste para reorganizar; clique para detalhar';
  f.onclick=()=>detalha(c);
  arrastavel(f);
  cortica.appendChild(f);
 });
 cortica.style.minHeight=(Math.ceil(d.lista_cenas.length/cols)*172+40)+'px';
 const pers=d.personagens.map(p=>p.nome+' '+p.falas).join(' · ');
 painel.innerHTML='<h2>'+d.titulo+(d.autor?' — de '+d.autor:'')+'</h2>'+
  '<div class="numeros">'+d.cenas+' cenas · '+d.falas+' falas · '+
  String(d.paginas).replace('.',',')+' páginas ≈ '+
  String(d.minutos).replace('.',',')+' min · '+
  String(d.pct_dialogo).replace('.',',')+'% diálogo<br>'+
  'falas por personagem: '+pers+'<br>'+
  'atos: '+d.cenas_por_ato.join(' + ')+' cenas · viradas por volta das cenas '+
  d.virada_1+' e '+d.virada_2+'</div>'+
  '<ul>'+d.revisao.map(n=>'<li>'+n+'</li>').join('')+'</ul>';
}
function detalha(c){
 painel.querySelector('h2').textContent='Cena '+c.numero+' — '+c.cabecalho;
}
function arrastavel(el){
 el.addEventListener('pointerdown',ev=>{
  const r=el.getBoundingClientRect(),dx=ev.clientX-r.left,dy=ev.clientY-r.top;
  el.style.zIndex=10;
  function move(e){const q=cortica.getBoundingClientRect();
   el.style.left=Math.max(0,Math.min(q.width-170,e.clientX-q.left-dx))+'px';
   el.style.top=Math.max(0,e.clientY-q.top-dy)+'px';}
  function solta(){removeEventListener('pointermove',move);
   removeEventListener('pointerup',solta);}
  addEventListener('pointermove',move);addEventListener('pointerup',solta);
 });
}
fetch('/api/demo').then(r=>r.json()).then(mostra)
 .catch(()=>{painel.innerHTML='<h2>Não consegui ler /api/demo</h2>'});
document.getElementById('analisar').onclick=()=>{
 const texto=document.getElementById('fonte').value;
 if(!texto.trim())return;
 fetch('/api/analisar',{method:'POST',body:texto})
  .then(r=>r.json()).then(mostra);
};
</script></body></html>
"#;
