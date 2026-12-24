//! Deterministic classification of an incorrect answer against its accepted answers.
//! Only token-level evidence is used; when nothing specific matches, no type is claimed.
use serde::Serialize;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ErrorType {
    ToBeVsDo,
    DoDoesConfusion,
    DidVsDo,
    SubjectPronoun,
    ObjectPronoun,
    Possessive,
    WordOrder,
    QuestionForm,
    Article,
    Plural,
    Preposition,
    VerbForm,
    Tense,
    Spelling,
    Vocabulary,
    ThisThatTheseThose,
    NegativeForm,
}

impl ErrorType {
    pub const ALL: [ErrorType; 17] = [
        Self::ToBeVsDo,
        Self::DoDoesConfusion,
        Self::DidVsDo,
        Self::SubjectPronoun,
        Self::ObjectPronoun,
        Self::Possessive,
        Self::WordOrder,
        Self::QuestionForm,
        Self::Article,
        Self::Plural,
        Self::Preposition,
        Self::VerbForm,
        Self::Tense,
        Self::Spelling,
        Self::Vocabulary,
        Self::ThisThatTheseThose,
        Self::NegativeForm,
    ];
    pub fn code(self) -> &'static str {
        match self {
            Self::ToBeVsDo => "TO_BE_VS_DO",
            Self::DoDoesConfusion => "DO_DOES_CONFUSION",
            Self::DidVsDo => "DID_VS_DO",
            Self::SubjectPronoun => "SUBJECT_PRONOUN",
            Self::ObjectPronoun => "OBJECT_PRONOUN",
            Self::Possessive => "POSSESSIVE",
            Self::WordOrder => "WORD_ORDER",
            Self::QuestionForm => "QUESTION_FORM",
            Self::Article => "ARTICLE",
            Self::Plural => "PLURAL",
            Self::Preposition => "PREPOSITION",
            Self::VerbForm => "VERB_FORM",
            Self::Tense => "TENSE",
            Self::Spelling => "SPELLING",
            Self::Vocabulary => "VOCABULARY",
            Self::ThisThatTheseThose => "THIS_THAT_THESE_THOSE",
            Self::NegativeForm => "NEGATIVE_FORM",
        }
    }
    pub fn from_code(code: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|e| e.code() == code)
    }
    /// Tokens whose presence in an answer makes a question a useful probe or contrast for this error.
    pub fn probe_tokens(self) -> &'static [&'static str] {
        match self {
            Self::ToBeVsDo => &[
                "do", "does", "am", "is", "are", "don't", "doesn't", "isn't", "aren't",
            ],
            Self::DoDoesConfusion => &["do", "does", "don't", "doesn't"],
            Self::DidVsDo => &["did", "didn't", "do", "does"],
            Self::SubjectPronoun | Self::ObjectPronoun => {
                &["me", "him", "her", "us", "them", "he", "she", "we", "they"]
            }
            Self::Possessive => &["my", "your", "his", "her", "its", "our", "their"],
            Self::Article => &["a", "an", "the"],
            Self::ThisThatTheseThose => &["this", "that", "these", "those"],
            Self::NegativeForm => &["not", "don't", "doesn't", "isn't", "aren't", "didn't"],
            Self::Preposition => PREPOSITIONS,
            _ => &[],
        }
    }
}

