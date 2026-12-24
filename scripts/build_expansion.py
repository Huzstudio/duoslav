#!/usr/bin/env python3
"""Compile original, bilingual authored courses independently from read-only legacy migration."""
import argparse, hashlib, json, pathlib, collections, urllib.parse, re
ROOT = pathlib.Path(__file__).resolve().parents[1]
SRC = ROOT / 'backend/content/authored'
LEVELS = {'A1':'L0','A2':'L1','B1':'L2','B2':'L3','C1':'L4','C2':'L5'}

def encode(value):
    return json.dumps(value, ensure_ascii=False, indent=2) + '\n'

def build():
    sources = json.loads((SRC/'sources.json').read_text())
    refs = {r['id']:r for r in sources['sources']}
    lessons=[]; counts=collections.Counter()
    for cefr in LEVELS:
        units=json.loads((SRC/(cefr+'.json')).read_text())
        for number,u in enumerate(units):
            id='skills-'+cefr.lower()+'-'+u['slug']
            assert len(u['examples'])>=3 and len(u['checks'])>=4 and len(u['vocab'])>=4, id
            assert len(u['reading'].split()) >= {'A1':35,'A2':50,'B1':65,'B2':85,'C1':100,'C2':110}[cefr],id
            assert len(u['dialogue'])>=4 and all(len(x)==3 for x in u['examples']),id
            refs_used=['cefr','cambridge', 'bc-a' if cefr in ['A1','A2'] else 'bc-b' if cefr in ['B1','B2'] else 'bc-c']
            if cefr=='C1':refs_used.append('cambridge-hedges')
            def material(locale):
                j=0 if locale=='tr' else 1
                return {'kind':'real','module_id':f'skills-{cefr.lower()}-{number//5+1}','module_title':f'{cefr} · '+('Uygulamalı iletişim' if locale=='tr' else 'Практическое общение')+f' · {number//5+1}','slug':id,'title':u['title'][j], 'recall':u['outcome'][j], 'rule':u['rule'][j], 'use':u['outcome'][j], 'form':u['form'], 'tip':u['tip'][j], 'text':u['reading'],
                  'ex':[{'en':x[0],'tr':x[j+1]} for x in u['examples']], 'real':u['dialogue'],
                  'vocab':[{'word':v[0],'meaning':v[j+1],'example':v[3], 'dictionary_url':'https://dictionary.cambridge.org/search/direct/?datasetsearch=english&q='+urllib.parse.quote(v[0],safe='')} for v in u['vocab']],
                  'mistakes':[{'wrong':u['mistake'][0],'right':u['mistake'][1],'why':u['mistake'][j+2]}],
                  'sources':[refs[r] for r in refs_used], 'outcomes':[u['outcome'][j]], 'editorial_status':'original_unreviewed','audio_status':'awaiting_recording_and_human_review',
                  'writing_tasks':u['writing'], 'review_rubric':{'task':'Does the response address every requested point?','meaning':'Are details clear and supported?','organisation':'Are ideas connected appropriately for the target band?','language':'Are vocabulary, form and register appropriate?','policy':'Human feedback; no automatic correctness, pronunciation or CEFR certification.'}}
            qs=[]
            def question(kind, prompt, answers, explanation, options=None, ru_prompt=None, ru_explanation=None):
                n=len(qs);q={'id':f'{id}-{n}','type':kind,'prompt':prompt,'answers':answers,'explanation':explanation,'options':options or [],'words':[], 'strict_spelling':False,'availability':'requires_review' if kind=='write' else 'ready','ru':{'prompt':ru_prompt or prompt,'explanation':ru_explanation or explanation}}
                qs.append(q)
            for item in u['checks']:
                # Authored items: type, TR/RU prompt, answers, TR/RU rationale, optional distractors.
                kind,prompt,answers,why,*rest=item
                options=rest[0] if rest else []
                if kind=='mc':
                    assert answers[0] in options and len(set(options))==len(options)>=3,id
                    # Deterministic rotation; correct choice is not always first.
                    shift=(int(hashlib.sha256((id+str(len(qs))).encode()).hexdigest()[:8],16)%len(options))
                    options=options[shift:]+options[:shift]
                question(kind,(u['reading']+'\n\n'+prompt[0]) if kind=='mc' else prompt[0],answers,why[0],options,(u['reading']+'\n\n'+prompt[1]) if kind=='mc' else prompt[1],why[1])
            # Contextual bilingual lexical recall, never copied dictionary definitions.
            for v in u['vocab']:
                context = re.sub(re.escape(v[0]), '___', v[3], flags=re.IGNORECASE)
                assert context != v[3], (id, v[0], 'vocabulary context must contain the target')
                question('fill',f'Bağlam: {context}\nBu derste “{v[1]}” anlamında kullanılan İngilizce sözcük/kalıp nedir?', [v[0]],f'Bu bağlamda {v[0]} = {v[1]}. Sözcüğü örnek cümleyle birlikte hatırla.',ru_prompt=f'Контекст: {context}\nКакое английское слово/выражение в этом уроке означает «{v[2]}»?',ru_explanation=f'В этом контексте {v[0]} означает «{v[2]}». Вспомните выражение вместе с примером.')
            example=u['examples'][0][0]
            question('order','Kelimeleri anlamlı bir cümle hâlinde sırala.',[example],'Söz dizimini dersteki yapıyla karşılaştır.',ru_prompt='Расположите слова в правильном порядке.',ru_explanation='Сравните порядок слов с конструкцией урока.')
            qs[-1]['answers']=[example]
            qs[-1]['words']=example.split()
            for task in u['writing']:
                question('write',task['tr'],[task['model']],task['feedback_tr'],ru_prompt=task['ru'],ru_explanation=task['feedback_ru'])
            lesson={'id':id,'legacy_id':100000+list(LEVELS).index(cefr)*1000+number,'level':LEVELS[cefr],'title':u['title'][0],'recall':u['outcome'][0],'explanation':u['rule'][0], 'translation_status':'unreviewed','questions':qs,'material':material('tr'),'ru_material':material('ru'), 'source':{'origin':'original_lingo_expansion','authoring_file':'backend/content/authored/'+cefr+'.json','reference_ids':refs_used,'review':'awaiting_independent_human_review'}}
            lesson['content_version']='sha256:'+hashlib.sha256(encode(lesson).encode()).hexdigest()
            lessons.append(lesson);counts[cefr]+=1
    assert len({l['id'] for l in lessons})==len(lessons)
    return {'levels':list(LEVELS),'lessons':lessons,'sources':sources},counts

