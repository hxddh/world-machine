#!/usr/bin/env python3
"""Makes the app's own typefaces (crates/world-gpui/fonts) from open ones.

The app ships its type, so a World reads in one hand on every computer and
in every language: Alegreya and Alegreya Sans for Latin, LXGW WenKai for
Chinese and Klee One for Japanese (WenKai was drawn from Klee, so the two
are one hand). All four are under the SIL Open Font License; what is made
here is a modified version, so it goes by names of its own ("World Text",
"World Story") and none of theirs.

For each language one family covers everything it shows: the Latin letters,
drawn a little larger to sit with Chinese and Japanese ones, and the
characters the app's catalogs use together with the common ones a player or
a World's own words may bring (GB 2312's first level; JIS X 0208's). A
character outside them falls back to the system's.

Run it only to change the type, not in a build:

    pip install fonttools brotli
    npm pack @fontsource/alegreya @fontsource/alegreya-sans \\
        @fontsource/klee-one lxgw-wenkai-webfont     # each unpacked into <dir>/<name>
    python3 scripts/make-fonts.py <dir>
"""

from __future__ import annotations

import sys
from io import BytesIO
from pathlib import Path

from fontTools import subset
from fontTools.merge import Merger
from fontTools.pens.ttGlyphPen import TTGlyphPen
from fontTools.pens.transformPen import TransformPen
from fontTools.ttLib import TTFont

ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / "crates/world-gpui/fonts"
LATIN = [*range(0x20, 0x7F), *range(0xA0, 0x180), *range(0x2010, 0x2028),
         0x2030, 0x2032, 0x2033, 0x2039, 0x203A, 0x20AC, 0x2116, 0x2122,
         *range(0x2190, 0x2194), 0x2212, 0x00D7]
# In Chinese and Japanese these are the language's own, a full square wide.
SQUARE = {0x2014, 0x2018, 0x2019, 0x201C, 0x201D, 0x2026}
LICENCE = ("This Font Software is licensed under the SIL Open Font License, "
           "Version 1.1. See https://openfontlicense.org")


def level_one(codec: str, first: int, last: int) -> set[int]:
    """The common characters of a 94x94 set: rows `first` to `last`."""
    out = set()
    for row in range(first, last + 1):
        for cell in range(1, 95):
            try:
                out.add(ord(bytes([row + 0xA0, cell + 0xA0]).decode(codec)))
            except UnicodeDecodeError:
                pass
    return out


def shown(language: str) -> set[int]:
    """Every character the catalogs of `language` can show."""
    out: set[int] = set()
    for catalog in ROOT.glob(f"*/*/locales/*{language}.tsv"):
        out |= {ord(c) for c in catalog.read_text() if ord(c) > 0x2E00}
    # Said in code rather than in a catalog.
    for source in ROOT.glob("*/*/src/**/*.rs"):
        out |= {ord(c) for c in source.read_text() if ord(c) > 0x2E00}
    return out


def keep(font: TTFont, characters, features) -> TTFont:
    options = subset.Options()
    options.layout_features = features
    options.name_IDs = []
    options.notdef_outline = True
    options.hinting = False
    options.drop_tables += ["FFTM", "bsln", "feat", "morx", "prop", "vhea",
                            "vmtx", "BASE", "STAT", "gasp", "GDEF"]
    subsetter = subset.Subsetter(options)
    subsetter.populate(unicodes=characters)
    subsetter.subset(font)
    return font


def reread(font: TTFont) -> TTFont:
    held = BytesIO()
    font.flavor = None
    font.save(held)
    held.seek(0)
    return TTFont(held)


def merge(fonts: list[TTFont]) -> TTFont:
    held = []
    for font in fonts:
        data = BytesIO()
        font.flavor = None
        font.save(data)
        data.seek(0)
        held.append(data)
    return Merger().merge(held)


def larger(font: TTFont, by: float) -> None:
    """Every glyph and its room, `by` times larger."""
    glyphs, metrics = font["glyf"], font["hmtx"]
    drawn = font.getGlyphSet()
    made = {}
    for name in font.getGlyphOrder():
        pen = TTGlyphPen(None)
        drawn[name].draw(TransformPen(
            _Flat(pen, drawn), (by, 0, 0, by, 0, 0)))
        made[name] = pen.glyph()
    for name, glyph in made.items():
        glyphs[name] = glyph
        glyph.recalcBounds(glyphs)
        advance, _ = metrics[name]
        metrics[name] = (round(advance * by), getattr(glyph, "xMin", 0) or 0)
    if "GPOS" in font:
        scale_kerning(font, by)


class _Flat:
    """Draws a component as the outline it stands for."""

    def __new__(cls, pen, glyphs):
        from fontTools.pens.recordingPen import DecomposingRecordingPen

        class Pen(DecomposingRecordingPen):
            pass

        recorder = Pen(glyphs)

        class Through:
            def __getattr__(self, name):
                return getattr(pen, name)

            def addComponent(self, name, transform):
                recorder.value = []
                recorder.addComponent(name, transform)
                for op, args in recorder.value:
                    getattr(pen, op)(*args)

        return Through()


def scale_kerning(font: TTFont, by: float) -> None:
    from fontTools.ttLib.scaleUpem import visit, ScalerVisitor
    visitor = ScalerVisitor(by)
    visitor.visit(font["GPOS"].table)


