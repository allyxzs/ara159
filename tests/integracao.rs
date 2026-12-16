use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};

use ara159::nucleo::{
    alfabeto, braille_para_texto, campo_json, celula_para_unicode, demo_json, grafico_svg,
    letra_dos_pontos, pontos_da_letra, texto_para_braille, unicode_para_celula,
};
use ara159::web::{pagina, servir};

#[test]
fn alfabeto_tem_27_sinais_unicos() {
    let letras = alfabeto();
    assert_eq!(letras.len(), 27);
    let mut unicodes: Vec<char> = letras.iter().map(|(_, _, u)| *u).collect();
    unicodes.sort_unstable();
    unicodes.dedup();
    assert_eq!(unicodes.len(), 27);
}

#[test]
fn pontos_conhecidos() {
    assert_eq!(pontos_da_letra('a'), Some([true, false, false, false, false, false]));
    assert_eq!(letra_dos_pontos(&[1, 2, 4]), Some('f'));
    assert_eq!(letra_dos_pontos(&[4, 2, 1]), Some('f')); // ordem não importa
    assert_eq!(letra_dos_pontos(&[6]), None); // ponto 6 sozinho é sinal de maiúscula
    assert_eq!(celula_para_unicode([true, false, false, false, false, false]), '⠁');
    assert_eq!(unicode_para_celula('⠁'), Some([true, false, false, false, false, false]));
    assert_eq!(unicode_para_celula('x'), None);
}

#[test]
fn converter_e_voltar() {
    for texto in ["ler", "Braille", "casa 12", "ano 2026", "oi, tudo bem?"] {
        let braille = texto_para_braille(texto);
        assert_eq!(braille_para_texto(&braille), texto, "ida e volta de {texto:?}");
    }
}

#[test]
fn maiuscula_e_numero_tem_sinal() {
    assert!(texto_para_braille("Ler").starts_with('⠠'));
    assert!(texto_para_braille("2026").starts_with('⠼'));
    assert_eq!(braille_para_texto("⠼⠃⠚⠃⠋"), "2026");
}

#[test]
fn demo_e_grafico_deterministicos() {
    assert_eq!(demo_json(), demo_json());
    assert!(demo_json().contains("\"agente\": \"ara159\""));
    assert_eq!(grafico_svg(), grafico_svg());
    assert!(grafico_svg().starts_with("<svg"));
}

#[test]
fn campo_json_simples() {
    assert_eq!(campo_json("{\"texto\": \"oi \\\"mundo\\\"\"}", "texto").as_deref(), Some("oi \"mundo\""));
    assert_eq!(campo_json("{}", "texto"), None);
}

fn pedir(porta: u16, pedido: &str) -> String {
    let mut stream = TcpStream::connect(("127.0.0.1", porta)).unwrap();
    stream.write_all(pedido.as_bytes()).unwrap();
    let mut resposta = String::new();
    stream.read_to_string(&mut resposta).unwrap();
    resposta
}

#[test]
fn servidor_health_demo_pagina_e_post() {
    let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let porta = listener.local_addr().unwrap().port();
    std::thread::spawn(move || servir(listener));

    let health = pedir(porta, "GET /api/health HTTP/1.1\r\nHost: x\r\n\r\n");
    assert!(health.contains("{\"ok\":true,\"agente\":\"ara159\",\"porta\":1590}"), "{health}");

    let demo = pedir(porta, "GET /api/demo HTTP/1.1\r\nHost: x\r\n\r\n");
    assert!(demo.contains("\"agente\": \"ara159\""));

    let pagina_http = pedir(porta, "GET / HTTP/1.1\r\nHost: x\r\n\r\n");
    assert!(pagina_http.contains("Braille"));
    assert!(pagina_http.contains(&pagina()[..200]));

    let corpo = "{\"texto\":\"ler\"}";
    let post = pedir(porta, &format!(
        "POST /api/converter HTTP/1.1\r\nHost: x\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{corpo}",
        corpo.len()
    ));
    assert!(post.contains(&texto_para_braille("ler")), "{post}");

    let corpo = "{\"pontos\":[1,2,4]}";
    let celula = pedir(porta, &format!(
        "POST /api/celula HTTP/1.1\r\nHost: x\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{corpo}",
        corpo.len()
    ));
    assert!(celula.contains("\"letra\":\"f\""), "{celula}");
}
