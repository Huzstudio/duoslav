#!/usr/bin/env python3
"""Verify immutable ready recordings and complete source coverage without learner data."""
import argparse,hashlib,json
from pathlib import Path
from build_ready_audio import english_sources,key,mp3_info
from build_study_audio import jobs
p=argparse.ArgumentParser();p.add_argument('--pack',type=Path,required=True);p.add_argument('--source',type=Path,required=True);a=p.parse_args()
m=json.loads((a.pack/'catalogue.json').read_text());assert m['version']==1 and m['complete'] is True
entries=m['entries'];clips={}
for identity,e in entries.items():
 assert identity==key(e['voice'],e['text'])
 for speed in ['normal','slow']:
  c=e.get(speed)
  if c:
   assert c['file']==c['sha256']+'.mp3'
   path=a.pack/c['file'];assert path.is_file() and not path.is_symlink()
   if c['sha256'] not in clips:
    info=mp3_info(path);assert info['sha256']==c['sha256'] and info['bytes']==c['bytes'];clips[c['sha256']]=info
 if e.get('slow'):assert e['slow']['duration_seconds']>e['normal']['duration_seconds']*1.1,(e['language'],e['text'],'slow playback insufficient')
primary,secondary=english_sources()
for voices,texts in [(['af_heart','bf_emma'],primary),(['am_michael','bm_george'],secondary)]:
 for voice in voices:
  for text in texts:assert key(voice,text) in entries,(voice,text)
source=json.loads(a.source.read_text());native=jobs(source)
for e in native.values():assert key(e['voice'],e['text']) in entries,(e['language'],e['text'])
for sha,c in m.get('retired_clips',{}).items():
 assert sha==c['sha256'] and hashlib.sha256((a.pack/c['file']).read_bytes()).hexdigest()==sha
print(json.dumps({'complete':True,'course_lessons':len(source['lessons']),'english_texts':len(primary),'secondary_dialogue_texts':len(secondary),'required_english_voice_bindings':2*(len(primary)+len(secondary)),'required_native_bindings':len(native),'catalogue_bindings':len(entries),'verified_mp3s':len(clips),'mp3_bytes':sum(c['bytes'] for c in clips.values()),'retired_clips':len(m.get('retired_clips',{}))},indent=2))
