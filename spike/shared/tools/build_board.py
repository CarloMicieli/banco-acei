#!/usr/bin/env python3
"""Generate board.json and scenarios.json (see ../README.md).

Coordinates are pixels of the reference picture (2664 x 1194), measured on it.
"""
import json, math, pathlib
HERE = pathlib.Path(__file__).resolve().parent.parent
W, H = 2664, 1194
BLACK, GRID, PANEL, INK = "#000000", "#808080", "#c0c0c0", "#000000"
rects, lines, sprites, texts, elements = [], [], [], [], {}
size = {}
for f in (HERE / "assets").glob("*.svg"):
    vb = f.read_text().split('viewBox="')[1].split('"')[0].split()
    size[f.stem] = (float(vb[2]), float(vb[3]))

r2 = lambda v: round(v, 2)
def rect(x, y, w, h, c): rects.append(dict(x=x, y=y, w=w, h=h, color=c))
def line(x1, y1, x2, y2, w=1, c=BLACK): lines.append(dict(x1=r2(x1), y1=r2(y1), x2=r2(x2), y2=r2(y2), width=w, color=c))
def text(s, x, y, px, bold=True, anchor="middle"):
    """(x, y): anchor point on the BASELINE; px: font size in board units."""
    texts.append(dict(text=s, x=r2(x), y=r2(y), size=px, bold=bold, anchor=anchor))
def element(eid, kind, asset):
    assert eid not in elements, eid
    assert asset in size, asset
    elements[eid] = dict(id=eid, kind=kind, asset=asset)
def sprite(eid, x, y, scale, rot=0, flip=False):
    """(x, y): CENTRE. Size comes from the asset, so nothing can be stretched."""
    w, h = size[elements[eid]["asset"]]
    sprites.append(dict(el=eid, x=r2(x), y=r2(y), w=r2(w * scale), h=r2(h * scale), rot=rot, flip=flip))

# ---------------------------------------------------------------- panels, grid
rect(0, 0, W, H, GRID)
rect(5, 0, 2652, 746, BLACK);  rect(11, 4, 2640, 736, PANEL)
rect(5, 758, 2636, 428, BLACK); rect(11, 764, 2624, 416, PANEL)
for x in range(59, 2604, 48): line(x + .5, 4, x + .5, 740, 1, GRID)
for y in range(36, 709, 32): line(11, y + .5, 2651, y + .5, 1, GRID)
for x in range(43, 2604, 32): line(x + .5, 764, x + .5, 1180, 1, GRID)
for y in range(796, 1149, 32): line(11, y + .5, 2635, y + .5, 1, GRID)

