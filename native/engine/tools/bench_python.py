#!/usr/bin/env python3
"""Measure the Python v4.0.1 search on the same positions as the native harness.

Comparability
-------------
The positions are identical to `native/engine/examples/bench.rs`: the playout
below reproduces the same 64-bit linear congruential sequence, so the printed
bit maps can be compared directly. The budgets are node limits, not seconds,
because a Python search and a Rust search do the same number of *nodes* at very
different speeds; timing both tells you how fast each edition thinks, node
counts tell you how much work each transposition table needed to reach the same
depth. Do not read a single speed-up factor into the output.

Usage:  python3 native/engine/tools/bench_python.py
"""

from __future__ import annotations

import sys
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "src"))

from iago.ai.search import SearchLimits, Searcher  # noqa: E402
from iago.core.bitboard import Position  # noqa: E402

MASK = (1 << 64) - 1


def playout(size: int, seed: int, empties: int) -> Position:
    position = Position(size)
    state = seed | 1
    while position.empty_count() > empties and not position.is_terminal():
        moves = position.legal_moves()
        if not moves:
            position = position.pass_turn()
            continue
        state = (state * 6364136223846793005 + 1442695040888963407) & MASK
        indices = []
        mask = moves
        while mask:
            lsb = mask & -mask
            indices.append(lsb.bit_length() - 1)
            mask ^= lsb
        position = position.apply_index(indices[state % len(indices)])
    return position


CASES = [
    (Position(8), 8, 0, 0),
    (playout(8, 1, 40), 8, 0, 0),
    (playout(8, 2, 24), 10, 0, 0),
    (playout(8, 3, 14), 24, 14, 0),
    (playout(6, 4, 12), 12, 12, 0),
    (playout(10, 5, 60), 6, 0, 0),
]


def main() -> int:
    print("# python iago v4.0.1 benchmark (same positions as the native harness)")
    print("position,depth,exact,nodes,millis,nps,best,score,pv")
    for position, depth, endgame, nodes_limit in CASES:
        searcher = Searcher(position.size, seed=1)
        limits = SearchLimits(
            time_limit=0.0,
            max_depth=depth,
            endgame_empties=endgame,
            node_limit=nodes_limit,
        )
        started = time.perf_counter()
        result = searcher.search(position, limits)
        elapsed = time.perf_counter() - started
        nps = result.nodes / elapsed if elapsed > 0 else 0.0
        label = (
            f"{position.size}x{position.size} empties={position.empty_count()} "
            f"black={position.black:x} white={position.white:x} turn={position.turn}"
        )
        print(
            f'"{label}",{result.depth},{result.complete},{result.nodes},'
            f"{elapsed * 1000:.3f},{nps:.0f},{result.index},{result.score},"
            f"{' '.join(str(i) for i in result.pv)}"
        )
    return 0


if __name__ == "__main__":
    sys.exit(main())
