"""Confere os comentários escritos: lances, fatos e palavras que exigem prova.

Uso: python scripts/aberturas/conferir.py <lote.json> [...]

Cada comentário tem:
  "line"    lances em SAN até o lance comentado, inclusive ("e4 d5 exd5")
  "pt"/"en" {"text": o que faz e por que importa, "care": o que cuidar, "more": "explica melhor"}
  "facts"   afirmações testáveis (veja FACTS)
  "lines"   sequências citadas, jogadas depois do lance (ou antes dele, com "instead ")
  "arrows", "squares"  destaques no tabuleiro

Lances no texto vão entre colchetes, sempre em inglês: "[Nf3]". O app traduz a sigla.
"""
import json, re, sqlite3, sys
from pathlib import Path
import chess

sys.path.insert(0, str(Path(__file__).parent))
from importlib import import_module
tree = import_module("2-arvore")
VALUE = tree.PIECES
SAN = r"(?:[KQRBN][a-h]?[1-8]?x?[a-h][1-8](?:=[QRBN])?|[a-h]x[a-h][1-8]|O-O(?:-O)?)[+#]?"

# Palavras que só podem aparecer com o fato correspondente.
NEEDS = [
    (r"xeque-mate|checkmate", ("mate",)),
    (r"\bxeque\b(?!-mate)|\bcheck\b", ("check", "mate")),
    (r"cravad|crava |\bpin(?:s|ned|ning)?\b", ("pinned",)),
    (r"sem defesa|desprotegid|indefes|undefended|unprotected", ("undefended",)),
    (r"\bataca|\battack(?:s|ing|ed)?\b", ("attacks",)),
    (r"\bdefende|\bprotege|\bdefend(?:s|ed|ing)?\b|\bprotect(?:s|ed|ing)?\b", ("defends", "castle")),
    (r"perd\w+ (?:a dama|uma torre|um cavalo|um bispo|uma peça)|(?:loses?|lost) (?:the queen|a rook|a knight|a bishop|a piece)", ("wins", "loses")),
    (r"de graça|for free", ("wins", "loses")),
]


def play(board, sans):
    boards = [board.copy(stack=False)]
    for san in sans:
        board = boards[-1].copy(stack=False)
        board.push_san(san)
        boards.append(board)
    return boards


def fact_holds(fact, before, after, move, lines, evals):
    words = fact.split()
    board = after
    if words[0].startswith("line"):                      # "line0@2 attacks b5 c6": depois do 2º lance da linha 0
        index, ply = words[0][4:].split("@")
        board = lines[int(index)][int(ply)]
        words = words[1:]
    elif words[0] == "before":
        board, words = before, words[1:]
    name, args = words[0], words[1:]
    squares = [chess.parse_square(a) for a in args if re.fullmatch(r"[a-h][1-8]", a)]
    if name == "attacks":                                 # peça de A ataca uma peça inimiga em B
        a, b = map(board.piece_at, squares)
        return bool(a and b and a.color != b.color and squares[1] in board.attacks(squares[0]))
    if name == "defends":                                 # peça de A defende uma peça amiga em B
        a, b = map(board.piece_at, squares)
        return bool(a and b and a.color == b.color and squares[1] in board.attacks(squares[0]))
    if name == "controls":                                # peça de A alcança a casa B
        return bool(board.piece_at(squares[0])) and squares[1] in board.attacks(squares[0])
    if name == "undefended":
        piece = board.piece_at(squares[0])
        return bool(piece) and not board.attackers(piece.color, squares[0])
    if name == "pinned":
        piece = board.piece_at(squares[0])
        return bool(piece) and board.is_pinned(piece.color, squares[0])
    if name == "can":                                     # o lance é possível agora
        return bool(board.parse_san(args[0]))
    if name == "cannot":
        try:
            return not board.parse_san(args[0])
        except ValueError:
            return True
    if name == "capture":
        return before.is_capture(move)
    if name == "check":
        return board.is_check()
    if name == "mate":
        return board.is_checkmate()
    if name == "castle":
        return before.is_castling(move)
    if name in ("wins", "loses"):                         # "wins 0 3": quem fez o lance ganha 3 pontos na linha 0
        final = lines[int(args[0])][-1]
        delta = tree.material(final, before.turn) - tree.material(before, before.turn)
        return delta >= int(args[1]) if name == "wins" else -delta >= int(args[1])
    if name == "loss":                                    # "loss < 3": perda de chance de vitória do lance
        loss = tree.judge(evals, before.turn)[move.uci()]
        return loss < float(args[1]) if args[0] == "<" else loss > float(args[1])
    raise ValueError(f"fato desconhecido: {fact}")


