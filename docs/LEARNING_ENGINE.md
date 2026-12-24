# Adaptive learning engine

Code: `backend/src/learning/`. Deterministic and test-covered; no language model is involved. A **topic** is a lesson (each lesson teaches one point). All tunable values are named constants in the module that uses them.

## Evidence

Every assessed answer — lesson or practice — becomes an `exercise_attempts` row: lesson, question, type, correctness, response time (`response_ms` sent by the client, excluded from the retry fingerprint; > 10 min stored as untimed), classified error type, attempt number and study day in the learner's time zone. Migration 0013 backfills existing lesson answers (no timing/error data existed); `cargo run -- rebuild-learning-state` replays all attempts into `topic_progress` with the same rules.

## Content tags (`tags.rs`, `content/concepts.json`)

Every question gets a **skill** and, for grammar questions, a **concept**, computed deterministically (no content files are rewritten):

- Skill: dictation → listening, writing tasks → writing, multiple choice after a ≥ 30-word text → reading, vocabulary lessons / meaning questions / vocabulary-in-context prompts → vocabulary, otherwise grammar.
- Concept: `content/concepts.json` is a curated, human-reviewable map of 58 grammar concepts (TR/RU titles, level, lessons from both courses, prerequisites, answer patterns). Whole grammar lessons map directly; mixed checkpoint/test questions are assigned only when exactly one candidate concept of their module (checkpoints) or level (tests) matches the expected answer best — otherwise they stay untagged rather than guessed. Coverage (ready questions): grammar lessons 1721/1737, checkpoints 233/563, level tests 61/181. `cargo test -- --ignored print_report --nocapture` prints the current report.
- Uses: reading and vocabulary scores in the profile come from tagged answers; the profile lists weak concepts across all lessons that practise them; review/weak practice and follow-ups may draw a same-concept question from up to four related lessons at the same or lower level (credit still goes to the practised topic); `GET /daily` returns prerequisite concepts of today's lesson where the learner has shown weak results (guidance only, nothing is locked). Migration 0014 adds the columns; `rebuild-learning-state` tags older attempts.

## Generated exercises (`generate.rs`)

Daily practice turns existing lesson vocabulary and reading texts into three extra exercise types, so a word is met several ways without new authored content (counts from the bundled content: 69 word-bank passages, 207 matching groups, 726 spelling items):

- **match** — pair 3–4 words of one lesson with their meanings (recognition); one answer per line, assessed per item.
- **anagram** — spell a single word (3–12 letters) from shuffled letter tiles, prompted by its meaning; exact spelling, no typo tolerance.
- **cloze** — fill the gaps of a continuous passage of a practised lesson's own reading text from a word bank (2–4 gaps plus one unused lesson word as a distractor); assessed per gap.

Word order in practice: new words are introduced by matching (or spelling when fewer than three share a lesson); recognition schedules a same-day recall but never lengthens an interval; a word due with interval 0 is spelled from letters, later ones are typed from memory. Shuffles are seeded by the item id, so a snapshot is stable.

## Vocabulary groups (`vocab.rs`)

The 1,302 curriculum words are listed in learning order (level first) and split into groups of ten within each level (`P0-1`, `L0-1`, …). `GET /vocabulary/groups` reports per group how many words are new, learning or learned (interval ≥ 7 days) and due; `GET /vocabulary/groups/{id}` returns the word cards. `POST /vocabulary/groups/{id}/sessions` starts a staged study session: words 1–5 matched and spelled, words 6–10 matched and spelled, then all ten recalled from memory in a different order. A correct recall lengthens a word's interval only when the word was due, so meeting a word twice in one session counts as one spaced step (this also applies to daily practice). Example sentences have no Turkish/Russian translations in the source content; cards return `example_translation: null` rather than machine-made text.

## Listening (device voice)

No curriculum recording is reviewed yet, so daily practice voices listening items with the learner's device speech synthesis (`audio.status = synthesized`, `speech_text`), built from practised lessons: hear an example sentence and choose its meaning among the lesson's example translations (`listen_choose`), type a short sentence — including the lessons' own 179 dictation texts — (`dict`, ≤ 8 words), and type the word missing from a vocabulary example (`listen_gap`). Up to three per lesson, one per lesson in turn; recently mastered items are skipped. The daily plan reserves 10% for listening and moves 10% more from reviews when listening trails the stronger of grammar and vocabulary by ≥ 10 points. Listening answers set the profile's listening score (≥ 5 answers in 90 days) and do not change lesson topics. Because the spoken text is the answer source and is sent to the client, these items exist only in practice that earns no XP and completes no lesson; lesson dictations still require reviewed recordings (D-028).

