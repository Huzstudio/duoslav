//! Original content is imported separately, preserving every legacy identifier and editorial correction.
use crate::{content::Lesson, error::*};
use serde_json::{Value, json};
use sqlx::{PgPool, Row};
use std::collections::BTreeMap;

pub fn bundle() -> Value {
    serde_json::from_str(include_str!("../content/expansion.json"))
        .expect("validated original content")
}
pub async fn import(pool: &PgPool, dry_run: bool) -> ApiResult<Value> {
    let raw = bundle();
    let mut tx = pool.begin().await?;
    let mut added = Vec::new();
    let mut updated = Vec::new();
    let mut protected = Vec::new();
    for (i, payload) in raw["lessons"].as_array().unwrap().iter().enumerate() {
        let lesson: Lesson = serde_json::from_value(payload.clone()).map_err(|_| unavailable())?;
        let existing = sqlx::query("SELECT content_version,source_version FROM current_lessons WHERE lesson_id=$1 FOR UPDATE")
            .bind(&lesson.id).fetch_optional(&mut *tx).await?;
        if let Some(row) = existing {
            let version: String = row.get("content_version");
            if row.get::<Option<String>, _>("source_version").as_ref() != Some(&version) {
                protected.push(lesson.id);
                continue;
            }
            if version == lesson.content_version {
                continue;
            }
            updated.push(lesson.id.clone());
        } else {
            added.push(lesson.id.clone());
        }
        if !dry_run {
            sqlx::query("INSERT INTO lesson_versions(lesson_id,content_version,payload) VALUES($1,$2,$3) ON CONFLICT DO NOTHING")
                .bind(&lesson.id).bind(&lesson.content_version).bind(payload).execute(&mut *tx).await?;
            sqlx::query("INSERT INTO current_lessons(lesson_id,content_version,source_version,position) VALUES($1,$2,$2,$3) ON CONFLICT(lesson_id) DO UPDATE SET content_version=EXCLUDED.content_version,source_version=EXCLUDED.source_version,position=EXCLUDED.position WHERE current_lessons.content_version=current_lessons.source_version")
                .bind(&lesson.id).bind(&lesson.content_version).bind(10000+i as i32).execute(&mut *tx).await?;
        }
    }
    tx.commit().await?;
    Ok(
        json!({"dry_run":dry_run,"added":added,"updated":updated,"protected_editorial":protected,"original_bundle_lessons":raw["lessons"].as_array().unwrap().len(),"review_status":"original_unreviewed"}),
    )
}
/// Only current, actually imported lessons become navigable modules; no phantom course entries.
pub async fn modules(pool: &PgPool, locale: &str) -> ApiResult<Vec<Value>> {
    let rows=sqlx::query("SELECT lesson_id,payload->>'level' AS level,payload->'material'->>'module_id' AS module_id,CASE WHEN $1='ru' THEN COALESCE(payload->'ru_material'->>'module_title',payload->'material'->>'module_title') ELSE payload->'material'->>'module_title' END AS title FROM current_lessons JOIN lesson_versions USING(lesson_id,content_version) WHERE payload->'material'->>'module_id' IS NOT NULL ORDER BY position,lesson_id")
        .bind(locale).fetch_all(pool).await?;
    let mut modules: BTreeMap<String, Value> = BTreeMap::new();
    for r in rows {
        let id: String = r.get("module_id");
        let item=modules.entry(id.clone()).or_insert_with(||json!({"id":id,"level":r.get::<String,_>("level"),"title":r.get::<String,_>("title"),"lesson_ids":[]}));
        item["lesson_ids"]
            .as_array_mut()
            .unwrap()
            .push(json!(r.get::<String, _>("lesson_id")));
    }
    Ok(modules.into_values().collect())
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::{assessment, content};
    #[test]
    fn all_original_keys_assess_and_public_payloads_hide_them() {
        let raw = bundle();
        assert_eq!(raw["lessons"].as_array().unwrap().len(), 81);
        let mut count = 0;
        for payload in raw["lessons"].as_array().unwrap() {
            let l: Lesson = serde_json::from_value(payload.clone()).unwrap();
            for locale in ["tr", "ru"] {
                let localized = content::localized(l.clone(), locale);
                let public = content::public(&localized);
                for (q, wire) in localized
                    .questions
                    .iter()
                    .zip(public["questions"].as_array().unwrap())
                {
                    assert!(wire.get("answers").is_none());
                    assert!(wire.get("explanation").is_none());
                    if q.availability == "ready" {
                        for answer in &q.answers {
                            assert!(
                                assessment::correct(answer, q),
                                "{} {locale}: {answer}",
                                q.id
                            );
                        }
                        for distractor in &q.options {
                            if !q.answers.contains(distractor) {
                                assert!(
                                    !assessment::correct(distractor, q),
                                    "distractor accepted: {} {locale}: {distractor}",
                                    q.id
                                );
                            }
                        }
                        count += 1;
                    }
                }
            }
        }
        assert_eq!(count, 1458);
    }
}