def lining(font: TTFont) -> None:
    """Figures as tall as capitals, all one width: they are counts here."""
    swaps = {}
    table = font["GSUB"].table
    for wanted in ("lnum", "tnum"):
        for record in table.FeatureList.FeatureRecord:
            if record.FeatureTag != wanted:
                continue
            for index in record.Feature.LookupListIndex:
                for sub in table.LookupList.Lookup[index].SubTable:
                    sub = getattr(sub, "ExtSubTable", sub)
                    swaps.setdefault(wanted, {}).update(getattr(sub, "mapping", {}))
    for cmap in font["cmap"].tables:
        for code in range(0x30, 0x3A):
            name = cmap.cmap.get(code)
            if name:
                for wanted in ("lnum", "tnum"):
                    name = swaps.get(wanted, {}).get(name, name)
                cmap.cmap[code] = name


def latin(source: Path, stem: str, weight: int, italic: bool, by: float,
          without=frozenset()) -> TTFont:
    style = "italic" if italic else "normal"
    parts = []
    seen: set[int] = set()
    for part in ("latin", "latin-ext"):
        font = TTFont(source / f"{stem}-{part}-{weight}-{style}.woff2")
        if part == "latin":
            lining(font)
            font = reread(font)
        have = {c for c in font.getBestCmap() if c in LATIN} - seen - set(without)
        seen |= have
        parts.append(reread(keep(font, have, ["kern"])))
    font = merge(parts)
    larger(font, by)
    return font


def slices(paths, wanted: set[int]) -> list[TTFont]:
    out, seen = [], set()
    for path in sorted(paths):
        font = TTFont(path)
        have = (set(font.getBestCmap()) & wanted) - seen
        if have:
            seen |= have
            out.append(reread(keep(font, have, [])))
    return out


def finish(font: TTFont, family: str, weight: int, italic: bool, name: str,
           credit: str) -> None:
    style = {400: "Regular", 500: "Medium", 600: "SemiBold", 700: "Bold"}[weight]
    if italic:
        style = "Italic" if weight == 400 else f"{style} Italic"
    names = font["name"]
    names.names = []
    full = f"{family} {style}"
    plain = weight in (400, 700)
    entries = {
        0: credit,
        1: family if plain else f"{family} {style}",
        2: style if plain else "Regular",
        3: f"{full};2.0",
        4: full,
        5: "Version 2.000",
        6: full.replace(" ", ""),
        13: LICENCE,
        14: "https://openfontlicense.org",
        16: family,
        17: style,
    }
    for number, text in entries.items():
        names.setName(text, number, 3, 1, 0x409)
        names.setName(text, number, 1, 0, 0)
    os2, head = font["OS/2"], font["head"]
    os2.usWeightClass = weight
    os2.fsSelection = (0x01 if italic else 0) | (0x20 if weight == 700 else 0) \
        | (0x40 if weight == 400 and not italic else 0) | 0x80
    head.macStyle = (1 if weight == 700 else 0) | (2 if italic else 0)
    os2.achVendID = "WRLD"
    os2.fsType = 0
    # One line for every family, so a line holds in every language.
    for table, up, down in ((font["hhea"], "ascent", "descent"),
                            (os2, "sTypoAscender", "sTypoDescender")):
        setattr(table, up, 980)
        setattr(table, down, -280)
    font["hhea"].lineGap = os2.sTypoLineGap = 0
    os2.usWinAscent, os2.usWinDescent = 1100, 320
    font["head"].created = font["head"].modified = 3_880_000_000
    font.recalcTimestamp = False
    font["post"].formatType = 3.0
    path = OUT / name
    font.save(path)
    print(f"{name}: {path.stat().st_size / 1e6:.2f} MB, "
          f"{len(font.getBestCmap())} characters")


def main() -> int:
    if len(sys.argv) != 2:
        print(__doc__)
        return 2
    base = Path(sys.argv[1])

    def files(stem: str) -> Path:
        return next(base.glob(f"*{stem}*/package/files"))

    serif = next(p for p in base.glob("*alegreya*/package/files") if "sans" not in str(p))
    sans = files("alegreya-sans")
    kai, klee = files("wenkai"), files("klee")
    OUT.mkdir(exist_ok=True)
    alegreya = "Copyright 2011-2013 The Alegreya and Alegreya Sans Project Authors"
    wenkai = "Copyright 2021 The LXGW WenKai Project Authors; Copyright 2020 The Klee Project Authors"
    one = "Copyright 2020 The Klee Project Authors"

    for weight in (400, 500, 700):
        finish(latin(sans, "alegreya-sans", weight, False, 1.1),
               "World Text", weight, False, f"WorldText-{weight}.ttf", alegreya)
    for weight, italic in ((400, False), (400, True), (700, False)):
        finish(latin(serif, "alegreya", weight, italic, 1.06),
               "World Story", weight, italic,
               f"WorldStory-{weight}{'i' if italic else ''}.ttf", alegreya)

    kana = set(range(0x3041, 0x3100)) | set(range(0x31F0, 0x3200))
    marks = set(range(0x3000, 0x3020)) | set(range(0xFF01, 0xFF61)) | SQUARE
    chinese = level_one("gb2312", 16, 55) | shown("zh-Hans") | marks | kana
    japanese = level_one("euc_jp", 16, 47) | shown("ja") | marks | kana
    for language, source, stem, wanted, weights, credit in (
        ("SC", kai, "lxgwwenkai-{}-subset-*.woff2", chinese,
         {400: "regular", 700: "bold"}, wenkai),
        ("JA", klee, "klee-one-*-{}-normal.woff2", japanese,
         {400: "400", 700: "600"}, one),
    ):
        for weight, word in weights.items():
            letters = latin(sans, "alegreya-sans", weight, False, 1.1, SQUARE)
            parts = slices(source.glob(stem.format(word)), wanted - set(LATIN) | SQUARE)
            finish(merge([reread(letters), *parts]), f"World Text {language}",
                   weight, False, f"WorldText{language}-{weight}.ttf",
                   f"{alegreya}; {credit}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