const BE: &[&str] = &[
    "am", "is", "are", "was", "were", "be", "i'm", "you're", "he's", "she's", "it's", "we're",
    "they're", "isn't", "aren't", "wasn't", "weren't",
];
const DO: &[&str] = &["do", "does", "did", "don't", "doesn't", "didn't"];
const ARTICLES: &[&str] = &["a", "an", "the"];
const DEMONSTRATIVES: &[&str] = &["this", "that", "these", "those"];
const SUBJECT: &[&str] = &["i", "you", "he", "she", "it", "we", "they"];
const OBJECT: &[&str] = &["me", "you", "him", "her", "it", "us", "them"];
const POSSESSIVE: &[&str] = &[
    "my", "your", "his", "her", "its", "our", "their", "mine", "yours", "hers", "ours", "theirs",
];
const PREPOSITIONS: &[&str] = &[
    "in", "on", "at", "to", "for", "from", "with", "by", "of", "about", "into", "onto", "under",
    "over", "between", "behind", "near", "since", "during", "until", "till",
];
const NEGATIONS: &[&str] = &["not", "no", "never"];
const PAST_MARKERS: &[&str] = &[
    "was", "were", "did", "had", "went", "will", "would", "has", "have",
];
/// A word this short or shorter is never treated as a typo of another word.
const MIN_TYPO_LENGTH: usize = 4;
const MAX_TYPO_DISTANCE: usize = 2;

