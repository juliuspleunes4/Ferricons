#!/usr/bin/env python3
"""
Generates `src/icons.rs` from `tools/icons_src.py`.

    python tools/gen.py            # writes src/icons.rs
    python tools/gen.py --preview  # also writes tools/preview.html

Every coordinate is stored as one byte in tenths of a unit (0.0 .. 25.5),
so a cubic curve costs 7 bytes and a whole icon is usually 40 to 120 bytes.
"""
import math
import re
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from icons_src import ICONS  # noqa: E402

ROOT = Path(__file__).resolve().parent.parent

NUM = re.compile(r"[-+]?(?:\d*\.\d+|\d+\.?)(?:[eE][-+]?\d+)?")


def attrs(s):
    return dict(re.findall(r'([\w-]+)="([^"]*)"', s))


def nums(s):
    return [float(x) for x in NUM.findall(s)]


# --------------------------------------------------------------------------- arcs
def arc_to_cubics(x1, y1, rx, ry, phi, fa, fs, x2, y2):
    if rx == 0 or ry == 0 or (x1 == x2 and y1 == y2):
        return [("L", x2, y2)]
    rx, ry = abs(rx), abs(ry)
    phi = math.radians(phi)
    cp, sp = math.cos(phi), math.sin(phi)
    dx, dy = (x1 - x2) / 2, (y1 - y2) / 2
    x1p = cp * dx + sp * dy
    y1p = -sp * dx + cp * dy
    lam = (x1p / rx) ** 2 + (y1p / ry) ** 2
    if lam > 1:
        s = math.sqrt(lam)
        rx, ry = rx * s, ry * s
    num = rx**2 * ry**2 - rx**2 * y1p**2 - ry**2 * x1p**2
    den = rx**2 * y1p**2 + ry**2 * x1p**2
    co = math.sqrt(max(0, num / den))
    if fa == fs:
        co = -co
    cxp = co * rx * y1p / ry
    cyp = -co * ry * x1p / rx
    cx = cp * cxp - sp * cyp + (x1 + x2) / 2
    cy = sp * cxp + cp * cyp + (y1 + y2) / 2

    def ang(ux, uy, vx, vy):
        a = math.atan2(ux * vy - uy * vx, ux * vx + uy * vy)
        return a

    t1 = ang(1, 0, (x1p - cxp) / rx, (y1p - cyp) / ry)
    dt = ang((x1p - cxp) / rx, (y1p - cyp) / ry, (-x1p - cxp) / rx, (-y1p - cyp) / ry)
    if not fs and dt > 0:
        dt -= 2 * math.pi
    elif fs and dt < 0:
        dt += 2 * math.pi
    n = max(1, math.ceil(abs(dt) / (math.pi / 2) - 1e-9))
    d = dt / n
    k = 4 / 3 * math.tan(d / 4)
    out = []
    t = t1
    for _ in range(n):
        c1, s1 = math.cos(t), math.sin(t)
        c2, s2 = math.cos(t + d), math.sin(t + d)
        pts = [
            (c1 - k * s1, s1 + k * c1),
            (c2 + k * s2, s2 - k * c2),
            (c2, s2),
        ]
        flat = []
        for ux, uy in pts:
            ex, ey = ux * rx, uy * ry
            flat += [cp * ex - sp * ey + cx, sp * ex + cp * ey + cy]
        out.append(("C", *flat))
        t += d
    return out