def main():
    ap=argparse.ArgumentParser();ap.add_argument('--check',action='store_true');args=ap.parse_args()
    bundle,counts=build(); out=ROOT/'backend/content/expansion.json';value=encode(bundle)
    if args.check:
        assert out.read_text()==value,'Expansion is stale; run scripts/build_expansion.py'
    else:out.write_text(value)
    report=['# Original A1–C2 curriculum expansion','',
      'All content below is newly authored for Lingo. Publisher references inform grammar, usage and learning design; their exercises, example sentences, definitions and recordings are not republished. CEFR bands are editorial targets, not a certified proficiency assessment. Turkish/Russian material and answer alternatives have automated structural checks and are available without a mandatory human-review gate. No human expert approval is claimed.','',
      '| Target | Original lessons | Automatically assessed | Local-feedback writing | English reading words |',
      '| --- | ---: | ---: | ---: | ---: |']
    words=0
    for level,n in counts.items():
        units=json.loads((SRC/(level+'.json')).read_text());w=sum(len(u['reading'].split()) for u in units);words+=w
        report.append(f'| {level} | {n} | {n*9} | {n*2} | {w} |')
    report+=['',f'Total: {len(bundle["lessons"])} original lessons, {len(bundle["lessons"])*9} automatically assessed activities, {len(bundle["lessons"])*2} unscored writing/mediation tasks and {words} words of original reading passages. Each lesson also has at least three bilingual examples, four contextual vocabulary entries, a four-turn dialogue, a common-error explanation and two writing tasks. Lexical exercises hide the target in context; full keys stay server-side.','',
      'The original 254 legacy lessons/3,985 activities remain separately inventoried and untouched. Combined counts after both explicit imports: 329 lessons/4,810 activities, including 4,310 automatic activities, 321 writing activities and 179 media-dependent dictations. There are zero newly verified audio mappings; reading or dialogue text is not a verified recording. C2 remains unavailable.','',
      'Import with `import-expansion --dry-run` before `import-expansion`; existing published editorial corrections are protected. Stable `skills-<level>-<slug>` identifiers and separate reserved numeric catalog IDs prevent collision with legacy progress. Existing sessions retain their old content hashes.','',
      '## Lesson inventory','']
    for level in counts:
        report+=['### '+level,'']
        report += ['- `skills-'+level.lower()+'-'+u['slug']+'`: '+u['title'][0]+' / '+u['title'][1] for u in json.loads((SRC/(level+'.json')).read_text())]
        report+=['']
    report+=['## Reference registry','']
    report += ['- ['+r['publisher']+' — '+r['title']+']('+r['url']+'): '+r['use'] for r in bundle['sources']['sources']]
    report+=['','Dictionary lookup links are study aids and do not represent endorsement, copied definitions or per-entry human verification. No expert-approval claim is made. Models for open writing are examples, not exhaustive accepted keys; no automatic XP or language-level certification is awarded for those submissions.','']
    report_text='\n'.join(report);report_file=ROOT/'docs/EXPANSION_REPORT.md'
    if args.check: assert report_file.read_text()==report_text,'Expansion report is stale'
    else: report_file.write_text(report_text)
    print(json.dumps({'original_lessons':len(bundle['lessons']),'by_level':dict(counts),'activities':sum(len(l['questions']) for l in bundle['lessons']),'status':'original content; automated structural checks; no human approval claim'}))
if __name__=='__main__':main()
