"""Junta árvores, comentários e aulas no arquivo que vai dentro do app.

Uso: python scripts/aberturas/8-material.py

Entradas: as árvores e os textos de dados-aberturas/, e aulas/escandinava.json.
Saída:    src-tauri/openings/scandinavian.json, uma posição por linha.

As provas dos textos ("facts" e "lines") ficam de fora: elas não aparecem na
tela. De cada lance citado entra o caminho até ele, para a tela poder mostrá-lo:
"[Nf3]" vira "[Nf3|e4,c7c5,g1f3]", contado a partir da posição antes do lance
comentado. Sem caminho ("[Nc3|]"), o lance já foi jogado e só é mostrado.
"""
import csv, json, re, sys
from importlib import import_module
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
import chess

tree = import_module("2-arvore")
lines_check = import_module("7-linhas")
neutro = import_module("neutro").neutro
OUTPUT = tree.ROOT / "src-tauri/openings"
SIDES = {"black": "pretas", "white": "brancas"}
APPROVED = tree.DATA / "textos/teste.json"       # textos aprovados pelo autor, só de pretas

# Nomes da lista do Lichess, sem o prefixo "Scandinavian Defense: ".
NAMES_PT = {
    "Scandinavian Defense": "Defesa Escandinava",
    "Main Line": "Linha principal",
    "Main Line, Leonhardt Gambit": "Gambito Leonhardt",
    "Main Line, Mieses Variation": "Variante Mieses",
    "Mieses-Kotrč Variation": "Variante Mieses-Kotrč",
    "Bronstein Variation": "Variante Bronstein",
    "Classical Variation": "Variante Clássica",
    "Gubinsky-Melts Defense": "Defesa Gubinsky-Melts",
    "Kádas Gambit": "Gambito Kádas",
    "Lasker Variation": "Variante Lasker",
    "Marshall Variation": "Variante Marshall",
    "Modern Variation": "Variante Moderna",
    "Modern Variation, Gipslis Variation": "Variante Gipslis",
    "Panov Transfer": "Transposição Panov",
    "Portuguese Gambit": "Gambito Português",
    "Portuguese Gambit, Wuss Variation": "Gambito Português",
    "Richter Variation": "Variante Richter",
    "Valencian Variation": "Variante Valenciana",
    "Valencian Variation, Ilundain Variation": "Variante Ilundain",
    "Valencian Variation, Main Line": "Variante Valenciana, linha principal",
}


def board_after(sans):
    board = chess.Board()
    for san in sans:
        board.push_san(san)
    return board


def ucis(board, sans):
    """Os lances em UCI, conferidos a partir da posição."""
    board, result = board.copy(stack=False), []
    for san in sans:
        move = board.parse_san(san)
        result.append(move.uci())
        board.push(move)
    return result


def link_moves(text, before, move, played, lines):
    """Acrescenta a cada lance citado o caminho até ele."""
    sequences = []
    for line in lines:
        sans = line.split()
        prefix = [] if sans[0] == "instead" else [before.san(move)]
        sans = [s for s in sans if s != "instead"]
        sequences.append((len(prefix), prefix + sans, ucis(before, prefix + sans)))
    current = None                                       # (sequência, posição) do último lance citado

    def find(san):
        nonlocal current
        plain = san.rstrip("+#")
        same = lambda other: other.rstrip("+#") == plain
        if current:                                      # a frase costuma seguir a mesma sequência
            index, position = current
            _, sans, moves = sequences[index]
            if position + 1 < len(sans) and same(sans[position + 1]):
                current = (index, position + 1)
                return moves[: position + 2]
        for index, (first, sans, moves) in enumerate(sequences):
            for position in range(first, len(sans)):
                if same(sans[position]):
                    current = (index, position)
                    return moves[: position + 1]
        if same(before.san(move)):
            return [move.uci()]
        if any(same(s) for s in played):
            return []
        raise ValueError(f"lance citado sem origem: [{san}]")

    return re.sub(r"\[([^\]]+)\]", lambda m: f"[{m[1]}|{','.join(find(m[1]))}]", text)


def compact(comment, before, move, played):
    """O comentário como a tela precisa dele."""
    result = {}
    for language in ("pt", "en"):
        texts = comment[language]
        result[language] = {
            field: link_moves(texts[field], before, move, played, comment.get("lines", []))
            for field in ("text", "care", "more") if texts.get(field)
        }
    for field in ("arrows", "squares", "principle", "trap"):
        if comment.get(field):
            result[field] = comment[field]
    return result


def read_comments(side):
    """(posição, lance) -> comentário. Os textos aprovados valem mais que os dos lotes."""
    files = sorted((tree.DATA / "textos/lotes").glob(f"{side}-*.json"))
    if side == "pretas":
        files.append(APPROVED)
    found = {}
    for path in files:
        for comment in json.load(open(path, encoding="utf8")):
            *played, san = comment["line"].split()
            before = board_after(played)
            move = before.parse_san(san)
            found[before.epd(), move.uci()] = compact(comment, before, move, played)
    return found


