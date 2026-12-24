"""Quality gates for original content; legacy parity remains a separate test suite."""
import json
import pathlib
import unittest
import importlib.util

ROOT = pathlib.Path(__file__).resolve().parents[2]
SOURCE = ROOT / 'backend/content/authored'

class AuthoredContentTests(unittest.TestCase):
    def test_authored_units_are_substantive_bilingual_and_unique(self):
        ids, passages, prompts = set(), set(), set()
        minima = {'A1':35, 'A2':50, 'B1':65, 'B2':85, 'C1':100, 'C2':110}
        files = [p for p in SOURCE.glob('*.json') if p.stem in minima]
        self.assertGreaterEqual(len(files), 4)
        for file in files:
            units = json.loads(file.read_text())
            self.assertEqual(len(units), 6 if file.stem=='C2' else 15, file.name)
            for unit in units:
                uid = file.stem + ':' + unit['slug']
                self.assertNotIn(uid, ids); ids.add(uid)
                self.assertNotIn(unit['reading'], passages); passages.add(unit['reading'])
                self.assertGreaterEqual(len(unit['reading'].split()), minima[file.stem], uid)
                self.assertNotIn('\ufffd', json.dumps(unit, ensure_ascii=False), uid)
                for field in ['title','outcome','rule','tip']:
                    self.assertEqual(len(unit[field]), 2, uid)
                    self.assertTrue(all(isinstance(v,str) and v.strip() for v in unit[field]), uid)
                self.assertGreaterEqual(len(unit['dialogue']), 4, uid)
                self.assertGreaterEqual(len(unit['examples']), 3, uid)
                self.assertGreaterEqual(len(unit['checks']), 4, uid)
                self.assertGreaterEqual(len(unit['vocab']), 4, uid)
                for example in unit['examples']:
                    self.assertEqual(len(example), 3, uid)
                for vocab in unit['vocab']:
                    self.assertEqual(len(vocab), 6 if file.stem=='C2' else 4, uid)
                    self.assertTrue(all(v.strip() for v in vocab), uid)
                for check in unit['checks']:
                    kind, prompt, answers, rationale, *options = check
                    self.assertEqual(len(prompt), 2, uid)
                    self.assertEqual(len(rationale), 2, uid)
                    self.assertTrue(all(x.strip() for x in prompt + answers + rationale), uid)
                    self.assertNotIn(prompt[0], prompts, uid); prompts.add(prompt[0])
                    if kind == 'mc':
                        self.assertEqual(len(set(options[0])),3,uid)
                        self.assertIn(answers[0],options[0],uid)
                self.assertEqual(len(unit['writing']),2,uid)
                for task in unit['writing']:
                    self.assertTrue(all(task[k].strip() for k in ['tr','ru','model','feedback_tr','feedback_ru']),uid)

    def test_compiled_bundle_matches_sources_and_hides_lexical_targets(self):
        spec=importlib.util.spec_from_file_location('expansion', ROOT/'scripts/build_expansion.py')
        module=importlib.util.module_from_spec(spec); spec.loader.exec_module(module)
        first,counts=module.build(); second,_=module.build()
        self.assertEqual(module.encode(first),module.encode(second))
        self.assertEqual(module.encode(first),(ROOT/'backend/content/expansion.json').read_text())
        self.assertEqual(dict(counts),{**dict.fromkeys(['A1','A2','B1','B2','C1'],15),'C2':6})
        self.assertEqual(len(first['lessons']),81)
        self.assertEqual(len({l['legacy_id'] for l in first['lessons']}),81)
        self.assertTrue(all(l['legacy_id']>=100000 for l in first['lessons']))
        positions=set()
        for lesson in first['lessons']:
            self.assertEqual(len(lesson['questions']),11)
            for q in lesson['questions']:
                if q['type']=='mc': positions.add(q['options'].index(q['answers'][0]))
                if q['type']=='write': self.assertEqual(q['availability'],'requires_review')
                if q['type']=='fill' and q['prompt'].startswith('Bağlam:'):
                    self.assertIn('___',q['prompt'])
        self.assertEqual(positions,{0,1,2})

    def test_source_policy_excludes_republication_and_certification(self):
        sources=json.loads((SOURCE/'sources.json').read_text())
        self.assertIn('not external certification',sources['policy'])
        for source in sources['sources']:
            self.assertTrue(source['url'].startswith('https://'))
            self.assertIn(source['publisher'],['Council of Europe','British Council','Cambridge University Press & Assessment'])

if __name__ == '__main__': unittest.main()
