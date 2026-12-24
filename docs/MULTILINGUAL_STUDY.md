# Multilingual teaching and audio

The user confirmed **personal/non-commercial use** on 2026-11-02. English teaching speech uses the frontend's Kokoro integration. Turkish and Russian use pre-generated Piper speech: `tr_TR-dfki-medium` and `ru_RU-denis-medium`. This is a teaching layer; assessment keys, immutable lesson versions, active sessions, scores and progress are unchanged.

## Content contract

Contract 0.11.1 extends optional `teaching.multilingual` to lesson responses and `study` to vocabulary cards/items. Every teaching item has a stable lesson/kind/index ID, its English source and a source SHA-256. Native explanations have no invented English transcript; their `en` is empty and their source hash covers both existing native texts. Turkish/Russian text, status, provenance and audio are separate. An absent translation stays null; the client never substitutes the other language. Existing source translations remain labelled unreviewed.

Examples and word meanings are aligned by their English source, rather than by translated-array position. Ambiguous matches remain missing unless an explicit authored correction exists. `backend/content/study-translations.json` holds source-hash-bound additions for readings, dialogue turns and vocabulary examples. Changing the source invalidates stale additions. Additions retain authored_draft or machine_draft provenance and unreviewed status; neither denotes expert approval. Do not use this file to change answer keys or give automatic credit.

## Build and resume

```sh
# No database/provider credentials are needed for the bundled-content export.
cargo run --locked --manifest-path backend/Cargo.toml -- export-study > /tmp/lingo-study.json
uv run --with piper-tts==1.8.0 python scripts/build_study_audio.py --source /tmp/lingo-study.json --report-only
uv run --with piper-tts==1.8.0 python scripts/build_study_audio.py --source /tmp/lingo-study.json
# Optional limited model smoke: --limit 5, or --language tr / ru.
```

The exporter and API share the same Rust content projection. The Python tool only synthesizes explicitly present translations, deduplicates normalized text by language, pins each model download revision, records the model SHA-256 and synthesis recipe, generates normal/slow WAVs with length scale 1/1.35, verifies non-empty mono PCM and checksums, and checkpoints its manifest atomically. A rerun skips matching verified clips. `coverage.json` lists missing translations with English text and source hashes for editorial work. `NOTICE.md` records model attribution and license references. Generated voices, audio and reports are ignored by Git; source `.assets/`, learner data and secrets are never read by this pipeline.

The bundled export covers the checked-in curriculum and expansion. For published editorial versions, use `DATABASE_URL=... cargo run --locked --manifest-path backend/Cargo.toml -- export-study --current-database > /tmp/lingo-study.json` instead. This command uses a read-only transaction and performs no migration; it exports the actual current versions. Do not treat the bundled pack as proof of audio coverage for different published versions. The API requests audio by language and the actual current text, so unmatched text honestly has null audio.

## Serve a complete pack

```sh
STUDY_AUDIO_DIR=/absolute/path/to/generated/study-audio DATABASE_URL=postgres://localhost/lingo_dev cargo run --locked --manifest-path backend/Cargo.toml
```

With `STUDY_AUDIO_DIR` unset, bilingual text is still returned and native audio stays null. With it set, startup validates the manifest, language/text identities, exact filenames, file types/sizes and checksum format, rejecting symlinks. The builder validates the full corpus; serving validates canonical paths, WAV signatures and actual checksums before releasing any bytes. This avoids reading the whole audio corpus during API startup. `/api/v1/study-audio/{key}/{normal|slow}` serves only catalogued bytes and rechecks integrity. It accepts no text, runs no inference, and serves no learner recordings. A malformed configured pack fails startup, rather than claiming success or falling back to an English voice.

For Compose, use `deploy/compose.study-audio.yaml` with an absolute `STUDY_AUDIO_HOST_DIR`. No Piper/Python service is added to the application. Build into a new versioned directory, verify it, update the mount and recreate the backend; retain the old directory for rollback. Do not write into a pack while an API process is using it. The authorized release serves native packs through the same-origin catalogue route and a read-only server volume. The production helper enables the override only when shared/study-audio/current/manifest.json exists. R2 remains the target object store; this release does not claim R2 publication. Release-specific deploy/images.env pins image names without editing shared provider credentials.

## Licenses and quality

