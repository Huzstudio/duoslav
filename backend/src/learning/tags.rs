//! Content tags derived deterministically from lesson structure and the curated concept map
//! (`content/concepts.json`): which skill a question exercises and which grammar concept it
//! targets. Mixed checkpoint/test questions are assigned a concept only when exactly one
//! candidate concept of their module (or level) matches best; otherwise they stay untagged.
use crate::content::{Lesson, Question};
use regex::Regex;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::sync::LazyLock;

/// Words of context before a multiple-choice question that make it a reading task.
pub const READING_CONTEXT_WORDS: usize = 30;
/// Prompt phrases used by authored vocabulary-in-context questions.
const VOCABULARY_CUES: &[&str] = &["anlamında kullanılan", "в значении"];
/// Lesson kinds whose questions mix earlier concepts.
const MIXED_KINDS: &[&str] = &["checkpoint", "test"];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Skill {
    Grammar,
    Vocabulary,
    Reading,
    Listening,
    Writing,
}
impl Skill {
    pub fn code(self) -> &'static str {
        match self {
            Self::Grammar => "grammar",
            Self::Vocabulary => "vocabulary",
            Self::Reading => "reading",
            Self::Listening => "listening",
            Self::Writing => "writing",
        }
    }
}

#[derive(Deserialize)]
struct RawConcept {
    id: String,
    level: String,
    title: HashMap<String, String>,
    lessons: Vec<String>,
    patterns: Vec<String>,
    requires: Vec<String>,
}
pub struct Concept {
    pub id: String,
    pub level: String,
    pub title_tr: String,
    pub title_ru: String,
    pub lessons: Vec<String>,
    /// (matches the prompt instead of the answer, pattern)
    pub patterns: Vec<(bool, Regex)>,
    pub requires: Vec<String>,
}
impl Concept {
    pub fn title(&self, locale: &str) -> &str {
        if locale == "ru" {
            &self.title_ru
        } else {
            &self.title_tr
        }
    }
}

pub static CONCEPTS: LazyLock<Vec<Concept>> = LazyLock::new(|| {
    #[derive(Deserialize)]
    struct File {
        concepts: Vec<RawConcept>,
    }
    let file: File = serde_json::from_str(include_str!("../../content/concepts.json"))
        .expect("valid concept map");
    file.concepts
        .into_iter()
        .map(|c| Concept {
            title_tr: c.title["tr"].clone(),
            title_ru: c.title["ru"].clone(),
            patterns: c
                .patterns
                .iter()
                .map(|p| match p.strip_prefix("prompt:") {
                    Some(rest) => (true, Regex::new(rest).expect("valid concept pattern")),
                    None => (false, Regex::new(p).expect("valid concept pattern")),
                })
                .collect(),
            id: c.id,
            level: c.level,
            lessons: c.lessons,
            requires: c.requires,
        })
        .collect()
});

pub fn concept(id: &str) -> Option<&'static Concept> {
    CONCEPTS.iter().find(|c| c.id == id)
}

/// Concepts a whole lesson teaches, in map order.
pub fn lesson_concepts(lesson_id: &str) -> Vec<&'static Concept> {
    CONCEPTS
        .iter()
        .filter(|c| c.lessons.iter().any(|l| l == lesson_id))
        .collect()
}

/// Lessons sharing a module with each legacy lesson (checkpoints review their module).
static MODULE_SIBLINGS: LazyLock<HashMap<String, Vec<String>>> = LazyLock::new(|| {
    let raw: serde_json::Value =
        serde_json::from_str(include_str!("../../content/curriculum.json")).unwrap();
    let mut out = HashMap::new();
    for m in raw["modules"].as_array().unwrap() {
        let units: Vec<String> = m["units"]
            .as_array()
            .unwrap()
            .iter()
            .map(|u| u.as_i64().unwrap().to_string())
            .collect();
        for u in &units {
            out.insert(u.clone(), units.clone());
        }
    }
    out
});

fn source_prompt(q: &Question) -> &str {
    q.source_prompt.as_deref().unwrap_or(&q.prompt)
}

pub fn skill(lesson_kind: &str, q: &Question) -> Skill {
    let prompt = source_prompt(q);
    match q.kind.as_str() {
        "dict" | "listen_choose" | "listen_gap" => Skill::Listening,
        "write" => Skill::Writing,
        "match" | "anagram" | "cloze" => Skill::Vocabulary,
        "mc" if prompt
            .rfind("\n\n")
            .is_some_and(|i| prompt[..i].split_whitespace().count() >= READING_CONTEXT_WORDS) =>
        {
            Skill::Reading
        }
        _ if lesson_kind == "vocab"
            || q.kind == "meaning"
            || VOCABULARY_CUES.iter().any(|c| prompt.contains(c)) =>
        {
            Skill::Vocabulary
        }
        _ => Skill::Grammar,
    }
}

