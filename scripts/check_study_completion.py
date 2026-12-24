#!/usr/bin/env python3
"""Read-only study coverage/integrity audit. Never authenticates or changes learner data."""
import argparse
from collections import Counter
from concurrent.futures import ThreadPoolExecutor
import io
import json
from pathlib import Path
import urllib.request
import wave

from build_study_audio import audio_key, coverage, jobs, valid_wav


def check_pack(source, root):
    manifest = json.loads((root / 'manifest.json').read_text())
    assert manifest['version'] == 1
    expected = jobs(source)
    assert expected.keys() <= manifest['assets'].keys(), 'missing required audio jobs in manifest'
    count = size = 0
    for key, asset in manifest['assets'].items():
        assert key == audio_key(asset['language'], asset['text'])
        assert asset['slow']['duration_seconds'] > asset['normal']['duration_seconds'], (key, 'slow duration')
        for speed in ['normal', 'slow']:
            clip = asset[speed]
            assert clip['file'] == f'{key}-{speed}.wav'
            path = root / clip['file']
            assert not path.is_symlink()
            info = valid_wav(path, clip['sha256'])
            assert info['sample_rate'] == clip['sample_rate'] == 22050
            assert info['duration_seconds'] == clip['duration_seconds']
            count += 1
            size += path.stat().st_size
    return {'required_assets': len(expected), 'catalogued_assets': len(manifest['assets']), 'verified_wavs': count, 'audio_bytes': size}


def check_live(source, base):
    def get_json(path):
        with urllib.request.urlopen(base + path, timeout=30) as response:
            assert response.status == 200
            return json.load(response)

    expected = {lesson['id']: lesson['items'] for lesson in source['lessons']}
    curriculum = get_json('/api/v1/curriculum?locale=tr')
    assert set(expected) == {lesson['id'] for lesson in curriculum['lessons']}
    samples = {}

    def lesson_check(lesson_id):
        result = {}
        for language in ['tr', 'ru']:
            lesson = get_json(f'/api/v1/lessons/{lesson_id}?locale={language}')
            items = lesson['teaching']['multilingual']
            assert len(items) == len(expected[lesson_id]), lesson_id
            by_id = {item['id']: item for item in items}
            teaching = lesson['teaching']
            assert all(v.get('example','').strip() for v in teaching['vocabulary']), (lesson_id,language,'missing visible vocabulary example')
            visible = [('example', i, row['en']) for i,row in enumerate(teaching['examples'])]
            visible += [('dialogue', i, line) for i,line in enumerate(teaching['dialogue'])]
            visible += [('reading', i, line.strip()) for i,line in enumerate(line for line in teaching['text'].splitlines() if line.strip()) if any(c.isalnum() for c in line)]
            for i,word in enumerate(teaching['vocabulary']):
                visible.append(('vocabulary', i, word['word']))
                if word.get('example'):visible.append(('vocabulary_example', i, word['example']))
            for kind,index,english in visible:
                if not english.strip():continue
                matches=[item for item in items if item['kind']==kind and any(' '.join(label.split())==' '.join(english.split()) for label in [item['en'],*item.get('en_aliases',[])])]
                indexed=[item for item in matches if item['index']==index]
                assert len(indexed or matches)==1,(lesson_id,language,kind,index,english,'visible translation alignment')
            for item in expected[lesson_id]:
                actual = by_id[item['id']]
                assert actual['source_sha256'] == item['source_sha256'], item['id']
                for native in ['tr', 'ru']:
                    translation = actual['translations'][native]
                    assert translation['text'] == item['translations'][native]['text'], (item['id'], native)
                    assert translation['status'] == 'unreviewed'
                    audio = translation['audio']
                    assert audio and audio['language'] == native and audio['provider'] == 'piper', (item['id'], native)
                    import re
                    assert re.fullmatch(r'/api/v1/audio/[a-f0-9]{64}\.mp3',audio['url'])
                    assert re.fullmatch(r'/api/v1/audio/[a-f0-9]{64}\.mp3',audio['slow_url'])
                    result.setdefault((native, item['kind']), audio)
        return result

    # Keep the shared production server's request concurrency bounded.
    with ThreadPoolExecutor(max_workers=3) as pool:
        for result in pool.map(lesson_check, expected):
            for kind, audio in result.items():
                samples.setdefault(kind, audio)
    for (language, kind), audio in samples.items():
        durations = []
        for field in ['url', 'slow_url']:
            with urllib.request.urlopen(base + audio[field], timeout=30) as response:
                assert response.status == 200 and response.headers.get_content_type() == 'audio/mpeg'
                import hashlib
                from mutagen.mp3 import MP3
                data=response.read()
                assert hashlib.sha256(data).hexdigest()==audio[field].rsplit('/',1)[1][:-4]
                info=MP3(io.BytesIO(data)).info
                assert info.channels==1 and info.length>0
                durations.append(info.length)
        assert durations[1] > durations[0], (language, kind, durations)
    return {'lessons': len(expected), 'localized_lesson_responses': len(expected) * 2, 'sampled_mp3s': len(samples) * 2}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--source', type=Path, required=True)
    parser.add_argument('--pack', type=Path)
    parser.add_argument('--base-url')
    args = parser.parse_args()
    source = json.loads(args.source.read_text())
    report = coverage(source)
    assert not report['missing'], f"{len(report['missing'])} missing translation occurrences"
    assert len(source['lessons']) == 335
    expected_counts = {'example': 719, 'vocabulary': 1326, 'vocabulary_example': 1326, 'dialogue': 841, 'reading': 134, 'explanation': 297}
    counts = Counter(item['kind'] for lesson in source['lessons'] for item in lesson['items'])
    assert dict(counts) == expected_counts, counts
    result = {'coverage': report['coverage'], 'formatting_only': source.get('formatting_only', [])}
    if args.pack:
        result['pack'] = check_pack(source, args.pack)
    if args.base_url:
        base = args.base_url.rstrip('/')
        assert base.startswith(('https://', 'http://127.0.0.1:', 'http://localhost:'))
        result['live'] = check_live(source, base)
    print(json.dumps(result, ensure_ascii=False, indent=2))


if __name__ == '__main__':
    main()
