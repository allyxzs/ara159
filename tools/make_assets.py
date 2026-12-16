"""Gera assets/print.png e assets/demo.gif (PIL) refletindo a UI preta/âmbar."""
import os

from PIL import Image, ImageDraw, ImageFont

RAIZ = os.path.join(os.path.dirname(__file__), "..", "assets")
FUNDO, VIDRO, NEON, TEXTO, SUAVE = (10, 8, 5), (41, 32, 5), (245, 158, 11), (254, 243, 199), (252, 211, 77)


def fonte(tamanho, negrito=False):
    caminho = "/usr/share/fonts/truetype/dejavu/DejaVuSans%s.ttf" % ("-Bold" if negrito else "")
    return ImageFont.truetype(caminho, tamanho) if os.path.exists(caminho) else ImageFont.load_default()


def base():
    img = Image.new("RGB", (1200, 675), FUNDO)
    d = ImageDraw.Draw(img, "RGBA")
    d.ellipse([760, -260, 1420, 300], fill=(69, 26, 3, 170))
    d.ellipse([-220, 380, 340, 820], fill=(41, 32, 5, 160))
    return img, d


def cartao(d, caixa, raio=26):
    d.rounded_rectangle(caixa, raio, fill=VIDRO + (215,), outline=NEON + (110,), width=2)


def celula(d, x, y, raio, ligados, rotulos=False):
    ordem = [1, 4, 2, 5, 3, 6]
    for i, n in enumerate(ordem):
        cx = x + (i % 2) * (raio * 2 + 34)
        cy = y + (i // 2) * (raio * 2 + 30)
        if n in ligados:
            d.ellipse([cx, cy, cx + raio * 2, cy + raio * 2], fill=NEON)
            d.ellipse([cx + raio * 0.4, cy + raio * 0.3, cx + raio, cy + raio * 0.9], fill=(253, 230, 138))
        else:
            d.ellipse([cx, cy, cx + raio * 2, cy + raio * 2], fill=(245, 158, 11, 22), outline=NEON + (130,), width=3)
        if rotulos:
            d.text((cx + raio - 8, cy + raio - 14), str(n), font=fonte(26, True),
                   fill=(69, 26, 3) if n in ligados else SUAVE)


def print_png():
    img, d = base()
    for i, rotulo in enumerate(["ARA 159 · Braille & Leitura Tátil", "Célula de 6 pontos", "Texto ⇄ braille"]):
        x = 48 + i * 360
        d.rounded_rectangle([x, 36, x + 332, 78], 21, fill=(245, 158, 11, 40), outline=NEON + (130,))
        d.text((x + 22, 47), rotulo, font=fonte(19, i == 0), fill=TEXTO)
    cartao(d, [48, 108, 640, 560])
    d.text((84, 138), "Ler com a ponta", font=fonte(50, True), fill=TEXTO)
    d.text((84, 196), "dos dedos.", font=fonte(50, True), fill=NEON)
    celula(d, 150, 286, 34, {1, 2, 4}, rotulos=True)
    cartao(d, [672, 108, 1152, 560])
    d.text((712, 140), "Sua célula forma", font=fonte(26), fill=SUAVE)
    d.text((820, 186), "f", font=fonte(170, True), fill=(251, 191, 36))
    d.text((796, 392), "pontos 1-2-4", font=fonte(34, True), fill=TEXTO)
    d.text((712, 470), "⠋⠗⠁⠊⠇⠇⠑", font=fonte(44), fill=NEON)
    img.save(os.path.join(RAIZ, "print.png"))


def demo_gif():
    quadros = []
    etapas = [({1}, "a"), ({1, 2}, "b"), ({1, 2, 4}, "f"), ({1, 2, 4, 5}, "g"), ({1, 2, 4, 5}, "g")]
    for ligados, letra in etapas:
        img, d = base()
        cartao(d, [70, 60, 1130, 615])
        d.text((110, 96), "Ligue os pontos, descubra a letra", font=fonte(38, True), fill=TEXTO)
        celula(d, 170, 210, 52, ligados, rotulos=True)
        d.text((760, 220), letra, font=fonte(220, True), fill=(251, 191, 36))
        d.text((720, 480), "pontos " + "-".join(str(n) for n in sorted(ligados)), font=fonte(32), fill=SUAVE)
        d.text((110, 550), "ARA 159 · Braille & Leitura Tátil · local e privado", font=fonte(24), fill=SUAVE)
        quadros.append(img)
    quadros[0].save(os.path.join(RAIZ, "demo.gif"), save_all=True,
                    append_images=quadros[1:], duration=700, loop=0)


if __name__ == "__main__":
    os.makedirs(RAIZ, exist_ok=True)
    print_png()
    demo_gif()
    print("assets gerados: print.png, demo.gif")
