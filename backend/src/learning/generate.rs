//! Exercises generated from existing lesson vocabulary and reading texts, so one word is met in
//! several ways (recognise → spell → recall → use in context) without authoring new content.
//! Shuffles are seeded by the item id: the same item always looks the same.
use crate::content::Question;
use serde_json::Value;
use sha2::{Digest, Sha256};

/// Words practised together in one matching exercise.
pub const MATCH_SIZE: usize = 4;
pub const MIN_MATCH_SIZE: usize = 3;
/// Letter tiles stay manageable on a phone; longer words and phrases are typed instead.
pub const ANAGRAM_LETTERS: std::ops::RangeInclusive<usize> = 3..=12;
/// Gaps in one word-bank text, and how many of them it needs to be worth doing.
pub const MAX_CLOZE_GAPS: usize = 4;
pub const MIN_CLOZE_GAPS: usize = 2;

/// Deterministic Fisher–Yates; never returns the original order for two or more items.
fn shuffle<T: Clone + PartialEq>(items: &[T], seed: &str) -> Vec<T> {
    let digest = Sha256::digest(seed.as_bytes());
    let mut state = u64::from_le_bytes(digest[..8].try_into().unwrap()) | 1;
    let mut out = items.to_vec();
    for i in (1..out.len()).rev() {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        out.swap(i, (state % (i as u64 + 1)) as usize);
    }
    if out.len() > 1 && out == items {
        out.rotate_left(1);
    }
    out
}

fn first_form(word: &str) -> &str {
    word.split(" / ").next().unwrap_or(word).trim()
}

/// A ready, automatically assessed question with a single (possibly multi-line) answer.
fn question(id: String, kind: &str, answer: String) -> Question {
    Question {
        id,
        kind: kind.into(),
        prompt: String::new(),
        answers: vec![answer],
        explanation: String::new(),
        options: vec![],
        words: vec![],
        strict_spelling: false,
        availability: "ready".into(),
        ru: Value::Null,
        source_prompt: None,
    }
}

/// Spell the word from its letters, prompted by its meaning: recall with scaffolding.
pub fn anagram(entry: &Value) -> Option<Question> {
    // A word listed with alternatives ("start / finish") has a combined meaning; it is typed instead.
    let word = entry["word"].as_str()?.trim();
    if !word.chars().all(|c| c.is_ascii_alphabetic()) || !ANAGRAM_LETTERS.contains(&word.len()) {
        return None;
    }
    let id = format!("{}:spell", entry["id"].as_str()?);
    let letters: Vec<String> = word.to_lowercase().chars().map(String::from).collect();
    if letters.iter().all(|l| *l == letters[0]) {
        return None;
    }
    let tiles = shuffle(&letters, &id);
    let example = entry["example"].as_str().unwrap_or(word).to_string();
    Some(Question {
        prompt: entry["meaning"].as_str()?.to_string(),
        explanation: example,
        words: tiles,
        strict_spelling: true,
        ..question(id, "anagram", word.to_lowercase())
    })
}

/// Match English words (left, in order) with their meanings (shuffled): recognition.
/// The answer is one meaning per line in the order of the words.
pub fn matching(entries: &[&Value]) -> Option<Question> {
    if entries.len() < MIN_MATCH_SIZE {
        return None;
    }
    let pairs: Vec<(String, String)> = entries
        .iter()
        .map(|e| {
            Some((
                e["word"].as_str()?.trim().to_string(),
                e["meaning"].as_str()?.trim().to_string(),
            ))
        })
        .collect::<Option<_>>()?;
    let meanings: Vec<String> = pairs.iter().map(|p| p.1.clone()).collect();
    // Identical meanings would make the key ambiguous.
    if meanings
        .iter()
        .enumerate()
        .any(|(i, m)| meanings[..i].contains(m))
    {
        return None;
    }
    let ids: Vec<&str> = entries.iter().filter_map(|e| e["id"].as_str()).collect();
    let id = format!("{}:match", ids.join("+"));
    let options = shuffle(&meanings, &id);
    let explanation = pairs
        .iter()
        .map(|(w, m)| format!("{w} — {m}"))
        .collect::<Vec<_>>()
        .join("\n");
    Some(Question {
        explanation,
        options,
        words: pairs.into_iter().map(|p| p.0).collect(),
        ..question(id, "match", meanings.join("\n"))
    })
}

