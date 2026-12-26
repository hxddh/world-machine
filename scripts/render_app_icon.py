#!/usr/bin/env python3
"""Draws the World Machine app icon and writes it as a PNG.

The gull, in the hat it was given, with the sun behind it and the harbour's
sea below. Its eyebrow is always like that.

The shapes are SVG paths filled one over another, by nothing but a stdlib
Python, so the same source gives the same file on any machine. Run

    python3 scripts/render_app_icon.py apps/world-machine-desktop/macos/icon.png

to draw it again; scripts/check-app-icon.py checks that the committed PNG is
what this script draws.
"""

from __future__ import annotations

import math
import re
import struct
import sys
import zlib
from pathlib import Path

SIZE = 1024
# Rows a pixel is cut into; along a row, coverage is exact.
ROWS = 5

SKY = ((0x5F, 0xB3, 0xCF), (0xCF, 0xE9, 0xE6))
SUN = 0xFDF3CF
SEA, DEEP = 0x2F8A9D, 0x1F647C
WHITE, SHADE = 0xFFFDF6, 0xD3DDE0
INK, SPOT = 0x253445, 0xC8483C
BILL, JAW = 0xF2A43A, 0xD9822B
STRAW, BRIM, UNDER = 0xE9B956, 0xF2C96B, 0xCF9940


def flat(path: str) -> list[list[tuple[float, float]]]:
    """An SVG path of absolute M, L, C, Q and Z as closed polygons."""
    shapes: list[list[tuple[float, float]]] = []
    for letter, rest in re.findall(r"([MLCQZ])([^MLCQZ]*)", path):
        n = [float(word) for word in rest.replace(",", " ").split()]
        points = list(zip(n[::2], n[1::2]))
        if letter == "M":
            shapes.append([points[0]])
        elif letter == "L":
            shapes[-1] += points
        elif letter in "CQ":
            order = 3 if letter == "C" else 2
            for at in range(0, len(points), order):
                bend = [shapes[-1][-1], *points[at : at + order]]
                for step in range(1, 33):
                    t = step / 32
                    line = bend
                    while len(line) > 1:
                        line = [
                            (a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t)
                            for a, b in zip(line, line[1:])
                        ]
                    shapes[-1].append(line[0])
    return shapes


def oval(x: float, y: float, rx: float, ry: float) -> list[list[tuple[float, float]]]:
    turn = [step * math.tau / 160 for step in range(160)]
    return [[(x + rx * math.cos(a), y + ry * math.sin(a)) for a in turn]]


def moved(shapes, x: float, y: float, scale: float = 1.0, degrees: float = 0.0):
    c = math.cos(math.radians(degrees)) * scale
    s = math.sin(math.radians(degrees)) * scale
    return [[(x + c * u - s * v, y + s * u + c * v) for u, v in one] for one in shapes]


def tile() -> list[list[tuple[float, float]]]:
    """The rounded square a Mac icon is: a margin all round, and a corner
    that is a squircle rather than an arc."""
    half = SIZE / 2 - 92.0
    points = []
    for step in range(720):
        c, s = math.cos(step * math.tau / 720), math.sin(step * math.tau / 720)
        points.append(
            (
                SIZE / 2 + math.copysign(abs(c) ** 0.4, c) * half,
                SIZE / 2 + math.copysign(abs(s) ** 0.4, s) * half,
            )
        )
    return [points]


def sea(y: float, waves: int) -> list[list[tuple[float, float]]]:
    wide = 904 / waves / 2
    path = f"M60 {y}"
    for half in range(waves * 2):
        x = 60 + half * wide
        path += f"Q{x + wide / 2} {y + (14 if half % 2 else -14)} {x + wide} {y}"
    return flat(path + "L964 1000L60 1000Z")


