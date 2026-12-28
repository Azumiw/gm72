"""Monta a árvore de estudo da Escandinava a partir das partidas e do Stockfish.

Uso: python scripts/aberturas/2-arvore.py <partidas.tsv> <pretas|brancas> [posições]

Regras (decididas com o autor):
- do lado que se aprende, um lance principal por posição (dois só em 2.exd5);
- do adversário, todo lance com pelo menos 5% das partidas em alguma das faixas;
- um erro do adversário abre um ramo curto, só até a punição aparecer;
- com lances demais, entram primeiro as posições a que mais gente chega.
"""
import heapq, json, math, os, pickle, sqlite3, subprocess, sys
from collections import Counter, defaultdict
from pathlib import Path
import chess, chess.engine

ROOT = Path(__file__).resolve().parents[2]
DATA = ROOT / "dados-aberturas"
LAST_PLY = 16            # lance 8 das pretas
COMMON = 0.05
MIN_GAMES = 5            # menos que isto é acaso, não costume
ERROR = 10.0             # pontos de chance de vitória perdidos, com perda de material
BLUNDER = 20.0           # é erro mesmo sem perda de material à vista
NODES, NODES_EXTRA = 2_000_000, 500_000
BANDS = {"fortes": (1400, 2000), "iniciantes": (0, 1200)}

# Lances fixados pelo autor ou pela coerência da aula (posição -> lances, o primeiro é o principal).
FIXED = {
    "pretas": {"e4 d5 exd5": ["Qxd5", "Nf6"], "e4 d5 exd5 Qxd5 Nc3": ["Qa5"], "e4 d5 exd5 Qxd5 Nc3 Qa5 d4": ["Nf6"]},
    "brancas": {"e4 d5": ["exd5"], "e4 d5 exd5 Qxd5": ["Nc3"]},
}
SECOND_LINE_WEIGHT = 0.4
# Entre lances quase iguais, vale o que repete a mesma montagem: é mais fácil de lembrar.
SETUP = {
    "pretas": {"Nf6", "c6", "Bf5", "e6", "Nbd7", "Bb4", "O-O"},
    "brancas": {"d4", "Nf3", "Bc4", "Bd2", "O-O", "Nc3"},
}
SETUP_BONUS = 0.25


def win_percent(cp):
    return 50 + 50 * (2 / (1 + math.exp(-0.00368208 * max(-1000, min(1000, cp)))) - 1)


def load_games(path):
    """Quantas vezes cada lance foi jogado em cada posição, por faixa."""
    # Contar leva minutos: o resultado fica guardado ao lado do arquivo.
    cache = Path(path).with_suffix(".contagem")
    if cache.exists() and cache.stat().st_mtime > Path(path).stat().st_mtime:
        return pickle.loads(cache.read_bytes())
    trie, stats = {}, defaultdict(lambda: {band: Counter() for band in BANDS})
    totals = Counter()
    for line in open(path, encoding="utf8"):
        rating, _, moves = line.rstrip("\n").split("\t")
        band = next((b for b, (low, high) in BANDS.items() if low <= float(rating) < high), None)
        if not band:
            continue
        totals[band] += 1
        node = trie
        for san in moves.split()[: LAST_PLY + 2]:
            child = node.get(san)
            if child is None:
                board = chess.Board(node["fen"]) if node else chess.Board()
                node.setdefault("fen", board.fen()); node.setdefault("epd", board.epd())
                try:
                    move = board.push_san(san)
                except ValueError:
                    break
                child = node[san] = {"fen": board.fen(), "epd": board.epd(), "uci": move.uci()}
            stats[node["epd"]][band][child["uci"]] += 1
            node = child
    # Posição vista uma vez só não diz nada sobre costume.
    stats = {epd: counts for epd, counts in stats.items() if sum(map(sum, (c.values() for c in counts.values()))) > 1}
    cache.write_bytes(pickle.dumps((stats, totals)))
    return stats, totals


