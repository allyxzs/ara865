#!/usr/bin/env python3
"""Gera assets/print.png e assets/demo.gif (900x500): a bancada do
laboratório de sons com a onda real do whoosh da demo (lida de
`ara865 demo --json`); o GIF varre o feixe do osciloscópio."""
import json
import math
import os
import subprocess

from PIL import Image, ImageDraw, ImageFont

W, H = 900, 500
FUNDO, PAINEL, BORDA = (16, 19, 22), (27, 33, 39), (10, 12, 14)
TELA, GRADE, FEIXE = (7, 21, 13), (20, 64, 42), (125, 255, 154)
TEXTO, APAGADO, AMBAR = (216, 222, 226), (143, 160, 172), (255, 180, 84)
CABOS = [(224, 79, 63), (255, 180, 84), (63, 143, 224)]


def fonte(tamanho, negrito=False):
    nome = "DejaVuSansMono-Bold.ttf" if negrito else "DejaVuSansMono.ttf"
    caminho = f"/usr/share/fonts/truetype/dejavu/{nome}"
    if os.path.exists(caminho):
        return ImageFont.truetype(caminho, tamanho)
    return ImageFont.load_default()


def cena(pontos, progresso=1.0):
    im = Image.new("RGB", (W, H), FUNDO)
    dr = ImageDraw.Draw(im)
    dr.rounded_rectangle([18, 14, W - 18, H - 14], 16, fill=PAINEL, outline=BORDA, width=3)
    dr.text((44, 38), "ARA 865 · SOUND DESIGN", font=fonte(25, True), fill=TEXTO)
    dr.text((W - 44, 44), "127.0.0.1:8650", font=fonte(14), fill=APAGADO, anchor="ra")
    # tela do osciloscópio
    x0, y0, x1, y1 = 44, 78, W - 44, 306
    dr.rounded_rectangle([x0, y0, x1, y1], 42, fill=TELA, outline=(42, 49, 56), width=7)
    for gx in range(x0 + 46, x1 - 20, 46):
        dr.line([gx, y0 + 12, gx, y1 - 12], fill=GRADE)
    for gy in range(y0 + 46, y1 - 20, 46):
        dr.line([x0 + 14, gy, x1 - 14, gy], fill=GRADE)
    meio = (y0 + y1) // 2
    for gx in range(x0 + 16, x1 - 16, 14):
        dr.line([gx, meio, gx + 7, meio], fill=(44, 122, 75), width=2)
    ate = max(2, int(len(pontos) * progresso))
    linha = []
    for i in range(ate):
        x = x0 + 26 + (x1 - x0 - 52) * i / (len(pontos) - 1)
        y = meio - pontos[i] * 96
        linha.append((x, y))
    if len(linha) > 1:
        dr.line(linha, fill=(57, 211, 83), width=6)
        dr.line(linha, fill=FEIXE, width=2)
        px, py = linha[-1]
        dr.ellipse([px - 6, py - 6, px + 6, py + 6], fill=(220, 255, 228))
    dr.text((x0 + 26, y0 + 18), "whoosh · Passagem de cena", font=fonte(15), fill=FEIXE)
    dr.text((x1 - 26, y1 - 38), "650 ms · 900 Hz · semente 865",
            font=fonte(13), fill=(110, 190, 135), anchor="ra")
    # cabos patch pendurados
    for i, cor in enumerate(CABOS):
        cx = 180 + i * 270
        dr.ellipse([cx - 9, 318, cx + 9, 336], fill=BORDA, outline=APAGADO, width=2)
        pontos_cabo = []
        for k in range(31):
            t = k / 30
            pontos_cabo.append((cx + 130 * t, 330 + 52 * math.sin(t * math.pi) + 26 * t))
        dr.line(pontos_cabo, fill=cor, width=6)
        ex, ey = pontos_cabo[-1]
        dr.ellipse([ex - 8, ey - 8, ex + 8, ey + 8], fill=BORDA, outline=APAGADO, width=2)
    # botões do gerador
    rotulos = ["DURAÇÃO", "FREQUÊNCIA", "INTENSIDADE", "SEMENTE"]
    for i, rot in enumerate(rotulos):
        cx, cy = 130 + i * 215, 448
        dr.ellipse([cx - 27, cy - 27, cx + 27, cy + 27], fill=(35, 43, 51),
                   outline=(57, 67, 77), width=3)
        ang = -2.2 + progresso * 2.6 + i * 0.5
        dr.line([cx, cy, cx + 21 * math.cos(ang), cy + 21 * math.sin(ang)],
                fill=AMBAR, width=4)
        dr.text((cx, cy + 38), rot, font=fonte(12), fill=APAGADO, anchor="mm")
    return im


def main():
    raiz = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
    saida = subprocess.run(
        [os.path.join(raiz, "bin", "ara865"), "demo", "--json"],
        capture_output=True, text=True, check=True)
    demo = json.loads(saida.stdout)
    pontos = demo["receitas"][0]["pontos"]
    cena(pontos).save(os.path.join(raiz, "assets", "print.png"))
    quadros = [cena(pontos, (i + 1) / 18) for i in range(18)]
    quadros += [cena(pontos, 1.0)] * 6
    quadros[0].save(os.path.join(raiz, "assets", "demo.gif"),
                    save_all=True, append_images=quadros[1:],
                    duration=90, loop=0)
    print("assets/print.png e assets/demo.gif gerados")


if __name__ == "__main__":
    main()