# --------------------------------------------------------------------------- paths
def parse_path(d):
    toks = re.findall(r"[MmLlHhVvCcSsQqAaZz]|" + NUM.pattern, d)
    i = 0
    segs = []
    cur = (0.0, 0.0)
    start = (0.0, 0.0)
    cmd = None
    last_c2 = None
    last_q = None

    def num():
        nonlocal i
        v = float(toks[i])
        i += 1
        return v

    while i < len(toks):
        if re.match(r"[A-Za-z]", toks[i]):
            cmd = toks[i]
            i += 1
            if cmd in "Zz":
                segs.append(("Z",))
                cur = start
                last_c2 = last_q = None
                continue
        rel = cmd.islower()
        c = cmd.upper()
        ox, oy = cur if rel else (0.0, 0.0)
        if c == "M":
            x, y = num() + ox, num() + oy
            segs.append(("M", x, y))
            cur = start = (x, y)
            cmd = "l" if rel else "L"
            last_c2 = last_q = None
        elif c == "L":
            x, y = num() + ox, num() + oy
            segs.append(("L", x, y))
            cur = (x, y)
            last_c2 = last_q = None
        elif c == "H":
            x = num() + ox
            segs.append(("L", x, cur[1]))
            cur = (x, cur[1])
            last_c2 = last_q = None
        elif c == "V":
            y = num() + oy
            segs.append(("L", cur[0], y))
            cur = (cur[0], y)
            last_c2 = last_q = None
        elif c == "C":
            v = [num() + (ox if k % 2 == 0 else oy) for k in range(6)]
            segs.append(("C", *v))
            cur = (v[4], v[5])
            last_c2 = (v[2], v[3])
            last_q = None
        elif c == "S":
            v = [num() + (ox if k % 2 == 0 else oy) for k in range(4)]
            if last_c2:
                c1 = (2 * cur[0] - last_c2[0], 2 * cur[1] - last_c2[1])
            else:
                c1 = cur
            segs.append(("C", c1[0], c1[1], *v))
            cur = (v[2], v[3])
            last_c2 = (v[0], v[1])
            last_q = None
        elif c == "Q":
            v = [num() + (ox if k % 2 == 0 else oy) for k in range(4)]
            q, e = (v[0], v[1]), (v[2], v[3])
            segs.append((
                "C",
                cur[0] + 2 / 3 * (q[0] - cur[0]), cur[1] + 2 / 3 * (q[1] - cur[1]),
                e[0] + 2 / 3 * (q[0] - e[0]), e[1] + 2 / 3 * (q[1] - e[1]),
                e[0], e[1],
            ))
            cur = e
            last_c2 = None
        elif c == "A":
            rx, ry, phi, fa, fs = num(), num(), num(), int(num()), int(num())
            x, y = num() + ox, num() + oy
            segs += arc_to_cubics(cur[0], cur[1], rx, ry, phi, fa, fs, x, y)
            cur = (x, y)
            last_c2 = last_q = None
        else:
            raise ValueError(f"unsupported path command {cmd}")
    return segs


def q(v):
    r = round(v * 10)
    if not 0 <= r <= 255:
        raise ValueError(f"coordinate {v} outside 0..25.5")
    return r


def convert(markup):
    """Markup string -> list of tuples with quantised ints."""
    out = []
    for tag, body in re.findall(r"<(\w+)([^>]*?)/?>", markup):
        a = attrs(body)
        f = lambda k, d=0: float(a.get(k, d))  # noqa: E731
        if tag == "path":
            for s in parse_path(a["d"]):
                out.append((s[0], *[q(v) for v in s[1:]]))
        elif tag == "circle":
            out.append(("Circle", q(f("cx")), q(f("cy")), q(f("r"))))
        elif tag == "rect":
            out.append(("Rect", q(f("x")), q(f("y")), q(f("width")), q(f("height")), q(f("rx"))))
        elif tag == "line":
            out.append(("M", q(f("x1")), q(f("y1"))))
            out.append(("L", q(f("x2")), q(f("y2"))))
        elif tag in ("polyline", "polygon"):
            p = nums(a["points"])
            pts = list(zip(p[0::2], p[1::2]))
            for k, (x, y) in enumerate(pts):
                out.append(("M" if k == 0 else "L", q(x), q(y)))
            if tag == "polygon":
                out.append(("Z",))
        elif tag == "dot":
            out.append(("Dot", q(f("cx")), q(f("cy"))))
        else:
            raise ValueError(f"unsupported element <{tag}>")
    return out


# ---------------------------------------------------------------------------- emit
def ident(name):
    return name.upper().replace("-", "_")


def rust_seg(s):
    if s[0] == "Z":
        return "Z"
    return f"{s[0]}({','.join(str(v) for v in s[1:])})"


