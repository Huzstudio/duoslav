//! New lessons remain private drafts until a different administrator explicitly publishes them.
use crate::{AppState, auth, content::Lesson, error::*};
use axum::{
    Json,
    extract::{Path, State},
    http::{HeaderMap, StatusCode},
};
use serde::Deserialize;
use serde_json::{Value, json};
use sqlx::{Row, postgres::PgRow};
use uuid::Uuid;
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Create {
    operation_id: Uuid,
    payload: Value,
    reason: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Publish {
    #[serde(default)]
    review_note: String,
}
fn editor(role: &str) -> ApiResult<()> {
    if !matches!(role, "admin" | "editor") {
        return Err(ApiError(StatusCode::FORBIDDEN, "editor_required"));
    }
    Ok(())
}
fn public(r: &PgRow) -> Value {
    json!({"draft_id":r.get::<Uuid,_>("id"),"lesson_id":r.get::<String,_>("lesson_id"),"author_id":r.get::<Option<Uuid>,_>("author_id"),"payload":r.get::<Value,_>("payload"),"reason":r.get::<String,_>("reason"),"review_note":r.get::<Option<String>,_>("review_note"),"published":r.get::<Option<chrono::DateTime<chrono::Utc>>,_>("published_at").is_some()})
}
fn validate(l: &Lesson) -> ApiResult<()> {
    if !l.id.starts_with("custom-")
        || !(10..=80).contains(&l.id.len())
        || !l
            .id
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
        || !["P0", "L0", "L1", "L2", "L3", "L4", "L5"].contains(&l.level.as_str())
        || l.title.trim().is_empty()
        || l.title.chars().count() > 200
        || l.explanation.trim().chars().count() < 40
        || !(5..=100).contains(&l.questions.len())
        || l.questions
            .iter()
            .filter(|q| q.availability == "ready")
            .count()
            < 3
    {
        return Err(bad("invalid_new_lesson"));
    }
    crate::admin::validate(
        l,
        &serde_json::to_value(l).map_err(|_| bad("invalid_content"))?,
    )?;
    let ru = l
        .ru_material
        .as_ref()
        .ok_or_else(|| bad("bilingual_teaching_required"))?;
    let min_words = match l.level.as_str() {
        "L5" => 110,
        "L4" => 100,
        "L3" => 85,
        "L2" => 65,
        "L1" => 50,
        "L0" => 35,
        _ => 20,
    };
    for m in [&l.material, ru] {
        if m["text"]
            .as_str()
            .is_none_or(|v| v.split_whitespace().count() < min_words)
            || m["ex"].as_array().is_none_or(|v| v.len() < 3)
            || m["vocab"].as_array().is_none_or(|v| v.len() < 4)
            || m["real"].as_array().is_none_or(|v| v.len() < 4)
        {
            return Err(bad("substantive_teaching_required"));
        }
        for ex in m["ex"].as_array().unwrap() {
            if ["en", "tr"]
                .iter()
                .any(|k| ex[k].as_str().is_none_or(|v| v.trim().is_empty()))
            {
                return Err(bad("bilingual_examples_required"));
            }
        }
        for word in m["vocab"].as_array().unwrap() {
            if ["word", "meaning", "example"]
                .iter()
                .any(|k| word[k].as_str().is_none_or(|v| v.trim().is_empty()))
            {
                return Err(bad("contextual_vocabulary_required"));
            }
        }

        for key in ["title", "rule", "recall"] {
            if m[key].as_str().is_none_or(|x| x.trim().is_empty()) {
                return Err(bad("bilingual_teaching_required"));
            }
        }
        let refs = m["sources"]
            .as_array()
            .ok_or_else(|| bad("content_sources_required"))?;
        if refs.is_empty() || refs.len() > 10 {
            return Err(bad("content_sources_required"));
        }
        for r in refs {
            let url = reqwest::Url::parse(r["url"].as_str().unwrap_or(""))
                .map_err(|_| bad("invalid_source_url"))?;
            if url.scheme() != "https"
                || url.host_str().is_none()
                || !url.username().is_empty()
                || url.password().is_some()
            {
                return Err(bad("invalid_source_url"));
            }
            if ["id", "publisher", "title", "use"].iter().any(|k| {
                r[k].as_str()
                    .is_none_or(|x| x.trim().is_empty() || x.len() > 1000)
            }) {
                return Err(bad("content_sources_required"));
            }
        }
    }
    for q in &l.questions {
        if q.ru["prompt"].as_str().is_none_or(|x| x.trim().is_empty())
            || q.ru["explanation"]
                .as_str()
                .is_none_or(|x| x.trim().is_empty())
        {
            return Err(bad("bilingual_questions_required"));
        }
    }
    Ok(())
}
pub async fn create(
    State(s): State<AppState>,
    h: HeaderMap,
    Json(b): Json<Create>,
) -> ApiResult<Json<Value>> {
    let who = auth::identity(&s, &h, true).await?;
    editor(&who.role)?;
    auth::limit(&s, &format!("authoring:{}", who.id), 20).await?;
    if !(10..=2000).contains(&b.reason.trim().len()) {
        return Err(bad("correction_reason_required"));
    }
    let fp = auth::hash(&json!([b.payload, b.reason]).to_string());
    let mut tx = s.pool.begin().await?;
    let exists: Option<Uuid> =
        sqlx::query_scalar("SELECT id FROM users WHERE id=$1 AND deleting_at IS NULL FOR UPDATE")
            .bind(who.id)
            .fetch_optional(&mut *tx)
            .await?;
    if exists.is_none() {
        return Err(ApiError(
            StatusCode::UNAUTHORIZED,
            "authentication_required",
        ));
    }
    if let Some(r) =
        sqlx::query("SELECT * FROM new_lesson_drafts WHERE author_id=$1 AND operation_id=$2")
            .bind(who.id)
            .bind(b.operation_id)
            .fetch_optional(&mut *tx)
            .await?
    {
        if r.get::<String, _>("fingerprint") != fp {
            return Err(conflict());
        }
        return Ok(Json(r.get("create_response")));
    }
    let mut l: Lesson = serde_json::from_value(b.payload).map_err(|_| bad("invalid_new_lesson"))?;
    validate(&l)?;
    let used: bool =
        sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM current_lessons WHERE lesson_id=$1)")
            .bind(&l.id)
            .fetch_one(&mut *tx)
            .await?;
    if used {
        return Err(conflict());
    }
    l.legacy_id = sqlx::query_scalar::<_, i64>("SELECT nextval('original_catalog_id')")
        .fetch_one(&mut *tx)
        .await? as i32;
    l.translation_status = "unreviewed".into();
    l.content_version = String::new();
    for material in [&mut l.material, l.ru_material.as_mut().unwrap()] {
        material["editorial_status"] = json!("original_unreviewed");
        material["module_id"] = json!(format!("custom-{}", l.level));
    }
    l.material["module_title"] = json!("Editör dersleri");
    l.ru_material.as_mut().unwrap()["module_title"] = json!("Уроки редакторов");
    let mut payload = serde_json::to_value(&l).map_err(|_| bad("invalid_content"))?;
    payload["source"] = json!({"origin":"staff_authored","review":"administrator_publication"});
    payload["content_version"] = json!(format!("sha256:{}", auth::hash(&payload.to_string())));
    let row=sqlx::query("INSERT INTO new_lesson_drafts(id,author_id,operation_id,fingerprint,lesson_id,payload,reason) VALUES($1,$2,$3,$4,$5,$6,$7) RETURNING *")
 .bind(Uuid::new_v4()).bind(who.id).bind(b.operation_id).bind(fp).bind(l.id).bind(payload).bind(b.reason).fetch_one(&mut *tx).await?;
    let response = public(&row);
    sqlx::query("UPDATE new_lesson_drafts SET create_response=$2 WHERE id=$1")
        .bind(row.get::<Uuid, _>("id"))
        .bind(&response)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(Json(response))
}
pub async fn list(State(s): State<AppState>, h: HeaderMap) -> ApiResult<Json<Value>> {
    let who = auth::identity(&s, &h, false).await?;
    editor(&who.role)?;
    let rows = sqlx::query("SELECT * FROM new_lesson_drafts ORDER BY created_at DESC LIMIT 100")
        .fetch_all(&s.pool)
        .await?;
    Ok(Json(
        json!({"items":rows.iter().map(public).collect::<Vec<_>>()}),
    ))
}
pub async fn get(
    State(s): State<AppState>,
    h: HeaderMap,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<Value>> {
    let who = auth::identity(&s, &h, false).await?;
    editor(&who.role)?;
    let r = sqlx::query("SELECT * FROM new_lesson_drafts WHERE id=$1")
        .bind(id)
        .fetch_optional(&s.pool)
        .await?
        .ok_or_else(missing)?;
    Ok(Json(public(&r)))
}
pub async fn publish(
    State(s): State<AppState>,
    h: HeaderMap,
    Path(id): Path<Uuid>,
    Json(b): Json<Publish>,
) -> ApiResult<Json<Value>> {
    let who = auth::identity(&s, &h, true).await?;
    if who.role != "admin" {
        return Err(ApiError(StatusCode::FORBIDDEN, "admin_required"));
    }
    if b.review_note.len() > 2000 {
        return Err(bad("review_note_required"));
    }
    let mut tx = s.pool.begin().await?;
    let r = sqlx::query("SELECT * FROM new_lesson_drafts WHERE id=$1 FOR UPDATE")
        .bind(id)
        .fetch_optional(&mut *tx)
        .await?
        .ok_or_else(missing)?;

    let payload: Value = r.get("payload");
    let lesson: Lesson = serde_json::from_value(payload.clone()).map_err(|_| unavailable())?;
    if r.get::<Option<chrono::DateTime<chrono::Utc>>, _>("published_at")
        .is_some()
    {
        return Ok(Json(
            json!({"lesson_id":lesson.id,"content_version":lesson.content_version,"published":true}),
        ));
    }
    validate(&lesson)?;
    sqlx::query("INSERT INTO lesson_versions(lesson_id,content_version,payload) VALUES($1,$2,$3)")
        .bind(&lesson.id)
        .bind(&lesson.content_version)
        .bind(&payload)
        .execute(&mut *tx)
        .await?;
    let inserted=sqlx::query("INSERT INTO current_lessons(lesson_id,content_version,source_version,position) SELECT $1,$2,NULL,COALESCE(max(position),10000)+1 FROM current_lessons ON CONFLICT DO NOTHING").bind(&lesson.id).bind(&lesson.content_version).execute(&mut *tx).await?;
    if inserted.rows_affected() != 1 {
        return Err(conflict());
    }
    sqlx::query("UPDATE new_lesson_drafts SET published_by=$2,review_note=$3,published_at=now() WHERE id=$1").bind(id).bind(who.id).bind(b.review_note).execute(&mut *tx).await?;
    tx.commit().await?;
    Ok(Json(
        json!({"lesson_id":lesson.id,"content_version":lesson.content_version,"published":true}),
    ))
}
