//! Speaking practice: questions from lesson dialogues, answered aloud (browser transcription)
//! or typed, with at most three short, high-precision feedback points. Pronunciation and
//! fluency are not assessed and nothing about the voice is stored.
use super::tags;
use crate::{AppState, auth, content, error::*};
use axum::{
    Json,
    extract::{Query, State},
    http::HeaderMap,
};
use regex::Regex;
use serde::Deserialize;
use serde_json::{Value, json};
use std::{collections::HashSet, sync::LazyLock};

/// Feedback points shown after an answer; more would overwhelm a beginner.
pub const MAX_ISSUES: usize = 3;
/// Prompts offered per lesson.
pub const PROMPTS_PER_LESSON: usize = 3;
/// Dialogue questions longer than this are not used as prompts.
pub const MAX_PROMPT_WORDS: usize = 14;
pub const MAX_TRANSCRIPT_CHARS: usize = 2000;

/// Shortest useful answer per level: a beginner answers in a short sentence, later levels say more.
pub fn min_words(level: &str) -> usize {
    match level {
        "P0" => 2,
        "L0" => 3,
        "L1" => 5,
        "L2" => 7,
        _ => 10,
    }
}

pub struct Prompt {
    pub id: String,
    pub question: String,
    pub model: String,
}

fn speech_text(line: &str) -> &str {
    line.split_once(':').map_or(line, |(_, t)| t).trim()
}

/// Questions in a lesson's dialogue whose next line answers them.
pub fn prompts(lesson: &content::Lesson) -> Vec<Prompt> {
    let lines: Vec<&str> = lesson.material["real"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .collect();
    lines
        .windows(2)
        .enumerate()
        .filter_map(|(i, w)| {
            let q = speech_text(w[0]);
            // A line may greet first ("Hi! Where are you from?"): keep only its last sentence.
            let q = q.rsplit_once(['.', '!']).map_or(q, |(_, rest)| rest).trim();
            (q.ends_with('?') && (2..=MAX_PROMPT_WORDS).contains(&q.split_whitespace().count()))
                .then(|| Prompt {
                    id: format!("{}:speak:{i}", lesson.id),
                    question: q.to_string(),
                    model: speech_text(w[1]).to_string(),
                })
        })
        .take(PROMPTS_PER_LESSON)
        .collect()
}

static VERBS: LazyLock<(HashSet<String>, HashSet<String>)> = LazyLock::new(|| {
    let supplemental: Value =
        serde_json::from_str(include_str!("../../content/supplemental.json")).unwrap();
    let (mut base, mut past) = (HashSet::new(), HashSet::new());
    for row in supplemental["irregularVerbs"].as_array().unwrap() {
        if let (Some(b), Some(p)) = (row[0].as_str(), row[1].as_str()) {
            base.insert(b.trim().to_lowercase());
            past.extend(p.split('/').map(|v| v.trim().to_lowercase()));
        }
    }
    base.extend(
        [
            "like", "love", "live", "work", "play", "watch", "want", "need", "study", "cook",
            "walk", "talk", "visit", "listen", "start", "finish", "help", "travel", "open",
            "close", "stay", "use", "wait", "dance", "call", "clean",
        ]
        .map(String::from),
    );
    (base, past)
});

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Issue {
    TooShort,
    ThirdPersonS,
    DidWithPast,
    PastTimePresentVerb,
    BeWithVerb,
    ArticleJob,
    TargetStructure,
}
impl Issue {
    pub fn code(self) -> &'static str {
        match self {
            Self::TooShort => "too_short",
            Self::ThirdPersonS => "third_person_s",
            Self::DidWithPast => "did_with_past",
            Self::PastTimePresentVerb => "past_time_present_verb",
            Self::BeWithVerb => "be_with_verb",
            Self::ArticleJob => "article_job",
            Self::TargetStructure => "target_structure",
        }
    }
    pub fn message(self, locale: &str, min: usize, target: &str) -> String {
        let ru = locale == "ru";
        match self {
            Self::TooShort if ru => format!("Ответь полнее: хотя бы {min} слов(а), целым предложением."),
            Self::TooShort => format!("Daha uzun cevap ver: en az {min} kelimelik tam bir cümle kur."),
            Self::ThirdPersonS if ru => "После he/she/it глагол в Present Simple получает -s: She works here.".into(),
            Self::ThirdPersonS => "he/she/it ile Present Simple'da fiil -s alır: She works here.".into(),
            Self::DidWithPast if ru => "После did глагол в начальной форме: Did you go? I didn't see.".into(),
            Self::DidWithPast => "did'den sonra fiil yalın kalır: Did you go? I didn't see.".into(),
            Self::PastTimePresentVerb if ru => "Ты говоришь о прошлом (yesterday, last…): используй прошедшее время: I went, I visited.".into(),
            Self::PastTimePresentVerb => "Geçmişten bahsediyorsun (yesterday, last…): geçmiş zaman kullan: I went, I visited.".into(),
            Self::BeWithVerb if ru => "С глаголом действия не нужен am/is/are: I like…, не I am like…".into(),
            Self::BeWithVerb => "Eylem fiiliyle am/is/are kullanılmaz: I like…, I am like… değil.".into(),
            Self::ArticleJob if ru => "Перед профессией нужен a/an: I am a teacher.".into(),
            Self::ArticleJob => "Meslekten önce a/an gerekir: I am a teacher.".into(),
            Self::TargetStructure if ru => format!("Попробуй использовать тему урока: {target}."),
            Self::TargetStructure => format!("Dersin yapısını kullanmayı dene: {target}."),
        }
    }
}

