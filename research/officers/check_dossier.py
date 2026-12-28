"""檢查考據檔並自動填 layer／sources。用法：python3 research/officers/check_dossier.py [檔案…]，不給檔案就檢查全部。

引文逐字比對 research/sources/ 的史書原文（只比漢字）。有任何問題就 exit 1。
"""
import collections,functools,json,pathlib,re,sys
HERE=pathlib.Path(__file__).resolve().parent; W=HERE.parent/'sources'; REPO=HERE.parents[1]/'data'
HX=r'[^\u3400-\u9fff\U00020000-\U0003ffff]'
DEF={'武將':[60,62,45,35,50],'統帥型文臣':[60,35,62,58,50],'文臣':[30,25,62,58,50],'其他':[10,15,55,35,50]}
AB=['lea','war','int','pol','cha']; NOTE={'sgz':'裴注','hhs':'李賢注','js':'正文'}
SK={s['id'] for s in json.load(open(REPO/'rules/skills.json'))['officer_skills']}
FO={s['id'] for s in json.load(open(REPO/'rules/formations.json'))['formations']}
CI={s['id'] for s in json.load(open(REPO/'world/cities.json'))['cities']} if 'cities' in json.load(open(REPO/'world/cities.json')) else set()
@functools.cache
def src(b,v):
    p=W/str(b)/f'{v}.txt'
    if not p.exists(): return None
    t=p.read_text(); han=[];dep=[];d=0;i=0
    while i<len(t):
        if t.startswith('〔注：',i): d+=1;i+=3;continue
        c=t[i]
        if c=='〔': d+=1
        elif c=='〕': d=max(0,d-1)
        elif not re.match(HX,c): han.append(c);dep.append(d)
        i+=1
    return ''.join(han),dep
