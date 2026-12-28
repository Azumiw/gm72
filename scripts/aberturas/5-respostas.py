"""Acrescenta a cada lance do adversário a resposta que o Coach ensina (our_reply) e aponta textos que recomendam outra."""
import json,os,re,sys,chess;from pathlib import Path
os.chdir(Path(__file__).resolve().parents[2]/"dados-aberturas")
T={s:json.load(open(f'arvore-{s}-1000.json',encoding='utf8')) for s in('pretas','brancas')};bad=0
for f in sorted(Path('lotes').glob('*.json')):
    L=json.load(open(f,encoding='utf8'));t=T[f.stem.split('-')[0]];R={}
    for x in L:
        b=chess.Board();[b.push_san(m) for m in x['line'].split()];n=t.get(b.epd())
        x['our_reply']=[b.san(chess.Move.from_uci(u)) for u in n['children']] if x['mover']=='opponent' and n else [];R[x['line']]=(b,x['our_reply'])
    f.write_text(json.dumps(L,ensure_ascii=False,indent=0),encoding='utf8')
    o=Path('textos/lotes')/f.name
    if o.exists():
        for c in json.load(open(o,encoding='utf8')):
            b,r=R[c['line']];q=[]
            for m in re.findall(r'\[([^\]]+)\]',c['pt']['text']+(c['pt'].get('care') or '')):
                try:b.parse_san(m);q.append(m)
                except ValueError:pass
            if r and q and not set(q)&set(r): bad+=1;print(f.stem,c['line'],'recomenda',q,'ensinamos',r)
print('conflitos',bad)
