#!/usr/bin/env python3
"""Compile source-bound, authored C2 teaching translations without altering legacy entries."""
import hashlib,json
from pathlib import Path
root=Path(__file__).resolve().parents[1]
path=root/'backend/content/study-translations.json';data=json.loads(path.read_text())
for unit in json.loads((root/'backend/content/authored/C2.json').read_text()):
    lesson='skills-c2-'+unit['slug']
    sources=[('reading',0,unit['reading'],unit['reading_tr'],unit['reading_ru'])]
    sources += [('dialogue',i,en,unit['dialogue_tr'][i],unit['dialogue_ru'][i]) for i,en in enumerate(unit['dialogue'])]
    sources += [('vocabulary_example',i,v[3],v[4],v[5]) for i,v in enumerate(unit['vocab'])]
    for kind,index,en,tr,ru in sources:
        normalized=' '.join(en.split());assert tr.strip() and ru.strip()
        data['items'][f'{lesson}:{kind}:{index}']={'source_sha256':hashlib.sha256(normalized.encode()).hexdigest(),'source_en':en,'tr':tr,'ru':ru,'methods':{'tr':'authored','ru':'authored'}}
path.write_text(json.dumps(data,ensure_ascii=False,indent=2)+'\n')
print('C2 source-bound translations compiled')