/// Pronoun contractions are expanded so "it's raining" reads as a verb form, not a possessive.
fn expand_contractions(text: &str) -> String {
    static SUBJECT_S: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"\b(it|he|she|that|what|there|who|where|here|how)'s\b").unwrap()
    });
    let text = SUBJECT_S.replace_all(text, "$1 is");
    text.replace("i'm", "i am").replace("'re", " are")
}

/// The candidate whose pattern matches the longest span of the expected answer (or, for
/// `prompt:` patterns, of the prompt), if unique.
fn best_match(
    candidates: &[&'static Concept],
    prompt: &str,
    answer: &str,
) -> Option<&'static Concept> {
    let answer = expand_contractions(&answer.to_lowercase().replace('’', "'"));
    let text = answer.trim().trim_end_matches(['.', '!']);
    let prompt = prompt.to_lowercase();
    let mut scored: Vec<(usize, &'static Concept)> = candidates
        .iter()
        .filter_map(|c| {
            c.patterns
                .iter()
                .filter_map(|(on_prompt, p)| {
                    p.find(if *on_prompt { &prompt } else { text })
                        .map(|m| m.len())
                })
                .max()
                .map(|n| (n, *c))
        })
        .collect();
    scored.sort_by_key(|s| std::cmp::Reverse(s.0));
    match scored.as_slice() {
        [(n, c), rest @ ..] if rest.first().is_none_or(|(m, _)| m < n) => Some(*c),
        _ => None,
    }
}

/// The grammar concept a question targets (grammar questions only).
pub fn question_concept(lesson: &Lesson, q: &Question) -> Option<&'static Concept> {
    let kind = lesson.material["kind"].as_str().unwrap_or("grammar");
    if skill(kind, q) != Skill::Grammar {
        return None;
    }
    let answer = q.answers.first()?;
    if MIXED_KINDS.contains(&kind) {
        let mut seen = HashSet::new();
        let candidates: Vec<&'static Concept> = match MODULE_SIBLINGS.get(&lesson.id) {
            Some(siblings) if kind == "checkpoint" => siblings
                .iter()
                .flat_map(|s| lesson_concepts(s))
                .filter(|c| seen.insert(c.id.as_str()))
                .collect(),
            _ => CONCEPTS
                .iter()
                .filter(|c| c.level == lesson.level)
                .collect(),
        };
        return best_match(&candidates, source_prompt(q), answer);
    }
    let own = lesson_concepts(&lesson.id);
    match own.as_slice() {
        [] => None,
        [one] => Some(*one),
        many => best_match(many, source_prompt(q), answer).or(Some(many[0])),
    }
}

pub struct Tags {
    pub skill: Skill,
    pub concept: Option<&'static str>,
}
pub fn tag(lesson: &Lesson, q: &Question) -> Tags {
    let kind = lesson.material["kind"].as_str().unwrap_or("grammar");
    Tags {
        skill: skill(kind, q),
        concept: question_concept(lesson, q).map(|c| c.id.as_str()),
    }
}

/// Every bundled question tagged with each concept: (lesson id, question id, lesson level).
/// Lets practice draw a different question on the same point from another lesson.
/// (lesson id, question id, lesson level)
pub type TaggedQuestion = (String, String, String);
pub static CONCEPT_QUESTIONS: LazyLock<HashMap<&'static str, Vec<TaggedQuestion>>> =
    LazyLock::new(|| {
        let mut out: HashMap<&'static str, Vec<TaggedQuestion>> = HashMap::new();
        let expansion: Vec<Lesson> =
            serde_json::from_value(crate::expansion::bundle()["lessons"].clone()).unwrap();
        for l in crate::content::bundled()
            .lessons
            .into_iter()
            .chain(expansion)
        {
            for q in &l.questions {
                if let Some(c) = question_concept(&l, q) {
                    out.entry(c.id.as_str()).or_default().push((
                        l.id.clone(),
                        q.id.clone(),
                        l.level.clone(),
                    ));
                }
            }
        }
        out
    });

