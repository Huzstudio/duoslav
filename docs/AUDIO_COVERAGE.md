# Audio and assessment coverage

Read-only MP3 inspection: 24 tracks, mono, 24 kHz; durations 154.94–644.66 seconds. No embedded lyric/transcript tags or source sidecar transcripts were found. Technical validity does not verify spoken content. There are **zero verified question-to-audio mappings**, so no playable URLs are published. No tracks were uploaded, transcribed, or marked verified. Human listening/transcript/segment review remains required. Filename-based mapping would be invented.

`Question.audio` declares `status`, nullable `url` and `slow_url`; current dictations are `unverified` and all other questions `not_applicable`. A future verified mapping requires reviewed audio/transcript against the immutable question version and actual R2 upload verification. There is no synthetic speech or pronunciation score.

`POST /lesson-sessions/{id}/skip` records `cannot_listen` for a dictation only. The record is owner-scoped and idempotent, gives zero XP, no correct answer, and no accuracy credit. Skips are returned on resume. Current dictation remains outside automatic completion totals; the learner can complete ready activities without listening. Completion explicitly reports unassessed/skipped counts and `listening_assessed=false`. Writing remains separate review content.

| Type | Automatic | Media required | Writing review |
| --- | ---: | ---: | ---: |
| ask | 92 | 0 | 0 |
| dict | 0 | 179 | 0 |
| fill | 1341 | 0 | 0 |
| fix | 706 | 0 | 0 |
| mc | 756 | 0 | 0 |
| meaning | 54 | 0 | 0 |
| order | 190 | 0 | 0 |
| reply | 49 | 0 | 0 |
| tr | 305 | 0 | 0 |
| transform | 142 | 0 | 0 |
| write | 0 | 0 | 171 |

MP3 technical metadata/hashes: `backend/content/audio-inspection.json`. Reproduce with `uv run --with mutagen python scripts/inspect_audio.py`. No source files are modified.
