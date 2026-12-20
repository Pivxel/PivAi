"""Turns Pivxel's 5x7 pixel font (font.rs) into src/pivxel.ttf.

  uv run --with fonttools python font.py ~/Pivxel/src/ui/font.rs
"""
import os, re, sys
from fontTools.fontBuilder import FontBuilder
from fontTools.pens.ttGlyphPen import TTGlyphPen

code = open(os.path.expanduser(sys.argv[1])).read()
body = code[code.index("fn glyph_rows"):code.index("fn compact_glyph_rows")]
glyphs = {}
for char, rows in re.findall(r"'(\\?.)'\s*=>\s*\[([^\]]+)\]", body):
    values = [int(v, 16) for v in rows.split(",") if v.strip()]
    if len(values) == 7:
        glyphs[char[-1]] = values

PX = 100   # one font pixel


def shape(rows):
    pen = TTGlyphPen(None)
    for y, bits in enumerate(rows):
        for x in range(5):
            if bits >> (4 - x) & 1:
                left, top = x * PX, (7 - y) * PX
                pen.moveTo((left, top))
                pen.lineTo((left + PX, top))
                pen.lineTo((left + PX, top - PX))
                pen.lineTo((left, top - PX))
                pen.closePath()
    return pen.glyph()


names = {c: f"u{ord(c):04X}" for c in glyphs}
order = [".notdef"] + list(names.values())
fb = FontBuilder(9 * PX, isTTF=True)
fb.setupGlyphOrder(order)
fb.setupCharacterMap({ord(c): n for c, n in names.items()})
fb.setupGlyf({".notdef": shape([0x1F, 0x11, 0x11, 0x11, 0x11, 0x11, 0x1F]),
              **{names[c]: shape(rows) for c, rows in glyphs.items()}})
fb.setupHorizontalMetrics({n: (6 * PX, 0) for n in order})
fb.setupHorizontalHeader(ascent=8 * PX, descent=-PX)
fb.setupNameTable({"familyName": "Pivxel", "styleName": "Regular"})
fb.setupOS2(sTypoAscender=8 * PX, sTypoDescender=-PX, usWinAscent=8 * PX, usWinDescent=PX)
fb.setupPost()
fb.save(os.path.join(os.path.dirname(os.path.abspath(__file__)), "src", "pivxel.ttf"))
print(len(glyphs), "letters written to src/pivxel.ttf")
