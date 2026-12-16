//! Página e servidor local do ARA 159 — preto, vidro, neon âmbar,
//! célula braille gigante clicável como herói. Só 127.0.0.1, sem crates.

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};

use crate::nucleo::{
    alfabeto, braille_para_texto, campo_json, celula_para_unicode, demo_json, escapar_json,
    letra_dos_pontos, texto_para_braille, RESSALVA,
};

pub const PORTA: u16 = 1590;

pub fn pagina() -> String {
    let mut cartoes = String::new();
    for (letra, celula, unicode) in alfabeto() {
        let pontos: Vec<String> = celula.iter().enumerate()
            .filter(|(_, l)| **l).map(|(i, _)| (i + 1).to_string()).collect();
        let mut grade = String::new();
        for ligado in celula {
            grade.push_str(if ligado { "<i class=\"on\"></i>" } else { "<i></i>" });
        }
        cartoes.push_str(&format!(
            "<article class=\"card mini\"><div class=\"grade\">{grade}</div><b>{letra}</b><span>{unicode}</span><small>pontos {}</small></article>",
            pontos.join("-")
        ));
    }
    format!(r#"<!DOCTYPE html><html lang="pt-BR"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 159 · Braille &amp; Leitura Tátil</title><style>
*{{box-sizing:border-box}}body{{margin:0;font-family:system-ui,sans-serif;color:#fef3c7;
background:radial-gradient(900px 500px at 85% -10%,#451a03 0,transparent 60%),
radial-gradient(700px 500px at -10% 40%,#292005 0,transparent 55%),#0a0805;min-height:100vh}}
.wrap{{max-width:1180px;margin:auto;padding:28px 22px 60px}}
nav{{display:flex;gap:10px;flex-wrap:wrap;margin-bottom:22px}}
nav span{{padding:8px 16px;border-radius:999px;background:rgba(245,158,11,.12);
border:1px solid rgba(251,191,36,.4);font-size:14px}}nav b{{color:#fbbf24}}
.hero{{display:grid;grid-template-columns:1fr 1fr;gap:22px}}@media(max-width:860px){{.hero{{grid-template-columns:1fr}}}}
.card{{background:rgba(41,32,5,.5);border:1px solid rgba(251,191,36,.3);border-radius:28px;
padding:28px;backdrop-filter:blur(14px);box-shadow:0 24px 60px rgba(0,0,0,.5)}}
h1{{font-size:50px;margin:6px 0;line-height:1.03}}h1 em{{color:#f59e0b;font-style:normal}}
.sub{{color:#fde68a;font-size:17px;line-height:1.55}}
.celula{{display:grid;grid-template-columns:repeat(2,110px);gap:26px;justify-content:center;padding:18px 0}}
.ponto{{width:110px;height:110px;border-radius:50%;border:2px solid rgba(251,191,36,.45);
background:rgba(245,158,11,.06);cursor:pointer;color:#fde68a;font-size:20px;font-weight:700}}
.ponto.on{{background:radial-gradient(circle at 35% 30%,#fde68a,#f59e0b 65%,#b45309);
color:#451a03;box-shadow:0 0 44px rgba(245,158,11,.65)}}
.resultado{{text-align:center}}.resultado .letra{{font-size:96px;font-weight:800;color:#fbbf24;line-height:1}}
.resultado .uni{{font-size:56px;color:#f59e0b}}
h2{{font-size:28px;margin:38px 0 6px}}.hint{{color:#fcd34d;margin:0 0 16px}}
textarea{{width:100%;min-height:96px;font:inherit;font-size:20px;border-radius:16px;padding:14px;
background:rgba(10,8,5,.75);border:1px solid rgba(251,191,36,.4);color:#fef3c7}}
button.acao{{font:inherit;font-weight:700;border:0;border-radius:14px;padding:12px 18px;
background:#d97706;color:white;cursor:pointer;margin:10px 8px 0 0}}
#saida{{font-size:34px;letter-spacing:4px;margin-top:14px;word-break:break-all}}
.grade-letras{{display:grid;grid-template-columns:repeat(auto-fill,minmax(128px,1fr));gap:14px}}
.mini{{padding:18px;text-align:center}}.mini b{{font-size:34px;color:#fbbf24;display:block}}
.mini span{{font-size:30px;color:#f59e0b}}.mini small{{display:block;color:#fcd34d}}
.grade{{display:grid;grid-template-columns:repeat(2,18px);gap:7px;justify-content:center;margin-bottom:10px}}
.grade i{{width:18px;height:18px;border-radius:50%;border:1.5px solid rgba(251,191,36,.5)}}
.grade i.on{{background:#f59e0b;box-shadow:0 0 12px rgba(245,158,11,.8)}}
.ressalva{{margin-top:34px;border-left:4px solid #f59e0b;background:rgba(245,158,11,.1);
padding:16px 20px;border-radius:0 18px 18px 0;color:#fde68a;line-height:1.55}}
</style></head><body><div class="wrap">
<nav><span><b>ARA 159</b> · Braille &amp; Leitura Tátil</span><span>Célula de 6 pontos</span>
<span>Texto ⇄ braille</span><span>127.0.0.1:1590 · local e privado</span></nav>
<section class="hero">
<div class="card"><h1>Ler com a <em>ponta dos dedos</em>.</h1>
<p class="sub">Ligue os pontos da célula gigante e descubra a letra. Depois converta
texto em braille (e de volta) sem sair da sua máquina.</p>
<div class="celula" id="celula"></div></div>
<div class="card resultado"><p class="hint">Sua célula forma</p>
<div class="letra" id="letra">?</div><div class="uni" id="uni">⠀</div>
<p class="sub" id="pontos">nenhum ponto ligado</p>
<p class="sub">Pontos 1-2-3 à esquerda, 4-5-6 à direita, de cima para baixo —
como na leitura tátil de verdade.</p></div></section>

<h2>Converter texto ⇄ braille</h2>
<p class="hint">Maiúsculas ganham o sinal ⠠ e números o sinal ⠼ automaticamente.</p>
<div class="card"><textarea id="texto">Ler com as maos abre mundos 2026</textarea>
<button class="acao" onclick="converter()">Texto → braille</button>
<button class="acao" onclick="decodificar()">Braille → texto</button>
<div id="saida"></div></div>

<h2>Alfabeto braille</h2><p class="hint">27 sinais: a–z e ç, com os pontos de cada um.</p>
<div class="grade-letras">{cartoes}</div>
<p class="ressalva"><b>Ressalva:</b> {RESSALVA}</p>
</div><script>
const ligados=new Set([1,2,4]);
const celula=document.getElementById('celula');
[1,4,2,5,3,6].forEach(n=>{{const b=document.createElement('button');b.className='ponto';
b.textContent=n;b.onclick=()=>{{ligados.has(n)?ligados.delete(n):ligados.add(n);atualizar()}};
b.dataset.n=n;celula.appendChild(b)}});
async function post(rota,corpo){{const r=await fetch(rota,{{method:'POST',
headers:{{'Content-Type':'application/json'}},body:JSON.stringify(corpo)}});return r.json()}}
async function atualizar(){{document.querySelectorAll('.ponto').forEach(b=>
b.classList.toggle('on',ligados.has(+b.dataset.n)));
const d=await post('/api/celula',{{pontos:[...ligados].sort()}});
document.getElementById('letra').textContent=d.letra||'?';
document.getElementById('uni').textContent=d.unicode;
document.getElementById('pontos').textContent=ligados.size?
'pontos '+[...ligados].sort().join('-'):'nenhum ponto ligado'}}
async function converter(){{const d=await post('/api/converter',
{{texto:document.getElementById('texto').value}});
document.getElementById('saida').textContent=d.braille}}
async function decodificar(){{const d=await post('/api/decodificar',
{{braille:document.getElementById('texto').value}});
document.getElementById('saida').textContent=d.texto}}
atualizar();
</script></body></html>"#)
}

fn responder(stream: &mut TcpStream, status: &str, tipo: &str, corpo: &str) {
    let resposta = format!(
        "HTTP/1.1 {status}\r\nContent-Type: {tipo}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{corpo}",
        corpo.len()
    );
    let _ = stream.write_all(resposta.as_bytes());
}

fn atender(mut stream: TcpStream) {
    let mut buffer = [0u8; 16384];
    let lidos = stream.read(&mut buffer).unwrap_or(0);
    let pedido = String::from_utf8_lossy(&buffer[..lidos]).into_owned();
    let mut partes = pedido.splitn(2, "\r\n\r\n");
    let cabecalho = partes.next().unwrap_or("");
    let corpo = partes.next().unwrap_or("");
    let linha = cabecalho.lines().next().unwrap_or("");
    let mut campos = linha.split_whitespace();
    let metodo = campos.next().unwrap_or("");
    let rota = campos.next().unwrap_or("/");

    match (metodo, rota) {
        ("GET", "/api/health") => responder(&mut stream, "200 OK", "application/json",
            &format!("{{\"ok\":true,\"agente\":\"ara159\",\"porta\":{PORTA}}}")),
        ("GET", "/api/demo") => responder(&mut stream, "200 OK", "application/json", &demo_json()),
        ("GET", "/" | "/index.html") => responder(&mut stream, "200 OK", "text/html; charset=utf-8", &pagina()),
        ("POST", "/api/converter") => {
            let texto = campo_json(corpo, "texto").unwrap_or_default();
            responder(&mut stream, "200 OK", "application/json",
                &format!("{{\"braille\":\"{}\"}}", escapar_json(&texto_para_braille(&texto))));
        }
        ("POST", "/api/decodificar") => {
            let braille = campo_json(corpo, "braille").unwrap_or_default();
            responder(&mut stream, "200 OK", "application/json",
                &format!("{{\"texto\":\"{}\"}}", escapar_json(&braille_para_texto(&braille))));
        }
        ("POST", "/api/celula") => {
            let pontos: Vec<u8> = corpo.chars()
                .filter(|c| ('1'..='6').contains(c))
                .filter_map(|c| c.to_digit(10).map(|d| d as u8))
                .collect();
            // Remove dígitos que não são pontos (ex.: nenhum outro campo é esperado).
            let mut celula = [false; 6];
            for p in &pontos {
                celula[(*p - 1) as usize] = true;
            }
            let letra = letra_dos_pontos(&pontos)
                .map(|l| format!("\"{}\"", escapar_json(&l.to_string())))
                .unwrap_or_else(|| "null".to_string());
            responder(&mut stream, "200 OK", "application/json",
                &format!("{{\"letra\":{letra},\"unicode\":\"{}\"}}", celula_para_unicode(celula)));
        }
        _ => responder(&mut stream, "404 Not Found", "application/json", "{\"erro\":\"rota não encontrada\"}"),
    }
}

pub fn servir(listener: TcpListener) {
    for stream in listener.incoming() {
        if let Ok(stream) = stream {
            std::thread::spawn(move || atender(stream));
        }
    }
}

pub fn serve() -> std::io::Result<()> {
    let listener = TcpListener::bind(("127.0.0.1", PORTA))?;
    println!("ARA 159 · Braille & Leitura Tátil em http://127.0.0.1:{PORTA} (Ctrl+C para parar)");
    servir(listener);
    Ok(())
}
