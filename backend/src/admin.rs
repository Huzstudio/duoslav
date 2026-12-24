//! Versioned correction workflow. A separate administrator reviews publication; no expert approval claim.
use crate::{
    AppState, auth,
    content::{self, Lesson},
    error::*,
};
use axum::{
    Json,
    extract::{Path, State},
    http::{HeaderMap, StatusCode},
};
use serde::Deserialize;
use serde_json::{Value, json};
use sqlx::Row;
use uuid::Uuid;
fn editor(role: &str) -> ApiResult<()> {
    if !matches!(role, "editor" | "admin") {
        return Err(ApiError(StatusCode::FORBIDDEN, "editor_required"));
    }
    Ok(())
}
pub(crate) fn validate(base: &Lesson, payload: &Value) -> ApiResult<Lesson> {
    let l: Lesson = serde_json::from_value(payload.clone()).map_err(|_| bad("invalid_content"))?;
    if l.id != base.id
        || l.legacy_id != base.legacy_id
        || l.level != base.level
        || l.title.trim().is_empty()
        || (l.explanation.trim().is_empty() && !base.explanation.trim().is_empty())
        || l.questions.len() < base.questions.len()
        || l.questions.len() > 200
    {
        return Err(bad("invalid_content"));
    }
    for (i, q) in l.questions.iter().enumerate() {
        if q.id != format!("{}-{i}", base.id)
            || q.answers.is_empty()
            || q.answers.len() > 50
            || q.answers
                .iter()
                .any(|a| a.trim().is_empty() || a.len() > 4000)
            || q.explanation.trim().is_empty()
            || ![
                "fill",
                "mc",
                "meaning",
                "fix",
                "tr",
                "order",
                "ask",
                "reply",
                "transform",
                "dict",
                "write",
            ]
            .contains(&q.kind.as_str())
            || !["ready", "requires_media", "requires_review"].contains(&q.availability.as_str())
            || (q.kind == "write" && q.availability != "requires_review")
            || (q.kind == "dict" && q.availability != "requires_media")
        {
            return Err(bad("invalid_content"));
        }
        if matches!(q.kind.as_str(), "mc" | "meaning")
            && (!q.options.contains(&q.answers[0]) || q.options.len() < 2)
        {
            return Err(bad("invalid_choices"));
        }
        if i < base.questions.len() && q.id != base.questions[i].id {
            return Err(bad("question_id_changed"));
        }
    }
    Ok(l)
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Draft {
    base_version: String,
    payload: Value,
    reason: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Publish {
    #[serde(default)]
    review_note: String,
}
pub async fn get(
    State(s): State<AppState>,
    h: HeaderMap,
    Path(id): Path<String>,
) -> ApiResult<Json<Value>> {
    let who = auth::identity(&s, &h, false).await?;
    editor(&who.role)?;
    let payload:Value=sqlx::query_scalar("SELECT payload FROM lesson_versions JOIN current_lessons USING(lesson_id,content_version) WHERE lesson_id=$1").bind(id).fetch_optional(&s.pool).await?.ok_or_else(missing)?;
    Ok(Json(payload))
}
pub async fn draft(
    State(s): State<AppState>,
    h: HeaderMap,
    Path(id): Path<String>,
    Json(mut body): Json<Draft>,
) -> ApiResult<Json<Value>> {
    let who = auth::identity(&s, &h, true).await?;
    editor(&who.role)?;
    if body.reason.trim().len() < 10 || body.reason.len() > 2000 {
        return Err(bad("correction_reason_required"));
    }
    let base = content::get(&s.pool, &id, None).await?;
    if base.content_version != body.base_version {
        return Err(conflict());
    }
    validate(&base, &body.payload)?;
    // Source trace stays immutable; correction rationale lives in the audit table.
    let original: Value = sqlx::query_scalar(
        "SELECT payload FROM lesson_versions WHERE lesson_id=$1 AND content_version=$2",
    )
    .bind(&id)
    .bind(&base.content_version)
    .fetch_one(&s.pool)
    .await?;
    body.payload["source"] = original["source"].clone();
    body.payload["translation_status"] = json!("unreviewed");
    body.payload
        .as_object_mut()
        .unwrap()
        .remove("content_version");
    let version = format!("sha256:{}", auth::hash(&body.payload.to_string()));
    body.payload["content_version"] = json!(version);
    let draft = Uuid::new_v4();
    sqlx::query("INSERT INTO content_drafts(id,lesson_id,base_version,author_id,payload,reason) VALUES($1,$2,$3,$4,$5,$6)").bind(draft).bind(id).bind(body.base_version).bind(who.id).bind(body.payload).bind(body.reason).execute(&s.pool).await?;
    Ok(Json(json!({"draft_id":draft,"content_version":version})))
}
pub async fn publish(
    State(s): State<AppState>,
    h: HeaderMap,
    Path(id): Path<Uuid>,
    Json(body): Json<Publish>,
) -> ApiResult<Json<Value>> {
    let who = auth::identity(&s, &h, true).await?;
    if who.role != "admin" {
        return Err(ApiError(StatusCode::FORBIDDEN, "admin_required"));
    }
    if body.review_note.len() > 2000 {
        return Err(bad("review_note_required"));
    }
    let mut tx = s.pool.begin().await?;
    let d=sqlx::query("SELECT lesson_id,base_version,author_id,payload,published_by,published_at FROM content_drafts WHERE id=$1 FOR UPDATE").bind(id).fetch_optional(&mut *tx).await?.ok_or_else(missing)?;

    let payload: Value = d.get("payload");
    let version = payload["content_version"]
        .as_str()
        .ok_or_else(unavailable)?;
    let lesson: String = d.get("lesson_id");
    if d.get::<Option<chrono::DateTime<chrono::Utc>>, _>("published_at")
        .is_some()
    {
        return Ok(Json(
            json!({"lesson_id":lesson,"content_version":version,"published":true}),
        ));
    }
    let current: String = sqlx::query_scalar(
        "SELECT content_version FROM current_lessons WHERE lesson_id=$1 FOR UPDATE",
    )
    .bind(&lesson)
    .fetch_one(&mut *tx)
    .await?;
    if current != d.get::<String, _>("base_version") {
        return Err(conflict());
    }
    sqlx::query("INSERT INTO lesson_versions(lesson_id,content_version,payload) VALUES($1,$2,$3) ON CONFLICT DO NOTHING").bind(&lesson).bind(version).bind(&payload).execute(&mut *tx).await?;
    sqlx::query("UPDATE current_lessons SET content_version=$2 WHERE lesson_id=$1")
        .bind(&lesson)
        .bind(version)
        .execute(&mut *tx)
        .await?;
    sqlx::query(
        "UPDATE content_drafts SET published_by=$2,review_note=$3,published_at=now() WHERE id=$1",
    )
    .bind(id)
    .bind(who.id)
    .bind(body.review_note)
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(Json(
        json!({"lesson_id":lesson,"content_version":version,"published":true}),
    ))
}

pub async fn get_draft(
    State(s): State<AppState>,
    h: HeaderMap,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<Value>> {
    let who = auth::identity(&s, &h, false).await?;
    editor(&who.role)?;
    let r=sqlx::query("SELECT lesson_id,base_version,author_id,payload,reason,published_by,review_note FROM content_drafts WHERE id=$1").bind(id).fetch_optional(&s.pool).await?.ok_or_else(missing)?;
    Ok(Json(
        json!({"draft_id":id,"lesson_id":r.get::<String,_>("lesson_id"),"base_version":r.get::<String,_>("base_version"),"author_id":r.get::<Option<Uuid>,_>("author_id"),"payload":r.get::<Value,_>("payload"),"reason":r.get::<String,_>("reason"),"published_by":r.get::<Option<Uuid>,_>("published_by"),"review_note":r.get::<Option<String>,_>("review_note")}),
    ))
}
