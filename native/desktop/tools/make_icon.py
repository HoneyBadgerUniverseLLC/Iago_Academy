#!/usr/bin/env python3
"""Draw the Iago Academy application icon.

Deterministic and offline: the same pixels every run, no fonts to install and no
network. The mark is a sage board corner with a black and a white disc, in the
muted Contemporary Classic palette.

Usage:  python3 native/desktop/tools/make_icon.py
"""

from __future__ import annotations

import sys
from pathlib import Path

from PIL import Image, ImageDraw

OUT = Path(__file__).resolve().parents[1] / "assets" / "icon.png"
SIZE = 1024
PAPER = (245, 242, 235, 255)
EDGE = (90, 99, 81, 255)
LIGHT = (126, 140, 112, 255)
DARK = (110, 124, 98, 255)
BLACK = (36, 33, 30, 255)
WHITE = (247, 245, 239, 255)
RING = (47, 44, 39, 255)


def main() -> int:
    image = Image.new("RGBA", (SIZE, SIZE), PAPER)
    draw = ImageDraw.Draw(image)

    margin = SIZE // 10
    board = (margin, margin, SIZE - margin, SIZE - margin)
    draw.rounded_rectangle(board, radius=SIZE // 16, fill=LIGHT, outline=EDGE, width=8)

    cell = (board[2] - board[0]) // 2
    draw.rectangle((board[0] + cell, board[1], board[2], board[1] + cell), fill=DARK)
    draw.rectangle((board[0], board[1] + cell, board[0] + cell, board[3]), fill=DARK)

    radius = int(cell * 0.34)

    def disc(center: tuple[int, int], fill, outline) -> None:
        x, y = center
        draw.ellipse(
            (x - radius, y - radius, x + radius, y + radius),
            fill=fill,
            outline=outline,
            width=10,
        )

    disc((board[0] + cell // 2, board[1] + int(cell * 1.52)), BLACK, BLACK)
    disc((board[0] + int(cell * 1.52), board[1] + cell // 2), WHITE, RING)

    OUT.parent.mkdir(parents=True, exist_ok=True)
    image.save(OUT, "PNG")
    print(f"wrote {OUT} ({SIZE}x{SIZE})")
    return 0


if __name__ == "__main__":
    sys.exit(main())