def svg_of(segs, size=48, sw=1.5, color="currentColor"):
    parts, d = [], []
    for s in segs:
        v = [x / 10 for x in s[1:]]
        k = s[0]
        if k == "M":
            d.append(f"M{v[0]} {v[1]}")
        elif k == "L":
            d.append(f"L{v[0]} {v[1]}")
        elif k == "C":
            d.append("C" + " ".join(map(str, v)))
        elif k == "Z":
            d.append("Z")
        elif k == "Circle":
            parts.append(f'<circle cx="{v[0]}" cy="{v[1]}" r="{v[2]}"/>')
        elif k == "Rect":
            parts.append(f'<rect x="{v[0]}" y="{v[1]}" width="{v[2]}" height="{v[3]}" rx="{v[4]}"/>')
        elif k == "Dot":
            parts.append(f'<circle cx="{v[0]}" cy="{v[1]}" r="{round(sw * 0.7, 3)}" fill="{color}" stroke="none"/>')
    if d:
        parts.append(f'<path d="{" ".join(d)}"/>')
    return (
        f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" width="{size}" height="{size}" fill="none" stroke="{color}" '
        f'stroke-width="{sw}" stroke-linecap="round" stroke-linejoin="round">{"".join(parts)}</svg>'
    )


def main():
    lines = [
        "//! Every icon in the set, as a `const`. Use them as `icons::SETTINGS`.",
        "//!",
        "//! @generated by `tools/gen.py` from `tools/icons_src.py`. Do not edit by hand.",
        "#![allow(clippy::all)]",
        "use crate::{Icon, Seg::*};",
        "",
    ]
    flat = []
    cats = []
    total = 0
    for cat, items in ICONS:
        cat_names = []
        for name, markup in items:
            segs = convert(markup)
            total += 1
            flat.append((name, segs))
            cat_names.append(name)
            body = ",".join(rust_seg(s) for s in segs)
            lines.append(f'/// `{name}`')
            lines.append(f"pub const {ident(name)}: Icon = Icon::new(&[{body}]);")
        cats.append((cat, cat_names))
        lines.append("")
    lines.append("/// Every icon with its name. Only linked into your binary if you use it.")
    lines.append("pub const ALL: &[(&str, Icon)] = &[")
    for name, _ in flat:
        lines.append(f'    ("{name}", {ident(name)}),')
    lines.append("];")
    lines.append("")
    lines.append("/// Every icon, grouped by category.")
    lines.append("pub const CATEGORIES: &[(&str, &[(&str, Icon)])] = &[")
    for cat, names in cats:
        lines.append(f'    ("{cat}", &[')
        for n in names:
            lines.append(f'        ("{n}", {ident(n)}),')
        lines.append("    ]),")
    lines.append("];")
    (ROOT / "src" / "icons.rs").write_text("\n".join(lines) + "\n", encoding="utf-8")
    print(f"wrote src/icons.rs with {total} icons")

    if "--svgs" in sys.argv:
        out = ROOT / "docs" / "icons"
        out.mkdir(parents=True, exist_ok=True)
        for name, segs in flat:
            (out / f"{name}.svg").write_text(svg_of(segs, 48, 1.5, "#6e7681"), encoding="utf-8")
        crab = dict(flat)["crab"]
        (ROOT / "docs" / "logo.svg").write_text(svg_of(crab, 96, 1.5, "#F74C00"), encoding="utf-8")
        print(f"wrote {len(flat)} svgs to docs/icons and docs/logo.svg")

    if "--preview" in sys.argv:
        html = [
            "<!doctype html><meta charset=utf-8><title>preview</title>",
            "<style>body{font:12px system-ui;background:#fff;color:#222;margin:24px}"
            "h2{font-size:13px;margin:28px 0 8px;color:#666}"
            ".g{display:grid;grid-template-columns:repeat(auto-fill,96px);gap:8px}"
            ".c{text-align:center;padding:10px 0 6px;border:1px solid #eee;border-radius:8px}"
            ".c svg{display:block;margin:0 auto 6px}"
            ".c span{font-size:10px;color:#777}</style>",
        ]
        by_name = dict(flat)
        for cat, names in cats:
            html.append(f"<h2>{cat}</h2><div class=g>")
            for n in names:
                html.append(f'<div class=c>{svg_of(by_name[n])}<span>{n}</span></div>')
            html.append("</div>")
        (ROOT / "tools" / "preview.html").write_text("\n".join(html), encoding="utf-8")
        print("wrote tools/preview.html")


if __name__ == "__main__":
    main()
