"""Avalia com o Stockfish cada lance das sequências citadas nos textos.

Uso: python scripts/aberturas/7-linhas.py [lote ...]     (sem nomes: todos os escritos)

O verificador garante que os lances são legais; este programa vê se são bons.
Conta o que o leitor vê: os lances entre colchetes e os lances ditos por
extenso ("o bispo pode ir a f4"), reconhecidos pela casa de destino. As outras
sequências são provas dos fatos e não aparecem no app.
Um lance ruim pode estar certo no texto ("não capture"), por isso o resultado é
uma lista para revisar, e não um erro.
"""
import json, re, sys
from importlib import import_module
from pathlib import Path
sys.path.insert(0, str(Path(__file__).parent))
import chess
tree = import_module("2-arvore")
import sqlite3
LEARNER_LIMIT, OPPONENT_LIMIT = 8, 15       # pontos de chance de vitória perdidos
tree.NODES, tree.NODES_EXTRA = 400_000, 200_000


class LineEngine(tree.Engine):
    """Consulta primeiro as avaliações da árvore; as novas vão para outro arquivo."""

    def __init__(self):
        super().__init__()
        self.main = self.db
        self.db = sqlite3.connect(tree.DATA / "avaliacoes-linhas.db", timeout=60)
        self.db.execute("CREATE TABLE IF NOT EXISTS evals (epd TEXT, uci TEXT, cp INTEGER, mate INTEGER, depth INTEGER, pv TEXT, rank INTEGER, PRIMARY KEY (epd, uci))")

    def start(self):
        super().start()
        self.process.configure({"Threads": 4, "Hash": 256})     # vários agentes podem rodar ao mesmo tempo

    def known(self, epd):
        own = super().known(epd)
        self.db, self.main = self.main, self.db
        try:
            return {**own, **super().known(epd)}
        finally:
            self.db, self.main = self.main, self.db


def moves_of(comment):
    """(sequência, posição, lance) de cada lance citado."""
    for text in comment.get("lines", []):
        board, line = chess.Board(), text.split()
        played = comment["line"].split()
        if line[0] == "instead":
            line, played = line[1:], played[:-1]
        for san in played:
            board.push_san(san)
        for san in line:
            move = board.parse_san(san)
            yield text, board.copy(stack=False), move
            board.push(move)


def confirm(engine, board, move, evals):
    """A busca rápida às vezes erra por pouco: olha melhor a posição depois do lance."""
    after = board.copy(stack=False)
    after.push(move)
    if after.is_game_over():
        return tree.judge(evals, board.turn)[move.uci()]
    quick, tree.NODES = tree.NODES, 2_000_000
    try:
        replies = engine.evaluate(after)
    finally:
        tree.NODES = quick
    sign = 1 if board.turn == chess.WHITE else -1
    best_reply = next(e for e in replies.values() if e["rank"] == 0)
    best = max(tree.win_percent(sign * e["cp"]) for e in evals.values())
    return max(0, best - tree.win_percent(sign * best_reply["cp"]))


def main():
    engine, found, count = LineEngine(), [], 0
    folder = tree.DATA / "textos/lotes"
    names = sys.argv[1:] or sorted(f.stem for f in folder.glob("*.json"))
    for name in names:
        learner = chess.BLACK if name.startswith("pretas") else chess.WHITE
        for comment in json.loads((folder / f"{name}.json").read_text(encoding="utf8")):
            prose = " ".join(str(v) for v in comment["pt"].values())
            cited = set(re.findall(r"\[([^\]]+)\]", prose))
            for text, board, move in moves_of(comment):
                mine = board.turn == learner
                square = chess.square_name(move.to_square)
                bracketed = board.san(move) in cited
                if not bracketed and not re.search(rf"\b{square}\b", re.sub(r"\[[^\]]+\]", "", prose)):
                    continue
                count += 1
                evals = engine.evaluate(board, [move.uci()])
                loss = tree.judge(evals, board.turn)[move.uci()]
                if (LEARNER_LIMIT if mine else OPPONENT_LIMIT) < loss < 20:
                    loss = confirm(engine, board, move, evals)
                if loss > (LEARNER_LIMIT if mine else OPPONENT_LIMIT):
                    best = min((e for e in evals.values() if e["rank"] is not None), key=lambda e: e["rank"])
                    found.append({"batch": name, "line": comment["line"], "sequence": text, "move": board.san(move),
                                  "by": "learner" if mine else "opponent", "said": next((t for t in re.split(r"(?<=[.!?:]) ", " ".join(str(v) for v in comment["pt"].values())) if (f"[{board.san(move)}]" if bracketed else square) in t), ""), "loss": round(loss, 1),
                                  "white_eval_after": evals[move.uci()]["cp"] / 100,
                                  "best": board.variation_san([chess.Move.from_uci(u) for u in best["pv"][:6]])})
    if engine.process:
        engine.process.quit()
    for f in found:
        print(f"{f['batch']} | {f['line']} | sequence: {f['sequence']} | {f['by']}{'' if f"[{f['move']}]" in f['said'] else ' (in words)'} plays {f['move']}, loses {f['loss']} (White eval after: {f['white_eval_after']:+.1f}) | Stockfish: {f['best']} | {f['said']}")
    print(f"{len(names)} lotes, {count} lances avaliados; para revisar: {sum(f['by'] == 'learner' for f in found)} do aluno, {sum(f['by'] == 'opponent' for f in found)} do adversário")


if __name__ == "__main__":
    main()