def gull():
    """Its shapes and their colours, from the back to the front."""
    body = lambda path: moved(flat(path), -30, 24)  # noqa: E731
    hat = lambda path: moved(flat(path), 494, 396, 1.3, -7)  # noqa: E731
    return [
        (
            body(
                "M196 1010C214 850 318 760 322 560C322 400 410 318 530 318"
                "C650 318 738 404 734 540C732 660 716 720 756 830"
                "C780 900 790 950 790 1010Z"
            ),
            WHITE,
        ),
        (
            body(
                "M196 1010C214 850 318 760 322 560C322 470 350 408 396 368"
                "C376 480 420 600 372 740C336 850 330 930 334 1010Z"
            ),
            SHADE,
        ),
        (
            body("M716 500C790 496 872 518 922 562C931 580 923 594 906 598L716 604Z"),
            BILL,
        ),
        (body("M716 570L910 597C870 630 790 646 722 640C708 620 706 590 716 570Z"), JAW),
        (moved(oval(856, 590, 18, 18), -30, 24), SPOT),
        (moved(oval(622, 490, 46, 46), -30, 24), INK),
        (moved(oval(638, 473, 14, 14), -30, 24), WHITE),
        (
            body(
                "M551 403L693 431C703 433 707 443 705 450C703 458 696 463 687 461"
                "L545 433C535 431 531 422 533 414C535 406 542 401 551 403Z"
            ),
            INK,
        ),
        (hat("M-118 0C-118 -150 -80 -178 0 -178C80 -178 118 -150 118 0Z"), STRAW),
        (hat("M40 -174C95 -160 118 -120 118 0L60 0C72 -60 66 -130 40 -174Z"), UNDER),
        (hat("M-113 -76Q0 -44 112 -76L118 0L-118 0Z"), SPOT),
        (moved(oval(0, 0, 232, 42), 494, 396, 1.3, -7), UNDER),
        (hat("M-232 0C-232 -56 232 -56 232 0Q0 34 -232 0Z"), BRIM),
    ]


def rows_of(shapes) -> dict[int, list[float]]:
    """How much of every pixel the shapes cover, a row at a time."""
    edges = [
        (a, b) if a[1] < b[1] else (b, a)
        for one in shapes
        for a, b in zip(one, one[1:] + one[:1])
        if a[1] != b[1]
    ]
    crossings: dict[int, list[float]] = {}
    for (ax, ay), (bx, by) in edges:
        first = max(0, math.ceil(ay * ROWS - 0.5))
        last = min(SIZE * ROWS, math.ceil(by * ROWS - 0.5))
        for line in range(first, last):
            y = (line + 0.5) / ROWS
            x = ax + (bx - ax) * (y - ay) / (by - ay)
            crossings.setdefault(line, []).append(min(float(SIZE), max(0.0, x)))
    rows: dict[int, list[float]] = {}
    for line, found in crossings.items():
        found.sort()
        row = rows.setdefault(line // ROWS, [0.0] * SIZE)
        for left, right in zip(found[::2], found[1::2]):
            for x in range(int(left), min(SIZE, math.ceil(right))):
                row[x] += (min(right, x + 1) - max(left, x)) / ROWS
    return rows


def rgb(colour: int) -> tuple[int, int, int]:
    return colour >> 16, colour >> 8 & 255, colour & 255


def render() -> bytearray:
    picture = []
    for y in range(SIZE):
        t = min(1.0, y / (SIZE * 0.75))
        picture.append([[a + (b - a) * t for a, b in zip(*SKY)] for _ in range(SIZE)])
    layers = [(oval(516, 524, 350, 350), SUN), (sea(780, 3), SEA), (sea(850, 2), DEEP)]
    for shapes, colour in layers + gull():
        for y, row in rows_of(shapes).items():
            for x, covered in enumerate(row):
                if covered > 0.0:
                    pixel = picture[y][x]
                    for band, value in enumerate(rgb(colour)):
                        pixel[band] += (value - pixel[band]) * min(1.0, covered)
    inside = rows_of(tile())
    rows = bytearray()
    for y in range(SIZE):
        rows.append(0)  # PNG filter type 0 for this scanline
        for pixel, covered in zip(picture[y], inside.get(y, [0.0] * SIZE)):
            if covered <= 0.0:
                rows.extend((0, 0, 0, 0))
            else:
                rows.extend(int(value + 0.5) for value in pixel)
                rows.append(int(min(1.0, covered) * 255 + 0.5))
    return rows


def chunk(kind: bytes, payload: bytes) -> bytes:
    return (
        struct.pack(">I", len(payload))
        + kind
        + payload
        + struct.pack(">I", zlib.crc32(kind + payload) & 0xFFFFFFFF)
    )


def png(rows: bytearray) -> bytes:
    header = struct.pack(">IIBBBBB", SIZE, SIZE, 8, 6, 0, 0, 0)
    return (
        b"\x89PNG\r\n\x1a\n"
        + chunk(b"IHDR", header)
        + chunk(b"IDAT", zlib.compress(bytes(rows), 9))
        + chunk(b"IEND", b"")
    )


def main() -> int:
    if len(sys.argv) != 2:
        print("usage: render_app_icon.py <output.png>", file=sys.stderr)
        return 2
    Path(sys.argv[1]).write_bytes(png(render()))
    return 0


if __name__ == "__main__":
    sys.exit(main())
