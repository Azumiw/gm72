"""Troca "o que praticamos" por "o da aula".

Os comentários também aparecem no Coach, antes de a pessoa treinar qualquer
coisa. "Praticamos" ali não faz sentido; "da aula" vale nos dois lugares.
"""
import re

_V = r'(?:praticamos|treinamos|ensinamos|estudamos|estamos treinando|estamos praticando)'
_W = r'(?:practice|train|teach|study|are practicing|are training)'
_REGRAS = {
    'pt': [
        # "tão bom quanto o do treino, só não é o que praticamos" ficaria se contradizendo.
        (rf'\bo do treino, só não é o que {_V}\b', 'o da aula, só não é o mesmo'),
        (r'\bo nosso treino comece\b', 'a aula comece'),
        (r'\bO treino( aqui)? é\b', r'O lance da aula\1 é'),
        (r'\b([Dd])o (?:nosso )?treino\b', r'\1a aula'),
        (r'\b([Nn])o (?:nosso )?treino\b', r'\1a aula'),
        (r'\b([Aa]) gente (só )?treina\b', r'\1 aula \2joga'),
        (r'\b([Aa]) gente treine\b', r'\1 aula jogue'),
        (r'\b([Ee]scolhemos .{0,20}?)para praticar\b', r'\1para a aula'),
        (rf'\bnão ([oa]) {_V}\b', r'a aula não \1 joga'),
        (rf'\b(lance|plano|movimento|captura|recuo|caminho|resposta|ideia|linha|jogada|casa|escolha|montagem|ordem|desenvolvimento)(s?) que (?:nós |a gente )?{_V}\b', r'\1\2 da aula'),
        (rf'\b([Oo]|[Aa]o|[Dd]o|[Àà]|[Aa]|[Dd]a) que (?:nós |a gente )?{_V}\b', r'\1 da aula'),
        (rf'\b(?:Nós |A gente ){_V}\b', 'A aula joga'),
        (rf'\b(?:nós |a gente )?{_V}\b', 'a aula joga'),
        (r'\b(?:Praticamos|Treinamos|Ensinamos)\b', 'A aula joga'),
        # Joga-se um lance; diante de um verbo ("rocar primeiro"), a aula prefere.
        (r'\b([Aa]) aula joga (?=\w+[aei]r\b)', r'\1 aula prefere '),
        (r'\bcomo a aula joga\b', 'como na aula'),
        (r'\bsó a aula joga outra ordem\b', 'a aula só segue outra ordem'),
    ],
    'en': [
        (rf'\bour training move, (just|only) not the one we {_W}\b', r'the lesson move, \1 not the same one'),
        (r'\bIn (?:our training|our practice|training)\b', 'In the lesson'),
        (r'\bIn practice(?= we |, the knight comes)', 'In the lesson'),
        (r'\bour (?:training|practice) (move|line)\b', r'the lesson \1'),
        (r'\bOur (?:training|practice) (move|line)\b', r'The lesson \1'),
        (r'\b(chose .{0,20}?)to practice\b', r'\1for the lesson'),
        (r'\bwe (first|just|simply) practice\b', r'the lesson \1 plays'),
        (r'\bWe (first|just|simply) practice\b', r'The lesson \1 plays'),
        (rf"\bwe (?:just )?(?:don't|do not) {_W} (it|this)\b", r'the lesson does not play \1'),
        (rf"\bWe (?:just )?(?:don't|do not) {_W} (it|this)\b", r'The lesson does not play \1'),
        (rf'\b(one|move) we {_W} first\b', r'\1 the lesson plays first'),
        (rf'\b(one|move|plan|idea|line|choice|capture|retreat|square|reply|response|way|option|setup|order)(s?)(?: that)? we {_W}\b', r'\1\2 in the lesson'),
        (rf'\bwhat we {_W}\b', 'the lesson move'),
        (rf'\bWe {_W}\b', 'The lesson plays'),
        (rf'\bwe {_W}\b', 'the lesson plays'),
        (r'\b([Tt])he lesson plays (?=\w+ing\b)', r'\1he lesson prefers '),
        (r'\bas the lesson plays\b', 'as in the lesson'),
    ],
}


def neutro(valor, idioma=None):
    """Troca em todos os textos de um pedaço do material, por mais fundo que estejam."""
    if isinstance(valor, dict):
        return {chave: neutro(item, chave if chave in _REGRAS else idioma) for chave, item in valor.items()}
    if isinstance(valor, list):
        return [neutro(item, idioma) for item in valor]
    if isinstance(valor, str) and idioma:
        for procurado, novo in _REGRAS[idioma]:
            valor = re.sub(procurado, novo, valor)
    return valor
