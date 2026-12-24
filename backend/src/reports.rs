use crate::{AppState, auth, content, error::*};
use axum::{
    Json,
    extract::{Path, State},
    http::{HeaderMap, StatusCode},
};
use serde::Deserialize;
use serde_json::{Value, json};
use sqlx::Row;
use uuid::Uuid;
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Report {
    operation_id: Uuid,
    lesson_id: String,
    content_version: String,
    question_id: Option<String>,
    kind: String,
    message: String,
    submitted: Option<String>,
}
fn public(r: &sqlx::postgres::PgRow) -> Value {
    json!({"id":r.get::<Uuid,_>("id"),"lesson_id":r.get::<String,_>("lesson_id"),"content_version":r.get::<String,_>("content_version"),"question_id":r.get::<Option<String>,_>("question_id"),"kind":r.get::<String,_>("kind"),"message":r.get::<String,_>("message"),"submitted":r.get::<Option<String>,_>("submitted"),"status":r.get::<String,_>("status"),"resolution":r.get::<Option<String>,_>("resolution"),"created_at":r.get::<chrono::DateTime<chrono::Utc>,_>("created_at")})
}
pub async fn create(
    State(s): State<AppState>,
    h: HeaderMap,
    Json(b): Json<Report>,
) -> ApiResult<Json<Value>> {
    let who = auth::identity(&s, &h, true).await?;
    auth::limit(&s, &format!("report:{}", who.id), 10).await?;
    if !["answer_rejected", "content_error", "audio_problem", "other"].contains(&b.kind.as_str())
        || b.message.trim().len() < 5
        || b.message.len() > 4000
        || b.submitted.as_ref().is_some_and(|s| s.len() > 4000)
    {
        return Err(bad("invalid_report"));
    }
    let l = content::get(&s.pool, &b.lesson_id, Some(&b.content_version)).await?;
    if b.question_id
        .as_ref()
        .is_some_and(|id| !l.questions.iter().any(|q| &q.id == id))
    {
        return Err(bad("invalid_question"));
    }
    let fp = auth::hash(
        &json!([
            b.lesson_id,
            b.content_version,
            b.question_id,
            b.kind,
            b.message,
            b.submitted
        ])
        .to_string(),
    );
    let id = Uuid::new_v4();
    sqlx::query("INSERT INTO content_reports(id,user_id,operation_id,fingerprint,lesson_id,content_version,question_id,kind,message,submitted) VALUES($1,$2,$3,$4,$5,$6,$7,$8,$9,$10) ON CONFLICT(user_id,operation_id) DO NOTHING").bind(id).bind(who.id).bind(b.operation_id).bind(&fp).bind(b.lesson_id).bind(b.content_version).bind(b.question_id).bind(b.kind).bind(b.message.trim()).bind(b.submitted).execute(&s.pool).await?;
    let row = sqlx::query("SELECT * FROM content_reports WHERE user_id=$1 AND operation_id=$2")
        .bind(who.id)
        .bind(b.operation_id)
        .fetch_one(&s.pool)
        .await?;
    if row.get::<String, _>("fingerprint") != fp {
        return Err(conflict());
    }
    Ok(Json(public(&row)))
}
pub async fn mine(State(s): State<AppState>, h: HeaderMap) -> ApiResult<Json<Value>> {
    let who = auth::identity(&s, &h, false).await?;
    let rows = sqlx::query(
        "SELECT * FROM content_reports WHERE user_id=$1 ORDER BY created_at DESC LIMIT 100",
    )
    .bind(who.id)
    .fetch_all(&s.pool)
    .await?;
    Ok(Json(
        json!({"items":rows.iter().map(public).collect::<Vec<_>>()}),
    ))
}
pub async fn admin_reports(State(s): State<AppState>, h: HeaderMap) -> ApiResult<Json<Value>> {
    let who = auth::identity(&s, &h, false).await?;
    if !["editor", "admin"].contains(&who.role.as_str()) {
        return Err(ApiError(StatusCode::FORBIDDEN, "editor_required"));
    }
    let rows = sqlx::query("SELECT * FROM content_reports ORDER BY created_at DESC LIMIT 100")
        .fetch_all(&s.pool)
        .await?;
    Ok(Json(
        json!({"items":rows.iter().map(public).collect::<Vec<_>>()}),
    ))
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Resolution {
    status: String,
    resolution: String,
}
pub async fn resolve(
    State(s): State<AppState>,
    h: HeaderMap,
    Path(id): Path<Uuid>,
    Json(b): Json<Resolution>,
) -> ApiResult<Json<Value>> {
    let who = auth::identity(&s, &h, true).await?;
    if !["editor", "admin"].contains(&who.role.as_str()) {
        return Err(ApiError(StatusCode::FORBIDDEN, "editor_required"));
    }
    if !["open", "resolved", "dismissed"].contains(&b.status.as_str())
        || b.resolution.trim().len() < 5
        || b.resolution.len() > 2000
    {
        return Err(bad("invalid_resolution"));
    }
    let r = sqlx::query(
        "UPDATE content_reports SET status=$2,resolution=$3,resolved_by=$4 WHERE id=$1 RETURNING *",
    )
    .bind(id)
    .bind(b.status)
    .bind(b.resolution)
    .bind(who.id)
    .fetch_optional(&s.pool)
    .await?
    .ok_or_else(missing)?;
    Ok(Json(public(&r)))
}
pub async fn admin_lessons(State(s): State<AppState>, h: HeaderMap) -> ApiResult<Json<Value>> {
    let who = auth::identity(&s, &h, false).await?;
    if !["editor", "admin"].contains(&who.role.as_str()) {
        return Err(ApiError(StatusCode::FORBIDDEN, "editor_required"));
    }
    let rows:Vec<Value>=sqlx::query_scalar("SELECT jsonb_build_object('id',lesson_id,'title',payload->'title','kind',COALESCE(payload->'material'->'kind','\"grammar\"'::jsonb),'level',payload->'level','question_count',jsonb_array_length(payload->'questions'),'content_version',content_version,'state','published','translation_status',payload->'translation_status') FROM current_lessons JOIN lesson_versions USING(lesson_id,content_version) ORDER BY position").fetch_all(&s.pool).await?;
    Ok(Json(json!({"items":rows})))
}
