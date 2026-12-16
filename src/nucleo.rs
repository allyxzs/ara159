//! Núcleo do ARA 159 — Braille & Leitura Tátil.
//!
//! Célula braille de 6 pontos: 1-2-3 na coluna esquerda (de cima para
//! baixo) e 4-5-6 na direita. Conversor simplificado de estudo: letras
//! a–z e ç, maiúsculas com sinal ⠠, números com sinal ⠼ e pontuação
//! básica. A grafia braille oficial em português tem sinais próprios
//! para letras acentuadas e outros contextos — confira a grafia
//! oficial e aprenda com pessoas cegas e revisores braille.

pub const RESSALVA: &str = "Conversor simplificado de estudo (a–z, ç, números e pontuação básica). A grafia braille oficial em português tem sinais próprios para acentos e contextos; confira a grafia oficial e aprenda com pessoas cegas.";

const LETRAS: &[(char, &[u8])] = &[
    ('a', &[1]), ('b', &[1, 2]), ('c', &[1, 4]), ('d', &[1, 4, 5]),
    ('e', &[1, 5]), ('f', &[1, 2, 4]), ('g', &[1, 2, 4, 5]), ('h', &[1, 2, 5]),
    ('i', &[2, 4]), ('j', &[2, 4, 5]), ('k', &[1, 3]), ('l', &[1, 2, 3]),
    ('m', &[1, 3, 4]), ('n', &[1, 3, 4, 5]), ('o', &[1, 3, 5]),
    ('p', &[1, 2, 3, 4]), ('q', &[1, 2, 3, 4, 5]), ('r', &[1, 2, 3, 5]),
    ('s', &[2, 3, 4]), ('t', &[2, 3, 4, 5]), ('u', &[1, 3, 6]),
    ('v', &[1, 2, 3, 6]), ('w', &[2, 4, 5, 6]), ('x', &[1, 3, 4, 6]),
    ('y', &[1, 3, 4, 5, 6]), ('z', &[1, 3, 5, 6]), ('ç', &[1, 2, 3, 4, 6]),
];

const PONTUACAO: &[(char, &[u8])] = &[
    (',', &[2]), (';', &[2, 3]), (':', &[2, 5]), ('.', &[2, 5, 6]),
    ('?', &[2, 3, 6]), ('!', &[2, 3, 5]), ('-', &[3, 6]), ('\'', &[3]),
];

pub fn pontos_da_letra(letra: char) -> Option<[bool; 6]> {
    let minuscula = letra.to_lowercase().next()?;
    let pontos = LETRAS.iter().chain(PONTUACAO).find(|(c, _)| *c == minuscula)?.1;
    let mut celula = [false; 6];
    for p in pontos {
        celula[(*p - 1) as usize] = true;
    }
    Some(celula)
}

pub fn celula_para_unicode(celula: [bool; 6]) -> char {
    let mut bits: u32 = 0;
    for (i, ligado) in celula.iter().enumerate() {
        if *ligado {
            bits |= 1 << i;
        }
    }
    char::from_u32(0x2800 + bits).unwrap_or('⠀')
}

pub fn unicode_para_celula(ch: char) -> Option<[bool; 6]> {
    let codigo = ch as u32;
    if !(0x2800..=0x283F).contains(&codigo) {
        return None;
    }
    let bits = codigo - 0x2800;
    let mut celula = [false; 6];
    for (i, ponto) in celula.iter_mut().enumerate() {
        *ponto = bits & (1 << i) != 0;
    }
    Some(celula)
}

/// Identifica a letra/sinal de uma célula pelos pontos ligados (1–6).
pub fn letra_dos_pontos(pontos: &[u8]) -> Option<char> {
    let mut ordenados: Vec<u8> = pontos.to_vec();
    ordenados.sort_unstable();
    ordenados.dedup();
    LETRAS.iter().chain(PONTUACAO)
        .find(|(_, p)| *p == ordenados.as_slice())
        .map(|(c, _)| *c)
}

fn sem_acento(ch: char) -> char {
    match ch {
        'á' | 'à' | 'â' | 'ã' | 'ä' => 'a',
        'é' | 'è' | 'ê' | 'ë' => 'e',
        'í' | 'ì' | 'î' => 'i',
        'ó' | 'ò' | 'ô' | 'õ' => 'o',
        'ú' | 'ù' | 'û' | 'ü' => 'u',
        outro => outro,
    }
}

/// Texto → braille (Unicode). Acentos são simplificados para a letra
/// base (veja a ressalva); caracteres sem correspondência viram ⠿.
pub fn texto_para_braille(texto: &str) -> String {
    let mut saida = String::new();
    let mut modo_numero = false;
    for ch in texto.chars() {
        if ch.is_ascii_digit() {
            if !modo_numero {
                saida.push('⠼'); // sinal de número (pontos 3-4-5-6)
                modo_numero = true;
            }
            let letra = if ch == '0' { 'j' } else { (b'a' + ch as u8 - b'1') as char };
            saida.push(celula_para_unicode(pontos_da_letra(letra).unwrap()));
            continue;
        }
        modo_numero = false;
        if ch == ' ' {
            saida.push('⠀');
        } else if ch.is_uppercase() {
            saida.push('⠠'); // sinal de maiúscula (ponto 6)
            let base = sem_acento(ch.to_lowercase().next().unwrap_or(ch));
            match pontos_da_letra(base) {
                Some(celula) => saida.push(celula_para_unicode(celula)),
                None => saida.push('⠿'),
            }
        } else {
            let base = sem_acento(ch);
            match pontos_da_letra(base) {
                Some(celula) => saida.push(celula_para_unicode(celula)),
                None => saida.push('⠿'),
            }
        }
    }
    saida
}

