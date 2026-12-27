#!/usr/bin/env python3
"""Compose the expected picture as one SVG, to compare the applications with.

usage: render_reference.py <scenario 1|2|3> <out.svg>
Render it at the wanted size with a browser, e.g.
google-chrome --headless --window-size=1920,1080 --screenshot=out.png out.svg
"""
import json, pathlib, sys, base64
from xml.sax.saxutils import escape
H = pathlib.Path(__file__).resolve().parent.parent
b = json.loads((H / "board.json").read_text()); s = json.loads((H / "scenarios.json").read_text())["scenarios"][int(sys.argv[1]) - 1]
st = {e["id"]: e["asset"] for e in b["elements"]} | s["states"]
o = [f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {b["width"]} {b["height"]}" width="100%" height="100%" style="background:{b["background"]}"><style>']
for w, n in ((700, "Bold"), (500, "Medium")):
    d = base64.b64encode((H / f"fonts/FiraSansCondensed-{n}.otf").read_bytes()).decode()
    o.append(f'@font-face{{font-family:F;font-weight:{w};src:url(data:font/otf;base64,{d})}}')
o.append("text{font-family:F}</style><defs>")
for a in sorted(set(st.values())):
    t = (H / f"assets/{a}.svg").read_text(); vb = t.split('viewBox="')[1].split('"')[0]; body = t.split(">", 1)[1].rsplit("</svg>", 1)[0]
    o.append(f'<symbol id="{a}" viewBox="{vb}">{body}</symbol>')
o.append("</defs>")
for r in b["rects"]: o.append(f'<rect x="{r["x"]}" y="{r["y"]}" width="{r["w"]}" height="{r["h"]}" fill="{r["color"]}"/>')
for l in b["lines"]: o.append(f'<line x1="{l["x1"]}" y1="{l["y1"]}" x2="{l["x2"]}" y2="{l["y2"]}" stroke-width="{l["width"]}" stroke="{l["color"]}"/>')
for p in b["sprites"]:
    o.append(f'<use href="#{st[p["el"]]}" x="{-p["w"]/2}" y="{-p["h"]/2}" width="{p["w"]}" height="{p["h"]}" transform="translate({p["x"]} {p["y"]}) rotate({p["rot"]}){" scale(-1 1)" if p["flip"] else ""}"/>')
for t in b["texts"]: o.append(f'<text x="{t["x"]}" y="{t["y"]}" font-size="{t["size"]}" font-weight="{700 if t["bold"] else 500}" text-anchor="{t["anchor"]}">{escape(t["text"])}</text>')
pathlib.Path(sys.argv[2]).write_text("\n".join(o) + "</svg>")
