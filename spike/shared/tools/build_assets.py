#!/usr/bin/env python3
"""Derive the board assets from ../../symbols (PR #1).

Catalogue symbols are complete tiles: background, example text and, for some,
a piece of track. The board has its own background and labels, so each asset is
the ORIGINAL markup minus the tile rectangle, the example <text> and <title>,
cropped with viewBox. No shape, colour or proportion is changed.
Blink animations are dropped: the catalogue defines steady light as fallback.
"""
import pathlib, re, json
HERE = pathlib.Path(__file__).resolve().parent.parent
SYM = HERE.parent.parent / "symbols"
OUT = HERE / "assets"
SIG = (12, 33, 102, 24)
CROPS = {}  # asset name -> (source, viewBox)
for f in sorted((SYM / "quadro").glob("segnale-*.svg")):
    if not re.search("avanzamento|avvio|partenza|lampeggiant", f.stem):
        CROPS[f.stem] = (f, SIG)
Q, D = SYM / "quadro", SYM / "banco"
for s in ("libero", "bloccato", "occupato"):
    CROPS[f"cdb-{s}"] = (Q / f"cdb-{s}.svg", (6, 44, 36, 12))        # one group of 3 lamps
for s in ("bianco", "rosso", "spento"):
    CROPS[f"scudetto-{s}"] = (Q / f"scudetto-{s}.svg", (40, 12, 40, 52))
for s in ("attiva", "non-attiva"):
    CROPS[f"intallonabilita-{s}"] = (Q / f"intallonabilita-{s}.svg", (79, 7, 28, 15))
for s in ("libero", "occupato"):
    CROPS[f"blocco-{s}"] = (Q / f"blocco-{s}.svg", (28, 28, 64, 34))
CROPS["freccia-accesa"] = (Q / "blocco-libero.svg", (95, 34, 20, 22))
CROPS["freccia-spenta"] = (Q / "blocco-libero.svg", (5, 34, 20, 22))  # turned below
for s in ("acceso", "spento"):
    CROPS[f"annuncio-treno-{s}"] = (Q / f"annuncio-treno-{s}.svg", (28, 20, 64, 46))
CROPS["paraurti"] = (Q / "paraurti.svg", (75, 32, 26, 36))
for n in ("pulsante-itinerario-riposo", "pulsante-itinerario-registrato", "pulsante-tacc",
          "levetta-d-automatico-normale", "levetta-d-automatico-rovescio",
          "levetta-tl-tm-riposo", "levetta-tl-tm-origine-bloccata",
          "levetta-tb-s-destra", "levetta-tb-s-verticale",
          "levetta-tbd-riposo", "levetta-tbd-attivabile",
          "levetta-tcd-riposo", "levetta-tld-riposo"):
    CROPS[n] = (D / f"{n}.svg", (0, 0, 90, 90))

def derive(src, vb):
    s = src.read_text()
    s = re.sub(r"\s*<title>.*?</title>", "", s, flags=re.S)
    s = re.sub(r"\s*<text\b.*?</text>", "", s, flags=re.S)
    s = re.sub(r'\s*<rect x="0\.5" y="0\.5"[^>]*/>', "", s, count=1)
    s = re.sub(r"\s*<animate\b[^>]*/>", "", s)
    x, y, w, h = vb
    return re.sub(r'width="\d+" height="\d+" viewBox="[^"]*"',
                  f'width="{w}" height="{h}" viewBox="{x} {y} {w} {h}"', s, count=1)

if __name__ == "__main__":
    OUT.mkdir(exist_ok=True)
    for old in OUT.glob("*.svg"):
        old.unlink()
    for name, (src, vb) in CROPS.items():
        svg = derive(src, vb)
        if name == "freccia-spenta":   # the catalogue only has it pointing left: turn it, so both states point right
            svg = re.sub(r"(<svg[^>]*>)(.*)(</svg>)", r'\1<g transform="rotate(180 15 45)">\2</g>\3', svg, flags=re.S)
        (OUT / f"{name}.svg").write_text(svg)
    print(len(CROPS), "assets")