fn sentences(text: &str) -> Vec<&str> {
    let mut out = vec![];
    let mut start = 0;
    for (i, c) in text.char_indices() {
        if matches!(c, '.' | '!' | '?') {
            let s = text[start..=i].trim();
            if !s.is_empty() {
                out.push(s);
            }
            start = i + 1;
        }
    }
    if !text[start..].trim().is_empty() {
        out.push(text[start..].trim());
    }
    out
}

/// Byte range of `word` as a whole word in `sentence`, ignoring case.
fn find_word(sentence: &str, word: &str) -> Option<std::ops::Range<usize>> {
    let lower = sentence.to_lowercase();
    let target = word.to_lowercase();
    let mut from = 0;
    while let Some(pos) = lower[from..].find(&target) {
        let start = from + pos;
        let end = start + target.len();
        let before = lower[..start]
            .chars()
            .last()
            .is_none_or(|c| !c.is_alphanumeric());
        let after = lower[end..]
            .chars()
            .next()
            .is_none_or(|c| !c.is_alphanumeric());
        if before && after {
            return Some(start..end);
        }
        from = end;
    }
    None
}

/// Complete a passage of the lesson's own reading text from a word bank (the lesson's words,
/// plus one unused word as a distractor when available). One answer per gap, one per line.
pub fn word_bank(lesson_id: &str, text: &str, entries: &[&Value]) -> Option<Question> {
    let words: Vec<String> = entries
        .iter()
        .filter_map(|e| e["word"].as_str().map(|w| first_form(w).to_string()))
        .collect();
    let mut gapped: Vec<String> = vec![];
    let mut original: Vec<&str> = vec![];
    let mut used: Vec<String> = vec![];
    for s in sentences(text) {
        if used.len() == MAX_CLOZE_GAPS {
            break;
        }
        let hit = words
            .iter()
            .filter(|w| !used.contains(w))
            .find_map(|w| find_word(s, w).map(|r| (w.clone(), r)));
        if let Some((w, range)) = hit {
            gapped.push(format!("{}___{}", &s[..range.start], &s[range.end..]));
            original.push(s);
            used.push(w);
        } else if !gapped.is_empty() {
            // Keep the passage continuous between the first and last gap.
            gapped.push(s.to_string());
            original.push(s);
        }
    }
    while gapped.last().is_some_and(|s| !s.contains("___")) {
        gapped.pop();
        original.pop();
    }
    if used.len() < MIN_CLOZE_GAPS {
        return None;
    }
    let id = format!("{lesson_id}:bank");
    let mut bank = used.clone();
    if let Some(extra) = words.iter().find(|w| !used.contains(w)) {
        bank.push(extra.clone());
    }
    let options = shuffle(&bank, &id);
    Some(Question {
        prompt: gapped.join(" "),
        explanation: original.join(" "),
        options,
        ..question(id, "cloze", used.join("\n"))
    })
}

/// Spoken sentences longer than this are not used for dictation at beginner pace.
pub const MAX_DICTATION_WORDS: usize = 8;
/// Options in a listen-and-choose-the-meaning exercise.
pub const LISTEN_OPTIONS: usize = 3;

/// Device-voice audio for a generated item. The text is the answer source, so these items are
/// used only in practice that earns no XP and completes no lesson (D-028).
pub fn speech(text: &str) -> Value {
    serde_json::json!({"status":"synthesized","url":null,"slow_url":null,"speech_text":text})
}