- [Piper 1.8.0 runtime](https://github.com/OHF-Voice/piper1-gpl): GPL-3.0. Keep its source/license obligations when distributing the runtime; the web application does not link or bundle it.
- [Turkish DFKI voice card](https://huggingface.co/rhasspy/piper-voices/blob/main/tr/tr_TR/dfki/medium/MODEL_CARD): DFKI OpenTTS dataset, CC BY-NC-SA 4.0. Retain attribution; this selection is for the user's confirmed non-commercial use.
- [Russian Denis voice card](https://huggingface.co/rhasspy/piper-voices/blob/main/ru/ru_RU/denis/medium/MODEL_CARD): dataset marked CC0. Both cards identify fine-tuning from Lessac; retain the upstream notices rather than treating the repository-wide MIT tag as blanket voice permission.
- [XTTS-v2 license](https://huggingface.co/coqui/XTTS-v2/blob/main/LICENSE.txt): CPML, non-commercial. XTTS is not installed or presented as a tested alternative. Piper was chosen for bounded CPU generation without GPU/reference-speaker dependencies.

TTS produces speech, not translations or pronunciation scores. The generated clips and authored additions need human language/listening review. The checked-in source-bound overlay fills every existing meaningful reading, dialogue and vocabulary example in the 329-lesson bundle. This presence audit is separate from human editorial approval. The UI permits Turkish, Russian or both alongside English, normal/slow audio and continued English practice without a native clip. Real mobile Safari and full listening-quality review are still required before claiming production quality.

## Verified text coverage (2026-11-02)

These are source-derived entries, before deduplication of identical audio text. Both language columns have the same counts after three explicit Russian draft additions. Presence does not imply human approval.

| Teaching material | Turkish | Russian | Remaining in each language |
| --- | ---: | ---: | ---: |
| Example sentence translations | 701 | 701 | 0 |
| Vocabulary meanings | 1,302 | 1,302 | 0 |
| Existing native lesson explanations | 291 | 291 | 0 of the 291 non-empty explanations |
| Vocabulary example translations | 1,000 | 1,000 | 0 |
| Dialogue turns | 805 | 805 | 0 |
| Reading paragraphs / headings | 128 | 128 | 0 |

All 4,227 meaningful items per language (8,454 native occurrences) have text. This covers existing sections: it does not invent reading/dialogue sections for lessons that never had them. The sole punctuation-only reading line, `179:reading:7` (`—`), is an email separator. Its source text and later indices are preserved; the export lists it under `formatting_only` and the UI offers no speech control for it.

## Translation completion and quality audit

Missing drafts were translated locally with [NLLB-200 distilled 1.3B](https://huggingface.co/facebook/nllb-200-distilled-1.3B), revision `7be3e24664b38ce1cac29b8aeed6911aa0cf0576`, CTranslate2 4.8.4 int8 / beam 4. Its CC BY-NC 4.0 terms fit the confirmed non-commercial use. Model files/cache are ignored and are never deployed. Source-bound text and model provenance are committed. Existing source translations and previous additions are preserved.

`scripts/translate_study_missing.py` produces an overlay/QA report from a before-completion export and existing overlay. It segments every sentence (including quoted endings and ellipses), protects common abbreviations, checks lossless segmentation and never truncates input. Whole-paragraph inference was rejected after it omitted later sentences. Dialogue speaker roles are localized separately. Optional `--editorial-edits` applies explicit body/sentence corrections; all outputs remain unreviewed. Cache entries are keyed by normalized source and language, tied to the pinned model revision.

Agent-authored corrections cover spelling versus pronunciation, surnames, spoken phone digits, sterling versus weight, time expressions, short-response repetition, phrasal verbs, and all fifteen original C1 readings (including preserved English grammar labels). QA flags empty/copied/artifact output, suspicious length, numeral changes, Russian script, negation and beginner lexical distinctions. Remaining warning localizations were inspected: written number versus digit changes preserve the value; Russian lexical negation and positive paraphrases preserve the negative meaning. This is an automated plus agent editorial audit, not native-speaker certification. Source vocabulary meanings/grammar explanations remain inherited unreviewed curriculum.

Dialogue WAV synthesis omits transcript speaker labels while keeping the full labelled text in its identity; `dialogue_body_v1` invalidates older labelled narration recipes. Normal/slow lengths are generated independently. Never mutate a mounted pack; seed a new version with hard links/copies, generate/check it, and atomically select the installed version before recreating the API.

```sh
python3 scripts/check_study_completion.py --source /tmp/lingo-study.json --pack /absolute/complete-pack
# Also checks every localized lesson and samples both speeds of each native material kind:
python3 scripts/check_study_completion.py --source /tmp/lingo-study.json --base-url https://lingo.huzstudio.com
```

The first command hashes and validates every WAV and verifies full source/manifest coverage. The second makes only read-only public requests, matches each source hash/text/audio identity in both interface languages, and checks real 22,050 Hz normal/slow bytes. It never creates learners, changes progress or bypasses login. The original 179 scored media-dependent dictations, human language/listening review and real Safari/iOS checks remain separate limitations.

## Published pack

The 2026-11-02 authorized release is live at https://lingo.huzstudio.com with backend 9a1f135 / frontend 127db8f. The exact pack has 8,259 current assets and 16,518 normal/slow WAVs (3,169,807,112 bytes, final v2 pack). A current-production read-only export matches the checked-in teaching items; all 658 localized lesson responses and 24 normal/slow WAV samples passed the public audit. Source/explicit-alias alignment is checked against every visible localized item, not merely aggregate counts. Full provenance, migration/backup/rollback evidence and limitations are in STATUS.md. New published English text invalidates stale translations; rerun current-database coverage after editorial changes.

The builder verifies that every actual slow clip is longer than normal, including cached pairs; a short stochastic output is retried under the same recipe up to five times, then fails rather than publishing a contradictory pair. Final v2 regeneration corrected sixteen short pairs and preserved the prior immutable pack. All-pair durations and full WAV checksums passed.
