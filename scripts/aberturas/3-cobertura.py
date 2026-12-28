"""Quantas partidas reais ficam dentro da árvore até cada lance.

Uso: python scripts/aberturas/3-cobertura.py <partidas.tsv> <pretas|brancas>

Só contam os lances do ADVERSÁRIO: quem estuda joga o lance ensinado, então a
partida real é seguida enquanto quem estuda também jogou o lance da árvore, e a
chance de continuar dentro é multiplicada posição a posição.
"""
import json, sys
from collections import defaultdict
from importlib import import_module
from pathlib import Path
sys.path.insert(0, str(Path(__file__).parent))
import chess
tree = import_module("2-arvore")


def coverage(nodes, stats, side, band):
    """Chance de o adversário ainda estar dentro da árvore depois do lance N."""
    learner = "b" if side == "pretas" else "w"
    chance = defaultdict(float)
    start = next(n for n in nodes.values() if n["ply"] == 2)
    walk = [(tuple(start["path"]), 1.0)]
    by_path_epd = nodes
    while walk:
        path, p = walk.pop()
        board = chess.Board()
        for uci in path:
            board.push_uci(uci)
        chance[len(path)] += p
        node = by_path_epd.get(board.epd())
        if not node or not node["children"]:
            # Um ramo de erro que terminou cumpriu o papel: conta como coberto até o fim.
            if node and node["punish"]:
                for ply in range(len(path) + 1, tree.LAST_PLY + 1):
                    chance[ply] += p
            continue
        if node["turn"] == learner:
            walk.append((path + (node["children"][0],), p))
        else:
            counts = stats.get(board.epd(), {band: {}})[band]
            for uci in node["children"]:
                walk.append((path + (uci,), p * tree.share(counts, uci)))
    return chance


if __name__ == "__main__":
    stats, totals = tree.load_games(sys.argv[1])
    nodes = json.load(open(tree.DATA / f"arvore-{sys.argv[2]}.json", encoding="utf8"))
    for band in tree.BANDS:
        chance = coverage(nodes, stats, sys.argv[2], band)
        print(f"{sys.argv[2]}, {band} ({totals[band]} partidas):", ", ".join(f"lance {n}: {100 * chance[2 * n]:.0f}%" for n in (3, 4, 5, 6, 7, 8)))
