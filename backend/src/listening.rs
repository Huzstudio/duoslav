//! Focused listening uses the same persisted, server-assessed practice sessions as daily work.
use crate::{
    AppState,
    content::{self, Lesson},
    error::*,
    learning::generate,
};
use axum::{
    Json,
    extract::{Query, State},
};
use serde::Deserialize;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

#[derive(Deserialize, Default)]
pub struct Filter {
    pub locale: Option<String>,
    pub level: Option<String>,
}

pub fn valid_level(level: &str) -> bool {
    ["P0", "L0", "L1", "L2", "L3", "L4", "L5"].contains(&level)
}

pub fn pool(l: &Lesson) -> Vec<Value> {
    let mut out = vec![];
    let mut add = |q: content::Question, spoken: &str, exercise: &str| {
        out.push(
            json!({"lesson_id":l.id,"content_version":l.content_version,"level":l.level,
            "topic":format!("listen:{}",q.id),"focus":{"kind":"listening","title":l.title},
            "exercise":exercise,"audio":generate::speech(spoken),"question":q}),
        );
    };
    let examples: Vec<(&str, &str)> = l.material["ex"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|v| Some((v["en"].as_str()?, v["tr"].as_str()?)))
        .collect();
    let alternatives: Vec<&str> = examples.iter().map(|(_, meaning)| *meaning).collect();
    for (i, (english, meaning)) in examples.iter().enumerate() {
        if let Some(q) = generate::listen_choose(
            format!("{}:focused:meaning:{i}", l.id),
            english,
            meaning,
            &alternatives,
        ) {
            add(q, english, "meaning");
        }
        if let Some(q) = generate::dictation(format!("{}:focused:dictation:{i}", l.id), english) {
            add(q, english, "dictation");
        }
    }
    for q in l.questions.iter().filter(|q| q.kind == "dict") {
        if let Some(text) = q.answers.first() {
            let mut q = q.clone();
            q.id = format!("{}:focused", q.id);
            q.prompt = String::new();
            q.availability = "ready".into();
            add(q, text, "dictation");
        }
    }
    for (i, v) in l.material["vocab"]
        .as_array()
        .into_iter()
        .flatten()
        .enumerate()
    {
        if let (Some(word), Some(example)) = (v["word"].as_str(), v["example"].as_str())
            && let Some(q) =
                generate::listen_gap(format!("{}:focused:gap:{i}", l.id), example, word)
        {
            add(q, example, "gap");
        }
    }
    out
}

pub fn choose(mut items: Vec<Value>, seed: &str, exercise: &str) -> Vec<Value> {
    items.retain(|item| exercise == "mixed" || item["exercise"] == exercise);
    items.sort_by_key(|i| {
        hex::encode(Sha256::digest(
            format!("{seed}:{}", i["question"]["id"]).as_bytes(),
        ))
    });
    items.truncate(20);
    items
}

pub async fn catalogue(
    State(s): State<AppState>,
    Query(f): Query<Filter>,
) -> ApiResult<Json<Value>> {
    let locale = f.locale.as_deref().unwrap_or("tr");
    if !["tr", "ru"].contains(&locale) || f.level.as_deref().is_some_and(|v| !valid_level(v)) {
        return Err(bad("invalid_listening_filter"));
    }
    let query = format!(
        "SELECT payload FROM lesson_versions JOIN current_lessons USING(lesson_id,content_version) ORDER BY {}",
        content::LESSON_ORDER
    );
    let rows: Vec<Value> = sqlx::query_scalar(&query).fetch_all(&s.pool).await?;
    let mut units = vec![];
    for raw in rows {
        let l = content::localized(
            serde_json::from_value(raw).map_err(|_| unavailable())?,
            locale,
        );
        if f.level.as_deref().is_some_and(|level| l.level != level) {
            continue;
        }
        let items = pool(&l);
        if items.is_empty() {
            continue;
        }
        units.push(
            json!({"lesson_id":l.id,"title":l.title,"level":l.level,"question_count":items.len(),
            "meaning_count":items.iter().filter(|v|v["exercise"]=="meaning").count(),
            "dictation_count":items.iter().filter(|v|v["exercise"]=="dictation").count(),
            "gap_count":items.iter().filter(|v|v["exercise"]=="gap").count()}),
        );
    }
    let total: usize = units
        .iter()
        .map(|u| u["question_count"].as_u64().unwrap() as usize)
        .sum();
    Ok(Json(
        json!({"locale":locale,"units":units,"total_questions":total}),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn original_dictations_are_available_and_focused_sessions_are_bounded_and_seeded() {
        let lessons = content::bundled().lessons;
        let original = lessons
            .iter()
            .flat_map(|l| &l.questions)
            .filter(|q| q.kind == "dict")
            .count();
        let items: Vec<Value> = lessons.iter().flat_map(pool).collect();
        let dictated = items
            .iter()
            .filter(|v| v["question"]["id"].as_str().unwrap().ends_with(":focused"))
            .count();
        assert_eq!(original, 179);
        assert_eq!(dictated, original);
        for item in &items {
            let q: content::Question = serde_json::from_value(item["question"].clone()).unwrap();
            assert!(
                q.answers.iter().all(|a| crate::assessment::correct(a, &q)),
                "{}",
                q.id
            );
        }
        let a = choose(items.clone(), "one", "mixed");
        assert_eq!(a.len(), 20);
        assert_eq!(a, choose(items.clone(), "one", "mixed"));
        assert_ne!(a, choose(items.clone(), "two", "mixed"));
        assert!(
            choose(items, "one", "gap")
                .iter()
                .all(|v| v["question"]["type"] == "listen_gap")
        );
    }
}
