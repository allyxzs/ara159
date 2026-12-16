//! CLI do ARA 159 — Braille & Leitura Tátil.
use ara159::nucleo::{
    braille_para_texto, campo_json, demo_json, escapar_json, grafico_svg, letra_dos_pontos,
    texto_para_braille, RESSALVA,
};
use ara159::web;

const USO: &str = "ARA 159 · Braille & Leitura Tátil — alfabeto braille e acessibilidade na leitura

Uso:
  ara159 demo                    demonstração determinística offline
  ara159 converter <texto...>    texto → braille (Unicode)
  ara159 decodificar <braille>   braille (Unicode) → texto
  ara159 celula 1,2,4            qual letra os pontos formam
  ara159 arquivo <texto.json>    converte {\"texto\": \"...\"} de um arquivo
  ara159 grafico [arquivo]       gera o grafico.svg (padrão: assets/grafico.svg)
  ara159 serve                   sobe a página em http://127.0.0.1:1590
  ara159 --version
";

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let cmd = args.first().map(|s| s.as_str()).unwrap_or("ajuda");
    let resto = &args[args.len().min(1)..];
    let codigo = match cmd {
        "--version" => {
            println!("ara159 {}", env!("CARGO_PKG_VERSION"));
            0
        }
        "demo" => {
            println!("{}", demo_json());
            0
        }
        "converter" if !resto.is_empty() => {
            let texto = resto.join(" ");
            println!("{}", texto_para_braille(&texto));
            println!("\n{RESSALVA}");
            0
        }
        "decodificar" if !resto.is_empty() => {
            println!("{}", braille_para_texto(&resto.join(" ")));
            0
        }
        "celula" if !resto.is_empty() => {
            let pontos: Vec<u8> = resto[0].split(',')
                .filter_map(|p| p.trim().parse().ok())
                .filter(|p| (1..=6).contains(p))
                .collect();
            match letra_dos_pontos(&pontos) {
                Some(letra) => println!("pontos {} = letra '{}'", resto[0], letra),
                None => println!("pontos {} não formam letra conhecida neste conversor", resto[0]),
            }
            0
        }
        "arquivo" if !resto.is_empty() => match std::fs::read_to_string(&resto[0]) {
            Ok(conteudo) => {
                let texto = campo_json(&conteudo, "texto").unwrap_or_default();
                let braille = texto_para_braille(&texto);
                println!("{{\"texto\":\"{}\",\"braille\":\"{}\",\"volta\":\"{}\"}}",
                    escapar_json(&texto), escapar_json(&braille),
                    escapar_json(&braille_para_texto(&braille)));
                0
            }
            Err(erro) => {
                eprintln!("não consegui ler {}: {erro}", resto[0]);
                1
            }
        },
        "grafico" => {
            let destino = resto.first().map(|s| s.as_str()).unwrap_or("assets/grafico.svg");
            match std::fs::write(destino, grafico_svg()) {
                Ok(()) => {
                    println!("gráfico gerado em {destino}");
                    0
                }
                Err(erro) => {
                    eprintln!("não consegui escrever {destino}: {erro}");
                    1
                }
            }
        }
        "serve" => match web::serve() {
            Ok(()) => 0,
            Err(erro) => {
                eprintln!("servidor falhou: {erro}");
                1
            }
        },
        "ajuda" | "-h" | "--help" => {
            print!("{USO}");
            0
        }
        _ => {
            eprint!("{USO}");
            2
        }
    };
    std::process::exit(codigo);
}