/// Hear an English sentence, choose its meaning among the lesson's other example translations.
pub fn listen_choose(id: String, en: &str, meaning: &str, others: &[&str]) -> Option<Question> {
    let mut options: Vec<String> = vec![meaning.to_string()];
    options.extend(
        others
            .iter()
            .filter(|o| **o != meaning)
            .take(LISTEN_OPTIONS - 1)
            .map(|o| o.to_string()),
    );
    if options.len() < LISTEN_OPTIONS || en.trim().is_empty() {
        return None;
    }
    let options = shuffle(&options, &id);
    Some(Question {
        options,
        explanation: en.to_string(),
        ..question(id, "listen_choose", meaning.to_string())
    })
}

/// Hear a short sentence and type it.
pub fn dictation(id: String, text: &str) -> Option<Question> {
    let words = text.split_whitespace().count();
    (2..=MAX_DICTATION_WORDS)
        .contains(&words)
        .then(|| Question {
            explanation: text.to_string(),
            ..question(id, "dict", text.to_string())
        })
}

/// Hear a sentence, type the word missing from its written form.
pub fn listen_gap(id: String, sentence: &str, word: &str) -> Option<Question> {
    if word.contains(' ') || word.contains('/') {
        return None;
    }
    let range = find_word(sentence, word)?;
    let gapped = format!("{}___{}", &sentence[..range.start], &sentence[range.end..]);
    let answer = sentence[range].to_string();
    Some(Question {
        prompt: gapped,
        explanation: sentence.to_string(),
        ..question(id, "listen_gap", answer)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    fn entry(id: &str, word: &str, meaning: &str) -> Value {
        json!({"id":id,"word":word,"meaning":meaning,"example":format!("I like the {word}.")})
    }
    #[test]
    fn shuffles_are_stable_and_never_the_original_order() {
        let items: Vec<u32> = (0..5).collect();
        assert_eq!(shuffle(&items, "a"), shuffle(&items, "a"));
        assert_ne!(shuffle(&items, "a"), items);
        let mut sorted = shuffle(&items, "b");
        sorted.sort();
        assert_eq!(sorted, items);
        assert_eq!(shuffle(&[1, 2], "x").len(), 2);
    }
    #[test]
    fn anagram_uses_single_words_only() {
        let q = anagram(&entry("50:v:0", "Guitar", "gitar")).unwrap();
        assert_eq!(
            (q.kind.as_str(), q.prompt.as_str(), q.answers[0].as_str()),
            ("anagram", "gitar", "guitar")
        );
        let mut letters = q.words.clone();
        letters.sort();
        assert_eq!(letters.concat(), "agirtu");
        assert!(q.strict_spelling);
        assert!(anagram(&entry("x", "lead singer", "solist")).is_none());
        assert!(anagram(&entry("x", "go", "gitmek")).is_none());
        assert!(anagram(&entry("x", "start / finish", "başlamak / bitirmek")).is_none());
    }
    #[test]
    fn matching_keeps_words_in_order_and_needs_distinct_meanings() {
        let es = [
            entry("a", "band", "grup"),
            entry("b", "voice", "ses"),
            entry("c", "lyrics", "şarkı sözleri"),
        ];
        let refs: Vec<&Value> = es.iter().collect();
        let q = matching(&refs).unwrap();
        assert_eq!(q.words, ["band", "voice", "lyrics"]);
        assert_eq!(q.answers[0], "grup\nses\nşarkı sözleri");
        assert_ne!(q.options, ["grup", "ses", "şarkı sözleri"]);
        assert!(q.explanation.contains("voice — ses"));
        assert!(matching(&refs[..2]).is_none());
        let dup = [
            entry("a", "band", "grup"),
            entry("b", "group", "grup"),
            entry("c", "voice", "ses"),
        ];
        assert!(matching(&dup.iter().collect::<Vec<_>>()).is_none());
    }
    #[test]
    fn word_bank_gaps_whole_words_in_a_continuous_passage() {
        let text = "Deniz is new in Bristol. Her neighbour is Leo. The weather is nice. Leo is a teacher at the station school.";
        let es = [
            entry("1", "neighbour", "komşu"),
            entry("2", "station", "istasyon"),
            entry("3", "teacher", "öğretmen"),
            entry("4", "colleague", "iş arkadaşı"),
        ];
        let q = word_bank("skills-a1-x", text, &es.iter().collect::<Vec<_>>()).unwrap();
        assert_eq!(
            q.prompt,
            "Her ___ is Leo. The weather is nice. Leo is a teacher at the ___ school."
        );
        assert_eq!(q.answers[0], "neighbour\nstation");
        assert_eq!(q.options.len(), 3, "two answers plus one distractor");
        assert!(q.options.contains(&"teacher".to_string()));
        assert!(
            word_bank(
                "x",
                "Nothing relevant here.",
                &es.iter().collect::<Vec<_>>()
            )
            .is_none()
        );
        assert!(find_word("A teachers' room.", "teacher").is_none());
    }
    #[test]
    fn real_lessons_yield_assessable_exercises() {
        let expansion: Vec<crate::content::Lesson> =
            serde_json::from_value(crate::expansion::bundle()["lessons"].clone()).unwrap();
        let legacy = crate::content::bundled().lessons;
        let (mut banks, mut matches, mut spells) = (0, 0, 0);
        for l in legacy.iter().chain(&expansion) {
            let raw = serde_json::to_value(l).unwrap();
            let words = crate::practice::vocabulary_rows(vec![raw], "tr").unwrap();
            let refs: Vec<&Value> = words.iter().collect();
            let check = |q: &Question| {
                assert!(
                    crate::assessment::correct(&q.answers[0], q),
                    "{} {}",
                    q.id,
                    q.answers[0]
                )
            };
            if let Some(q) = l.material["text"]
                .as_str()
                .and_then(|t| word_bank(&l.id, t, &refs))
            {
                check(&q);
                banks += 1;
            }
            if refs.len() >= MIN_MATCH_SIZE
                && let Some(q) = matching(&refs[..refs.len().min(MATCH_SIZE)])
            {
                check(&q);
                matches += 1;
            }
            for q in refs.iter().filter_map(|w| anagram(w)) {
                check(&q);
                spells += 1;
            }
        }
        eprintln!(
            "generated from real content: {banks} word banks, {matches} matching groups, {spells} spelling items"
        );
        assert!(banks >= 40, "{banks} word-bank passages");
        assert!(matches >= 100, "{matches} matching groups");
        assert!(spells >= 500, "{spells} spelling items");
    }
    #[test]
    fn listening_items_hide_nothing_but_the_audio_carries_the_answer() {
        let q = listen_choose(
            "l:listen:0".into(),
            "Good morning, Mr Brown.",
            "Günaydın, Bay Brown.",
            &["İyi geceler.", "Merhaba!"],
        )
        .unwrap();
        assert_eq!(
            (q.kind.as_str(), q.answers[0].as_str()),
            ("listen_choose", "Günaydın, Bay Brown.")
        );
        assert_eq!(q.options.len(), LISTEN_OPTIONS);
        assert!(listen_choose("x".into(), "Hi.", "Selam.", &["Selam."]).is_none());
        assert_eq!(
            dictation("d".into(), "I have two brothers.")
                .unwrap()
                .answers[0],
            "I have two brothers."
        );
        assert!(dictation("d".into(), "one two three four five six seven eight nine").is_none());
        let g = listen_gap("g".into(), "My neighbour is Leo.", "neighbour").unwrap();
        assert_eq!(
            (g.prompt.as_str(), g.answers[0].as_str()),
            ("My ___ is Leo.", "neighbour")
        );
        assert!(listen_gap("g".into(), "My friend is Leo.", "neighbour").is_none());
        assert_eq!(speech("Hi")["status"], "synthesized");
    }
}