static WORDS: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[a-z']+").unwrap());
const JOBS: &[&str] = &[
    "teacher", "doctor", "student", "engineer", "nurse", "driver", "lawyer", "designer", "waiter",
    "cook", "pilot", "farmer", "manager", "writer", "singer", "artist",
];
const PAST_MARKERS: &[&str] = &["yesterday", "ago", "last"];

/// High-precision checks only; when unsure, say nothing. Grammar points come first, then the
/// target structure, then length.
pub fn issues(transcript: &str, level: &str, target: Option<&tags::Concept>) -> Vec<Issue> {
    let text = transcript.to_lowercase().replace('’', "'");
    let words: Vec<&str> = WORDS.find_iter(&text).map(|m| m.as_str()).collect();
    // Pair checks never cross a sentence or clause boundary.
    let clauses: Vec<Vec<&str>> = text
        .split(['.', ',', '!', '?', ';'])
        .map(|c| WORDS.find_iter(c).map(|m| m.as_str()).collect())
        .collect();
    let (base, past) = &*VERBS;
    let mut out = vec![];
    // A subject opening its clause (or after a linking word) followed by a bare verb; after an
    // auxiliary ("does she finish", "what's he like") or "that" (subjunctive) it is correct.
    let openers = [
        "and", "but", "because", "so", "then", "when", "if", "yes", "no", "also",
    ];
    if clauses.iter().any(|c| {
        c.windows(2).enumerate().any(|(i, w)| {
            ["he", "she", "it"].contains(&w[0])
                && base.contains(w[1])
                && !["be", "can", "will", "must", "should", "like"].contains(&w[1])
                && (i == 0 || openers.contains(&c[i - 1]))
        })
    }) {
        out.push(Issue::ThirdPersonS);
    }
    // "did you went", "didn't went": the past form right after did + subject or after didn't.
    let pronouns = ["i", "you", "he", "she", "it", "we", "they"];
    let past_only = |w: &str| past.contains(w) && !base.contains(w);
    if clauses.iter().any(|c| {
        c.windows(3)
            .any(|w| w[0] == "did" && pronouns.contains(&w[1]) && past_only(w[2]))
            || c.windows(2).any(|w| w[0] == "didn't" && past_only(w[1]))
    }) {
        out.push(Issue::DidWithPast);
    }
    let past_time = words.iter().any(|w| PAST_MARKERS.contains(w));
    let past_verb = words.iter().any(|w| {
        (past.contains(*w) && !base.contains(*w))
            || ["was", "were", "did", "didn't", "wasn't", "weren't"].contains(w)
            || (w.ends_with("ed") && w.len() > 4)
    });
    if past_time && !past_verb && words.iter().any(|w| base.contains(*w)) {
        out.push(Issue::PastTimePresentVerb);
    }
    // Words that are also adjectives ("the gym is open") are left out.
    let adjectives = ["open", "close", "clean", "free", "used", "going"];
    let pairs = || words.windows(2).map(|w| (w[0], w[1]));
    if pairs().any(|(b, v)| {
        [
            "am", "is", "are", "i'm", "he's", "she's", "you're", "we're", "they're",
        ]
        .contains(&b)
            && base.contains(v)
            && !adjectives.contains(&v)
    }) {
        out.push(Issue::BeWithVerb);
    }
    if words.windows(3).any(|w| {
        ["i", "he", "she"].contains(&w[0]) && ["am", "is"].contains(&w[1]) && JOBS.contains(&w[2])
    }) || pairs().any(|(b, j)| ["i'm", "he's", "she's"].contains(&b) && JOBS.contains(&j))
    {
        out.push(Issue::ArticleJob);
    }
    // Only suggest the target structure when nothing more specific was found: a slip in the
    // structure ("she finish") already shows the learner tried it.
    if out.is_empty()
        && let Some(c) = target
        && !c.patterns.is_empty()
        && words.len() >= min_words(level)
        && !c
            .patterns
            .iter()
            .any(|(on_prompt, p)| !on_prompt && p.is_match(&text))
    {
        out.push(Issue::TargetStructure);
    }
    if words.len() < min_words(level) {
        out.push(Issue::TooShort);
    }
    out.truncate(MAX_ISSUES);
    out
}

/// Feedback JSON shared by the speaking endpoint and daily speaking items.
pub fn feedback(
    transcript: &str,
    lesson: &content::Lesson,
    model: &str,
    locale: &str,
    duration_ms: Option<u32>,
) -> Value {
    let target = tags::lesson_concepts(&lesson.id).into_iter().next();
    let found = issues(transcript, &lesson.level, target);
    let min = min_words(&lesson.level);
    let title = target.map(|c| c.title(locale)).unwrap_or("");
    let words = WORDS.find_iter(&transcript.to_lowercase()).count();
    let wpm = duration_ms
        .filter(|ms| *ms >= 1000)
        .map(|ms| (words as f64 * 60_000.0 / f64::from(ms)).round() as i64);
    json!({
        "issues":found.iter().map(|i|json!({"code":i.code(),"message":i.message(locale,min,title)})).collect::<Vec<_>>(),
        "word_count":words,
        "words_per_minute":wpm,
        "target_concept":target.map(|c|c.id.as_str()),
        "model_answer":model,
        "not_assessed":["pronunciation","fluency"],
    })
}

#[derive(Deserialize)]
pub struct PromptQuery {
    lesson_id: String,
}
pub async fn lesson_prompts(
    State(s): State<AppState>,
    h: HeaderMap,
    Query(q): Query<PromptQuery>,
) -> ApiResult<Json<Value>> {
    let who = auth::identity(&s, &h, false).await?;
    let lesson = content::localized(
        content::get(&s.pool, &q.lesson_id, None).await?,
        &who.locale,
    );
    let items: Vec<Value> = prompts(&lesson)
        .iter()
        .map(|p| json!({"id":p.id,"question":p.question}))
        .collect();
    Ok(Json(
        json!({"lesson_id":lesson.id,"level":lesson.level,"prompts":items}),
    ))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FeedbackRequest {
    prompt_id: String,
    transcript: String,
    duration_ms: Option<u32>,
}
/// Stateless: the transcript is checked and discarded; no audio ever reaches the server.
pub async fn check(
    State(s): State<AppState>,
    h: HeaderMap,
    Json(b): Json<FeedbackRequest>,
) -> ApiResult<Json<Value>> {
    let who = auth::identity(&s, &h, true).await?;
    auth::limit(&s, &format!("speaking:{}", who.id), 60).await?;
    if b.transcript.trim().is_empty() || b.transcript.len() > MAX_TRANSCRIPT_CHARS {
        return Err(bad("invalid_transcript"));
    }
    let lesson_id = b.prompt_id.split(":speak:").next().ok_or_else(missing)?;
    let lesson = content::localized(content::get(&s.pool, lesson_id, None).await?, &who.locale);
    let prompt = prompts(&lesson)
        .into_iter()
        .find(|p| p.id == b.prompt_id)
        .ok_or_else(missing)?;
    Ok(Json(feedback(
        &b.transcript,
        &lesson,
        &prompt.model,
        &who.locale,
        b.duration_ms,
    )))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn codes(t: &str, level: &str, concept: Option<&str>) -> Vec<&'static str> {
        issues(t, level, concept.and_then(tags::concept))
            .into_iter()
            .map(Issue::code)
            .collect()
    }
    #[test]
    fn prompts_come_from_dialogue_questions_with_their_replies() {
        let l = crate::content::bundled()
            .lessons
            .into_iter()
            .find(|l| l.id == "83")
            .unwrap();
        let p = prompts(&l);
        assert!(!p.is_empty());
        assert!(
            p.iter()
                .all(|p| p.question.ends_with('?') && !p.model.is_empty())
        );
        assert_eq!(p[0].question, "How are you?");
    }
    #[test]
    fn common_beginner_slips_are_named_once_each() {
        assert_eq!(codes("She work in a bank.", "L0", None), ["third_person_s"]);
        assert_eq!(
            codes("Did you went to the cinema?", "L1", None),
            ["did_with_past"]
        );
        assert_eq!(
            codes("Yesterday I go to the park with my friends.", "L1", None),
            ["past_time_present_verb"]
        );
        assert_eq!(
            codes("I am like coffee very much.", "L0", None),
            ["be_with_verb"]
        );
        assert_eq!(codes("I am teacher in Izmir.", "L0", None), ["article_job"]);
        assert_eq!(codes("Yes.", "L0", None), ["too_short"]);
    }
    #[test]
    fn correct_answers_get_no_invented_problems() {
        for ok in [
            "She works in a bank.",
            "Yesterday I went to the park.",
            "I like coffee very much.",
            "I am a teacher.",
            "I didn't see him last week.",
            "He can swim very well.",
        ] {
            assert_eq!(codes(ok, "L0", None), Vec::<&str>::new(), "{ok}");
        }
    }
    #[test]
    fn target_structure_is_suggested_only_for_full_answers_without_it() {
        assert_eq!(
            codes(
                "I like football and music a lot.",
                "L1",
                Some("past_simple")
            ),
            ["target_structure"]
        );
        assert_eq!(
            codes(
                "I watched a film and played football.",
                "L1",
                Some("past_simple")
            ),
            Vec::<&str>::new()
        );
        assert_eq!(codes("Football.", "L1", Some("past_simple")), ["too_short"]);
        assert_eq!(
            codes(
                "She finish at eight in the evening.",
                "L0",
                Some("present_simple")
            ),
            ["third_person_s"]
        );
        assert!(
            issues(
                "She work. He go. Did you went? I am like it. Yesterday I go.",
                "L2",
                None
            )
            .len()
                <= MAX_ISSUES
        );
    }
    #[test]
    fn grammar_checks_rarely_flag_authored_dialogue_lines() {
        let expansion: Vec<content::Lesson> =
            serde_json::from_value(crate::expansion::bundle()["lessons"].clone()).unwrap();
        let (mut lines, mut flagged) = (0, vec![]);
        for l in crate::content::bundled().lessons.iter().chain(&expansion) {
            for line in l.material["real"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(Value::as_str)
            {
                let t = speech_text(line);
                lines += 1;
                let grammar: Vec<Issue> = issues(t, "L0", None)
                    .into_iter()
                    .filter(|i| !matches!(i, Issue::TooShort | Issue::TargetStructure))
                    .collect();
                if !grammar.is_empty() {
                    flagged.push(format!("{grammar:?} {t}"));
                }
            }
        }
        eprintln!(
            "{} of {lines} authored lines flagged\n{}",
            flagged.len(),
            flagged.join("\n")
        );
        assert!(flagged.len() * 100 <= lines, "{} of {lines}", flagged.len());
    }
}