## Speaking (`speaking.rs`)

Speaking questions come from lesson dialogues: a question line and the line that answers it (the model answer); up to three per lesson. The learner answers aloud (browser transcription, when available) or by typing. Feedback is deterministic and limited to at most three points, grammar first: third-person -s after a clause-opening he/she/it, a past form after did/didn't, a past time word with no past verb, am/is/are before an action verb, a missing article before a job, the lesson's target structure not used (only for answers of full length), and an answer shorter than the level's minimum (2–10 words). On all 805 authored dialogue lines the grammar checks flag none (unit-tested). Pronunciation and fluency are explicitly not assessed; words per minute is reported only as information when the client sends the speaking duration.

`GET /speaking/prompts?lesson_id=…` and `POST /speaking/feedback` serve speaking after a lesson; the feedback endpoint is stateless (transcript checked and discarded, no audio ever sent). Daily practice ends with one speaking question from a practised lesson (rotating daily), read aloud by the device voice; its answer is `needs_review` with `speaking_feedback`, earns nothing, is excluded from session accuracy and is not an attempt, so the speaking skill stays unmeasured rather than estimated.

## Error classification (`errors.rs`)

Token comparison against the closest accepted answer yields one of 17 types (TO_BE_VS_DO, DO_DOES_CONFUSION, DID_VS_DO, pronoun/possessive, WORD_ORDER, QUESTION_FORM, ARTICLE, PLURAL, PREPOSITION, VERB_FORM, TENSE, SPELLING, VOCABULARY, THIS_THAT_THESE_THOSE, NEGATIVE_FORM) or none when no specific pattern matches. The assessment response adds `error_type` and a short Turkish/Russian `error_hint` with a contrast example.

## Topic state (`topic.rs`)

- **Mastery 0–100** = 30% smoothed accuracy ((correct+1)/(attempts+2)) + 30% recent accuracy (moving average) + 15% fluency + 15% success on separate days + 10% question-type variety, scaled down below 5 attempts, minus 5 per consecutive mistake (max 15).
- **Fluency** compares a correct answer's time with the learner's own median for that question type (≥ 8 recent samples): ≤ 0.75× median is fully fluent, ≥ 2.5× is not fluent. Without a baseline it is neutral.
- **Ceilings:** one study day caps mastery at 70, two at 85; only success on three separate days can exceed that.
- **Bands:** weak < 40, developing < 65, good < 80, strong < 90, mastered ≥ 90. **Learned** = mastery ≥ 80, success on ≥ 3 days, ≥ 2 question types and not slow.
- **Schedule:** stages 0 (same day, +4 h), 1, 3, 7, 14, 30, 60 days. A correct answer advances one stage only when the topic is due (two when fast three times in a row); a mistake drops two stages once per day and brings the topic back 4 hours later.
- **Decay:** overdue topics lose 0.5 points per overdue day (max 20) when read; stored mastery is unchanged.

## Daily plan (`plan.rs`, `api.rs`)

`GET /daily` returns today's steps: the next open lesson (level order, placement start honoured) and a mixed practice session. `POST /daily/sessions` snapshots that practice (mode `daily`, no XP, no lesson completion):

- Size: 1.5 items per chosen study minute, 8–25.
- Shares: same-day repetition of new topics 15%, due reviews 40%, weak topics/recurring errors 25%, vocabulary recall 20%. When grammar and vocabulary scores differ by ≥ 10 points, 10% moves toward the weaker skill. Unused capacity flows to the other kinds.
- Per topic at most 2 questions; questions matching the learner's recurring error are preferred (do/does mistakes get do/does and be contrasts), then ones not answered correctly in the last 3 days, then a different question type. Writing and dictation are excluded.
- Items are interleaved so one topic never appears twice in a row when avoidable.
- After a mistake, a different question on the same topic is inserted 3 items later (never immediately), at most 4 per session.

## Profile

`GET /learning/profile`: grammar and vocabulary scores, totals (answered, accuracy, words with ≥ 7-day intervals, topics practised/learned/due), weak/strong/review topics and the most frequent error types over 90 days. Listening, speaking, reading and writing are `null` — they are not measured automatically yet and are never estimated.

## Not yet covered

Listening/speaking (no verified audio or speech assessment), human review of the concept map, and interleaving inside lesson sessions (lessons keep their own completion rules; mixing happens in the daily session).