def check(comment, engine):
    problems = []
    *path, san = comment["line"].split()
    before = play(chess.Board(), path)[-1]
    move = before.parse_san(san)
    after = play(before, [san])[-1]
    lines, allowed = [], {before.san(move)}
    for text in comment.get("lines", []):
        instead = text.startswith("instead ")
        sans = text.replace("instead ", "").split()
        try:
            boards = play(before if instead else after, sans)
        except ValueError as error:
            problems.append(f"linha impossível: {text} ({error})")
            continue
        lines.append(boards)
        allowed |= {boards[i].san(boards[i].parse_san(s)) for i, s in enumerate(sans)}
    replay = chess.Board()
    for played in path:
        allowed.add(replay.san(replay.parse_san(played)))
        replay.push_san(played)
    evals = engine.known(before.epd())
    if move.uci() not in evals:
        problems.append("lance sem avaliação do Stockfish")
    names = set()
    for fact in comment.get("facts", []):
        try:
            if not fact_holds(fact, before, after, move, lines, evals):
                problems.append(f"fato falso: {fact}")
        except Exception as error:
            problems.append(f"fato inválido: {fact} ({error})")
        names |= set(fact.split())
    for arrow in comment.get("arrows", []):
        if not re.fullmatch(r"[a-h][1-8][a-h][1-8]", arrow):
            problems.append(f"seta inválida: {arrow}")
    for language in ("pt", "en"):
        texts = comment.get(language) or {}
        if not texts.get("text"):
            problems.append(f"falta o texto em {language}")
        full = " ".join(filter(None, [texts.get("text"), texts.get("care"), texts.get("more")]))
        for quoted in re.findall(r"\[([^\]]+)\]", full):
            if quoted not in allowed:
                problems.append(f"{language}: lance citado fora das linhas: [{quoted}]")
        plain = re.sub(r"\[[^\]]+\]", "", full)
        if loose := re.findall(rf"\b{SAN}", plain):
            problems.append(f"{language}: lance fora de colchetes: {loose}")
        if "—" in full or "–" in full:
            problems.append(f"{language}: travessão")
        for pattern, facts in NEEDS:
            if re.search(pattern, plain, re.I) and not names & set(facts):
                problems.append(f"{language}: '{re.search(pattern, plain, re.I).group()}' precisa de um destes fatos: {', '.join(facts)}")
        words = len(f"{texts.get('text', '')} {texts.get('care', '')}".split())
        if words > 75:
            problems.append(f"{language}: texto com {words} palavras (máximo 75)")
        if words < 25:
            problems.append(f"{language}: texto com {words} palavras (mínimo 25)")
    for field in ("care", "more"):
        if bool((comment.get("pt") or {}).get(field)) != bool((comment.get("en") or {}).get(field)):
            problems.append(f"'{field}' só em um idioma")
    return problems


if __name__ == "__main__":
    engine, total, bad = tree.Engine(), 0, 0
    for name in sys.argv[1:]:
        for comment in json.load(open(name, encoding="utf8")):
            total += 1
            try:
                problems = check(comment, engine)
            except Exception as error:
                problems = [f"não deu para ler: {error!r}"]
            if problems:
                bad += 1
                print(comment.get("line"), *("\n   - " + p for p in problems), sep="")
    print(f"{total} comentários, {bad} com problema")
    sys.exit(bool(bad))