class Engine:
    """Stockfish com as respostas guardadas em disco, para nunca repetir trabalho."""

    def __init__(self):
        self.db = sqlite3.connect(DATA / "avaliacoes.db")
        self.db.execute("CREATE TABLE IF NOT EXISTS evals (epd TEXT, uci TEXT, cp INTEGER, mate INTEGER, depth INTEGER, pv TEXT, rank INTEGER, PRIMARY KEY (epd, uci))")
        self.process = None

    def start(self):
        exe = next((ROOT / "src-tauri/binaries").glob("stockfish-*"))
        flags = subprocess.BELOW_NORMAL_PRIORITY_CLASS if os.name == "nt" else 0
        self.process = chess.engine.SimpleEngine.popen_uci(str(exe), creationflags=flags)
        self.process.configure({"Threads": max(1, os.cpu_count() - 2), "Hash": 1024})

    def known(self, epd):
        rows = self.db.execute("SELECT uci, cp, mate, depth, pv, rank FROM evals WHERE epd = ? ORDER BY rank IS NULL, rank", [epd])
        return {r[0]: {"cp": r[1], "mate": r[2], "depth": r[3], "pv": r[4].split(), "rank": r[5]} for r in rows}

    def search(self, board, limit, count, only=None):
        if not self.process:
            self.start()
        for rank, info in enumerate(self.process.analyse(board, chess.engine.Limit(nodes=limit), multipv=count, root_moves=only)):
            score = info["score"].white()
            pv = info["pv"]
            self.db.execute("INSERT OR IGNORE INTO evals VALUES (?,?,?,?,?,?,?)", [
                board.epd(), pv[0].uci(), score.score(mate_score=100000) if score.mate() is None else (1000 if score.mate() > 0 else -1000),
                score.mate(), info["depth"], " ".join(m.uci() for m in pv[:12]), rank if only is None else None])
        self.db.commit()

    def evaluate(self, board, wanted=()):
        """As 5 melhores e mais os lances pedidos."""
        epd = board.epd()
        known = self.known(epd)
        if not any(e["rank"] is not None for e in known.values()):
            self.search(board, NODES, 5)
            known = self.known(epd)
        missing = [chess.Move.from_uci(u) for u in wanted if u not in known]
        if missing:
            self.search(board, NODES_EXTRA * len(missing), len(missing), missing)
            known = self.known(epd)
        return known


def share(counter, uci):
    total = sum(counter.values())
    return counter[uci] / total if total else 0.0


def judge(evals, turn):
    """Perda de chance de vitória de cada lance, em relação ao melhor, para quem joga."""
    sign = 1 if turn == chess.WHITE else -1
    value = {u: win_percent(sign * e["cp"]) for u, e in evals.items()}
    best = max(value.values())
    return {u: best - v for u, v in value.items()}


PIECES = {chess.PAWN: 1, chess.KNIGHT: 3, chess.BISHOP: 3, chess.ROOK: 5, chess.QUEEN: 9, chess.KING: 0}


def material(board, color):
    return sum(v * (len(board.pieces(p, color)) - len(board.pieces(p, not color))) for p, v in PIECES.items())


def punishment(board, evaluation, loss):
    """Quantos lances mostrar depois de um erro, até a consequência aparecer. None se não for erro."""
    if loss <= ERROR:
        return None
    victim = board.turn
    line, before = board.copy(stack=False), material(board, victim)
    results = []
    for uci in evaluation["pv"][:6]:
        line.push_uci(uci)
        results.append(before - material(line, victim))
        if line.is_checkmate():
            return len(results) - 1
    # A perda precisa continuar valendo depois da resposta, senão é só uma troca.
    for ply in range(1, len(results) - 1):
        if min(results[ply:]) >= 2:
            return max(1, min(4, ply))
    return 3 if loss > BLUNDER else None


