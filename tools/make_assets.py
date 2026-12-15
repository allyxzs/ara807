#!/usr/bin/env python3
"""Gera assets/print.png e assets/demo.gif (820x460) com PIL.

Desenha o quadro de cortiça da interface com as fichas reais da demo
(9 cenas de "O Farol da Maré Baixa", cores por ato). No GIF, uma ficha
nova desliza e é pregada com o alfinete.
"""
import os
import random

from PIL import Image, ImageDraw, ImageFont

RAIZ = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
SERIF = "/usr/share/fonts/truetype/dejavu/DejaVuSerif-Bold.ttf"
MONO = "/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf"
MONO_B = "/usr/share/fonts/truetype/dejavu/DejaVuSansMono-Bold.ttf"

# dados reais da demo: (cabeçalho curto, ato, falas)
CENAS = [
    ("1. INT. COZINHA", 1, 3), ("2. EXT. CAIS", 1, 6),
    ("3. INT. MÁQUINAS", 2, 5), ("4. EXT. ESCADA", 2, 2),
    ("5. INT. LÂMPADA", 2, 11), ("6. EXT. MAR ABERTO", 2, 0),
    ("7. INT. MÁQUINAS", 3, 3), ("8. EXT. CAIS", 3, 3),
    ("9. INT. COZINHA", 3, 2),
]
CORES = {1: (253, 240, 184), 2: (251, 217, 184), 3: (217, 236, 200)}


def fonte(caminho, tamanho):
    return ImageFont.truetype(caminho, tamanho)


def ficha(d, x, y, cena, destaque=False):
    titulo, ato, falas = cena
    d.rounded_rectangle([x + 4, y + 6, x + 132, y + 106], 3,
                        fill=(60, 40, 20))
    d.rounded_rectangle([x, y, x + 128, y + 100], 3, fill=CORES[ato],
                        outline=(192, 57, 43) if destaque else (120, 90, 60),
                        width=3 if destaque else 1)
    d.ellipse([x + 56, y + 6, x + 72, y + 22], fill=(192, 57, 43),
              outline=(123, 36, 28), width=2)
    d.ellipse([x + 60, y + 9, x + 66, y + 15], fill=(255, 157, 138))
    d.text((x + 10, y + 30), titulo, font=fonte(MONO_B, 13), fill=(51, 51, 51))
    d.text((x + 10, y + 52), f"ato {ato} · {falas} falas",
           font=fonte(MONO, 12), fill=(102, 102, 102))
    for k in range(3):
        d.line([(x + 10, y + 72 + k * 9), (x + 104 - k * 16, y + 72 + k * 9)],
               fill=(170, 150, 120), width=2)


def quadro(i, total=12):
    img = Image.new("RGB", (820, 460), (58, 42, 28))
    d = ImageDraw.Draw(img)
    d.text((410, 18), "ARA 807 · ROTEIROS", font=fonte(SERIF, 30),
           fill=(243, 229, 207), anchor="ma")
    d.text((410, 54), "o quadro de cortiça — cada cena uma ficha",
           font=fonte(MONO, 15), fill=(216, 185, 138), anchor="ma")
    # moldura e cortiça
    d.rounded_rectangle([36, 84, 784, 396], 10, fill=(122, 90, 54),
                        outline=(43, 29, 18), width=3)
    d.rectangle([52, 100, 768, 380], fill=(176, 137, 104))
    rng = random.Random(807)
    for _ in range(900):
        x, y = rng.uniform(54, 766), rng.uniform(102, 378)
        cor = rng.choice([(160, 124, 92), (189, 149, 115), (150, 112, 80)])
        d.ellipse([x, y, x + rng.uniform(2, 6), y + rng.uniform(2, 5)], fill=cor)
    # fichas: a última (cena 9) desliza até o lugar e ganha o alfinete
    for idx, cena in enumerate(CENAS):
        col, lin = idx % 5, idx // 5
        x = 64 + col * 138
        y = 116 + lin * 128
        if idx == 8:
            progresso = min(1.0, i / (total - 3))
            x = int(x + (1 - progresso) * 190)
            y = int(y + (1 - progresso) * 60)
            ficha(d, x, y, cena, destaque=i >= total - 3)
        else:
            ficha(d, x, y, cena, destaque=(idx == 4))
    # legenda dos atos
    for k, (ato, rotulo) in enumerate([(1, "ato 1"), (2, "ato 2"), (3, "ato 3")]):
        x = 250 + k * 110
        d.rectangle([x, 406, x + 16, 422], fill=CORES[ato],
                    outline=(43, 29, 18))
        d.text((x + 22, 406), rotulo, font=fonte(MONO, 15),
               fill=(243, 229, 207))
    d.text((410, 432), "9 cenas · 35 falas · 3,8 páginas ≈ 3,8 min · 127.0.0.1:8070",
           font=fonte(MONO, 14), fill=(232, 207, 159), anchor="ma")
    return img


def main():
    os.makedirs(os.path.join(RAIZ, "assets"), exist_ok=True)
    quadros = [quadro(i) for i in range(12)]
    quadros[11].save(os.path.join(RAIZ, "assets", "print.png"))
    quadros[0].save(os.path.join(RAIZ, "assets", "demo.gif"), save_all=True,
                    append_images=quadros[1:], duration=110, loop=0)
    print("assets/print.png e assets/demo.gif gerados (820x460, 12 quadros)")


if __name__ == "__main__":
    main()
