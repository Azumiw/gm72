"""Cada lote escrito tem os mesmos lances, na mesma ordem, do lote pedido? Há textos repetidos?"""
import json,glob,os;from pathlib import Path;os.chdir(Path(__file__).resolve().parents[2]/"dados-aberturas")
from collections import defaultdict
seen=defaultdict(list);n=bad=0
for f in sorted(glob.glob('textos/lotes/*.json')):
    b=os.path.basename(f);w=json.load(open(f,encoding='utf8'));q=json.load(open('lotes/'+b,encoding='utf8'));n+=len(w)
    if [c['line'] for c in w]!=[c['line'] for c in q]: bad+=1;print('LANCES DIFERENTES',b,len(w),len(q))
    for c in w:
        if set(c)-{'line','pt','en','facts','lines','arrows','squares','principle','trap'}: print('campo estranho',b,c['line'],set(c))
        for k in ('text','care','more'):
            if bool(c['pt'].get(k))!=bool(c['en'].get(k)): print('só em um idioma:',k,b,c['line'])
        seen[c['pt']['text']].append(b+' '+c['line'])
for t,k in seen.items():
    if len(k)>1: print('repetido',k)
print(n,'comentários; lotes com lances diferentes:',bad)
