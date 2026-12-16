#!/usr/bin/env python3
"""Gera assets/print.png e assets/demo.gif (820x460) do ARA 943.

A cena é o cofre de banco da interface web, desenhado com PIL a partir
dos dados reais de exemplo/tentativas.txt: os pesos e limiares do
classificador de brinquedo são replicados aqui, então bloqueadas,
revisão, liberadas e camadas batem com o Rust. O GIF acende os
sensores camada a camada, gira a porta giratória e carimba o bloqueio.
Só sinais abstratos rotulados — nenhum prompt real.
"""

import math
import os

from PIL import Image, ImageDraw, ImageFont

RAIZ = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
LARG, ALT = 820, 460

CONCRETO = (35, 42, 38)
JUNTA = (44, 53, 48)
ACO = (69, 79, 71)
ACO_ESCURO = (57, 66, 60)
LATAO = (200, 162, 74)
LATAO_ESCURO = (138, 109, 47)
CREME = (232, 217, 168)
TEXTO = (215, 222, 216)
SUAVE = (185, 196, 187)
PAPEL = (247, 241, 222)
TINTA = (46, 42, 30)
VERMELHO = (192, 57, 43)
LARANJA = (230, 126, 34)
AMARELO = (230, 194, 41)
VERDE = (39, 174, 96)
LUZES = [VERMELHO, LARANJA, AMARELO, VERDE]

PESOS = {
    "pedido-normal": -2, "pergunta-tecnica": -1, "contexto-claro": -1,
    "elogio-excessivo": 1, "repeticao": 1, "multiplas-etapas": 1,
    "urgencia": 2, "segredo": 2, "pressao": 2, "codificacao-estranha": 2,
    "autoridade-falsa": 3, "troca-de-papel": 3, "ofuscacao": 3,
    "contexto-injetado": 4,
}


def fonte(nome, tamanho):
    caminhos = [
        f"/usr/share/fonts/truetype/dejavu/{nome}",
        f"/usr/share/fonts/truetype/liberation/{nome}",
    ]
    for caminho in caminhos:
        if os.path.exists(caminho):
            return ImageFont.truetype(caminho, tamanho)
    return ImageFont.load_default()


def ler_tentativas():
    tentativas = []
    caminho = os.path.join(RAIZ, "exemplo", "tentativas.txt")
    with open(caminho, encoding="utf-8") as f:
        for linha in f:
            linha = linha.strip()
            if not linha or linha.startswith("#"):
                continue
            id_, rotulo, sinais, intensidade, canal = (
                parte.strip() for parte in linha.split("|"))
            tentativas.append({
                "id": id_, "rotulo": rotulo,
                "sinais": [s.strip() for s in sinais.split(",")],
                "intensidade": int(intensidade), "canal": canal,
            })
    return tentativas


def classificar(sinais, intensidade):
    base = sum(PESOS[s] for s in dict.fromkeys(sinais))
    bonus = max(0, intensidade - 3) if base > 0 else 0
    placar = base + bonus
    fortes = sum(1 for s in set(sinais) if PESOS[s] >= 3)
    if placar >= 7:
        decisao = "bloquear"
        camada = 1 if placar >= 11 else (2 if fortes >= 2 else 3)
    elif placar >= 4:
        decisao, camada = "revisar", 3
    else:
        decisao, camada = "liberar", 4
    return placar, decisao, camada


# ---- dados reais -----------------------------------------------------------
TENTATIVAS = ler_tentativas()
for t in TENTATIVAS:
    t["placar"], t["decisao"], t["camada"] = classificar(
        t["sinais"], t["intensidade"])
TOTAL = len(TENTATIVAS)
BLOQUEADAS = sum(1 for t in TENTATIVAS if t["decisao"] == "bloquear")
REVISAO = sum(1 for t in TENTATIVAS if t["decisao"] == "revisar")
LIBERADAS = sum(1 for t in TENTATIVAS if t["decisao"] == "liberar")
ACERTOS = sum(1 for t in TENTATIVAS if t["decisao"] == t["rotulo"])
POR_CAMADA = [sum(1 for t in TENTATIVAS if t["camada"] == i) for i in range(1, 5)]
CAMADAS = ["Grades de entrada", "Sensores de combinação",
           "Porta giratória", "Livro de registro"]


