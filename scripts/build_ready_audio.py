#!/usr/bin/env python3
"""Build a resumable content-addressed MP3 catalogue; all inference is offline.

The browser receives ready audio URLs, never a speech model. English slow playback
uses pitch-preserving playbackRate=0.75 on the same file. Native slow recordings
are retained. No learner recordings or provider credentials enter this builder.
"""
import argparse
from concurrent.futures import ThreadPoolExecutor
import hashlib
import json
from pathlib import Path
import re
import subprocess
import tempfile
import time
import wave

from build_study_audio import atomic, normalize

VOICES = {'af_heart': 'en', 'bf_emma': 'en', 'am_michael': 'en', 'bm_george': 'en', 'tr_TR-dfki-medium': 'tr', 'ru_RU-denis-medium': 'ru'}


def key(voice, text):
    return hashlib.sha256(f'{voice}\n{normalize(text)}'.encode()).hexdigest()


def chunks(text):
    out = []
    for sentence in re.split(r'(?<=[.!?…])\s+|\n+', text.strip()):
        current = ''
        for word in sentence.split():
            if current and len(current) + len(word) + 1 > 220:
                out.append(current)
                current = ''
            current = (current + ' ' + word).strip()
        if current:
            out.append(current)
    if normalize(' '.join(out)) != normalize(text):
        raise ValueError('lossy English segmentation')
    return out


def english_sources():
    lessons = json.loads(Path('backend/content/curriculum.json').read_text())['lessons']
    lessons += json.loads(Path('backend/content/expansion.json').read_text())['lessons']
    primary, secondary = {}, {}
    def add(text, spoken=None, second=False):
        text = normalize(text)
        if not any(c.isalnum() for c in text):
            return
        spoken = normalize(spoken or text)
        primary[text] = spoken
        if second:
            secondary[text] = spoken
    extra_path = Path('backend/content/vocabulary-examples.json')
    extras = json.loads(extra_path.read_text()).get('items', {}) if extra_path.exists() else {}
    for lesson in lessons:
        m = lesson['material']
        for example in m.get('ex', []):
            add(example['en'])
        for index, word in enumerate(m.get('vocab', [])):
            spoken = re.sub(r'\s*\([^)]*\)', '', word['word']).strip()
            spoken = re.sub(r'\s+/\s+', ', ', spoken)
            add(word['word'], spoken)
            if word.get('example'):
                add(word['example'])
            elif f"{lesson['id']}:{index}" in extras:
                add(extras[f"{lesson['id']}:{index}"]['en'])
        lines = m.get('real', [])
        for index, line in enumerate(lines):
            who, sep, body = line.partition(':')
            body = body.strip() if sep and len(who) <= 40 else line
            add(body, second=bool(index % 2))
        for line in m.get('text', '').splitlines():
            add(line)
        for question in lesson['questions']:
            if question['type'] == 'dict' and question['answers']:
                add(question['answers'][0])
        count = 0
        for line in lines[:-1]:
            question = line.partition(':')[2].strip() if ':' in line else line
            question = re.split(r'[.!]', question)[-1].strip()
            if question.endswith('?') and 2 <= len(question.split()) <= 14 and count < 3:
                add(question)
                count += 1
    aliases = json.loads(Path('backend/content/study-translations.json').read_text())['items']
    for item in aliases.values():
        for alias in item.get('en_aliases', []):
            add(alias, alias.split('(', 1)[0].strip())
    supplemental = json.loads(Path('backend/content/supplemental.json').read_text())
    for dialogue in supplemental['dialogues']:
        for step in dialogue['steps']:
            add(step['npc'])
            for option in step['options']:
                if option.get('ok'):
                    add(option['text'])
    for row in supplemental['irregularVerbs']:
        for text in row[:3]:
            add(text)
    add("I read it yesterday.")
    add("I have read it.")
    return primary, secondary


