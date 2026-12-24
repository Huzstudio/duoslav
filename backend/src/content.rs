use crate::error::*;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::{PgPool, Row};
/// Learner-facing lesson order: level first, then authored position. Original-course lessons are
/// imported with positions after every legacy lesson, so position alone would hide them until C1.
pub const LESSON_ORDER: &str = "array_position(ARRAY['P0','L0','L1','L2','L3','L4','L5'],payload->>'level'),position,lesson_id";
#[derive(Clone, Serialize, Deserialize)]
pub struct Question {
    pub id: String,
    #[serde(rename = "type")]
    pub kind: String,
    pub prompt: String,
    pub answers: Vec<String>,
    pub explanation: String,
    pub options: Vec<String>,
    pub words: Vec<String>,
    pub strict_spelling: bool,
    pub availability: String,
    #[serde(default)]
    pub ru: Value,
    #[serde(default)]
    pub source_prompt: Option<String>,
}
#[derive(Clone, Serialize, Deserialize)]
pub struct Lesson {
    pub id: String,
    pub legacy_id: i32,
    pub level: String,
    pub title: String,
    pub recall: String,
    pub explanation: String,
    pub content_version: String,
    pub translation_status: String,
    pub questions: Vec<Question>,
    pub material: Value,
    pub ru_material: Option<Value>,
}
#[derive(Deserialize)]
pub struct Curriculum {
    pub levels: Value,
    pub lessons: Vec<Lesson>,
}
pub fn bundled() -> Curriculum {
    serde_json::from_str(include_str!("../content/curriculum.json"))
        .expect("validated content bundle")
}
pub fn levels() -> Value {
    static LEVELS: std::sync::LazyLock<Value> = std::sync::LazyLock::new(|| {
        let mut levels = bundled().levels;
        levels
            .as_array_mut()
            .unwrap()
            .push(json!({"id":"L5","name":"C2"}));
        levels
    });
    LEVELS.clone()
}
pub fn modules(locale: &str) -> Value {
    static MODULES: std::sync::LazyLock<Value> = std::sync::LazyLock::new(|| {
        serde_json::from_str::<Value>(include_str!("../content/curriculum.json")).unwrap()["modules"].clone()
    });
    Value::Array(MODULES.as_array().unwrap().iter().map(|m|json!({"id":m["id"],"level":m["level"],"title":if locale=="ru"{&m["rt"]}else{&m["title"]},"lesson_ids":m["units"].as_array().unwrap().iter().map(|n|n.as_i64().unwrap().to_string()).collect::<Vec<_>>()})).collect())
}
pub async fn preview(pool: &PgPool) -> ApiResult<Value> {
    use std::collections::{HashMap, HashSet};
    let versions: HashSet<(String, String)> =
        sqlx::query("SELECT lesson_id,content_version FROM lesson_versions")
            .fetch_all(pool)
            .await?
            .iter()
            .map(|r| (r.get("lesson_id"), r.get("content_version")))
            .collect();
    let current: HashMap<String, (String, Option<String>)> =
        sqlx::query("SELECT lesson_id,content_version,source_version FROM current_lessons")
            .fetch_all(pool)
            .await?
            .iter()
            .map(|r| {
                (
                    r.get("lesson_id"),
                    (r.get("content_version"), r.get("source_version")),
                )
            })
            .collect();
    let (mut new_versions, mut pointer_updates, mut protected, mut unchanged) =
        (vec![], vec![], vec![], vec![]);
    for l in bundled().lessons {
        if !versions.contains(&(l.id.clone(), l.content_version.clone())) {
            new_versions.push(l.id.clone())
        }
        match current.get(&l.id) {
            Some((version, source)) if Some(version) != source.as_ref() => protected.push(l.id),
            Some((version, _)) if version == &l.content_version => unchanged.push(l.id),
            _ => pointer_updates.push(l.id),
        }
    }
    Ok(
        json!({"new_version_lesson_ids":new_versions,"current_pointer_update_ids":pointer_updates,"protected_editorial_lesson_ids":protected,"unchanged_lesson_ids":unchanged}),
    )
}
pub async fn import(pool: &PgPool) -> ApiResult<usize> {
    let c = bundled();
    let raw: Value = serde_json::from_str(include_str!("../content/curriculum.json")).unwrap();
    let mut tx = pool.begin().await?;
    for (i, l) in c.lessons.iter().enumerate() {
        sqlx::query("INSERT INTO lesson_versions(lesson_id,content_version,payload) VALUES($1,$2,$3) ON CONFLICT DO NOTHING").bind(&l.id).bind(&l.content_version).bind(raw["lessons"][i].clone()).execute(&mut *tx).await?;
        sqlx::query("INSERT INTO current_lessons(lesson_id,content_version,source_version,position) VALUES($1,$2,$2,$3) ON CONFLICT(lesson_id) DO UPDATE SET content_version=EXCLUDED.content_version,source_version=EXCLUDED.source_version,position=EXCLUDED.position WHERE current_lessons.content_version=current_lessons.source_version").bind(&l.id).bind(&l.content_version).bind(i as i32).execute(&mut *tx).await?;
    }
    tx.commit().await?;
    Ok(c.lessons.len())
}
pub async fn get(pool: &PgPool, id: &str, version: Option<&str>) -> ApiResult<Lesson> {
    let row=if let Some(v)=version{sqlx::query("SELECT payload FROM lesson_versions WHERE lesson_id=$1 AND content_version=$2").bind(id).bind(v).fetch_optional(pool).await?}else{sqlx::query("SELECT payload FROM lesson_versions JOIN current_lessons USING(lesson_id,content_version) WHERE lesson_id=$1").bind(id).fetch_optional(pool).await?}.ok_or_else(missing)?;
    serde_json::from_value(row.get("payload")).map_err(|_| unavailable())
}
pub fn localized(mut l: Lesson, locale: &str) -> Lesson {
    crate::study::enrich_vocabulary(&l.id, &mut l.material);
    if let Some(material) = &mut l.ru_material {
        crate::study::enrich_vocabulary(&l.id, material);
    }
    if locale != "ru" {
        return l;
    }
    if let Some(m) = &l.ru_material {
        if let Some(v) = m["title"].as_str() {
            l.title = v.into()
        }
        if let Some(v) = m["recall"].as_str() {
            l.recall = v.into()
        }
        if let Some(v) = m["rule"].as_str() {
            l.explanation = v.into()
        }
        l.material = m.clone();
    }
    for q in &mut l.questions {
        q.source_prompt = Some(q.prompt.clone());
        if let Some(p) = q.ru["prompt"].as_str() {
            q.prompt = p.into()
        }
        if let Some(e) = q.ru["explanation"].as_str() {
            q.explanation = e.into()
        }
        if let Some(a) = q.ru["raw"]["a"].as_str() {
            q.answers = a.split(" / ").map(str::to_string).collect()
        }
        if let Some(o) = q.ru["raw"]["o"].as_array() {
            q.options = o
                .iter()
                .filter_map(|v| v.as_str().map(str::to_string))
                .collect()
        }
    }
    l
}
pub fn public(l: &Lesson) -> Value {
    let m = &l.material;
    let text = |key: &str| m[key].as_str().unwrap_or("");
    let list = |key: &str| m[key].as_array().cloned().unwrap_or_default();
    let mut teaching = json!({"use":text("use"),"form":text("form"),"tip":text("tip"),"text":text("text"),"covers":text("covers"),"examples":list("ex").iter().map(|e|json!({"en":e["en"],"translation":e["tr"]})).collect::<Vec<_>>(),"dialogue":list("real"),"vocabulary":list("vocab"),"mistakes":list("mistakes"),"legacy_mistake":text("mistake")});

    for key in [
        "sources",
        "outcomes",
        "editorial_status",
        "audio_status",
        "review_rubric",
    ] {
        if let Some(v) = m.get(key) {
            teaching[key] = v.clone();
        }
    }

    let mut value = json!({"id":l.id,"legacy_id":l.legacy_id,"level":l.level,"title":l.title,"recall":l.recall,"explanation":l.explanation,"content_version":l.content_version,"translation_status":l.translation_status,"teaching":teaching,"questions":l.questions.iter().map(|q|json!({"id":q.id,"type":q.kind,"prompt":q.prompt,"options":q.options,"words":q.words,"availability":q.availability,"assessment_mode":if q.kind=="write"{"writing_review"}else if q.kind=="dict"{"media_dependent"}else{"automatic"},"audio":{"status":if q.kind=="dict"{"unverified"}else{"not_applicable"},"url":null,"slow_url":null},"can_skip_listening":q.kind=="dict"})).collect::<Vec<_>>()});
    crate::test_fixture::project(l, &mut value);
    value
}
pub async fn get_tx(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    id: &str,
    version: Option<&str>,
) -> ApiResult<Lesson> {
    let row=if let Some(v)=version{sqlx::query("SELECT payload FROM lesson_versions WHERE lesson_id=$1 AND content_version=$2").bind(id).bind(v).fetch_optional(&mut **tx).await?}else{sqlx::query("SELECT payload FROM lesson_versions JOIN current_lessons USING(lesson_id,content_version) WHERE lesson_id=$1").bind(id).fetch_optional(&mut **tx).await?}.ok_or_else(missing)?;
    serde_json::from_value(row.get("payload")).map_err(|_| unavailable())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn no_keys_in_public_payload() {
        let c = bundled();
        assert_eq!(c.lessons.len(), 254);
        for l in c.lessons {
            let p = public(&l);
            for q in p["questions"].as_array().unwrap() {
                assert!(q.get("answers").is_none());
                assert!(q.get("explanation").is_none());
                assert!(q.get("ru").is_none());
            }
        }
    }
}
