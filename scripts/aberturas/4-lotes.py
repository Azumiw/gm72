"""Divide os lances a explicar em lotes, com os fatos já calculados para quem escreve.

Uso: python scripts/aberturas/4-lotes.py            cria os lotes que faltam
     python scripts/aberturas/4-lotes.py situacao   mostra o que já foi escrito

Ordem: pretas antes de brancas e, em cada lado, o que mais aparece nas partidas.
Um lote pronto fica em dados-aberturas/textos/lotes/<nome>.json. Um lote já
criado nunca muda, para que se possa parar e continuar a qualquer momento.
"""
import json, sys
from importlib import import_module
from pathlib import Path
sys.path.insert(0, str(Path(__file__).parent))
import chess
tree = import_module("2-arvore")
SIZE = 40
TODO, DONE = tree.DATA / "lotes", tree.DATA / "textos/lotes"
NAMES = {1: "pawn", 2: "knight", 3: "bishop", 4: "rook", 5: "queen", 6: "king"}


def sans(board, ucis):
    board, result = board.copy(stack=False), []
    for uci in ucis:
        move = chess.Move.from_uci(uci)
        result.append(board.san(move))
        board.push(move)
    return " ".join(result)


def facts(before, move):
    """Fatos verdadeiros depois do lance, no formato que o verificador entende."""
    after = before.copy(stack=False)
    result = []
    if before.is_capture(move): result.append("capture")
    if before.is_castling(move): result.append("castle")
    after.push(move)
    if after.is_checkmate(): result.append("mate")
    elif after.is_check(): result.append("check")
    here, sq = move.to_square, chess.square_name
    for target in after.attacks(here):
        piece = after.piece_at(target)
        if piece:
            result.append(f"{'attacks' if piece.color != before.turn else 'defends'} {sq(here)} {sq(target)}")
    for color in chess.COLORS:
        for square in chess.SquareSet(after.occupied_co[color]):
            piece = after.piece_at(square)
            if piece.piece_type == chess.KING: continue
            if after.is_pinned(color, square): result.append(f"pinned {sq(square)}")
            if after.is_attacked_by(not color, square) and not after.attackers(color, square):
                result.append(f"undefended {sq(square)}  (attacked, {NAMES[piece.piece_type]})")
    return result


def continuation(engine, board, info):
    """O que o Stockfish joga depois do lance. Às vezes ele só informa o próprio lance: aí perguntamos."""
    move, *after = info["pv"][:7]
    child = board.copy(stack=False)
    child.push_uci(move)
    if len(after) < 2 and not child.is_game_over():
        best = next(e for e in engine.evaluate(child).values() if e["rank"] == 0)
        after = best["pv"][:6]
    return sans(child, after)


def items(side, engine):
    nodes = json.load(open(tree.DATA / f"arvore-{side}-1000.json", encoding="utf8"))
    learner = "b" if side == "pretas" else "w"
    for node in nodes.values():                     # já estão na ordem de importância
        board = chess.Board()
        for uci in node["path"]:
            board.push_uci(uci)
        path = sans(chess.Board(), node["path"])
        for uci in node.get("explained", []):
            move, info = chess.Move.from_uci(uci), node["moves"][uci]
            yield {
                "line": f"{path} {board.san(move)}",
                "mover": "learner" if node["turn"] == learner else "opponent",
                "role": "taught" if uci in node["children"] and node["turn"] == learner else "continues" if uci in node["children"] else "only explained",
                "white_eval": f"M{info['mate']}" if info["mate"] is not None else f"{info['cp'] / 100:+.1f}",
                "loss": info["loss"], "beginners_play": f"{100 * info['share']['iniciantes']:.0f}%", "strong_play": f"{100 * info['share']['fortes']:.0f}%",
                "best_here": board.san(chess.Move.from_uci(next(u for u, m in node["moves"].items() if m["rank"] == 0))),
                "taught_here": [board.san(chess.Move.from_uci(u)) for u in node["children"]] if node["turn"] == learner else [],
                "after_it": continuation(engine, board, info),
                "true_facts": facts(board, move),
            }


if __name__ == "__main__":
    TODO.mkdir(exist_ok=True); DONE.mkdir(parents=True, exist_ok=True)
    if len(sys.argv) == 1:
        engine = tree.Engine()
        for side in ("pretas", "brancas"):
            every = list(items(side, engine))
            for start in range(0, len(every), SIZE):
                file = TODO / f"{side}-{start // SIZE + 1:03}.json"
                if not file.exists():
                    file.write_text(json.dumps(every[start:start + SIZE], ensure_ascii=False, indent=0), encoding="utf8")
        if engine.process:
            engine.process.quit()
    names = sorted((f.stem for f in TODO.glob("*.json")), key=lambda n: (n.startswith("brancas"), n))
    ready = {f.stem for f in DONE.glob("*.json")}
    missing = [n for n in names if n not in ready]
    print(f"{len(names)} lotes, {len(ready)} escritos, próximos: {missing[:8]}")