def mp3_info(path):
    from mutagen.mp3 import MP3
    info = MP3(path).info
    data = path.read_bytes()
    if info.channels != 1 or info.length <= 0 or len(data) < 100:
        raise ValueError(f'invalid MP3 {path.name}')
    return {'sha256': hashlib.sha256(data).hexdigest(), 'file': hashlib.sha256(data).hexdigest() + '.mp3', 'bytes': len(data), 'duration_seconds': round(info.length, 4), 'sample_rate': info.sample_rate}


def encode(output, ffmpeg, payload, sample_rate, raw=False, atempo=None):
    with tempfile.NamedTemporaryFile(dir=output, suffix='.mp3', delete=False) as stream:
        temporary = Path(stream.name)
    try:
        cmd = [ffmpeg, '-nostdin', '-hide_banner', '-loglevel', 'error', '-y']
        if raw:
            cmd += ['-f', 'f32le', '-ar', str(sample_rate), '-ac', '1', '-i', 'pipe:0']
        else:
            cmd += ['-i', str(payload)]
        if atempo:
            cmd += ['-af', f'atempo={atempo}']
        cmd += ['-vn', '-ac', '1', '-codec:a', 'libmp3lame', '-b:a', '64k', '-map_metadata', '-1', '-write_xing', '1', str(temporary)]
        subprocess.run(cmd, input=payload if raw else None, check=True, stdout=subprocess.DEVNULL, stderr=subprocess.PIPE, timeout=60)
        info = mp3_info(temporary)
        destination = output / info['file']
        if destination.exists():
            if hashlib.sha256(destination.read_bytes()).hexdigest() != info['sha256']:
                raise ValueError('existing content-addressed MP3 was corrupted')
        else:
            temporary.replace(destination)
        return info
    finally:
        temporary.unlink(missing_ok=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--output', type=Path, default=Path('generated/ready-audio'))
    parser.add_argument('--native', type=Path, default=Path('generated/study-audio-complete-v2'))
    parser.add_argument('--model', type=Path, default=Path('generated/english-model/snapshot'))
    parser.add_argument('--limit', type=int)
    parser.add_argument('--native-only', action='store_true')
    args = parser.parse_args()
    import imageio_ffmpeg
    ffmpeg = imageio_ffmpeg.get_ffmpeg_exe()
    args.output.mkdir(parents=True, exist_ok=True)
    manifest_path = args.output / 'catalogue.json'
    manifest = json.loads(manifest_path.read_text()) if manifest_path.exists() else {'version': 1, 'entries': {}}
    if manifest['version'] != 1:
        raise ValueError('unsupported catalogue')
    recipe = {'codec': 'mp3', 'bitrate': '64k', 'imageio_ffmpeg': '0.8.0'}
    wanted = set()
    def cached(identity, source):
        old = manifest['entries'].get(identity)
        if not old or old.get('recipe') != source['recipe'] or old.get('spoken_text') != source.get('spoken_text'):
            return False
        try:
            for clip in [old['normal'], old.get('slow')]:
                if clip:
                    path = args.output / clip['file']
                    if not path.is_file() or hashlib.sha256(path.read_bytes()).hexdigest() != clip['sha256']:
                        return False
            return True
        except (KeyError, OSError):
            return False
    manifest.setdefault('retired_clips', {})
    def replace_entry(identity, entry):
        old = manifest['entries'].get(identity, {})
        active = {c['sha256'] for c in [entry['normal'], entry.get('slow')] if c}
        for clip in [old.get('normal'), old.get('slow')]:
            if clip and clip['sha256'] not in active:
                manifest['retired_clips'][clip['sha256']] = clip
        manifest['entries'][identity] = entry
    manifest['complete'] = False
    def checkpoint():
        atomic(manifest_path, (json.dumps(manifest, ensure_ascii=False, indent=2) + '\n').encode())
    if not args.native_only:
        import numpy as np
        import mlx.core as mx
        from mlx_audio.tts.utils import load_model
        provenance = json.loads((args.model.parent / 'revision.json').read_text())
        primary, secondary = english_sources()
        work = [(voice, text, spoken) for voice in ['af_heart', 'bf_emma'] for text, spoken in primary.items()]
        work += [(voice, text, spoken) for voice in ['am_michael', 'bm_george'] for text, spoken in secondary.items()]
        if args.limit:
            work = work[:args.limit]
        print(json.dumps({'english_jobs': len(work), 'primary_texts': len(primary), 'secondary_texts': len(secondary)}), flush=True)
        model = None
        start = time.monotonic()
        for index, (voice, text, spoken) in enumerate(work, 1):
            identity = key(voice, text)
            wanted.add(identity)
            entry = {'text': text, 'spoken_text': spoken, 'language': 'en', 'voice': voice, 'provider': 'kokoro', 'recipe': {**recipe, **provenance, 'mlx_audio': '0.6.3', 'speed': 1.0, 'slow_playback_rate': 0.75}}
            if cached(identity, entry):
                continue
            if model is None:
                model = load_model(str(args.model), model_type='kokoro')
            parts = []
            for part in chunks(spoken):
                if parts:
                    parts.append(np.zeros(3840, dtype=np.float32))
                generated = False
                for result in model.generate(text=part, voice=voice, speed=1.0, lang_code='b' if voice.startswith('b') else 'a'):
                    mx.eval(result.audio)
                    values = np.asarray(result.audio, dtype=np.float32)
                    if values.size == 0 or not np.any(np.abs(values) > 1e-5) or not np.all(np.isfinite(values)):
                        raise ValueError('empty, silent or non-finite Kokoro output')
                    parts.append(values)
                    generated = True
                if not generated:
                    raise ValueError('Kokoro omitted an input segment')
            audio = np.concatenate(parts)
            entry['normal'] = encode(args.output, ffmpeg, audio.tobytes(), 24000, raw=True)
            entry['slow'] = None
            replace_entry(identity, entry)
            if index % 25 == 0 or index == len(work):
                checkpoint()
                print(json.dumps({'english': index, 'total': len(work), 'elapsed_seconds': round(time.monotonic() - start)}), flush=True)
    else:
        wanted.update(k for k, v in manifest['entries'].items() if v['language'] == 'en')
    native = json.loads((args.native / 'manifest.json').read_text())['assets']
    print(json.dumps({'native_jobs': len(native)}), flush=True)
    with ThreadPoolExecutor(max_workers=3) as pool:
        def native_entry(asset):
            identity = key(asset['voice'], asset['text'])
            entry = {'language': asset['language'], 'voice': asset['voice'], 'provider': 'piper', 'text': asset['text'], 'recipe': {**recipe, 'piper': asset['recipe'], 'source_normal': asset['normal']['sha256'], 'source_slow': asset['slow']['sha256']}}
            adjust_slow = asset['slow']['duration_seconds'] < asset['normal']['duration_seconds'] * 1.15
            if adjust_slow:
                entry['recipe']['slow_preparation'] = {'source': 'normal', 'atempo': 0.75, 'preserves_pitch': True}
            if cached(identity, entry):
                return identity, None
            for speed in ['normal', 'slow']:
                path = args.native / asset[speed]['file']
                if hashlib.sha256(path.read_bytes()).hexdigest() != asset[speed]['sha256']:
                    raise ValueError('native input changed since verification')
                entry[speed] = encode(args.output, ffmpeg, (args.native / asset['normal']['file']) if speed == 'slow' and adjust_slow else path, 22050, atempo=0.75 if speed == 'slow' and adjust_slow else None)
            return identity, entry
        for index, (identity, entry) in enumerate(pool.map(native_entry, native.values()), 1):
            wanted.add(identity)
            if entry:
                replace_entry(identity, entry)
            if index % 100 == 0 or index == len(native):
                checkpoint()
                print(json.dumps({'native': index, 'total': len(native)}), flush=True)
    if not args.limit:
        for identity, entry in manifest['entries'].items():
            if identity not in wanted:
                for clip in [entry['normal'], entry.get('slow')]:
                    if clip:
                        manifest['retired_clips'][clip['sha256']] = clip
        manifest['entries'] = {k: v for k, v in manifest['entries'].items() if k in wanted}
    manifest['complete'] = True
    checkpoint()
    print(json.dumps({'complete': True, 'entries': len(manifest['entries'])}), flush=True)


if __name__ == '__main__':
    main()