def main(f):
    mode='b' if re.match('dossier_[bw]',f.name) else 'sa'  # B 級是精簡版，欄位較少
    old=f.read_text(); D=json.loads(old); E=[]; n=0
    for p in D['officers']:
        nm=p.get('name_zh'); e=lambda w:E.append(f'{nm}: {w}')
        def fix(o,at):
            nonlocal n
            if isinstance(o,dict):
                if 'quote' in o:
                    if o.get('book')=='folk':
                        n+=1; o['layer']=o.get('layer_override') or '民間傳說'
                        if p.get('gender')=='M': e(f'{at} 民間傳說只用在女性')
                        if o['layer'] not in('民間傳說','其他古籍','演義'): e(f'{at} folk 引文的 layer 不對')
                        if not all(o.get(k) for k in('work','era','url')): e(f'{at} 民間傳說引文缺 work／era／url')
                        if len(re.sub(HX,'',str(o['quote'])))<4: e(f'{at} 引文少於 4 字')
                        return
                    n+=1; q=re.sub(HX,'',str(o['quote']).replace('〔注：','')); s=src(o.get('book'),o.get('vol'))
                    if s is None: return e(f'{at} 沒有這一卷 {o.get("book")}/{o.get("vol")}')
                    if len(q)<4: return e(f'{at} 引文少於 4 字')
                    i=s[0].find(q)
                    if i<0: return e(f'{at} 原文找不到：{o["quote"]}')
                    if len({d>0 for d in s[1][i:i+len(q)]})>1: e(f'{at} 引文橫跨正文與注，要拆開：{o["quote"]}')
                    if o.get('layer_override') not in(None,{'sgz':'裴注','hhs':'李賢注'}.get(o['book'])): e(f'{at} layer_override 不對')
                    o['layer']=o.get('layer_override') or ('演義' if o['book']=='yy' else NOTE[o['book']] if s[1][i] else '正文')
                else:
                    for k,v in o.items(): fix(v,f'{at}/{k}')
            elif isinstance(o,list):
                for i,v in enumerate(o): fix(v,f'{at}/{i}')
        fix(p,'')
        kind=lambda cs:{'傳說' if c.get('layer')=='民間傳說' else '其他' if c.get('layer')=='其他古籍' else '演義' if c.get('layer')=='演義' else '正史' if c.get('layer')=='正文' else '注' for c in cs}
        need=['rid','id','name_zh','courtesy_zh','gender','birth','death','native_place','historicity','factions','events','appearance','art_brief','abilities','skills','formations','uncertain']+(['other_names','personality','romance_differences'] if mode=='sa' else [])
        miss=[k for k in need if k not in p]
        if miss: e(f'缺欄位 {miss}'); continue
        if p['gender'] not in('M','F'): e('gender 要 M 或 F')
        if not re.fullmatch('[a-z][a-z0-9_]*',p['id']): e('id 要 snake_case')
        for k in('birth','death'):
            b=p[k]
            if b.get('basis') not in('記載','推算','不詳'): e(f'{k}.basis 不對')
            if b.get('year') is None and b.get('basis')=='記載': e(f'{k} 標記載卻沒有年份')
            if b.get('year') is not None and not b.get('cites'): e(f'{k} 有年份卻沒有引文')
        if isinstance(p['birth'].get('year'),int) and isinstance(p['death'].get('year'),int) and not 0<p['death']['year']-p['birth']['year']<105: e('生卒年相差不合理')
        if p['native_place'].get('city_id') not in CI|{None}: e('city_id 不存在')
        if p['native_place'].get('city_id') and not p['native_place'].get('cites'): e('籍貫沒有引文')
        for k in('events','appearance'):
            for x in p[k]:
                if not x.get('cites'): e(f'{k} 沒有引文：{x.get("what_zh")}'); continue
                x['sources']=sorted({c.get('layer','?').replace('正文','正史') for c in x['cites']})
        if not p['events']: e('沒有事蹟')
        if p['gender']=='F' and not p.get('name_source'): e('女性要填 name_source')
        for k in('recorded_zh','inferred_zh','weapon_zh','avoid_zh','age_stages'):
            if k not in p['art_brief']: e(f'art_brief 缺 {k}')
        if set(p['art_brief'].get('age_stages',[]))-{'youth','prime','elder'}: e('age_stages 不對')
        for i,k in enumerate(AB):
            a=p['abilities'].get(k)
            if not a: e(f'缺能力 {k}'); continue
            if not(1<=a['low']<a['high']<=100 and 4<=a['high']-a['low']<=10): e(f'{k} 區間不對')
            lo,hi,L=a['low'],a['high'],a.get('looks')
            if L:
                b=L.get('base',[0,0]); g={'絕色':15,'貌美':5}.get(L.get('grade'))
                if k!='cha' or g is None: e(f'{k} looks 只能用在魅力，等級要是絕色或貌美')
                elif L.get('bonus')!=min(g,max(0,96-b[1])) or [lo,hi]!=[x+L['bonus'] for x in b]: e(f'{k} 外貌加分算錯')
                if not L.get('cites'): e(f'{k} looks 沒有引文')
                lo,hi=b
            ev,ks=a.get('evidence'),kind(a.get('cites',[]))
            if ev=='不足':
                r=DEF.get(a.get('default_role'))
                if not r: e(f'{k} 不足要填 default_role')
                elif (lo,hi)!=(r[i],r[i]+8): e(f'{k} 不足要用預設 {r[i]}–{r[i]+8}')
            elif ev=='正史':
                if not ks&{'正史','注'}: e(f'{k} 標正史卻沒有史書引文')
            elif ev=='演義':
                if ks!={'演義'}: e(f'{k} 標演義但引文不全是演義')
            elif ev=='民間傳說':
                if '傳說' not in ks: e(f'{k} 標民間傳說卻沒有傳說引文')
            else: e(f'{k} evidence 不對')
        if len(p['skills'])>(6 if mode=='sa' else 3): e('特技太多')
        for s in p['skills']:
            if s.get('skill_id') not in SK: e(f'特技不存在 {s.get("skill_id")}')
            if not s.get('cites'): e(f'特技沒有引文 {s.get("skill_id")}')
        for s in p['formations']:
            if s.get('formation_id') not in FO: e(f'陣型不存在 {s.get("formation_id")}')
    for k in('rid','id'):
        L=[p.get(k) for p in D['officers']]
        if len(set(L))!=len(L): E.append(f'{k} 重複')
    new=json.dumps(D,ensure_ascii=False,indent=1)
    if new!=old: f.write_text(new)
    for x in E: print(x)
    print(f'{f.name}：{len(D["officers"])} 人，引文 {n} 條，問題 {len(E)} 個'); return len(E),D['officers']
if __name__=='__main__':
    if not W.is_dir(): sys.exit(f'找不到史書原文 {W}，無法比對引文')
    fs=[pathlib.Path(x) for x in sys.argv[1:]] or [HERE/'batch1.json']+sorted(HERE.glob('dossier_*.json'))
    R=[main(f) for f in fs]; bad=sum(b for b,_ in R); P=[p for _,o in R for p in o]
    roster={o['rid']:o for o in json.load(open(HERE/'master_roster.json'))['officers']}
    for p in P:
        m=roster.get(p.get('rid'),{})
        if (m.get('name_zh'),m.get('gender'))!=(p.get('name_zh'),p.get('gender')): bad+=1; print(f'{p.get("name_zh")}: rid、姓名、性別和總名冊對不上')
    for k in('rid','id'):
        for v,c in collections.Counter(p.get(k) for p in P).items():
            if c>1: bad+=1; print(f'{k} 跨檔重複：{v}')
    if not sys.argv[1:]:
        for r in roster.keys()-{p.get('rid') for p in P}:
            if roster[r]['tier'] in 'SAB': bad+=1; print(f'{roster[r]["name_zh"]}: S、A、B 級卻沒有考據')
    print(f'共 {len(fs)} 檔、{len(P)} 人，問題 {bad} 個'); sys.exit(bad>0)
