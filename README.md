# ARA 159 · Braille & Leitura Tátil

![Demonstração do ARA 159 ligando pontos da célula braille](assets/demo.gif)

<img src="assets/logo.svg" width="120" alt="Logo do ARA 159 — célula braille âmbar">

**O alfabeto braille e a acessibilidade na leitura, na ponta dos dedos.**

Agente local e privado da família ARA (Fundamentos & Aprendizado), em Rust sem
nenhuma crate externa: célula braille gigante clicável, conversor
texto ⇄ braille (Unicode) com sinais de maiúscula e de número, e o alfabeto
completo com os pontos de cada letra — tudo na sua máquina.

> ⚠️ **Ressalva:** conversor simplificado de estudo (a–z, ç, números e
> pontuação básica; acentos são simplificados para a letra base). A grafia
> braille oficial em português tem sinais próprios para acentos e contextos.
> Confira a grafia oficial e aprenda com pessoas cegas e revisores braille —
> acessibilidade se constrói com quem usa.

## O que ele faz

- **Célula gigante clicável** — ligue/desligue os 6 pontos (1-2-3 à esquerda,
  4-5-6 à direita) e veja a letra e o caractere Unicode formados na hora.
- **Texto → braille** — maiúsculas ganham o sinal ⠠, números o sinal ⠼
  (1–9, 0 = a–j), pontuação básica incluída.
- **Braille → texto** — o caminho de volta, respeitando os sinais.
- **Alfabeto completo** — 27 sinais (a–z e ç) em cartões com a grade de
  pontos, o Unicode e a lista de pontos.
- **Página web própria** — preto, vidro e neon âmbar, com a célula como herói.

## Demonstração (saída real, determinística e offline)

```console
$ ./bin/ara159 demo
{
  "agente": "ara159",
  "data_referencia": "2026-12-16",
  "letras": 27,
  "frase": "Ler com as maos abre mundos",
  "braille": "⠠⠇⠑⠗⠀⠉⠕⠍⠀⠁⠎⠀⠍⠁⠕⠎⠀⠁⠃⠗⠑⠀⠍⠥⠝⠙⠕⠎",
  "volta": "Ler com as maos abre mundos",
  "numeros_2026": "⠼⠃⠚⠃⠋",
  "celula_1_2_4": "f",
  ...
}

$ ./bin/ara159 celula 1,2,4
pontos 1,2,4 = letra 'f'
```

![Print da interface do ARA 159](assets/print.png)

![Gráfico de pontos em relevo por letra, gerado pelo próprio código](assets/grafico.svg)

## Como rodar

Requer Rust (cargo). Zero dependências.

```bash
./bin/ara159 demo                       # demonstração offline
./bin/ara159 converter "Ler abre mundos"
./bin/ara159 decodificar "⠇⠑⠗"
./bin/ara159 celula 1,2,4
./bin/ara159 arquivo exemplo/texto.json
./bin/ara159 grafico assets/grafico.svg
./bin/ara159 serve                      # http://127.0.0.1:1590
make test                               # cargo test
make check                              # testes + gráfico byte a byte + demo + exemplo
```

## API local (só 127.0.0.1:1590)

| Rota | Descrição |
|---|---|
| `GET /api/health` | `{"ok":true,"agente":"ara159","porta":1590}` |
| `GET /api/demo` | a mesma demo determinística da CLI |
| `POST /api/converter` | `{"texto":"ler"}` → `{"braille":"⠇⠑⠗"}` |
| `POST /api/decodificar` | `{"braille":"⠇⠑⠗"}` → `{"texto":"ler"}` |
| `POST /api/celula` | `{"pontos":[1,2,4]}` → `{"letra":"f","unicode":"⠋"}` |

## Privacidade

Servidor só em `127.0.0.1`, sem rede externa, CDN ou telemetria. Seus textos
não saem da máquina.

## Testes

7 testes de integração cobrindo alfabeto único, pontos conhecidos, ida e volta
texto ⇄ braille, sinais de maiúscula/número, demo e gráfico determinísticos e
o servidor (health, demo, página e POSTs). Rode `make check` numa cópia limpa.

## Licença

MIT © 2026 allyxzs — veja [LICENSE](LICENSE).
