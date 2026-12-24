//! Supplemental role-play snapshots hide correctness keys until each answer is assessed.
use crate::{AppState, content::Question, error::*, learning::generate};
use axum::{
    Json,
    extract::{Query, State},
};
use serde::Deserialize;
use serde_json::{Value, json};
use std::sync::LazyLock;
static SOURCE: LazyLock<Value> =
    LazyLock::new(|| serde_json::from_str(include_str!("../content/supplemental.json")).unwrap());
static RU: LazyLock<Value> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../content/supplemental-ru.json")).unwrap()
});
static TRANSLATIONS: LazyLock<Value> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../content/dialogue-translations.json")).unwrap()
});
#[derive(Deserialize)]
pub struct Locale {
    locale: Option<String>,
}
pub async fn catalogue(
    Query(q): Query<Locale>,
    State(_): State<AppState>,
) -> ApiResult<Json<Value>> {
    let locale = q.locale.as_deref().unwrap_or("tr");
    if !["tr", "ru"].contains(&locale) {
        return Err(bad("invalid_locale"));
    }
    Ok(Json(
        json!({"items":SOURCE["dialogues"].as_array().unwrap().iter().map(|d|{let id=d["id"].as_str().unwrap();json!({"id":id,"title":if locale=="ru"{&RU["dialogues"][id]["title"]}else{&d["title"]},"level":d["level"],"focus":d["focus"],"steps":d["steps"].as_array().unwrap().len()})}).collect::<Vec<_>>()}),
    ))
}
pub async fn verbs(Query(q): Query<Locale>, State(s): State<AppState>) -> ApiResult<Json<Value>> {
    let locale = q.locale.as_deref().unwrap_or("tr");
    if !["tr", "ru"].contains(&locale) {
        return Err(bad("invalid_locale"));
    }
    Ok(Json(
        json!({"items":SOURCE["irregularVerbs"].as_array().unwrap().iter().map(|v|json!({"base":v[0],"past":v[1],"participle":v[2],"meaning":if locale=="ru"{&RU["verbs"][v[0].as_str().unwrap()]}else{&v[3]},"audio":s.ready_audio.resolve(if locale=="ru"{RU["verbs"][v[0].as_str().unwrap()].as_str().unwrap()}else{v[3].as_str().unwrap()},if locale=="ru"{"ru_RU-denis-medium"}else{"tr_TR-dfki-medium"})})).collect::<Vec<_>>()}),
    ))
}
pub fn items(id: &str, locale: &str) -> ApiResult<Vec<Value>> {
    let d = SOURCE["dialogues"]
        .as_array()
        .unwrap()
        .iter()
        .find(|d| d["id"] == id)
        .ok_or_else(missing)?;
    let title = if locale == "ru" {
        RU["dialogues"][id]["title"].as_str().unwrap()
    } else {
        d["title"].as_str().unwrap()
    };
    let mut out = vec![];
    for (index, step) in d["steps"].as_array().unwrap().iter().enumerate() {
        let options = step["options"].as_array().unwrap();
        let correct = options.iter().find(|o| o["ok"] == true).unwrap();
        let canonical = correct["text"].as_str().unwrap();
        let npc = step["npc"].as_str().unwrap();
        let mut choices: Vec<String> = options
            .iter()
            .map(|o| o["text"].as_str().unwrap().to_string())
            .collect();
        let shift = (index + 1) % choices.len();
        choices.rotate_left(shift);
        let rule = if locale == "ru" {
            RU["dialogues"][id]["rule"].as_str().unwrap()
        } else {
            correct["exp"].as_str().unwrap()
        };
        let translated = TRANSLATIONS["texts"][canonical][locale].as_str().unwrap();
        let q = Question {
            id: format!("dialogue:{id}:{index}"),
            kind: "mc".into(),
            prompt: format!(
                "{npc}\n\n{}",
                TRANSLATIONS["texts"][npc][locale].as_str().unwrap()
            ),
            answers: vec![canonical.into()],
            explanation: format!("{rule}\n{translated}"),
            options: choices,
            words: vec![],
            strict_spelling: false,
            availability: "ready".into(),
            ru: Value::Null,
            source_prompt: None,
        };
        out.push(json!({"lesson_id":format!("dialogue:{id}"),"content_version":"supplemental-dialogues-v1","level":d["level"],"question":q,"focus":{"kind":"recent","title":title},"audio":generate::speech(npc)}));
    }
    Ok(out)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn all_dialogue_keys_assess_and_native_glosses_are_present() {
        assert_eq!(SOURCE["dialogues"].as_array().unwrap().len(), 14);
        assert_eq!(SOURCE["irregularVerbs"].as_array().unwrap().len(), 69);
        for d in SOURCE["dialogues"].as_array().unwrap() {
            for locale in ["tr", "ru"] {
                for item in items(d["id"].as_str().unwrap(), locale).unwrap() {
                    let q: Question = serde_json::from_value(item["question"].clone()).unwrap();
                    assert!(crate::assessment::correct(&q.answers[0], &q));
                    assert!(
                        q.options
                            .iter()
                            .filter(|o| crate::assessment::correct(o, &q))
                            .count()
                            == 1
                    );
                    assert!(!q.explanation.is_empty());
                }
            }
        }
        for row in SOURCE["irregularVerbs"].as_array().unwrap() {
            assert!(
                RU["verbs"][row[0].as_str().unwrap()]
                    .as_str()
                    .is_some_and(|v| !v.is_empty())
            );
        }
    }
}

pub fn study_items() -> Vec<Value> {
    let mut out = vec![];
    for d in SOURCE["dialogues"].as_array().unwrap() {
        for (index, step) in d["steps"].as_array().unwrap().iter().enumerate() {
            let correct = step["options"]
                .as_array()
                .unwrap()
                .iter()
                .find(|o| o["ok"] == true)
                .unwrap();
            for (kind, text) in [
                ("npc", step["npc"].as_str().unwrap()),
                ("reply", correct["text"].as_str().unwrap()),
            ] {
                out.push(utterance(
                    &format!("supplemental:{}:{index}:{kind}", d["id"].as_str().unwrap()),
                    "supplemental_dialogue",
                    text,
                    &TRANSLATIONS["texts"][text]["tr"],
                    &TRANSLATIONS["texts"][text]["ru"],
                ));
            }
        }
    }
    for row in SOURCE["irregularVerbs"].as_array().unwrap() {
        let word = row[0].as_str().unwrap();
        out.push(utterance(
            &format!("irregular:{word}"),
            "irregular_verb",
            word,
            &row[3],
            &RU["verbs"][word],
        ));
    }
    out
}
fn utterance(id: &str, kind: &str, en: &str, tr: &Value, ru: &Value) -> Value {
    json!({"id":id,"kind":kind,"index":0,"en":en,"source_sha256":crate::study::source_hash(en),"translations":{"tr":{"text":tr,"status":"unreviewed","source":if kind=="irregular_verb"{"curriculum"}else{"machine_draft"},"audio":null},"ru":{"text":ru,"status":"unreviewed","source":"machine_draft","audio":null}}})
}
pub fn reply(text: &str, audio: &crate::ready_audio::Catalog) -> Value {
    let mut items = vec![utterance(
        &format!("dialogue-reply:{}", crate::study::source_hash(text)),
        "dialogue",
        text,
        &TRANSLATIONS["texts"][text]["tr"],
        &TRANSLATIONS["texts"][text]["ru"],
    )];
    audio.attach_study(&mut items);
    items.remove(0)
}