def score(evaluation):
    """Centésimos de peão, ou "#3" quando há mate. Sempre do lado das brancas."""
    return evaluation["cp"] if evaluation["mate"] is None else f"#{evaluation['mate']}"


def positions(side, comments):
    nodes = json.load(open(tree.DATA / f"arvore-{side}-1000.json", encoding="utf8"))
    result = {}
    for epd, node in nodes.items():
        white = node["turn"] == "w"
        moves = {}
        for uci, data in node["moves"].items():
            comment = comments.get((epd, uci))
            if not comment:
                if uci in node["children"]:
                    raise ValueError(f"lance com continuação e sem texto: {epd} {uci}")
                continue
            moves[uci] = {
                "score": score(data),
                "loss": round(data["loss"], 1),
                "share": [round(data["share"][band], 3) for band in ("iniciantes", "fortes")],
                **comment,
            }
        # O melhor valor serve para medir os lances que não estão no material.
        best = (max if white else min)(node["moves"].values(), key=lambda m: m["cp"])
        result[epd] = {"best": score(best), "next": node["children"], "moves": moves}
        if node["punish"]:
            result[epd]["punish"] = True
    return result


def lesson_line(text, start, table, learner, engine, comments, notes):
    """Os lances de uma linha da aula. Fora da árvore, cada um precisa de texto próprio."""
    anchor, _, detour = text.partition("|")
    sans, first = anchor.split() + detour.split(), len(anchor.split())
    board, result, seen = start.copy(stack=False), [], {}
    for index, san in enumerate(sans):
        move, epd = board.parse_san(san), board.epd()
        san, node = board.san(move), table.get(epd)
        known = node["moves"].get(move.uci()) if node else None
        in_detour = bool(detour) and index >= first
        seen[san] = seen.get(san, 0) + (1 if in_detour else 0)
        note = notes.pop(san if seen[san] < 2 else f"{san} {seen[san]}", None) if in_detour else None
        step = {"uci": move.uci()}
        if not in_detour:
            if not known or move.uci() not in node["next"]:
                raise ValueError(f"fora da árvore: {text} ({san})")
        elif note or not known:
            comment = None if note else comments.get((epd, move.uci()))
            if not note and not comment:
                raise ValueError(f"desvio sem texto: {text} ({san})")
            step |= {"pt": {"text": note[0]}, "en": {"text": note[1]}} if note else comment
            step["score"] = score(engine.evaluate(board, [move.uci()])[move.uci()])
        result.append(step)
        board.push(move)
    if notes:
        raise ValueError(f"notas sem uso em {text}: {list(notes)}")
    return result, first, board


def two(pair):
    return dict(zip(("pt", "en"), pair, strict=True))


def guided_lesson(source, main, moves, sans, start, engine):
    """A aula em seis partes: ver uma vez, fazer com ajuda, fazer sozinho."""
    boards = [start.copy(stack=False)]
    for uci in moves:
        boards.append(boards[-1].copy(stack=False))
        boards[-1].push_uci(uci)
    # Uma aula parecida com a principal só traz os textos do que muda.
    new_from = sans.index(source["from"]) if "from" in source else 0
    known = [{key: text for key, text in move.items() if key != "task"} for move in main["moves"][:new_from]]
    moves_with_texts = known + source["moves"]
    if [move["san"] for move in moves_with_texts] != sans:
        raise ValueError(f"os lances da aula guiada não são os da linha: {sans}")

    def branch(item):
        """Um caminho que sai da linha no lugar do lance `instead`."""
        ply = sans.index(item["instead"])
        line = ucis(boards[ply], item["line"].split())
        before = boards[ply].copy(stack=False)
        for uci in line[:-1]:
            before.push_uci(uci)
        return {"ply": ply, "line": line, "score": score(engine.evaluate(before, [line[-1]])[line[-1]])}

    result = {
        "goal": two(source["goal"]),
        "tasks": [{"name": two(task["name"]), "text": two(task["text"])} for task in source["tasks"]],
        # Os lances que definem a abertura também são vistos e jogados na aula.
        "start": [{field: two(move[field]) for field in ("say", "hint") if field in move} for move in source.get("start", main["start"])],
        "new_from": new_from, "watch": source.get("watch", True),
        "moves": [], "mistakes": [], "surprises": [],
        "why": {
            "ply": sans.index(source["why"]["after"]), "question": two(source["why"]["question"]),
            # Sem resposta própria, a opção é a certa.
            "options": [{"text": two(option["text"]), "reply": two(option["reply"]) if "reply" in option else None}
                        for option in source["why"]["options"]],
            "right": two(source["why"]["right"]),
        },
    }
    for move in moves_with_texts:
        entry = {"say": two(move["say"])}
        if "task" in move:
            entry["task"] = move["task"] - 1             # no roteiro as tarefas contam a partir de 1
        if "hint" in move:
            entry["hint"] = two(move["hint"])
        result["moves"].append(entry)
    for mistake in source["mistakes"]:
        marks = {field: mistake[field] for field in ("arrows", "squares") if field in mistake}
        result["mistakes"].append({**branch(mistake), "text": two(mistake["text"]), **marks})
    for surprise in source["surprises"]:
        result["surprises"].append({**branch(surprise), "question": two(surprise["question"]), "result": two(surprise["result"])})
    return result