def build(side, stats, engine, limit):
    learner = chess.BLACK if side == "pretas" else chess.WHITE
    fixed = {}
    for line, sans in FIXED[side].items():
        board = chess.Board()
        for san in line.split():
            board.push_san(san)
        fixed[board.epd()] = [board.parse_san(s).uci() for s in sans]
    start = chess.Board(); start.push_san("e4"); start.push_san("d5")
    nodes, order = {}, 0
    # (prioridade, desempate, tabuleiro, caminho, chegada por faixa, lances que faltam no ramo de punição)
    queue = [(-1.0, 0, start, ["e2e4", "d7d5"], {b: 1.0 for b in BANDS}, None)]
    while queue and len(nodes) < limit:
        _, _, board, path, reach, punish = heapq.heappop(queue)
        epd = board.epd()
        if epd in nodes:
            continue
        counts = stats.get(epd) or {band: Counter() for band in BANDS}
        popular = {u for band in BANDS for u, n in counts[band].items() if share(counts[band], u) >= COMMON and n >= MIN_GAMES}
        beginner = [u for u, n in counts["iniciantes"].most_common(12) if n >= 3]
        ply = len(path)
        node = nodes[epd] = {"path": path, "ply": ply, "reach": reach, "punish": punish is not None, "children": [], "turn": "w" if board.turn else "b",
                             "games": {b: sum(counts[b].values()) for b in BANDS}}
        if board.is_game_over():
            node["moves"] = {}
            continue
        evals = engine.evaluate(board, sorted(popular | set(beginner)))
        loss = judge(evals, board.turn)
        node["moves"] = {u: {**{k: e[k] for k in ("cp", "mate", "rank", "pv")}, "loss": round(loss[u], 1),
                             "share": {b: round(share(counts[b], u), 3) for b in BANDS}} for u, e in evals.items()}
        # Lances explicados: 5 melhores, os comuns e os 3 erros mais frequentes dos iniciantes.
        top = [u for u, e in evals.items() if e["rank"] is not None]
        errors = [u for u in beginner if loss[u] >= 5 and u not in top][:3]
        chosen = []
        if punish is not None:
            if punish > 0:
                own = board.turn == learner
                chosen = [top[0]] if own or not popular else [max(popular, key=lambda u: max(share(counts[b], u) for b in BANDS) - loss[u] / 50)]
        elif ply >= LAST_PLY:
            pass
        elif board.turn == learner:
            if epd in fixed:
                chosen = fixed[epd]
            else:
                good = [u for u in evals if loss[u] <= 3 and counts["fortes"][u] >= MIN_GAMES]
                chosen = [max(good, key=lambda u: share(counts["fortes"], u) - loss[u] / 20 + SETUP_BONUS * (board.san(chess.Move.from_uci(u)) in SETUP[side]))] if good else [top[0]]
        else:
            chosen = sorted(popular, key=lambda u: -max(share(counts[b], u) for b in BANDS)) or [top[0]]
        node["explained"] = list(dict.fromkeys(chosen + top + errors))[:max(8, len(chosen))] if (punish is None or chosen) else list(dict.fromkeys(top[:1]))
        node["children"] = chosen
        for index, uci in enumerate(chosen):
            child = board.copy(stack=False); child.push_uci(uci)
            if board.turn == learner:
                new_reach = {b: r * (SECOND_LINE_WEIGHT if index else 1) for b, r in reach.items()}
                left = None if punish is None else punish - 1
            else:
                new_reach = {b: r * share(counts[b], uci) if sum(counts[b].values()) >= 20 else r * .3 for b, r in reach.items()}
                left = punish - 1 if punish is not None else punishment(board, evals[uci], loss[uci])
            order += 1
            heapq.heappush(queue, (-max(new_reach.values()), order, child, path + [uci], new_reach, left))
        if len(nodes) % 100 == 0:
            print(f"{len(nodes)} posições, chegada {max(reach.values()):.4f}", flush=True)
    # Filhos que ficaram fora do limite não têm página própria.
    for epd, node in nodes.items():
        board = chess.Board()
        for uci in node["path"]:
            board.push_uci(uci)
        kept = []
        for uci in node["children"]:
            board.push_uci(uci)
            if board.epd() in nodes:
                kept.append(uci)
            board.pop()
        node["cut"] = [u for u in node["children"] if u not in kept]
        node["children"] = kept
    return nodes


if __name__ == "__main__":
    stats, totals = load_games(sys.argv[1])
    print("partidas por faixa:", dict(totals), flush=True)
    side, limit = sys.argv[2], int(sys.argv[3]) if len(sys.argv) > 3 else 1000
    engine = Engine()
    try:
        tree = build(side, stats, engine, limit)
    finally:
        if engine.process:
            engine.process.quit()
    json.dump(tree, open(DATA / f"arvore-{side}.json", "w", encoding="utf8"))
    print(f"{side}: {len(tree)} posições, {sum(len(n.get('explained', [])) for n in tree.values())} comentários")
    print("por lance:", dict(sorted(Counter(n["ply"] for n in tree.values()).items())))
