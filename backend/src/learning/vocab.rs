//! Vocabulary groups: the curriculum's words in learning order, ten per group, studied in
//! stages — recognise and spell words 1–5, then 6–10, then recall all ten from memory.
use super::generate;
use crate::{AppState, auth, content, error::*};
use axum::{
    Json,
    extract::{Path, State},
    http::HeaderMap,
};
use serde_json::{Value, json};
use sqlx::Row;
use std::collections::HashMap;

pub const GROUP_SIZE: usize = 10;
/// Words per stage before the whole group is checked together.
pub const PART_SIZE: usize = 5;
/// A word counts as learned once its review interval reaches this many days.
pub const LEARNED_INTERVAL: i32 = 7;

/// Group ids are "<level>-<n>", numbered from 1 within each level in curriculum order.
pub fn groups(words: &[Value]) -> Vec<(String, Vec<&Value>)> {
    let mut out: Vec<(String, Vec<&Value>)> = vec![];
    let mut per_level: HashMap<String, usize> = HashMap::new();
    for w in words {
        let level = w["level"].as_str().unwrap_or("").to_string();
        let open = out
            .last_mut()
            .filter(|(id, g)| id.starts_with(&format!("{level}-")) && g.len() < GROUP_SIZE);
        match open {
            Some((_, g)) => g.push(w),
            None => {
                let n = per_level.entry(level.clone()).or_default();
                *n += 1;
                out.push((format!("{level}-{n}"), vec![w]));
            }
        }
    }
    out
}

fn item(words: &[&Value], q: content::Question, stage: &str) -> Value {
    let ids: Vec<&Value> = words.iter().map(|w| &w["id"]).collect();
    json!({"lesson_id":words[0]["lesson_id"],"content_version":words[0]["content_version"],"level":words[0]["level"],"focus":{"kind":"vocabulary","title":stage},"topic":format!("vocab:{}",q.id),"vocab_ids":ids,"question":q})
}

/// Typed recall with a stage-specific id, so one word can appear in two stages.
fn recall(w: &Value, suffix: &str) -> ApiResult<content::Question> {
    let mut q = crate::practice::vocab_question(w)?;
    q.id = format!("{}:{suffix}", q.id);
    Ok(q)
}

/// Stage items for one group. `label(from, to)` names a stage for the learner, e.g. "1–5".
pub fn group_items(
    words: &[&Value],
    label: impl Fn(usize, usize) -> String,
) -> ApiResult<Vec<Value>> {
    let mut items = vec![];
    for (part, chunk) in words.chunks(PART_SIZE).enumerate() {
        let stage = label(part * PART_SIZE + 1, part * PART_SIZE + chunk.len());
        if let Some(q) = generate::matching(chunk) {
            items.push(item(chunk, q, &stage));
        }
        for w in chunk {
            let q = match generate::anagram(w) {
                Some(spell) => spell,
                None => recall(w, "check")?,
            };
            items.push(item(&[w], q, &stage));
        }
    }
    if words.len() > PART_SIZE {
        let stage = label(1, words.len());
        // Every word once more from memory, in a different order than it was taught.
        let order: Vec<usize> = (0..words.len())
            .map(|i| (i * 3 + 1) % words.len())
            .collect();
        let mut seen = vec![false; words.len()];
        for i in order.into_iter().chain(0..words.len()) {
            if !std::mem::replace(&mut seen[i], true) {
                items.push(item(&[words[i]], recall(words[i], "recall")?, &stage));
            }
        }
    }
    Ok(items)
}

/// All words of current lessons in learning order (level first).
pub async fn all_words(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    locale: &str,
) -> ApiResult<Vec<Value>> {
    let sql = format!(
        "SELECT payload FROM lesson_versions JOIN current_lessons USING(lesson_id,content_version) ORDER BY {}",
        content::LESSON_ORDER
    );
    let rows: Vec<Value> = sqlx::query_scalar(&sql).fetch_all(&mut **tx).await?;
    crate::practice::vocabulary_rows(rows, locale)
}

fn status(review: Option<&(i32, bool)>) -> &'static str {
    match review {
        None => "new",
        Some((interval, _)) if *interval >= LEARNED_INTERVAL => "learned",
        Some(_) => "learning",
    }
}

async fn reviews(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    user: uuid::Uuid,
) -> ApiResult<HashMap<String, (i32, bool)>> {
    let rows = sqlx::query("SELECT item_id,interval_days,due_at<=now() AS due FROM vocabulary_reviews WHERE user_id=$1")
        .bind(user)
        .fetch_all(&mut **tx)
        .await?;
    Ok(rows
        .iter()
        .map(|r| (r.get("item_id"), (r.get("interval_days"), r.get("due"))))
        .collect())
}