def chapters(source, side, start, table, comments, engine):
    learner = chess.BLACK if side == "black" else chess.WHITE
    result = []
    for chapter in source["sides"][side]:
        line, _, end = lesson_line(chapter["line"], start, table, learner, engine, comments, {})
        moves = [step["uci"] for step in line]
        sans = chapter["line"].split()
        asks = {}
        for san, question in chapter["asks"].items():
            ply = sans.index(san)
            if board_after(source["start"].split() + sans[:ply]).turn != learner:
                raise ValueError(f"pergunta em lance do adversário: {chapter['id']} {san}")
            asks[ply] = question
        detours = []
        for detour in chapter["detours"]:
            steps, first, _ = lesson_line(detour["line"], start, table, learner, engine, comments, dict(detour.get("notes", {})))
            if [s["uci"] for s in steps[:first]] != moves[:first] or steps[first]["uci"] == moves[first]:
                raise ValueError(f"o desvio não sai da linha: {detour['line']}")
            detours.append({"ply": first, "steps": steps[first:]})
        result.append({
            "id": chapter["id"], "name": two(chapter["name"]), "moves": moves,
            "intro": [two(p) for p in chapter["intro"]],
            "asks": [{"ply": ply, **two(q)} for ply, q in sorted(asks.items())],
            "detours": detours,
            "ideas": [two(p) for p in chapter["ideas"]],
            "setup": two(chapter["setup"]), "plan": two(chapter["plan"]),
        })
        if "guided" in chapter:
            result[-1]["guided"] = guided_lesson(chapter["guided"], source["sides"][side][0]["guided"], moves, sans, start, engine)
        print(f"  {side} {chapter['id']}: {len(moves)} lances, {len(asks)} perguntas, {len(detours)} desvios, fim {end.board_fen()}")
    # A trilha vem primeiro; o resto aparece no app como "Mais variações".
    return sorted(result, key=lambda chapter: "guided" not in chapter)


def names(tables):
    known = {epd for table in tables for epd in table}
    result = {}
    for letter in "abcde":
        for row in csv.DictReader(open(tree.DATA / f"{letter}.tsv", encoding="utf8"), delimiter="\t"):
            if not row["name"].startswith("Scandinavian Defense"):
                continue
            epd = board_after(w for w in row["pgn"].split() if not w[0].isdigit()).epd()
            if epd in known:
                name = row["name"].removeprefix("Scandinavian Defense: ")
                result[epd] = {"pt": NAMES_PT[name], "en": name}
    return result


def main():
    source = json.load(open(Path(__file__).parent / "aulas/escandinava.json", encoding="utf8"))
    start = board_after(source["start"].split())
    engine = lines_check.LineEngine()
    sides = {}
    for side, data_name in SIDES.items():
        comments = read_comments(data_name)
        table = positions(data_name, comments)
        sides[side] = neutro({"chapters": chapters(source, side, start, table, comments, engine), "positions": table})
        print(side, len(table), "posições,", sum(len(p["moves"]) for p in table.values()), "comentários")
    dump = lambda value: json.dumps(value, ensure_ascii=False, separators=(",", ":"))
    # Uma posição por linha: o arquivo continua pequeno e o git mostra o que mudou.
    parts = []
    for side, data in sides.items():
        rows = ",\n".join(f"{dump(epd)}:{dump(node)}" for epd, node in data["positions"].items())
        lessons = ",\n".join(map(dump, data["chapters"]))
        parts.append(f'"{side}":{{"chapters":[\n{lessons}\n],"positions":{{\n{rows}\n}}}}')
    head = {"id": source["id"], "name": dict(zip(("pt", "en"), source["name"])), "start": ucis(chess.Board(), source["start"].split()),
            "names": names([d["positions"] for d in sides.values()])}
    text = dump(head)[:-1] + ',\n"sides":{' + ",\n".join(parts) + "}}\n"
    json.loads(text)
    OUTPUT.mkdir(exist_ok=True)
    (OUTPUT / f"{source['id']}.json").write_text(text, encoding="utf8", newline="\n")
    print(f"{len(text.encode()) / 1e6:.1f} MB")
    if engine.process:
        engine.process.quit()


if __name__ == "__main__":
    main()