#[cfg(test)]
mod tests {
    use super::*;
    fn all_lessons() -> Vec<Lesson> {
        let expansion: Vec<Lesson> =
            serde_json::from_value(crate::expansion::bundle()["lessons"].clone()).unwrap();
        crate::content::bundled()
            .lessons
            .into_iter()
            .chain(expansion)
            .collect()
    }
    #[test]
    fn concept_map_is_consistent() {
        let lessons: HashSet<String> = all_lessons().into_iter().map(|l| l.id).collect();
        let ids: HashSet<&str> = CONCEPTS.iter().map(|c| c.id.as_str()).collect();
        assert_eq!(ids.len(), CONCEPTS.len(), "duplicate concept ids");
        for c in CONCEPTS.iter() {
            assert!(!c.title_tr.is_empty() && !c.title_ru.is_empty(), "{}", c.id);
            for l in &c.lessons {
                assert!(lessons.contains(l), "{} maps unknown lesson {l}", c.id);
            }
            for r in &c.requires {
                assert!(ids.contains(r.as_str()), "{} requires unknown {r}", c.id);
            }
        }
        // Prerequisites must not form cycles.
        fn visit<'a>(id: &'a str, path: &mut Vec<&'a str>) {
            assert!(!path.contains(&id), "cycle through {id}");
            path.push(id);
            for r in &concept(id).unwrap().requires {
                visit(r, path);
            }
            path.pop();
        }
        for c in CONCEPTS.iter() {
            visit(&c.id, &mut vec![]);
        }
    }
    #[test]
    fn skills_follow_question_and_lesson_kind() {
        let l = crate::content::bundled()
            .lessons
            .into_iter()
            .find(|l| l.id == "50")
            .unwrap();
        let q = &l.questions[0];
        assert_eq!(tag(&l, q).skill, Skill::Grammar);
        assert_eq!(tag(&l, q).concept, Some("articles"));
        let mut reading = q.clone();
        reading.kind = "mc".into();
        reading.prompt = format!("{}\n\nWho is Leo?", "word ".repeat(READING_CONTEXT_WORDS));
        assert_eq!(skill("real", &reading), Skill::Reading);
        let mut dict = q.clone();
        dict.kind = "dict".into();
        assert_eq!(skill("grammar", &dict), Skill::Listening);
        assert_eq!(skill("vocab", q), Skill::Vocabulary);
    }
    #[test]
    fn checkpoint_questions_get_their_module_concepts() {
        let lessons = crate::content::bundled().lessons;
        let cp = lessons.iter().find(|l| l.id == "99").unwrap();
        let concept_of = |id: &str| {
            question_concept(cp, cp.questions.iter().find(|q| q.id == id).unwrap())
                .map(|c| c.id.as_str())
        };
        assert_eq!(concept_of("99-0"), Some("to_be"));
        assert_eq!(concept_of("99-4"), Some("possessive_adjectives"));
        assert_eq!(concept_of("99-5"), Some("plural_nouns"));
    }
    #[test]
    fn coverage_of_automatic_grammar_questions() {
        let (mut grammar, mut tagged) = (0, 0);
        for l in all_lessons() {
            for q in l.questions.iter().filter(|q| q.availability == "ready") {
                let t = tag(&l, q);
                if t.skill == Skill::Grammar
                    && !["real", "skills", "vocab"]
                        .contains(&l.material["kind"].as_str().unwrap_or("grammar"))
                {
                    grammar += 1;
                    tagged += usize::from(t.concept.is_some());
                }
            }
        }
        // Grammar lessons are mapped wholesale; most mixed checkpoint questions resolve uniquely.
        assert!(
            tagged * 100 >= grammar * 80,
            "{tagged}/{grammar} grammar questions tagged"
        );
        assert!(CONCEPT_QUESTIONS["to_be"].len() > 20);
    }
}
#[cfg(test)]
mod report {
    #[test]
    #[ignore = "manual coverage report"]
    fn print_report() {
        use super::*;
        let expansion: Vec<Lesson> =
            serde_json::from_value(crate::expansion::bundle()["lessons"].clone()).unwrap();
        let mut counts: HashMap<String, (usize, usize)> = HashMap::new();
        let mut skills: HashMap<&str, usize> = HashMap::new();
        for l in crate::content::bundled()
            .lessons
            .into_iter()
            .chain(expansion)
        {
            let kind = l.material["kind"].as_str().unwrap_or("grammar").to_string();
            for q in l.questions.iter().filter(|q| q.availability == "ready") {
                let t = tag(&l, q);
                *skills.entry(t.skill.code()).or_default() += 1;
                if t.skill == Skill::Grammar {
                    let e = counts.entry(kind.clone()).or_default();
                    e.0 += 1;
                    e.1 += usize::from(t.concept.is_some());
                }
                if ["99", "111", "122", "142", "162", "180"].contains(&l.id.as_str()) {
                    eprintln!(
                        "{} {:?} | {} | {}",
                        q.id,
                        t.concept,
                        q.prompt
                            .replace('\n', " ")
                            .chars()
                            .take(45)
                            .collect::<String>(),
                        q.answers[0]
                    );
                }
            }
        }
        eprintln!("{skills:?}\n{counts:?}");
    }
}