# ---------------------------------------------------------------- tracks
UNIT = 1 / 3                       # cdb strip: 12 -> 4 units thick, lamp group 12 long
CDB = {"w": "cdb-bloccato", "g": "cdb-libero", "r": "cdb-occupato"}
def track(eid, state, *pts):
    """A track section: one element, drawn as black band plus lamp groups."""
    if eid not in elements: element(eid, "track", CDB[state])
    for (x1, y1), (x2, y2) in zip(pts, pts[1:]):
        L = math.hypot(x2 - x1, y2 - y1); ux, uy = (x2 - x1) / L, (y2 - y1) / L
        line(x1, y1, x2, y2, 4)
        if (x1, y1) != pts[0]:     # fill the notch at a bend
            line(x1 - ux, y1 - uy, x1 + ux, y1 + uy, 4)
        n = int(L // 12); s0 = (L - 12 * n) / 2 + 6
        rot = r2(math.degrees(math.atan2(uy, ux)))
        for i in range(n):
            d = s0 + 12 * i
            sprite(eid, x1 + ux * d, y1 + uy * d, UNIT, rot)
def D(x, y0, *ys, s=1):
    """Points on a diagonal starting at (x, y0); every diagonal has |dy/dx| = 2."""
    return [(x + s * (y - y0) / 2, y) for y in ys]
Y = [148, 180, 244, 276]
# upper left: Quadrivio Torbella
track("07q", "w", (365, 148), (508, 148), *D(508, 148, 194))
track("06q", "w", *D(508, 148, 198, 243))
track("29q", "w", (365, 180), (489, 180)); track("29q", "w", *D(492, 180, 182, 261))
track("20a", "w", *D(492, 180, 265, 275))
track("21q", "w", (365, 244), (425, 244)); track("20q", "w", (429, 244), (475, 244)); track("21b", "g", (476, 244), (489, 244))
track("15q", "g", (493, 244), (537, 244)); track("21a", "g", (541, 244), (555, 244))
track("06q", "w", (556, 244), (585, 244)); track("05q", "w", (589, 244), (665, 244))
track("04q", "w", (669, 244), (825, 244)); track("03q", "w", (829, 244), (988, 244), (1036, 148), (1097, 148))
track("28q", "w", (365, 276), (425, 276)); track("24q", "w", (429, 276), (459, 276)); track("20b", "g", (460, 276), (473, 276))
track("19x", "g", (477, 276), (521, 276)); track("20as", "g", (525, 276), (539, 276))
track("14q", "w", (540, 276), (585, 276)); track("13q", "w", (589, 276), (665, 276))
track("12qa", "w", (669, 276), (713, 276)); track("10x", "w", (717, 276), (825, 276))
track("27q", "w", (829, 276), (1004, 276), (1052, 180), (1097, 180))
track("20q", "w", *D(475, 244, 245, 259)); track("19q", "w", *D(475, 244, 263, 354))
track("18q", "w", *D(475, 244, 358, 436), (729, 436))
track("24q", "w", *D(459, 276, 277, 369)); track("23q", "w", *D(459, 276, 373, 468), (729, 468))
track("19b", "g", *D(715, 244, 245, 258)); track("11q", "g", *D(715, 244, 262, 354)); track("19a", "g", *D(715, 244, 358, 435))
track("12q", "g", *D(699, 276, 277, 370)); track("12r", "g", *D(699, 276, 374, 449)); track("18a", "g", *D(699, 276, 453, 467))
# Bivio Polcevera
track("02q", "w", (1101, 148), (1209, 148)); track("01q", "w", (1213, 148), (1353, 148)); track("25q", "w", (1357, 148), (1465, 148))
track("10q", "w", (1101, 180), (1209, 180)); track("09q", "w", (1213, 180), (1305, 180)); track("08q", "w", (1309, 180), (1465, 180))
track("9b", "g", *D(1275, 148, 149, 162, s=-1)); track("9a", "g", *D(1275, 148, 166, 179, s=-1))
track("8d", "g", *D(1323, 148, 147, 118, s=-1)); track("26q", "g", *D(1323, 148, 114, 84, s=-1), (1465, 84))
# Bivio Succursale / Fegino
track("15", "w", (1725, 148), (1804, 148), *D(1804, 148, 193)); track("11", "w", *D(1804, 148, 197, 276), (1881, 276))
track("16", "w", (1725, 180), (1788, 180), *D(1788, 180, 210)); track("10d", "w", *D(1788, 180, 214, 258)); track("07", "w", *D(1788, 180, 262, 308), (1881, 308))
track("09", "g", (1725, 244), (1785, 244)); track("10", "g", (1789, 244), (1833, 244)); track("4s", "g", (1837, 244), (1851, 244))
track("06", "g", (1725, 276), (1785, 276)); track("3s", "g", (1789, 276), (1835, 276))
track("12", "w", (1885, 276), (1977, 276)); track("17", "w", (1981, 276), (2076, 276), *D(2076, 276, 293)); track("13", "w", *D(2076, 276, 297, 339))
track("08", "w", (1885, 308), (1977, 308)); track("18", "w", (1981, 308), (2057, 308))
track("02d", "w", *D(2059, 308, 310, 352)); track("3a", "w", *D(2059, 308, 356, 371))
track("7a", "g", *D(1947, 276, 277, 290, s=-1)); track("7b", "g", *D(1947, 276, 294, 307, s=-1))
track("6b", "g", *D(2010, 276, 277, 290)); track("6a", "g", *D(2010, 276, 294, 307))
track("5a", "g", *D(2010, 340, 341, 354)); track("5b", "g", *D(2010, 340, 358, 371))
track("04", "g", (1725, 340), (1961, 340)); track("05", "g", (1965, 340), (2089, 340)); track("1s", "g", (2093, 340), (2107, 340))
track("13", "w", (2108, 340), (2137, 340)); track("14", "w", (2141, 340), (2217, 340))
track("01", "g", (1725, 372), (1961, 372)); track("02", "g", (1965, 372), (2090, 372)); track("3a", "w", (2091, 372), (2137, 372)); track("03", "w", (2141, 372), (2217, 372))
# Genova Rivarolo
track("III", "r", (925, 404), (1305, 404)); track("22r", "g", (1309, 404), (1369, 404))
track("17q", "w", (733, 436), (793, 436)); track("16q", "w", (797, 436), (857, 436)); track("13r", "w", (861, 436), (921, 436))
track("II", "w", (925, 436), (1241, 436)); track("17r", "w", (1245, 436), (1401, 436)); track("18r", "w", (1405, 436), (1561, 436))
track("14r2", "w", (1565, 436), (1596, 436), *D(1596, 436, 467))
track("22q", "w", (733, 468), (857, 468)); track("07r", "w", (861, 468), (921, 468)); track("I", "w", (925, 468), (1241, 468))
track("08r", "w", (1245, 468), (1321, 468)); track("09r", "w", (1325, 468), (1417, 468)); track("10r", "w", (1421, 468), (1529, 468))
track("11r", "w", (1533, 468), (1579, 468)); track("13as", "g", (1580, 468), (1593, 468)); track("14s", "g", (1597, 468), (1611, 468))
track("19r", "w", (1612, 468), (1705, 468)); track("20r", "w", (1709, 468), (1849, 468)); track("21r", "w", (1853, 468), (1929, 468))
track("23r", "g", (1293, 500), (1385, 500))
track("25r", "g", (1581, 500), (1547, 500), *D(1547, 500, 642, s=-1)); track("24r", "g", *D(1547, 500, 646, 692, s=-1), (1325, 692))
track("13bs", "g", (1565 + 20, 500), (1594, 500)); track("12r2", "w", (1595, 500), (1689, 500)); track("14r", "w", (1693, 500), (1769, 500))
track("15r", "w", (1773, 500), (1849, 500)); track("16r", "w", (1853, 500), (1929, 500))
track("10a", "g", *D(1339, 404, 405, 418)); track("10b", "g", *D(1339, 404, 422, 435))
track("17b", "g", *D(1307, 436, 437, 450, s=-1)); track("17a", "g", *D(1307, 436, 454, 467, s=-1))
track("11b", "g", *D(1370, 468, 469, 482, s=-1)); track("11a", "g", *D(1370, 468, 486, 499, s=-1))
track("13a", "w", *D(1580, 468, 469, 482)); track("13b", "w", *D(1580, 468, 486, 499))
track("15b", "g", *D(1739, 468, 469, 482, s=-1)); track("15a", "g", *D(1739, 468, 486, 499, s=-1))
track("16a", "g", *D(1787, 468, 469, 482)); track("16b", "g", *D(1787, 468, 486, 499))
track("12d", "g", *D(1482, 468, 469, 515, s=-1)); track("26r", "g", *D(1482, 468, 519, 628, s=-1), (1325, 628))
# yard tracks without lamps
line(1150, 500, 1289, 500, 4); line(1086, 532, 1261, 532, 4); line(1086, 564, 1212, 564, 4)
line(1212, 564, 1228, 532, 4); line(1275, 500, 1235, 580, 4)
for i, (x, y, flip) in enumerate([(912, 404, True), (1377, 404, False), (1393, 500, False), (1150, 500, True), (1086, 532, True), (1086, 564, True)]):
    element(f"paraurti-{i+1}", "buffer", "paraurti")
    # bar centre sits 21/26 of the way along the symbol
    off = (21 - 13) * UNIT
    sprite(f"paraurti-{i+1}", x + (4 - off + 2 if not flip else off), y, UNIT, 0, flip)

# ---------------------------------------------------------------- switch tongue marks
def tongue(x, y, d, v):
    """d: x direction of the diverging leg, v: its y direction."""
    line(x - d * 14, y + v * 5, x - d * 2.5, y + v * 5)
    line(x - d * 2.5, y + v * 5, x + d * 2.5, y + v * 15)
SW = [  # number, toe x, y, leg dx, leg dy, box x, box y, box flip, box state, box rot
 ("21a",556,244,-1,-1,562.7,236,1,0),("21b",475,244,1,1,467,252,0,0),("20a",540,276,-1,-1,547,268,1,0),("20b",459,276,1,1,451,284,0,0),
 ("19b",715,244,1,1,707,252,0,1),("18b",699,276,1,1,691,284,0,0),("19a",811,436,-1,-1,819,428,1,0),("18a",795,468,-1,-1,803,460,1,1),
 ("8",1323,148,1,-1,1315,140,0,1),("9b",1275,148,-1,1,1283,156,1,0),("9a",1259,180,1,-1,1251,172,0,0),
 ("7a",1947,276,-1,1,1955,284,1,0),("7b",1931,308,1,-1,1923,300,0,0),("6b",2010,276,1,1,2002,284,0,1),("6a",2026,308,-1,-1,2034,300,1,1),
 ("1",2108,340,-1,-1,2116,332,1,0),("5a",2010,340,1,1,2002,348,0,0),("5b",2026,372,-1,-1,2034,364,1,0),("3",2091,372,-1,-1,2099,364,1,0),
 ("10b",1355,436,-1,-1,1363,428,1,0),("17b",1307,436,-1,1,1315,444,1,0),("17a",1291,468,1,-1,1283,460,0,0),
 ("12",1482,468,-1,1,1490,476,1,1),("13a",1580,468,1,1,1571,476,0,0),("14",1612,468,-1,-1,1619,460,1,0),("13b",1596,500,-1,-1,1604,492,1,0),
 ("15b",1739,468,-1,1,1747,476,1,0),("15a",1723,500,1,-1,1715,492,0,0),("16a",1787,468,1,1,1779,476,0,1),("16b",1803,500,-1,-1,1811,492,1,1)]
for n, x, y, d, v, bx, by, flip, on in SW:
    tongue(x, y, d, v)
    element(f"dev-{n}", "switch", "intallonabilita-attiva" if on else "intallonabilita-non-attiva")
    sprite(f"dev-{n}", bx, by, .36, 0, bool(flip))
for n, x, y, on in (("4", 1847, 254, 0), ("2", 1831, 285.5, 1)):
    element(f"dev-{n}", "switch", "intallonabilita-attiva" if on else "intallonabilita-non-attiva")
    sprite(f"dev-{n}", x, y, .36, 243.43)
for x, y, d, v in ((1339,404,1,1),(1370,468,-1,1),(1354,500,1,-1),(1275,500,-1,1),(1228,532,-1,1),(1259,532,1,-1)): tongue(x, y, d, v)

# ---------------------------------------------------------------- signals
def signal(sid, label, x, y, left, square, aspect, n=2):
    """x, y: centre of the lamp farthest from the post."""
    a = f"segnale-{'vela-quadra-' if square else ''}{n}-luc{'i' if n > 1 else 'e'}-{aspect}"
    element(sid, "signal", a)
    off = (90 - 51) * .265                    # head lamp to symbol centre
    sprite(sid, x + off if left else x - off, y, .265, 0, bool(left))
    if left: text(label, x - 6, y + 3.6, 10, False, "end")
    else: text(label, x + 6, y + 3.6, 10, False, "start")
R, Lf = 0, 1
for s in [
 ("s9a","9",240.5,139.5,R,0,"rosso"),("s9","9",384.5,139.5,R,0,"rosso-verde"),("s8a","8",240.5,188.5,R,1,"rosso"),("s8","8",384.5,188.5,R,1,"rosso"),
 ("s7a","7",240.5,235.5,R,0,"giallo-verde"),("s7","7",384.5,235.5,R,0,"rosso-giallo"),("s6a","6",240.5,284.5,R,1,"rosso"),("s6","6",384.5,284.5,R,1,"rosso"),
 ("s10","1",1104.5,139.5,R,0,"giallo-verde"),("s11","1",1104.5,188.5,R,1,"rosso"),
 ("s1","1",1445.5,92.5,Lf,0,"rosso"),("s1a","1",1589.5,92.5,Lf,0,"giallo"),("s2","2",1445.5,139.5,Lf,1,"rosso"),("s3","3",1445.5,188.5,Lf,0,"rosso-verde"),
 ("sC","C",1744.5,139.5,R,0,"rosso-giallo"),("sH","H",1744.5,188.5,R,1,"rosso"),("sBa","B",1600.5,235.5,R,0,"giallo"),("sB","B",1744.5,235.5,R,0,"rosso"),
 ("sAa","A",1600.5,331.5,R,0,"rosso"),("sA","A",1744.5,331.5,R,0,"rosso"),
 ("sE","E",2197.5,331.5,Lf,1,"rosso"),("sEa","E",2341.5,331.5,Lf,1,"rosso"),("sD","D",2197.5,380.5,Lf,0,"rosso-giallo"),("sDa","D",2341.5,380.5,Lf,0,"giallo-verde"),
 ("sIII","III",1264.5,395.5,R,0,"rosso"),("sIIs","Is",933.5,427.5,Lf,1,"rosso"),("sIIc","IIc",1216.5,427.5,R,0,"rosso-verde"),
 ("sIs","Is",933.5,476.5,Lf,0,"rosso-verde"),("sIc","Ic",1216.5,476.5,R,1,"rosso"),
 ("sL","L",1909.5,459.5,Lf,1,"rosso"),("sLa","L",2053.5,459.5,Lf,1,"rosso"),("sO","O",1909.5,508.5,Lf,0,"rosso-giallo"),("sOa","O",2053.5,508.5,Lf,0,"giallo-verde"),
 ("sNa","N",1200.5,619.5,R,0,"rosso"),("sN","N",1344.5,619.5,R,0,"rosso"),("sMa","M",1200.5,683.5,R,0,"rosso"),("sM","M",1344.5,683.5,R,0,"rosso")]: signal(*s)
for s in (("sG","G",1744.5,284.5),("sFa","F",1600.5,380.5),("sF","F",1744.5,380.5)): signal(*s, R, 1, "rosso", 1)

# ---------------------------------------------------------------- route points (scudetti)
SC = .25
def point(pid, label, x, y, rot, state, side):
    element(pid, "point", f"scudetto-{state}")
    sprite(pid, x, y, SC, rot)
    text(label, x + side * (6 if rot in (0, 180) else 8), y + 4.5, 12.5, False, "start" if side > 0 else "end")
for p in [
 ("p9","9",347,138,0,"rosso",1),("p8","8",347,190,180,"spento",-1),("p7","7",347,234,0,"rosso",1),("p6","6",347,286,180,"spento",-1),
 ("p10","10",1059,138.5,270,"rosso",1),("p11","11",1059,189.5,270,"bianco",1),
 ("q1","1",1483,74,0,"bianco",1),("q2","2",1483,138,0,"spento",1),("q3","3",1483,190,180,"rosso",-1),
 ("f6","6",1707,138,0,"rosso",1),("f5","5",1707,190,180,"spento",-1),("f4","4",1707,234,0,"bianco",1),("f3","3",1707,286,180,"bianco",-1),
 ("f2","2",1707,330,0,"bianco",1),("f1","1",1707,382,180,"bianco",-1),("f7","7",2235,330,0,"spento",1),("f8","8",2235,382,180,"rosso",-1),
 ("rIIId","III",1219,395,270,"bianco",1),("rIIIs","III",979,413.5,90,"bianco",-1),("rIIs","II",979,426.5,90,"bianco",-1),("rIId","II",1171,427,270,"rosso",1),
 ("rIs","I",979,477,90,"rosso",-1),("rId","I",1171,477,270,"bianco",1),
 ("g1","1",1947,458,0,"spento",1),("g3","3",1947,510,180,"rosso",-1),("g4","4",1307,618,0,"bianco",-1),("g5","5",1307,682,0,"bianco",-1)]: point(*p)

# ---------------------------------------------------------------- shunting marks beside the station tracks
for i, (x, y, rot, red) in enumerate([(1299,395,270,0),(1251,427,270,1),(1235,459,270,0),(1539,427,270,1),(1523,459,270,0),(1299,491,270,0),(1427,445,90,0),(1859,477,90,0),(1859,509,90,1),(1431,539,206.57,0)]):
    element(f"mp-{i+1}", "shunt-point", "scudetto-rosso" if red else "scudetto-spento"); sprite(f"mp-{i+1}", x, y, .19, rot)
for i, (x, y, rot, flip, on) in enumerate([(1319,395,0,0,0),(1271,427,0,0,1),(1255,459,0,0,0),(1558,427,0,0,1),(1543,459,0,0,0),(1319,491,0,0,0),(1408,445,0,1,0),(1839,477,0,1,0),(1839,509,0,1,1),(1440,521,296.57,0,0)]):
    element(f"ms-{i+1}", "shunt-signal", "segnale-avviso-verde" if on else "segnale-spento"); sprite(f"ms-{i+1}", x - 2, y, .16, rot, bool(flip))

# ---------------------------------------------------------------- line block: arrows, boxes, line sections, train announcement
for x, y, right in [(347,148,1),(347,180,0),(347,244,1),(347,276,0),(1483,84,1),(1483,148,1),(1483,180,0),(1707,148,1),(1707,180,0),(1707,244,1),(1707,276,0),
                    (1707,340,1),(1707,372,0),(2235,340,1),(2235,372,0),(1947,468,1),(1947,500,0),(1307,628,0),(1307,692,0)]:
    for side, lit in ((-1, not right), (1, right)):
        eid = f"arr-{x}-{y}-{'d' if side > 0 else 's'}"
        element(eid, "arrow", "freccia-accesa" if lit else "freccia-spenta")
        line(x + side * 1.5, y, x + side * 9, y, 4)
        sprite(eid, x + side * 11.5, y, .36, 0 if side > 0 else 180, False)
def box(x, y, top, bottom, lib_left, lib):
    eid = f"ba-{x}-{y}"
    element(eid, "block", "blocco-libero" if lib else "blocco-occupato")
    sprite(eid, x, y, .33, 0, not lib_left)
    text(top, x, y - 7, 8.5, False); text(bottom, x, y + 14, 8.5, False)
OL, LO = "OCC.LIB", "LIB.OCC"
for b in [(314,148,"BA104bp",OL,0,0),(314,180,OL,"BA104bd",0,1),(314,244,"BA104p",OL,0,0),(314,276,OL,"BA104d",0,1),(1515,84,"BA6",LO,1,1),
          (1547,148,"BA106Sp",LO,1,1),(1643,148,"BA106Sp",OL,0,0),(1547,180,LO,"BA106Sd",1,0),(1643,180,OL,"BA106Sd",0,1),
          (1674,244,"BA106C",OL,0,0),(1674,276,OL,"",0,0),(1674,340,"BA106p",OL,0,0),(1674,372,OL,"BA106d",0,1),
          (2267,340,"BA108p",LO,1,1),(2267,372,LO,"BA108d",1,0),(1979,468,"BA370p",LO,1,1),(1979,500,LO,"BA370d",1,0),
          (1274,628,"BA377",OL,0,1),(1274,692,"BA375",OL,0,1)]: box(*b)
def linesec(name, cx, y, above, occ):
    eid = f"ls-{name}"
    element(eid, "line-section", "cdb-occupato" if occ else "cdb-libero")
    line(cx - 30, y, cx + 30, y, 2)
    for x in (cx - 30, cx + 30): line(x, y - 3, x, y + 3, 1)
    sprite(eid, cx, y, .42)
    text(name.split("@")[0], cx, y - 6 if above else y + 12.5, 8.5, False)
for a in [("104B",267,148,0,1),("103B",267,180,1,0),("104",267,244,0,0),("103",267,276,1,0),("BA6",1563,84,1,0),("106S",1595,148,0,0),("105S",1595,180,1,0),
          ("106C",1627,244,0,0),("105C",1627,276,1,0),("106",1627,340,0,1),("105",1627,372,1,0),("108",2315,340,0,0),("107",2315,372,1,0),("110",2379,340,0,1),
          ("109",2379,372,1,1),("112",2443,340,0,1),("111",2443,372,1,1),("370",2027,468,0,0),("373",2027,500,1,0),("377",1227,628,1,0),("375",1227,692,1,0)]: linesec(*a)
for x, y, on, inline in [(171,148,1,0),(171,180,0,0),(171,244,1,0),(171,276,0,0),(1675,84,0,0),(1515,148,0,1),(1515,180,1,1),(1675,148,1,1),(1675,180,0,1),
                         (1547,244,0,0),(1547,340,0,0),(1547,372,0,0),(2523,340,0,0),(2523,372,1,0),(2107,468,0,0),(2107,500,1,0),(1147,628,0,0),(1147,692,0,0)]:
    if inline:
        line(x - 14, y, x + 14, y, 2)
        for q in (x - 14, x + 14): line(q, y - 3, q, y + 3, 1)
    element(f"at-{x}-{y}", "announce", "annuncio-treno-acceso" if on else "annuncio-treno-spento")
    sprite(f"at-{x}-{y}", x, y, .25)
    text("AT", x, y - 7.5, 8.5, False)

# ---------------------------------------------------------------- diagram texts
for s, x, y in [("(Via Bastioni)",89,155),("GENOVA",91,209),("SAMPIERDARENA",93,228),("(Via Sussidiaria)",91,266),("QUADRIVIO",602,204),("TORBELLA",601,223),
                ("BIVIO",1262,111),("POLCEVERA",1261,130),("OVADA - (Ge. Borzoli)",1778,90),("GENOVA",1466,250),("CAMPASSO",1465,279),("BIVIO",1932,219),("SUCCURSALE",1933,244),
                ("GENOVA P. P.",1437,348),("(Bivio/PC Bersaglio)",1435,374),("BIVIO/PC FEGINO",2090,397),("RONCO S.",2595,347),("(Ge. S. Quirico)",2597,380),
                ("RONCO S.",2207,479),("(Ge. Bolzaneto)",2207,501),("GE. RIVAROLO",1040,506),("GE. CAMPASSO",1073,631),("GENOVA P. P.",1063,686),("(Bivio/PC Bersaglio)",1063,705)]:
    text(s, x, y, 16)
for q in ((1101,491,1128,491),(1101,507,1128,507),(1101,491,1101,507),(1128,491,1128,507)): line(*q)   # station building
line(1105.5, 494, 1105.5, 504, 2); rect(1109, 498, 3, 3, BLACK)
SMALL = """07q 484 144|29q 435 176|06q 547 214|21q 404 254|20q 451 241|15q 515 254|05q 627 240|04q 755 240|28q 403 272|14q 563 272|13q 627 272|24q 466 312|19q 516 310|12q 722 344|11q 755 310
03q 990 214|27q 1027 248|18q 579 432|17q 755 432|16q 835 432|13r 900 446|23q 595 464|22q 771 464|07r 900 464|02q 1155 159|01q 1299 144|10q 1155 176|09q 1235 176|25q 1379 144|08q 1379 176|26q 1395 80
15 1795 144|16 1779 176|09 1747 254|06 1747 272|10 1812 254|12 1907 272|11 1859 280|07 1843 312|17 2051 272|08 1955 304|18 2003 304|13 2097 310|04 1811 336|05 2051 336|14 2179 350|01 1811 368|02 2067 368|03 2179 368
22r 1363 400|17r 1331 432|18r 1475 432|08r 1268 478|09r 1347 464|10r 1443 464|11r 1556 478|12r 1635 496|19r 1667 464|20r 1763 464|21r 1891 478|14r 1747 510|15r 1828 510|16r 1891 496|23r 1331 510|25r 1523 534|26r 1411 598|24r 1411 688"""
for item in SMALL.replace("\n", "|").split("|"):
    s, x, y = item.split(); text(s, float(x), float(y), 9, False)
for s, x, y in [("III",1091,400),("II",1091,432),("I",1091,464)]: text(s, x, y, 10, False)
for s, x, y in [("21a",546,242),("21b",486,252),("20a",529,274),("20b",470,284),("19b",726,252),("18b",710,284),("19a",800,434),("18a",784,466),("8",1329,146),("9b",1266,156),("9a",1269,178),
                ("7a",1938,284),("7b",1941,306),("6b",2020,284),("6a",2017,306),("5a",2021,348),("5b",2017,370),("1",2101,338),("3",2085,370),("4",1845,240),("2",1830,272),
                ("10a",1349,412),("10b",1345,434),("17b",1297,444),("17a",1302,466),("11b",1360,476),("11a",1365,498),("12",1474,476),("13a",1591,476),("13b",1586,498),("14",1604,466),("15b",1729,476),("15a",1734,498),("16a",1798,476),("16b",1793,498)]:
    text(s, x, y, 7.5, False)

# ================================================================ desk
cx = lambda c: 11 + 32 * c + 16.5
cy = lambda r: 764 + 32 * r + 16.5
def control(eid, kind, asset, c, r, *labels):
    element(eid, kind, asset); sprite(eid, cx(c), cy(r), 32 / 90)
    for s, dx, dy, anchor in labels: text(s, cx(c) + dx, cy(r) + dy, 7, False, anchor)
TR = lambda s: (s, 15.5, -9, "end"); T2 = lambda s: (s, 15.5, -2.6, "end")
def button(name, c, r, on=0): control(f"b:{name}", "route-button", "pulsante-itinerario-registrato" if on else "pulsante-itinerario-riposo", c, r, TR(name))
def ttat(n, c, r): control(f"ttat:{n}@{c}", "ttat", "pulsante-tacc", c, r, TR("TtAT"), T2(n))
def tltm(n, c, r, on): control(f"tl:{n}@{c}", "tl-tm", "levetta-tl-tm-origine-bloccata" if on else "levetta-tl-tm-riposo", c, r, TR("Tl-Tm"), T2(n))
def tbs(n, c, r): control(f"tb:{n}@{c}", "tb-s", "levetta-tb-s-destra", c, r, TR("Tb-S"), T2(n))
def dev(n, c, r): control(f"d:{n}", "d", "levetta-d-automatico-normale", c, r, ("D", -15, 0, "start"), (n, 15.5, 0, "end"))
def group(n, c, r, first, order, lit):
    """Block-line group. first: 'cs' = consent lever left, 'tb' = TbBA left."""
    a, b = order
    cl, tc = (c, c + 1) if first == "cs" else (c + 1, c)
    k = f"{n}@{c}"
    control(f"cs:{k}", "consent", "levetta-tb-s-verticale", cl, r, (a, -15, -3, "start"), (b, 15.5, -3, "end"))
    control(f"tbba:{k}", "tbba", "levetta-tbd-attivabile" if lit else "levetta-tbd-riposo", tc, r, TR("TbBA"))
    control(f"fs:{k}", "consent-button", "pulsante-tacc", cl, r + 1, (f"{a}/{b}-fs", -15, -9, "start"))
    control(f"tbfs:{k}", "tb-fs", "levetta-tb-s-destra", tc, r + 1, ("Tb", -15, -3, "start"), ("fs", 15.5, -3, "end"))
CR, RC = ("Cs", "Rc"), ("Rc", "Cs")
for g in [("9",3,3,"cs",CR,0),("8",6,3,"cs",RC,1),("7",3,7,"cs",CR,0),("6",6,7,"cs",RC,1),("02",44,2,"tb",RC,1),("03",48,2,"tb",CR,0),("12",44,9,"tb",RC,1),("13",48,9,"tb",CR,0),
          ("6",62,2,"cs",CR,0),("5",65,2,"cs",RC,1),("2",62,9,"cs",CR,0),("1",65,9,"cs",RC,1),("7",79,2,"tb",RC,1),("8",79,6,"tb",CR,0)]: group(*g)
for n, c, r, on in [("9",10,3,1),("7",10,5,1),("II",10,8,0),("I",10,9,1),("2",76,3,0),("4",76,5,0),("6",76,7,1),("8",76,9,1)]: tltm(n, c, r, on); tbs(n, c + 1, r)
for n, r, on in [("3",4,1),("10",5,1),("11",6,0),("13",8,1),("I",9,0),("II",10,1),("III",11,0)]: tbs(n, 40, r); tltm(n, 41, r, on)
for i, n in enumerate(range(18, 22)): dev(str(n), 13, 3 + i)
for i, n in enumerate(range(8, 18)): dev(str(n), 38, 2 + i)
for i, n in enumerate(range(1, 8)): dev(str(n), 74, 2 + i)
for n, c, r in [("8-I",19,3),("I-08",20,3),("06-I",21,3),("I-06",22,3),("9-II",15,4),("II-9",16,4),("7-II",17,4),("II-7",18,4),("8-11",19,5),("06-11",21,5),("9-10",15,6),("7-10",17,6),
                ("11-03",24,5),("11-02",26,5),("11-01",28,5),("10-02",26,6),("10-01",28,6),("02-09",27,7),("01-09",29,7),("03-08",25,8),("02-08",27,8),("01-08",29,8),
                ("02-07",27,9),("01-07",29,9),("03-06",25,10),("02-06",27,10),("01-06",29,10)]: button(n, c, r, n in ("I-06","7-II","9-10","10-02","03-08"))
for r, row in {3:"I-12n 12-In I-13n 13-In",4:"I-12d 12-Id I-13d 13-Id",5:"II-12 12-II II-13 13-II",6:"III-12 12-III III-13 13-III",7:"14-12 12-14 14-13 13-14",8:"15-12 12-15 15-13 13-15"}.items():
    for i, n in enumerate(row.split()): button(n, 32 + i, r, n in ("13-In", "II-12"))
for r, row in {2:"8-1 1-8",3:"8-2 2-8 7-2 2-7",5:"8-4 4-8 7-4 4-7",6:"8-5 5-8 7-5 5-7",7:"8-6 6-8 7-6 6-7"}.items():
    for i, n in enumerate(row.split()): button(n, 69 + i, r, n in ("8-5", "6-7"))
for a in [("09",15,7),("07",17,7),("08",19,7),("06",21,7),("03",25,3),("02",27,3),("01",29,3),("12",31,5),("13",31,6),("14",31,7),("15",31,8),("1",69,9),("5",71,9),("7",72,9),("2",69,10),("4",70,10),("6",71,10),("8",72,10)]: ttat(*a)
for n, c1, c2, r in [("01",43,44,6),("14",46,47,6),("15",49,50,6),("4",63,65,6)]:
    for k, c in (("Rc", c1), ("C", c2)):
        control(f"{k.lower()}:{n}", "consent-request", "pulsante-itinerario-riposo", c, r, (k, -15, 14, "start"), (n, 15.5, 14, "end"))
control("tacc", "tacc", "pulsante-tacc", 52, 1, ("Tacc.", 0, -9, "middle"))
control("tbd", "tbd", "levetta-tbd-riposo", 52, 3, TR("TbD")); control("tcd", "tcd", "levetta-tcd-riposo", 52, 4, TR("TcD"))
control("tld", "tld", "levetta-tld-riposo", 52, 6, TR("TlD")); control("tbm", "tbm", "levetta-tbd-riposo", 52, 8, TR("Tbm"))
text("Tb-Tc", cx(52), cy(5) + 4, 8, False)
# desk texts
text("IMPIANTO QUADRIVIO TORBELLA E GENOVA RIVAROLO", 751, 816, 13); text("IMPIANTO  –  DOPPIO BIVIO SUCCURSALE FEGINO", 2316, 787, 13)
for s, x, y in [("9",138,849),("8",235,848),("7",138,976),("6",235,976),("02",1451.5,816),("03",1579.5,816),("12",1451.5,1041),("13",1579.5,1041),("6",2026,817),("5",2122,817),("2",2026,1039),("1",2122,1039),("7",2570,816),("8",2572,945),
                ("01",1417,938),("14",1515,938),("15",1611,938),("4",2076,938)]: text(s, x, y, 14)
for s, x in (("BORZOLI",1420),("CAMPASSO",1515),("BERSAGLIO",1611)): text(s, x, 954, 13)
text("CAMPASSO", 2078, 955, 13)
for s, x, y in [("Tl/Tm",347,848),("Tb/S",380,848),("Tl/Tm",2458,817),("Tb/S",2490,817)]: text(s, x, y, 12)
for c, rows in ((23,{"I":3,"II":4,"11":5,"10":6,"9":7,"8":8,"7":9,"6":10}),(36,{"I":3,"II":5,"III":6,"14":7,"15":8}),(68,{"1":2,"2":3,"4":5,"5":6,"6":7})):
    for s, r in rows.items(): text(s, cx(c), cy(r) + 5, 14)
def heads(c, r, spec):
    for i, s in enumerate(spec.split()):
        n, d = s[:-1], 1 if s[-1] == ">" else -1
        x, y = cx(c + i), cy(r) + 8
        text(n, x, y - 7.5, 14); line(x - 6, y, x + 6, y, 1.5)
        for v in (-1, 1): line(x + d * 6.5, y, x + d * 2.5, y + v * 3, 1.5)
heads(15, 2, "9> 9< 7> 7< 8> 8< 6> 6<"); heads(24, 2, "3> 3< 2> 2< 1> 1<"); heads(32, 2, "12> 12< 13> 13<"); heads(69, 1, "8< 8> 7< 7>")

# ================================================================ scenarios
base = {k: e["asset"] for k, e in elements.items()}
IDLE = {}
for k, e in elements.items():                                   # everything at rest
    a, kind = e["asset"], e["kind"]
    if kind == "track": a = "cdb-libero"
    elif kind == "switch": a = "intallonabilita-non-attiva"
    elif kind == "point": a = "scudetto-bianco"
    elif kind == "shunt-point": a = "scudetto-spento"
    elif kind == "shunt-signal": a = "segnale-spento"
    elif kind == "signal": a = a if "1-luce" in a else ("segnale-vela-quadra-2-luci-rosso" if "quadra" in a else "segnale-2-luci-rosso")
    elif kind == "route-button": a = "pulsante-itinerario-riposo"
    elif kind == "tl-tm": a = "levetta-tl-tm-riposo"
    elif kind == "tbba": a = "levetta-tbd-riposo"
    elif kind == "line-section": a = "cdb-libero"
    elif kind == "announce": a = "annuncio-treno-spento"
    elif kind == "block": a = "blocco-libero"
    IDLE[k] = a
def scenario(sid, key, name, desc, states):
    for k, a in states.items():
        assert k in base, k
        assert a in size and size[a] == size[base[k]], (k, a)
    return dict(id=sid, key=key, name=name, description=desc, states={k: a for k, a in states.items() if a != base[k]})
def routes(lit, occ=(), sig=(), red=(), end=(), sw=(), btn=(), tl=(), rev=(), linocc=(), at=(), free0=()):
    s = dict(IDLE)
    for k in lit: s[k] = "cdb-bloccato"
    for k in occ: s[k] = "cdb-occupato"
    for k, asp in dict(sig).items(): s[k] = s[k].rsplit("-luci-", 1)[0] + "-luci-" + asp
    for k in red: s[k] = "scudetto-rosso"
    for k in end: s[k] = "scudetto-spento"
    for k in sw: s[f"dev-{k}"] = "intallonabilita-attiva"
    for k in btn: s[f"b:{k}"] = "pulsante-itinerario-registrato"
    for k in tl: s[f"tl:{k}"] = "levetta-tl-tm-origine-bloccata"
    for k in rev: s[f"d:{k}"] = "levetta-d-automatico-rovescio"
    for k in linocc: s[f"ls-{k}"] = "cdb-occupato"
    for k in at: s[f"at-{k}"] = "annuncio-treno-acceso"
    for k in free0: s[f"ba-{k}"] = "blocco-occupato"
    return s
S2 = routes(
    lit="21q 20q 21b 15q 21a 06q 05q 04q 03q 02q 01q 8d 26q 10q 09q 08q 27q 09 10 4s 11 12 17 13 14 23q 22q 07r I 08r 09r 10r 11r 13as 14s 19r 20r 21r".split(),
    occ="07 08".split(), sig={"s7":"rosso-verde","s7a":"giallo","s10":"verde","s3":"rosso-giallo","sB":"giallo-verde","sBa":"verde","sE":"verde","sEa":"giallo-verde","sIc":"verde","sL":"giallo","sLa":"verde"},
    red="p7 p10 q3 f4 rId".split(), end="q1 p11 f7 g1 rIs".split(), sw="21a 21b 8 4 1 12 15b 16a".split(), btn="7-10 10-01 06-11 4-7 I-12n 11-03".split(),
    tl="7@10 10@41 I@41 4@76".split(), rev="8 1 4".split(), linocc="104 107 373".split(), at="171-244 1547-244 1675-84 2107-468".split(), free0="314-244 1674-244 2267-372 1979-500".split())
S3 = routes(
    lit="28q 24q 23q 22q 07r I 08r 17a 17b 17r 18r 14r2 19r 20r 16a 16b 15r 16r 24r 25r 13bs 12r2 14r 16 10d 07 08 18 02d 3a 03 04 05 1s 25q 01q 9b 9a 09q 10q 27q 13q 14q".split(),
    occ="II 26r 12d III 12qa 10x".split(), sig={"s6":"giallo","s6a":"giallo-verde","sIs":"giallo","sIIc":"verde","sO":"verde","sOa":"verde","sH":"verde","sD":"rosso-verde","sDa":"giallo","s2":"giallo-verde","s11":"giallo","sM":"rosso-giallo","sMa":"giallo","sA":"verde","sAa":"verde"},
    red="p6 rIId g5 f5 q2 f2 g3".split(), end="p11 rIs f8 rIIs f7".split(), sw="20b 17a 17b 14 16b 13b 2 3 9a 9b".split(), btn="06-I II-13 15-12 5-8 02-08 2-7 III-12".split(),
    tl="II@41 3@41 13@41 2@76 II@10".split(), rev="20 17 14 16 9 3 13".split(), linocc="103 105S 105 110 112 375 BA6".split(), at="171-276 1515-180 1147-692 2523-372 1547-340".split(), free0="314-276 1643-180 1674-372 1274-692 1515-84".split())
scen = [scenario("scenario-1", "F2", "Scenario 1", "State shown by the reference picture", {}),
        scenario("scenario-2", "F3", "Scenario 2", "Arbitrary routing: Sampierdarena to Ovada, Campasso to Ronco, track I", S2),
        scenario("scenario-3", "F4", "Scenario 3", "Arbitrary routing: Sussidiaria to Bolzaneto, Bersaglio, Succursale", S3)]

board = dict(width=W, height=H, background=GRID, elements=list(elements.values()), rects=rects, lines=lines, sprites=sprites, texts=texts)
dump = lambda o: "{\n" + ",\n".join(f'"{k}": ' + ("[\n" + ",\n".join(json.dumps(i, ensure_ascii=False) for i in v) + "\n]" if isinstance(v, list) else json.dumps(v)) for k, v in o.items()) + "\n}\n"
(HERE / "board.json").write_text(dump(board)); (HERE / "scenarios.json").write_text(dump(dict(scenarios=scen)))
print({k: len(v) for k, v in board.items() if isinstance(v, list)}, "changed vs scenario 1:", [len(s["states"]) for s in scen])