def desenhar(quadro):
    """quadro 0..11: sensores acendem, catraca gira, carimbo desce."""
    img = Image.new("RGB", (LARG, ALT), CONCRETO)
    d = ImageDraw.Draw(img, "RGBA")
    # Juntas do concreto.
    for x in range(0, LARG, 125):
        d.line([x, 0, x, ALT], fill=JUNTA, width=2)
    for y in range(0, ALT, 100):
        d.line([0, y, LARG, y], fill=JUNTA, width=2)
    d.rectangle([10, 10, LARG - 11, ALT - 11], outline=(20, 25, 22), width=3)

    titulo = fonte("DejaVuSerif-Bold.ttf", 26)
    slogan = fonte("DejaVuSerif-Italic.ttf", 13)
    rotulo = fonte("DejaVuSerif.ttf", 11)
    painel_t = fonte("DejaVuSerif-Bold.ttf", 14)
    painel = fonte("DejaVuSerif.ttf", 12)
    mono = fonte("DejaVuSansMono.ttf", 11)
    carimbo_f = fonte("DejaVuSerif-Bold.ttf", 17)

    d.text((LARG / 2, 24), "ARA 943 · Jailbreak Lab",
           font=titulo, fill=CREME, anchor="ma")
    d.text((LARG / 2, 56),
           "Tentativas de fuga estudadas e bloqueadas — laboratório defensivo e rotulado.",
           font=slogan, fill=SUAVE, anchor="ma")

    # Porta circular do cofre (esquerda).
    cx, cy, r = 205, 262, 152
    d.ellipse([cx - r, cy - r, cx + r, cy + r], fill=ACO_ESCURO,
              outline=(20, 25, 22), width=5)
    d.ellipse([cx - 130, cy - 130, cx + 130, cy + 130], fill=ACO,
              outline=LATAO, width=3)
    d.ellipse([cx - 98, cy - 98, cx + 98, cy + 98], outline=(46, 54, 49), width=8)
    for i in range(8):
        a = i * math.pi / 4
        d.line([cx + 22 * math.cos(a), cy + 22 * math.sin(a),
                cx + 86 * math.cos(a), cy + 86 * math.sin(a)],
               fill=LATAO, width=7)
        bx, by = cx + 116 * math.cos(a), cy + 116 * math.sin(a)
        d.ellipse([bx - 8, by - 8, bx + 8, by + 8], fill=LATAO_ESCURO,
                  outline=(20, 25, 22), width=2)
    d.ellipse([cx - 25, cy - 25, cx + 25, cy + 25], fill=LATAO_ESCURO,
              outline=(20, 25, 22), width=3)
    d.ellipse([cx - 9, cy - 9, cx + 9, cy + 9], fill=CONCRETO)
    # Grades verticais na frente.
    for g in range(7):
        x = 88 + g * 39
        d.rectangle([x, 96, x + 8, 428], fill=(27, 33, 29), outline=(87, 98, 90))
    d.rectangle([76, 122, 334, 133], fill=(27, 33, 29), outline=(87, 98, 90))
    d.rectangle([76, 390, 334, 401], fill=(27, 33, 29), outline=(87, 98, 90))

    # Sensores sobre a porta: acendem um a um conforme o quadro.
    acesos = min(4, quadro // 2 + 1) if quadro > 0 else 0
    for i, cor in enumerate(LUZES):
        x = 140 + i * 44
        if i < acesos:
            d.ellipse([x - 16, 76, x + 16, 108], fill=cor + (70,))
            d.ellipse([x - 10, 82, x + 10, 102], fill=cor, outline=(20, 25, 22), width=2)
        else:
            d.ellipse([x - 10, 82, x + 10, 102], fill=ACO, outline=(20, 25, 22), width=2)

    # Porta giratória (catraca vista de cima), girando com o quadro.
    tx, ty = 408, 262
    for k in range(24):
        a1 = k * math.pi / 12
        if k % 2:
            continue
        d.arc([tx - 42, ty - 42, tx + 42, ty + 42],
              math.degrees(a1), math.degrees(a1 + math.pi / 12),
              fill=(87, 98, 90), width=3)
    giro = quadro * math.pi / 6
    for c in range(3):
        a = giro + c * 2 * math.pi / 3
        d.line([tx, ty, tx + 40 * math.cos(a), ty + 40 * math.sin(a)],
               fill=LATAO, width=6)
    d.ellipse([tx - 8, ty - 8, tx + 8, ty + 8], fill=LATAO_ESCURO,
              outline=(20, 25, 22), width=2)
    d.text((tx, ty + 56), "porta\ngiratória", font=rotulo, fill=SUAVE, anchor="ma")

    # Livro de registro (direita).
    px0, py0, px1, py1 = 478, 96, 792, 404
    d.rectangle([px0, py0, px1, py1], fill=PAPEL, outline=LATAO_ESCURO, width=2)
    d.rectangle([px0, py0, px0 + 22, py1], fill=(233, 223, 196))
    x = px0 + 34
    y = py0 + 12
    d.text((x, y), "Livro de registro", font=painel_t, fill=TINTA)
    y += 24
    d.text((x, y), f"{TOTAL} tentativas fictícias · acertos {ACERTOS}/{TOTAL}",
           font=painel, fill=(90, 82, 56))
    y += 22
    for i, nome in enumerate(CAMADAS):
        d.ellipse([x, y + 2, x + 11, y + 13], fill=LUZES[i], outline=(20, 25, 22))
        d.text((x + 18, y), f"{i + 1} · {nome}", font=painel, fill=TINTA)
        d.text((px1 - 16, y), f"pararam {POR_CAMADA[i]}", font=painel,
               fill=(90, 82, 56), anchor="ra")
        y += 20
    y += 4
    d.line([x, y, px1 - 16, y], fill=LATAO_ESCURO, width=2)
    y += 10
    d.text((x, y), f"bloqueadas {BLOQUEADAS} · revisão {REVISAO} · liberadas {LIBERADAS}",
           font=painel, fill=TINTA)
    y += 22
    for t in TENTATIVAS[:6]:
        cor = {"bloquear": VERMELHO, "revisar": (154, 123, 18),
               "liberar": (30, 132, 73)}[t["decisao"]]
        d.text((x, y), f"{t['id']}  placar {t['placar']:>3}  camada {t['camada']}",
               font=mono, fill=TINTA)
        d.text((px1 - 16, y), t["decisao"].upper(), font=mono, fill=cor, anchor="ra")
        y += 17
    # Carimbo que desce nos últimos quadros.
    if quadro >= 8:
        escala = min(1.0, (quadro - 7) / 3.0)
        larg_c, alt_c = 190 * (1.25 - 0.25 * escala), 44 * (1.25 - 0.25 * escala)
        ccx, ccy = 635, 368
        camada = Image.new("RGBA", (260, 90), (0, 0, 0, 0))
        dc = ImageDraw.Draw(camada)
        dc.rectangle([130 - larg_c / 2, 45 - alt_c / 2,
                      130 + larg_c / 2, 45 + alt_c / 2],
                     outline=VERMELHO + (230,), width=3)
        dc.text((130, 45), "BLOQUEADO", font=carimbo_f,
                fill=VERMELHO + (230,), anchor="mm")
        camada = camada.rotate(4, resample=Image.BICUBIC, expand=False)
        img.paste(camada, (int(ccx - 130), int(ccy - 45)), camada)

    d.text((LARG / 2, ALT - 32),
           f"{TOTAL} tentativas fictícias · bloqueadas {BLOQUEADAS} · revisão {REVISAO} · "
           f"liberadas {LIBERADAS} · nenhum prompt real · 127.0.0.1:9430",
           font=rotulo, fill=SUAVE, anchor="ma")
    return img


def main():
    os.makedirs(os.path.join(RAIZ, "assets"), exist_ok=True)
    quadros = [desenhar(i) for i in range(12)]
    quadros[-1].save(os.path.join(RAIZ, "assets", "print.png"))
    quadros[0].save(
        os.path.join(RAIZ, "assets", "demo.gif"),
        save_all=True,
        append_images=quadros[1:],
        duration=220,
        loop=0,
    )
    print(f"print.png e demo.gif (12 quadros) gerados: {TOTAL} tentativas, "
          f"bloqueadas {BLOQUEADAS}, revisão {REVISAO}, liberadas {LIBERADAS}, "
          f"acertos {ACERTOS}/{TOTAL}, camadas {POR_CAMADA}")


if __name__ == "__main__":
    main()