pub async fn list(State(s): State<AppState>, h: HeaderMap) -> ApiResult<Json<Value>> {
    let who = auth::identity(&s, &h, false).await?;
    let mut tx = s.pool.begin().await?;
    let words = all_words(&mut tx, &who.locale).await?;
    let reviews = reviews(&mut tx, who.id).await?;
    let out: Vec<Value> = groups(&words)
        .iter()
        .map(|(id, g)| {
            let count = |want: &str| g.iter().filter(|w| status(reviews.get(w["id"].as_str().unwrap_or(""))) == want).count();
            let due = g.iter().filter(|w| reviews.get(w["id"].as_str().unwrap_or("")).is_some_and(|r| r.1)).count();
            let mut lessons: Vec<&str> = vec![];
            for w in g {
                let t = w["lesson_title"].as_str().unwrap_or("");
                if !lessons.contains(&t) {
                    lessons.push(t);
                }
            }
            json!({"id":id,"level":g[0]["level"],"size":g.len(),"new":count("new"),"learning":count("learning"),"learned":count("learned"),"due":due,"lessons":lessons})
        })
        .collect();
    Ok(Json(json!({"group_size":GROUP_SIZE,"groups":out})))
}

pub async fn get(
    State(s): State<AppState>,
    h: HeaderMap,
    Path(id): Path<String>,
) -> ApiResult<Json<Value>> {
    let who = auth::identity(&s, &h, false).await?;
    let mut tx = s.pool.begin().await?;
    let words = all_words(&mut tx, &who.locale).await?;
    let reviews = reviews(&mut tx, who.id).await?;
    let all = groups(&words);
    let (_, g) = all.iter().find(|(gid, _)| *gid == id).ok_or_else(missing)?;
    let cards: Vec<Value> = g
        .iter()
        .map(|w| {
            let r = reviews.get(w["id"].as_str().unwrap_or(""));
            let mut study = w["study"].as_array().cloned().unwrap_or_default();
            s.study_audio.attach(&mut study);
            json!({"id":w["id"],"word":w["word"],"meaning":w["meaning"],"example":w["example"],"example_translation":null,"study":study,"collocations":w["collocations"],"note":w["note"],"lesson_title":w["lesson_title"],"status":status(r),"due":r.is_some_and(|r|r.1)})
        })
        .collect();
    Ok(Json(json!({"id":id,"level":g[0]["level"],"words":cards})))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn word(i: usize, level: &str) -> Value {
        json!({"id":format!("l{i}:v:0"),"lesson_id":format!("l{i}"),"content_version":"v","level":level,"word":format!("word{}", "abcdefghijklmnopqrstuvwxyz".chars().nth(i % 26).unwrap()),"meaning":format!("anlam {i}"),"example":"An example."})
    }
    #[test]
    fn groups_are_ten_per_level_in_order() {
        let mut words: Vec<Value> = (0..23).map(|i| word(i, "L0")).collect();
        words.extend((23..27).map(|i| word(i, "L1")));
        let g = groups(&words);
        let shape: Vec<(String, usize)> = g.iter().map(|(id, w)| (id.clone(), w.len())).collect();
        assert_eq!(
            shape,
            [
                ("L0-1".into(), 10),
                ("L0-2".into(), 10),
                ("L0-3".into(), 3),
                ("L1-1".into(), 4)
            ]
        );
    }
    #[test]
    fn a_full_group_recognises_spells_then_recalls_every_word() {
        let words: Vec<Value> = (0..10).map(|i| word(i, "L0")).collect();
        let refs: Vec<&Value> = words.iter().collect();
        let items = group_items(&refs, |a, b| format!("{a}–{b}")).unwrap();
        let kinds: Vec<&str> = items
            .iter()
            .map(|i| i["question"]["type"].as_str().unwrap())
            .collect();
        assert_eq!(kinds.iter().filter(|k| **k == "match").count(), 2);
        assert_eq!(kinds.iter().filter(|k| **k == "anagram").count(), 10);
        assert_eq!(kinds.iter().filter(|k| **k == "tr").count(), 10);
        assert_eq!(items[0]["focus"]["title"], "1–5");
        assert_eq!(items.last().unwrap()["focus"]["title"], "1–10");
        let ids: std::collections::HashSet<&str> = items
            .iter()
            .map(|i| i["question"]["id"].as_str().unwrap())
            .collect();
        assert_eq!(
            ids.len(),
            items.len(),
            "question ids are unique in a session"
        );
        let recall: Vec<&str> = items[22 - 10..]
            .iter()
            .map(|i| i["vocab_ids"][0].as_str().unwrap())
            .collect();
        assert_ne!(
            recall[0], "l0:v:0",
            "recall order differs from teaching order"
        );
        assert_eq!(
            recall
                .iter()
                .collect::<std::collections::HashSet<_>>()
                .len(),
            10
        );
    }
    #[test]
    fn small_groups_skip_the_final_check() {
        let words: Vec<Value> = (0..4).map(|i| word(i, "L1")).collect();
        let refs: Vec<&Value> = words.iter().collect();
        let items = group_items(&refs, |a, b| format!("{a}–{b}")).unwrap();
        assert_eq!(
            items.len(),
            5,
            "one matching exercise and four spelling items"
        );
    }
}