/// Braille (Unicode) → texto, respeitando sinal de número e maiúscula.
pub fn braille_para_texto(braille: &str) -> String {
    let mut saida = String::new();
    let mut modo_numero = false;
    let mut maiuscula = false;
    for ch in braille.chars() {
        if ch == ' ' || ch == '⠀' {
            saida.push(' ');
            modo_numero = false;
            maiuscula = false;
            continue;
        }
        if ch == '⠼' {
            modo_numero = true;
            continue;
        }
        if ch == '⠠' {
            maiuscula = true;
            continue;
        }
        let Some(celula) = unicode_para_celula(ch) else {
            saida.push(ch);
            continue;
        };
        let pontos: Vec<u8> = celula.iter().enumerate()
            .filter(|(_, ligado)| **ligado)
            .map(|(i, _)| (i + 1) as u8)
            .collect();
        match letra_dos_pontos(&pontos) {
            Some(letra) => {
                if modo_numero && ('a'..='j').contains(&letra) {
                    saida.push(if letra == 'j' { '0' } else { (b'1' + letra as u8 - b'a') as char });
                } else {
                    modo_numero = false;
                    if maiuscula {
                        saida.extend(letra.to_uppercase());
                        maiuscula = false;
                    } else {
                        saida.push(letra);
                    }
                }
            }
            None => saida.push('�'),
        }
    }
    saida
}

pub fn alfabeto() -> Vec<(char, [bool; 6], char)> {
    LETRAS.iter()
        .map(|(letra, _)| {
            let celula = pontos_da_letra(*letra).unwrap();
            (*letra, celula, celula_para_unicode(celula))
        })
        .collect()
}

pub fn escapar_json(texto: &str) -> String {
    let mut saida = String::with_capacity(texto.len() + 2);
    for ch in texto.chars() {
        match ch {
            '"' => saida.push_str("\\\""),
            '\\' => saida.push_str("\\\\"),
            '\n' => saida.push_str("\\n"),
            '\r' => saida.push_str("\\r"),
            '\t' => saida.push_str("\\t"),
            c if (c as u32) < 0x20 => saida.push_str(&format!("\\u{:04x}", c as u32)),
            c => saida.push(c),
        }
    }
    saida
}

/// Extrai um campo string simples de um objeto JSON (sem crates).
pub fn campo_json(corpo: &str, campo: &str) -> Option<String> {
    let chave = format!("\"{}\"", campo);
    let inicio = corpo.find(&chave)? + chave.len();
    let resto = corpo[inicio..].trim_start().strip_prefix(':')?.trim_start();
    let mut chars = resto.strip_prefix('"')?.chars();
    let mut valor = String::new();
    while let Some(ch) = chars.next() {
        match ch {
            '"' => return Some(valor),
            '\\' => match chars.next()? {
                'n' => valor.push('\n'),
                't' => valor.push('\t'),
                'r' => valor.push('\r'),
                'u' => {
                    let hex: String = chars.by_ref().take(4).collect();
                    valor.push(char::from_u32(u32::from_str_radix(&hex, 16).ok()?)?);
                }
                outro => valor.push(outro),
            },
            outro => valor.push(outro),
        }
    }
    None
}

pub fn demo_json() -> String {
    let frase = "Ler com as maos abre mundos";
    let braille = texto_para_braille(frase);
    format!(
        "{{\n  \"agente\": \"ara159\",\n  \"data_referencia\": \"2026-12-16\",\n  \"letras\": {},\n  \"frase\": \"{}\",\n  \"braille\": \"{}\",\n  \"volta\": \"{}\",\n  \"numeros_2026\": \"{}\",\n  \"celula_1_2_4\": \"{}\",\n  \"ressalva\": \"{}\"\n}}",
        LETRAS.len(),
        escapar_json(frase),
        escapar_json(&braille),
        escapar_json(&braille_para_texto(&braille)),
        escapar_json(&texto_para_braille("2026")),
        letra_dos_pontos(&[1, 2, 4]).unwrap_or('?'),
        escapar_json(RESSALVA),
    )
}

pub fn grafico_svg() -> String {
    let mut barras = String::new();
    for (i, (letra, celula, unicode)) in alfabeto().iter().enumerate() {
        let pontos = celula.iter().filter(|p| **p).count();
        let y = 66 + i * 26;
        let largura = pontos * 90;
        barras.push_str(&format!(
            "<text x=\"30\" y=\"{}\" fill=\"#fef3c7\" font-size=\"15\" font-family=\"sans-serif\">{} {}</text><rect x=\"110\" y=\"{}\" width=\"{}\" height=\"17\" rx=\"8\" fill=\"#f59e0b\"/><text x=\"{}\" y=\"{}\" fill=\"#fde68a\" font-size=\"14\" font-family=\"sans-serif\">{}</text>",
            y + 14, letra, unicode, y, largura, 120 + largura, y + 14, pontos
        ));
    }
    let altura = 96 + LETRAS.len() * 26;
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"720\" height=\"{altura}\" viewBox=\"0 0 720 {altura}\"><rect width=\"720\" height=\"{altura}\" rx=\"24\" fill=\"#0a0805\"/><text x=\"30\" y=\"42\" fill=\"#fffbeb\" font-size=\"22\" font-family=\"sans-serif\" font-weight=\"bold\">ARA 159 · Pontos em relevo por letra</text>{barras}</svg>\n"
    )
}