fn tokens(s: &str) -> Vec<String> {
    let s = s.to_lowercase().replace(['’', '‘', '`'], "'");
    s.split(|c: char| !(c.is_alphanumeric() || c == '\''))
        .filter(|w| !w.is_empty())
        .map(|w| w.trim_matches('\'').to_string())
        .filter(|w| !w.is_empty())
        .collect()
}
fn negated(ws: &[String]) -> bool {
    ws.iter()
        .any(|w| NEGATIONS.contains(&w.as_str()) || w.ends_with("n't"))
}
fn is(set: &[&str], w: &str) -> bool {
    set.contains(&w)
}
fn edit_distance(a: &str, b: &str) -> usize {
    let b: Vec<char> = b.chars().collect();
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for (i, x) in a.chars().enumerate() {
        let mut prev = row[0];
        row[0] = i + 1;
        for (j, y) in b.iter().enumerate() {
            let old = row[j + 1];
            row[j + 1] = (row[j + 1] + 1)
                .min(row[j] + 1)
                .min(prev + usize::from(x != *y));
            prev = old;
        }
    }
    row[b.len()]
}
/// Same stem with an inflectional ending difference (likes/like, worked/work, studies/study).
fn inflection(given: &str, expected: &str) -> Option<(&'static str, &'static str)> {
    const ENDINGS: &[&str] = &["ies", "ied", "ing", "es", "ed", "s", "d", ""];
    for e in ENDINGS {
        for g in ENDINGS {
            if e == g {
                continue;
            }
            let (Some(es), Some(gs)) = (expected.strip_suffix(e), given.strip_suffix(g)) else {
                continue;
            };
            let stem = |s: &str, ending: &str| {
                if ending.starts_with('i') {
                    format!("{s}y")
                } else {
                    s.to_string()
                }
            };
            if es.len() >= 2 && stem(es, e) == stem(gs, g) {
                return Some((g, e));
            }
        }
    }
    None
}
fn classify_pair(given: &str, expected: &str, previous: Option<&str>) -> Option<ErrorType> {
    let (g, e) = (given, expected);
    if (is(BE, g) && is(DO, e)) || (is(DO, g) && is(BE, e)) {
        return Some(ErrorType::ToBeVsDo);
    }
    let did = |w: &str| w == "did" || w == "didn't";
    if is(DO, g) && is(DO, e) {
        return Some(if did(g) != did(e) {
            ErrorType::DidVsDo
        } else {
            ErrorType::DoDoesConfusion
        });
    }
    if is(ARTICLES, g) && is(ARTICLES, e) {
        return Some(ErrorType::Article);
    }
    if is(DEMONSTRATIVES, g) && is(DEMONSTRATIVES, e) {
        return Some(ErrorType::ThisThatTheseThose);
    }
    if is(POSSESSIVE, e) && (is(POSSESSIVE, g) || is(SUBJECT, g) || is(OBJECT, g)) {
        return Some(ErrorType::Possessive);
    }
    if is(OBJECT, e) && !is(SUBJECT, e) && (is(SUBJECT, g) || is(OBJECT, g)) {
        return Some(ErrorType::ObjectPronoun);
    }
    if is(SUBJECT, e) && (is(SUBJECT, g) || is(OBJECT, g) || is(POSSESSIVE, g)) {
        return Some(ErrorType::SubjectPronoun);
    }
    if is(PREPOSITIONS, g) && is(PREPOSITIONS, e) {
        return Some(ErrorType::Preposition);
    }
    if is(PAST_MARKERS, g) != is(PAST_MARKERS, e)
        && (is(BE, g) || is(BE, e) || is(DO, g) || is(DO, e))
    {
        return Some(ErrorType::Tense);
    }
    if let Some((ge, ee)) = inflection(g, e) {
        let past = |s: &str| s == "ed" || s == "d" || s == "ied";
        if past(ge) != past(ee) {
            return Some(ErrorType::Tense);
        }
        let counted = previous.is_some_and(|p| {
            is(ARTICLES, p)
                || is(DEMONSTRATIVES, p)
                || p.parse::<u32>().is_ok()
                || ["two", "three", "many", "some", "few", "several"].contains(&p)
        });
        return Some(if counted {
            ErrorType::Plural
        } else {
            ErrorType::VerbForm
        });
    }
    if g.len() >= MIN_TYPO_LENGTH
        && e.len() >= MIN_TYPO_LENGTH
        && g.chars().next() == e.chars().next()
        && edit_distance(g, e) <= MAX_TYPO_DISTANCE
    {
        return Some(ErrorType::Spelling);
    }
    None
}
fn classify_against(given: &[String], expected: &[String]) -> Option<ErrorType> {
    if given == expected {
        return None;
    }
    if negated(given) != negated(expected) {
        return Some(ErrorType::NegativeForm);
    }
    let mut gs = given.to_vec();
    let mut es = expected.to_vec();
    gs.sort();
    es.sort();
    if gs == es {
        let auxiliary_first = |ws: &[String]| {
            ws.first().is_some_and(|w| {
                is(BE, w) || is(DO, w) || ["can", "will", "have", "has"].contains(&w.as_str())
            })
        };
        return Some(if auxiliary_first(expected) != auxiliary_first(given) {
            ErrorType::QuestionForm
        } else {
            ErrorType::WordOrder
        });
    }
    if given.len() == expected.len() {
        let diffs: Vec<usize> = (0..given.len())
            .filter(|&i| given[i] != expected[i])
            .collect();
        if diffs.len() == 1 {
            let i = diffs[0];
            let previous = i.checked_sub(1).map(|p| expected[p].as_str());
            return classify_pair(&given[i], &expected[i], previous)
                .or(Some(ErrorType::Vocabulary));
        }
        // Several differing words that are all the same kind of slip (e.g. two articles).
        let kinds: Vec<_> = diffs
            .iter()
            .map(|&i| {
                classify_pair(
                    &given[i],
                    &expected[i],
                    i.checked_sub(1).map(|p| expected[p].as_str()),
                )
            })
            .collect();
        if let Some(Some(first)) = kinds.first()
            && kinds.iter().all(|k| *k == Some(*first))
        {
            return Some(*first);
        }
        return None;
    }
    // One word missing or added: articles and auxiliaries are the usual culprits.
    let (long, short) = if given.len() > expected.len() {
        (given, expected)
    } else {
        (expected, given)
    };
    if long.len() == short.len() + 1 {
        let extra = (0..long.len()).find(|&i| {
            let mut rest = long.to_vec();
            rest.remove(i);
            rest == short
        })?;
        let w = long[extra].as_str();
        return if is(ARTICLES, w) {
            Some(ErrorType::Article)
        } else if is(BE, w) || is(DO, w) {
            let other = short.iter().any(|t| is(BE, t) || is(DO, t));
            Some(if other {
                ErrorType::ToBeVsDo
            } else {
                ErrorType::QuestionForm
            })
        } else if is(PREPOSITIONS, w) {
            Some(ErrorType::Preposition)
        } else {
            None
        };
    }
    None
}
/// Classify against the closest accepted answer (fewest differing tokens).
pub fn classify(submitted: &str, accepted: &[String]) -> Option<ErrorType> {
    let given = tokens(submitted);
    if given.is_empty() {
        return None;
    }
    let mut best: Option<(usize, Vec<String>)> = None;
    for a in accepted {
        let expected = tokens(a);
        let mut distance = given.len().abs_diff(expected.len()) * 2;
        distance += given.iter().zip(&expected).filter(|(g, e)| g != e).count();
        if best.as_ref().is_none_or(|(d, _)| distance < *d) {
            best = Some((distance, expected));
        }
    }
    classify_against(&given, &best?.1)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn c(given: &str, expected: &str) -> Option<&'static str> {
        classify(given, &[expected.to_string()]).map(ErrorType::code)
    }
    #[test]
    fn auxiliary_confusions() {
        assert_eq!(
            c("Are you like coffee?", "Do you like coffee?"),
            Some("TO_BE_VS_DO")
        );
        assert_eq!(c("Do you tired?", "Are you tired?"), Some("TO_BE_VS_DO"));
        assert_eq!(
            c("Do she work here?", "Does she work here?"),
            Some("DO_DOES_CONFUSION")
        );
        assert_eq!(
            c("Do you go there yesterday?", "Did you go there yesterday?"),
            Some("DID_VS_DO")
        );
        assert_eq!(c("Is", "Does"), Some("TO_BE_VS_DO"));
        assert_eq!(
            c("You like coffee?", "Do you like coffee?"),
            Some("QUESTION_FORM")
        );
    }
    #[test]
    fn grammar_word_classes() {
        assert_eq!(c("I have a apple", "I have an apple"), Some("ARTICLE"));
        assert_eq!(c("She is doctor", "She is a doctor"), Some("ARTICLE"));
        assert_eq!(
            c("These book is mine", "This book is mine"),
            Some("THIS_THAT_THESE_THOSE")
        );
        assert_eq!(
            c("I see he every day", "I see him every day"),
            Some("OBJECT_PRONOUN")
        );
        assert_eq!(
            c("Him is my friend", "He is my friend"),
            Some("SUBJECT_PRONOUN")
        );
        assert_eq!(c("This is she bag", "This is her bag"), Some("POSSESSIVE"));
        assert_eq!(c("I live on Bursa", "I live in Bursa"), Some("PREPOSITION"));
        assert_eq!(c("She like tea", "She likes tea"), Some("VERB_FORM"));
        assert_eq!(c("I have two cat", "I have two cats"), Some("PLURAL"));
        assert_eq!(c("I work yesterday", "I worked yesterday"), Some("TENSE"));
        assert_eq!(c("She is happy", "She isn't happy"), Some("NEGATIVE_FORM"));
    }
    #[test]
    fn order_spelling_vocabulary() {
        assert_eq!(
            c("Where you are from?", "Where are you from?"),
            Some("WORD_ORDER")
        );
        assert_eq!(
            c("You are from Izmir?", "Are you from Izmir?"),
            Some("QUESTION_FORM")
        );
        assert_eq!(c("beatiful", "beautiful"), Some("SPELLING"));
        assert_eq!(c("I am hungry", "I am tired"), Some("VOCABULARY"));
    }
    #[test]
    fn closest_answer_and_unclassifiable() {
        let answers = vec![
            "Do you like coffee?".to_string(),
            "Do you like tea?".to_string(),
        ];
        assert_eq!(
            classify("Are you like tea?", &answers),
            Some(ErrorType::ToBeVsDo)
        );
        assert_eq!(c("", "Do you like coffee?"), None);
        assert_eq!(
            c("completely different words here", "Do you like coffee?"),
            None
        );
        assert_eq!(ErrorType::from_code("ARTICLE"), Some(ErrorType::Article));
    }
}
