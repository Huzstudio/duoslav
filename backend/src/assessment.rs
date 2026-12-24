use crate::content::Question;
use regex::Regex;
use std::{
    collections::{HashMap, HashSet},
    sync::LazyLock,
};
use unicode_normalization::UnicodeNormalization;
static REGIONAL: LazyLock<HashMap<String, String>> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../content/regional-variants.json")).unwrap()
});
static RULES: LazyLock<Vec<(Regex, &'static str)>> = LazyLock::new(|| {
    [
 (r"^(col|hon|fav|flav|harb|hum|lab|neighb|rum|behavi|vap|od|rig|sav|endeav|arm|parl|splend|vig|tum|clam)our","${1}or"),
 (r"(cent|theat|met|lit|fib|spect|somb|calib|meag|lust)re(s)?$","${1}er${2}"),
 (r"^(travel|cancel|label|model|fuel|level|signal|quarrel|dial|total|marvel|counsel|channel|tunnel|equal|rival|pedal|panel)l(ed|ing|er|ers|or|ors|ous)$","${1}${2}"),
 (r"^(\w{2,})is(e|ed|es|ing|ation|ations|er|ers)$","${1}iz${2}"),
 (r"ys(e|ed|es|ing)$","yz${1}")].into_iter().map(|(r,v)|(Regex::new(r).unwrap(),v)).collect()
});
const VOCABULARY: &[&str] = &[
    "apartment",
    "apartments",
    "movie",
    "movies",
    "fall",
    "vacation",
    "vacations",
    "store",
    "stores",
    "pants",
    "soccer",
    "candy",
    "elevator",
    "cookie",
    "cookies",
    "trash",
    "garbage",
    "sidewalk",
    "truck",
    "trucks",
    "fries",
    "farther",
    "farthest",
];
fn fold_vocabulary(words: &mut [String]) {
    let original = words.to_vec();
    for (i, word) in original.iter().enumerate() {
        if !VOCABULARY.contains(&word.as_str()) {
            continue;
        }
        let before = &original[i.saturating_sub(3)..i];
        let previous = i.checked_sub(1).map(|n| original[n].as_str()).unwrap_or("");
        let noun = [
            "a", "an", "the", "this", "that", "these", "those", "my", "your", "his", "her", "our",
            "their", "some",
        ]
        .contains(&previous);
        let allowed = match word.as_str() {
            "fall" => ["in", "during", "last", "next", "this", "every"].contains(&previous),
            "vacation" | "vacations" => {
                noun || ["on", "during", "summer", "winter"].contains(&previous)
            }
            "soccer" => {
                noun || before.iter().any(|w| {
                    ["play", "plays", "playing", "watch", "watching"].contains(&w.as_str())
                })
            }
            "pants" => {
                noun || before
                    .iter()
                    .any(|w| ["wear", "wears", "wearing", "buy", "bought"].contains(&w.as_str()))
            }
            "candy" | "fries" => {
                noun || before
                    .iter()
                    .any(|w| ["eat", "eats", "eating", "like", "likes"].contains(&w.as_str()))
            }
            "farther" | "farthest" => original.iter().any(|w| {
                [
                    "away",
                    "walk",
                    "walked",
                    "distance",
                    "mile",
                    "miles",
                    "kilometer",
                    "kilometers",
                ]
                .contains(&w.as_str())
            }),
            _ => noun,
        };
        if allowed && let Some(v) = REGIONAL.get(word) {
            words[i] = v.clone()
        }
    }
}
fn fold_word(w: &str) -> String {
    if !VOCABULARY.contains(&w)
        && let Some(v) = REGIONAL.get(w)
    {
        return v.clone();
    }
    for (r, v) in RULES.iter() {
        if r.is_match(w) {
            return r.replace(w, *v).into_owned();
        }
    }
    w.to_string()
}
fn number(w: &str) -> Option<u64> {
    [
        "zero",
        "one",
        "two",
        "three",
        "four",
        "five",
        "six",
        "seven",
        "eight",
        "nine",
        "ten",
        "eleven",
        "twelve",
        "thirteen",
        "fourteen",
        "fifteen",
        "sixteen",
        "seventeen",
        "eighteen",
        "nineteen",
    ]
    .iter()
    .position(|n| *n == w)
    .map(|n| n as u64)
    .or(match w {
        "twenty" => Some(20),
        "thirty" => Some(30),
        "forty" => Some(40),
        "fifty" => Some(50),
        "sixty" => Some(60),
        "seventy" => Some(70),
        "eighty" => Some(80),
        "ninety" => Some(90),
        _ => None,
    })
}
fn number_word(w: &str) -> bool {
    number(w).is_some() || ["hundred", "thousand", "million"].contains(&w)
}
fn numbers(words: Vec<String>) -> Vec<String> {
    let mut out = vec![];
    let mut i = 0;
    while i < words.len() {
        if number(&words[i]).is_none() {
            out.push(words[i].clone());
            i += 1;
            continue;
        }
        let (mut total, mut current) = (0u64, 0u64);
        while i < words.len() {
            let w = &words[i];
            if let Some(n) = number(w) {
                let rest = current % 100;
                if !(current == 0
                    || (rest == 0 && n < 100)
                    || (rest >= 20 && rest.is_multiple_of(10) && n < 10))
                {
                    break;
                }
                current = current.saturating_add(n);
            } else if w == "hundred" {
                current = current.max(1).saturating_mul(100)
            } else if w == "thousand" || w == "million" {
                total = total.saturating_add(current.max(1).saturating_mul(if w == "thousand" {
                    1000
                } else {
                    1_000_000
                }));
                current = 0;
            } else if !(w == "and"
                && current >= 100
                && words.get(i + 1).is_some_and(|n| number(n).is_some()))
            {
                break;
            }
            i += 1;
        }
        out.push(total.saturating_add(current).to_string());
    }
    out
}
fn normalize(s: &str, strict: bool, convert_numbers: bool) -> String {
    let s = s
        .to_lowercase()
        .replace('ı', "i")
        .replace(['’', '‘', '`'], "'");
    let mut latin_base = false;
    let decomposed: String = s
        .nfd()
        .filter(|c| {
            if unicode_normalization::char::is_combining_mark(*c) {
                !latin_base
            } else {
                latin_base = c.is_ascii_alphabetic();
                true
            }
        })
        .collect();
    // Recompose preserved Cyrillic marks before punctuation filtering (й/и and ё/е differ).
    let mut s: String = decomposed.nfc().collect();
    if !strict {
        static THOUSANDS: LazyLock<Regex> =
            LazyLock::new(|| Regex::new(r"(\d),(\d{3})\b").unwrap());
        for _ in 0..4 {
            s = THOUSANDS.replace_all(&s, "${1}${2}").into_owned();
        }
        s = s.replace('%', " percent").replace("per cent", "percent");
    }
    let s: String = s
        .chars()
        .map(|c| {
            if c.is_alphanumeric() || c == '\'' || (strict && c == ',') {
                c
            } else {
                ' '
            }
        })
        .collect();
    let mut s = s.split_whitespace().collect::<Vec<_>>().join(" ");
    if !strict {
        for (a, b) in [
            ("e mail", "email"),
            ("web site", "website"),
            ("on line", "online"),
            ("week end", "weekend"),
        ] {
            s = s.replace(a, b)
        }
    }
    let mut words: Vec<String> = s
        .split_whitespace()
        .map(|w| if strict { w.to_string() } else { fold_word(w) })
        .collect();
    if !strict {
        fold_vocabulary(&mut words)
    }
    (if convert_numbers && !strict {
        numbers(words)
    } else {
        words
    })
    .join(" ")
}
static PARTICIPLES: LazyLock<HashSet<String>> = LazyLock::new(|| {
    let supplemental: serde_json::Value =
        serde_json::from_str(include_str!("../content/supplemental.json")).unwrap();
    supplemental["irregularVerbs"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|row| {
            row[2]
                .as_str()
                .unwrap()
                .split('/')
                .map(|v| v.trim().to_lowercase())
                .collect::<Vec<_>>()
        })
        .collect()
});
fn expand_word(w: &str, next: Option<&str>) -> Vec<String> {
    for (k, v) in [
        ("can't", "cannot"),
        ("won't", "will not"),
        ("shan't", "shall not"),
        ("i'm", "i am"),
        ("let's", "let us"),
    ] {
        if k == w {
            return vec![v.into()];
        }
    }
    for (suffix, ending) in [
        ("n't", " not"),
        ("'re", " are"),
        ("'ve", " have"),
        ("'ll", " will"),
    ] {
        if let Some(p) = w.strip_suffix(suffix) {
            return vec![format!("{p}{ending}")];
        }
    }
    if let Some(p) = w.strip_suffix("'s")
        && [
            "he", "she", "it", "that", "there", "what", "who", "where", "here", "how", "this",
        ]
        .contains(&p)
    {
        if next.is_some_and(|n| ["got", "been"].contains(&n)) {
            return vec![format!("{p} has")];
        }
        if next.is_none_or(|n| PARTICIPLES.contains(n) || n.ends_with("ed")) {
            return vec![format!("{p} is"), format!("{p} has")];
        }
        return vec![format!("{p} is")];
    }
    if let Some(p) = w.strip_suffix("'d")
        && ["i", "you", "he", "she", "it", "we", "they"].contains(&p)
    {
        return vec![format!("{p} would"), format!("{p} had")];
    }
    vec![w.into()]
}
fn closed(s: &str) -> String {
    static HYPHEN: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[\w']+(?:-[\w']+)+").unwrap());
    HYPHEN
        .replace_all(s, |c: &regex::Captures| {
            let p: Vec<_> = c[0].split('-').collect();
            if p.iter().all(|w| w.len() == 1) || p.iter().any(|w| number_word(&w.to_lowercase())) {
                c[0].to_string()
            } else {
                p.join("")
            }
        })
        .into_owned()
}
fn omitted_contractions(source: &str) -> Vec<String> {
    const PAIRS: &[(&str, &str, &str)] = &[
        ("i", "am", "im"),
        ("you", "are", "youre"),
        ("we", "are", "were"),
        ("they", "are", "theyre"),
        ("it", "is", "its"),
        ("he", "is", "hes"),
        ("she", "is", "shes"),
        ("that", "is", "thats"),
        ("there", "is", "theres"),
        ("what", "is", "whats"),
        ("who", "is", "whos"),
        ("where", "is", "wheres"),
        ("here", "is", "heres"),
        ("how", "is", "hows"),
        ("do", "not", "dont"),
        ("does", "not", "doesnt"),
        ("did", "not", "didnt"),
        ("is", "not", "isnt"),
        ("are", "not", "arent"),
        ("was", "not", "wasnt"),
        ("were", "not", "werent"),
        ("have", "not", "havent"),
        ("has", "not", "hasnt"),
        ("had", "not", "hadnt"),
        ("will", "not", "wont"),
        ("would", "not", "wouldnt"),
        ("could", "not", "couldnt"),
        ("should", "not", "shouldnt"),
        ("must", "not", "mustnt"),
        ("shall", "not", "shant"),
        ("need", "not", "neednt"),
        ("i", "will", "ill"),
        ("you", "will", "youll"),
        ("he", "will", "hell"),
        ("she", "will", "shell"),
        ("it", "will", "itll"),
        ("we", "will", "well"),
        ("they", "will", "theyll"),
        ("i", "have", "ive"),
        ("you", "have", "youve"),
        ("we", "have", "weve"),
        ("they", "have", "theyve"),
        ("let", "us", "lets"),
    ];
    fn walk<'a>(words: &[&'a str], i: usize, current: &mut Vec<&'a str>, out: &mut Vec<String>) {
        if out.len() >= 128 {
            return;
        }
        if i == words.len() {
            out.push(current.join(" "));
            return;
        }
        current.push(words[i]);
        walk(words, i + 1, current, out);
        current.pop();
        if words[i] == "cannot" {
            current.push("cant");
            walk(words, i + 1, current, out);
            current.pop();
        }
        if let Some(next) = words.get(i + 1) {
            for (a, b, omitted) in PAIRS {
                if words[i] == *a && *next == *b {
                    current.push(omitted);
                    walk(words, i + 2, current, out);
                    current.pop();
                }
            }
            // Auxiliary has can contract; main-verb possession before a noun must remain distinct.
            if *next == "has"
                && words
                    .get(i + 2)
                    .is_some_and(|w| PARTICIPLES.contains(*w) || w.ends_with("ed"))
            {
                let omitted = match words[i] {
                    "he" => Some("hes"),
                    "she" => Some("shes"),
                    "it" => Some("its"),
                    _ => None,
                };
                if let Some(omitted) = omitted {
                    current.push(omitted);
                    walk(words, i + 2, current, out);
                    current.pop();
                }
            }
        }
    }
    let words: Vec<_> = source.split_whitespace().collect();
    let mut out = vec![];
    walk(&words, 0, &mut vec![], &mut out);
    out
}
fn variants(s: &str, strict: bool, expected: bool, convert_numbers: bool) -> HashSet<String> {
    if strict {
        return HashSet::from([normalize(s, true, false)]);
    }
    let mut all = HashSet::new();
    for source in [s.to_string(), closed(s)] {
        let base = normalize(&source, false, convert_numbers);
        let mut out = vec![String::new()];
        let words: Vec<_> = base.split_whitespace().collect();
        for (i, &word) in words.iter().enumerate() {
            let mut options = expand_word(word, words.get(i + 1).copied());
            if expected && word.contains('\'') && options != vec![word.to_string()] {
                options.push(word.replace('\'', ""));
            }
            out = out
                .iter()
                .flat_map(|prefix| {
                    options
                        .iter()
                        .map(move |v| format!("{prefix} {v}").trim().to_string())
                })
                .take(128)
                .collect();
        }
        all.extend(out.into_iter().map(|v| v.replace("can not", "cannot")));
    }
    if expected {
        let mut seeds: Vec<_> = all.iter().cloned().collect();
        seeds.sort();
        for seed in seeds {
            for variant in omitted_contractions(&seed) {
                if all.len() >= 512 {
                    break;
                }
                all.insert(variant);
            }
        }
    }
    all
}
fn same(given: &str, expected: &str, strict: bool) -> bool {
    let number_only = normalize(expected, false, false)
        .split_whitespace()
        .all(|w| number_word(w) || w == "and");
    !variants(given, strict, false, !number_only).is_disjoint(&variants(
        expected,
        strict,
        true,
        !number_only,
    ))
}
fn groupings(words: &[&str], count: usize) -> Vec<Vec<String>> {
    if count == 1 {
        return if words.is_empty() {
            vec![]
        } else {
            vec![vec![words.join(" ")]]
        };
    }
    let mut out = vec![];
    for i in 1..words.len() {
        if words.len() - i < count - 1 {
            break;
        }
        for rest in groupings(&words[i..], count - 1) {
            let mut row = vec![words[..i].join(" ")];
            row.extend(rest);
            out.push(row);
        }
    }
    out
}
fn blank_sentences(prompt: &str, answer: &str, any_split: bool) -> Vec<String> {
    static PAREN: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\s*\([^)]*\)").unwrap());
    let clean = PAREN.replace_all(prompt, "");
    let p: Vec<_> = clean.split("___").collect();
    let count = p.len() - 1;
    let mut out = vec![];
    let fill = |groups: &[String]| {
        let mut s = p[0].to_string();
        for i in 0..count {
            s.push(' ');
            s.push_str(&groups[i]);
            s.push(' ');
            s.push_str(p[i + 1]);
        }
        s
    };
    let middle = normalize(&p[1..p.len() - 1].join(" "), false, true);
    if count == 2
        && !middle.is_empty()
        && format!(" {} ", normalize(answer, false, true)).contains(&format!(" {middle} "))
    {
        out.push(format!("{}{}{}", p[0], answer, p[2]));
    }
    let comma: Vec<String> = answer
        .split(',')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .collect();
    let a = answer.replace(',', " ");
    let words: Vec<_> = a.split_whitespace().collect();
    if comma.len() == count {
        out.push(fill(&comma))
    } else if words.len() == count {
        out.push(fill(
            &words.iter().map(|s| s.to_string()).collect::<Vec<_>>(),
        ))
    } else if any_split && words.len() <= 10 {
        for g in groupings(&words, count) {
            out.push(fill(&g))
        }
    }
    out
}
fn distance(a: &str, b: &str) -> usize {
    let b: Vec<_> = b.chars().collect();
    let mut row: Vec<_> = (0..=b.len()).collect();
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
static KNOWN_WORDS: LazyLock<HashSet<String>> = LazyLock::new(|| {
    let mut words: HashSet<String> = crate::content::bundled()
        .lessons
        .iter()
        .flat_map(|l| {
            l.questions.iter().flat_map(|q| {
                q.answers.iter().flat_map(|a| {
                    normalize(a, false, false)
                        .split_whitespace()
                        .map(str::to_string)
                        .collect::<Vec<_>>()
                })
            })
        })
        .collect();
    words.extend(REGIONAL.keys().cloned());
    words.extend(REGIONAL.values().cloned());
    words.extend(
        [
            "earning", "pubic", "public", "scarce", "scared", "desert", "dessert", "unable",
            "enable", "cannot", "not", "never", "without", "nothing",
        ]
        .into_iter()
        .map(str::to_string),
    );
    words
});
static OPEN_ANSWERS: LazyLock<HashMap<String, Vec<String>>> = LazyLock::new(|| {
    let file: serde_json::Value =
        serde_json::from_str(include_str!("../content/open-answers.json")).unwrap();
    serde_json::from_value(file["templates"].clone()).unwrap()
});

/// Whether a question asks for the learner's own information (a free `{x}` slot).
pub fn is_open(q: &Question) -> bool {
    OPEN_ANSWERS.contains_key(&q.id)
}

/// The words around the slot must match (with the usual tolerance); the slot takes anything.
fn matches_template(value: &str, template: &str) -> bool {
    let Some((before, after)) = template.split_once("{x}") else {
        return same(value, template, false);
    };
    let given = normalize(value, false, false);
    let (before, after) = (
        normalize(before, false, false),
        normalize(after, false, false),
    );
    let Some(rest) = given.strip_prefix(before.as_str()) else {
        return false;
    };
    let Some(slot) = rest.strip_suffix(after.as_str()) else {
        return false;
    };
    // The slot needs a real word, and the template's own words must end where it begins.
    (before.is_empty() || rest.starts_with(' ')) && slot.chars().any(char::is_alphanumeric)
}

/// Per-item results for multi-item exercises (matching pairs, word-bank gaps): one submitted
/// line per item, in order. None for other question types.
pub fn item_results(value: &str, q: &Question) -> Option<Vec<bool>> {
    if !["match", "cloze"].contains(&q.kind.as_str()) {
        return None;
    }
    let given: Vec<&str> = value.split('\n').collect();
    Some(
        q.answers[0]
            .split('\n')
            .enumerate()
            .map(|(i, e)| given.get(i).is_some_and(|g| same(g, e, false)))
            .collect(),
    )
}
pub fn correct(value: &str, q: &Question) -> bool {
    if let Some(items) = item_results(value, q) {
        return value.split('\n').count() == items.len() && items.iter().all(|ok| *ok);
    }
    if let Some(templates) = OPEN_ANSWERS.get(&q.id)
        && templates.iter().any(|t| matches_template(value, t))
    {
        return true;
    }
    // Spelling from letter tiles is exact: no typo tolerance.
    if q.kind == "anagram" {
        return value.trim().to_lowercase() == q.answers[0];
    }
    let prompt = q.source_prompt.as_deref().unwrap_or(&q.prompt);
    if prompt.starts_with("Virgül") {
        let given: Vec<_> = value.split(',').collect();
        return q.answers.iter().any(|a| {
            let expected: Vec<_> = a.split(',').collect();
            given.len() == expected.len()
                && given
                    .iter()
                    .zip(expected)
                    .all(|(g, a)| same(g, a, q.strict_spelling))
        });
    }
    for a in &q.answers {
        if same(value, a, q.strict_spelling) {
            return true;
        }
    }
    if q.kind == "fill" && !q.strict_spelling && (2..=3).contains(&prompt.matches("___").count()) {
        let mine = blank_sentences(prompt, value, true);
        for a in &q.answers {
            for expected in blank_sentences(prompt, a, false) {
                if mine.iter().any(|m| same(m, &expected, false)) {
                    return true;
                }
            }
        }
    }
    // Only one long, unknown English word can be a typo; never change a known word, number, short word or negation.
    if !q.strict_spelling && !["mc", "meaning", "listen_choose"].contains(&q.kind.as_str()) {
        for a in &q.answers {
            let g = normalize(value, false, true);
            let e = normalize(a, false, true);
            let gw: Vec<_> = g.split_whitespace().collect();
            let ew: Vec<_> = e.split_whitespace().collect();
            if gw.len() != ew.len() {
                continue;
            }
            let diffs: Vec<_> = gw.iter().zip(ew).filter(|(g, e)| **g != *e).collect();
            if diffs.len() != 1 {
                continue;
            }
            let (g, e) = diffs[0];
            if g.len() >= 6
                && e.len() >= 6
                && g.chars().next() == e.chars().next()
                && !KNOWN_WORDS.contains(*g)
                && g.chars().all(|c| c.is_ascii_alphabetic())
                && e.chars().all(|c| c.is_ascii_alphabetic())
                && !g.contains("not")
                && !e.contains("not")
                && distance(g, e) == 1
            {
                return true;
            }
        }
    }
    false
}
#[cfg(test)]
mod tests {
    use super::*;
    fn q(a: &str, strict: bool) -> Question {
        Question {
            id: "test".into(),
            kind: "fill".into(),
            prompt: "".into(),
            answers: a.split(" / ").map(str::to_string).collect(),
            explanation: "".into(),
            options: vec![],
            words: vec![],
            strict_spelling: strict,
            availability: "ready".into(),
            ru: serde_json::Value::Null,
            source_prompt: None,
        }
    }
    #[test]
    fn personal_answers_accept_any_value_in_the_slot() {
        let mut city = q("I'm from Istanbul. / I am from Istanbul.", false);
        city.id = "98-15".into();
        city.kind = "reply".into();
        for ok in [
            "I'm from bursa",
            "I am from Bursa.",
            "i'm from New York",
            "I'm from Kadıköy, Istanbul",
            "I come from Ankara",
            "I'm from Istanbul.",
        ] {
            assert!(correct(ok, &city), "{ok}");
        }
        for wrong in [
            "I from Bursa",
            "I'm from",
            "I'm from .",
            "Bursa",
            "I'm fromBursa",
            "I am Bursa",
        ] {
            assert!(!correct(wrong, &city), "{wrong}");
        }
        assert!(is_open(&city));
        let mut time = q("At seven.", false);
        time.id = "91-14".into();
        assert!(correct("At 6:30", &time) && correct("I usually get up at half past six.", &time));
        let mut other = q("I'm from Istanbul.", false);
        other.id = "x".into();
        assert!(
            !correct("I'm from Bursa", &other),
            "only listed questions are open"
        );
    }

    #[test]
    fn every_open_template_belongs_to_a_ready_question_and_accepts_its_key() {
        let lessons = crate::content::bundled().lessons;
        for (id, templates) in OPEN_ANSWERS.iter() {
            let q = lessons
                .iter()
                .flat_map(|l| &l.questions)
                .find(|q| &q.id == id)
                .unwrap_or_else(|| panic!("{id} missing"));
            assert_eq!(q.availability, "ready", "{id}");
            assert!(
                templates.iter().all(|t| t.matches("{x}").count() == 1),
                "{id}"
            );
            assert!(q.answers.iter().all(|a| correct(a, q)), "{id}");
        }
    }

    #[test]
    fn generated_exercises_assess_per_item_and_spell_exactly() {
        let mut m = q("grup\nses\nşarkı sözleri", false);
        m.kind = "match".into();
        assert!(correct("grup\nses\nşarkı sözleri", &m));
        assert!(correct("Grup\nses\nŞarkı sözleri", &m));
        assert!(!correct("ses\ngrup\nşarkı sözleri", &m));
        assert!(!correct("grup\nses", &m));
        assert_eq!(
            item_results("ses\nses\nşarkı sözleri", &m),
            Some(vec![false, true, true])
        );
        let mut a = q("guitar", true);
        a.kind = "anagram".into();
        assert!(correct("Guitar", &a));
        assert!(!correct("guitra", &a));
        assert_eq!(item_results("guitar", &a), None);
    }
    #[test]
    fn omissions_without_penalty() {
        for (a, b) in [
            ("It's cold.", "its cold"),
            ("I don't know.", "i dont know"),
            ("I'm ready.", "im ready"),
            ("I'm ready.", "I am ready"),
            ("It’s cold.", "it is cold"),
        ] {
            assert!(correct(b, &q(a, false)), "{a} / {b}")
        }
    }
    #[test]
    fn meaning_and_target_distinctions() {
        for (a, b, s) in [
            ("It isn't cold.", "its cold", false),
            ("its", "it's", true),
            ("it's", "its", true),
            ("its tail", "it's tail", false),
            ("seven", "7", false),
            ("I have 15 books", "I have 50 books", false),
            ("I can swim", "I can't swim", false),
            ("work", "word", false),
            ("I am learning English", "I am earning English", false),
        ] {
            assert!(!correct(b, &q(a, s)), "{a} / {b}")
        }
    }
    #[test]
    fn bounded_typo() {
        assert!(correct(
            "I visitted my aunt",
            &q("I visited my aunt", false)
        ));
        assert!(!correct(
            "I am earning English",
            &q("I am learning English", false)
        ));
    }
    #[test]
    fn legacy_regressions() {
        let fixtures: serde_json::Value =
            serde_json::from_str(include_str!("../content/assessment-regressions.json")).unwrap();
        for f in fixtures.as_array().unwrap() {
            let mut q = q(f["expected"].as_str().unwrap(), false);
            q.prompt = f["prompt"].as_str().unwrap().into();
            assert_eq!(
                correct(f["given"].as_str().unwrap(), &q),
                f["correct"].as_bool().unwrap(),
                "{f}"
            );
        }
    }
    #[test]
    fn accent_tolerance_preserves_russian_meaning() {
        assert!(correct("I work in a cafe", &q("I work in a café", false)));
        assert!(correct(
            "We live in Kadikoy",
            &q("We live in Kadıköy", false)
        ));
        assert!(correct("ЭТО МОЙ БРАТ.", &q("Это мой брат", false)));
        assert!(!correct("Это мои брат", &q("Это мой брат", false)));
        assert!(!correct("все", &q("всё", false)));
    }
    #[test]
    fn omissions_match_uncontracted_expected_context() {
        for (given, expected) in [
            ("i dont know", "I do not know."),
            ("its cold", "It is cold."),
            ("im ready", "I am ready."),
            ("he hasnt arrived", "He has not arrived."),
            ("i cant swim", "I cannot swim."),
            ("hes got a car", "He has got a car."),
            ("hes begun", "He has begun."),
            ("He has gone", "He's gone"),
            ("its sunny and it is warm", "It is sunny and it is warm."),
        ] {
            assert!(correct(given, &q(expected, false)), "{given} / {expected}");
        }
        for (given, expected, strict) in [
            ("its cold", "It is not cold", false),
            ("its a red tail", "It has a red tail", false),
            ("it's a red tail", "It has a red tail", false),
            ("It has cold", "It's cold", false),
            ("it's tail", "its tail", false),
            ("im ready", "I am ready", true),
        ] {
            assert!(
                !correct(given, &q(expected, strict)),
                "{given} / {expected}"
            );
        }
    }
    #[test]
    fn regional_vocabulary_preserves_context() {
        for (given, expected) in [
            ("I shop data safely", "I store data safely"),
            ("The road is apartment", "The road is flat"),
            ("I might autumn today", "I might fall today"),
            ("We need farther evidence", "We need further evidence"),
        ] {
            assert!(!correct(given, &q(expected, false)), "{given} / {expected}");
        }
        for (given, expected) in [
            ("The store had closed", "The shop had closed"),
            ("We spent a lot on vacation", "We spent a lot on holiday"),
            ("We travel in fall", "We travel in autumn"),
            ("Take the elevator", "Take the lift"),
        ] {
            assert!(correct(given, &q(expected, false)), "{given} / {expected}");
        }
    }
    #[test]
    fn source_contraction_targets_are_strict() {
        let c = crate::content::bundled();
        let q = c
            .lessons
            .iter()
            .find(|l| l.id == "94")
            .unwrap()
            .questions
            .iter()
            .find(|q| q.id == "94-4")
            .unwrap();
        assert!(q.strict_spelling);
        assert!(!correct("I'm", q));
        assert!(correct("I am", q));
    }
    #[test]
    fn russian_canonical_answers_and_meaning_keys() {
        for l in crate::content::bundled().lessons {
            let localized = crate::content::localized(l, "ru");
            for q in localized.questions {
                if q.availability == "ready" {
                    for answer in &q.answers {
                        assert!(correct(answer, &q), "{}: {}", q.id, answer);
                    }
                }
            }
        }
        let l = crate::content::localized(
            crate::content::bundled()
                .lessons
                .into_iter()
                .find(|l| l.id == "83")
                .unwrap(),
            "ru",
        );
        let q = l.questions.iter().find(|q| q.id == "83-13").unwrap();
        assert!(correct("Увидимся позже!", q));
        assert!(!correct("Sonra görüşürüz!", q));
    }
    #[test]
    fn all_canonical_answers_assess() {
        for l in crate::content::bundled().lessons {
            for q in l.questions {
                if q.availability == "ready" {
                    for answer in &q.answers {
                        assert!(correct(answer, &q), "{}: {}", q.id, answer)
                    }
                }
            }
        }
    }
}
