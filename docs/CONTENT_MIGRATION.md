# Content Inventory and Migration

## Known sources

- `.assets/lingo-legacy/content/README.md`: content format, identifier rules, and answer rules.
- `content/*.txt`: curriculum sources; file order and @old relationships matter.
- `content/ids.json`, `levels.json`, and `legacy-answers.json`: identifiers, level structure, and additional answers.
- `src/data/course.json`: documented source of the first 83 legacy lessons; verify the actual count.
- `src/data/curriculum.json` and `src/data/units/`: generated curriculum; cross-check against sources.
- Legacy translations, dialogues, vocabulary, irregular verbs, media, and third-party notices.
- `.assets/English_Vocabulary_Pre_Intermediate_corrected_3/`: 24 MP3 filenames were observed in the initial listing; their contents and mappings are not yet verified.
- `.assets/Грамматика.docx`: extract text, tables, and any images, then map them to topics.

Paths beginning with `content/` or `src/data/` above are relative to `.assets/lingo-legacy/`.

## Procedure

1. Inventory source files by relative path, type, size, and SHA-256. Do not include secrets or personal data as content.
2. Classify files as educational sources, application references, generated copies, dependencies, private data, or irrelevant system files. Record exclusion reasons.
3. Count lessons, questions, answer alternatives, explanations, translations, and media by level. Do not treat README counts as verified data.
4. Generate permanent source-to-target identifier mappings. Repeated runs must produce stable identifiers.
5. Preserve source question order and answer alternatives. If lessons are split into shorter sessions, retain traceability to original question identifiers.
6. Convert question types into a type-safe schema: fill, mc, meaning, fix, tr, order, ask, reply, transform, dict, and write. Report and support any additional types discovered.
7. Analyze or review MP3 contents; if source transcripts are absent, mark generated transcripts as drafts awaiting review. Do not invent word lists from filenames.
8. Break the grammar document into topics and map them to lessons; associate overlapping material without losing content. Explicitly record missing translations.
9. Build a repeatable importer. A second run against the same sources must not duplicate records; provide a dry run and change report first.
10. Migrate media to R2 using a source manifest, checksums, and target object keys. Without credentials, complete local verification and mark external uploads as pending.

## Migration acceptance

Compare source and target counts by content type and level. Explain every difference. Each source must have a target record or documented classification. Check for duplicate lessons, broken media references, identifier collisions, orphaned questions, and missing answer keys.

Turn legacy answer-acceptance examples into regression tests. In particular, do not incorrectly accept answers that change negation, numbers, short words, or the grammar feature being tested.

Missing Russian explanations, uncertain audio transcripts, and content awaiting expert review are not publication-ready. Do not reproduce source errors for learners; retain source references and correction rationale in target content versions.

## Explicit answer-flexibility cases

During implementation, add regression cases for omitted apostrophes. In ordinary typed-answer exercises, expected `It's cold.` must accept `its cold`, expected `I don't know.` must accept `i dont know`, and expected `I'm ready.` must accept `im ready`. These are correct answers with optional spelling guidance and no lost points. Accept straight and typographic apostrophes and retain the learner's original input.

Match omitted-apostrophe variants against the expected answer and context; never globally replace possessive `its` with `it's`. For an explicit possession-versus-contraction question, expected `its` and submitted `it's` must remain distinct. Expected `It isn't cold.` must not accept `its cold`; punctuation tolerance must not remove negation or admit a different meaning. Record question-level strictness in content metadata so targeted spelling questions can enforce the distinction deliberately.

## Progress migration

The previous personal/password-based profile system is not equivalent to the new account system. Backup import requires separate validation and account mapping. Provide a preview and backup before applying changes; do not silently overwrite existing progress. Report incompatible records instead of losing them.

## Required outputs

Inventory, conversion, validation, and import tools under `scripts/`; machine-readable source, identifier, and media manifests; and `docs/CONTENT_REPORT.md` with actual counts, coverage, exceptions, and validation results. The initial inventory, deterministic conversion, identifier/media manifests and coverage report now exist; see CONTENT_REPORT.md and STATUS.md for verified counts and remaining audio/editorial/supplemental migration work. Database import supports `import-content --dry-run` with a version/pointer change report and protects published editorial corrections.

## Legacy source location after repository consolidation

The private `.assets/` source tree stays in the original Lingo repository at the backend revision recorded in [STATUS.md](STATUS.md). The Duoslav runtime packages the current curated data in `backend/content/`. Re-running the legacy source parity, migration, or audio inventory scripts requires a read-only local copy of the original `.assets/` directory. These checks are an additional release prerequisite when changing curriculum sources. The Duoslav GitHub workflow verifies the committed runtime data and the API contract independently of that private corpus.
