//! Immutable, owner-scoped writing submissions and human feedback. Never awards automatic XP/CEFR scores.
use crate::{AppState, auth, content, error::*};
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
pub struct Submit {
    operation_id: Uuid,
    lesson_id: String,
    content_version: String,
    question_id: String,
    locale: String,
    text: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Review {
    strengths: String,
    improvements: String,
    revised_example: String,
}
fn staff(role: &str) -> ApiResult<()> {
    if !matches!(role, "editor" | "admin") {
        return Err(ApiError(StatusCode::FORBIDDEN, "editor_required"));
    }
    Ok(())
}
fn public(r: &PgRow) -> Value {
    let auto = r
        .get::<Option<Value>, _>("feedback")
        .is_some_and(|v| v["reviewer_type"] == "local_automatic");
    json!({"id":r.get::<Uuid,_>("id"),"lesson_id":r.get::<String,_>("lesson_id"),"content_version":r.get::<String,_>("content_version"),"question_id":r.get::<String,_>("question_id"),"locale":r.get::<String,_>("locale"),"text":r.get::<String,_>("body"),"status":if r.get::<Option<chrono::DateTime<chrono::Utc>>,_>("reviewed_at").is_some(){"reviewed"}else if auto {"automatically_checked"}else{"awaiting_human_review"},"feedback":r.get::<Option<Value>,_>("feedback"),"created_at":r.get::<chrono::DateTime<chrono::Utc>,_>("created_at"),"reviewed_at":r.get::<Option<chrono::DateTime<chrono::Utc>>,_>("reviewed_at"),"assessment_mode":if auto {"local_automatic"}else{"human_review"},"xp_awarded":0,"counts_toward_lesson_completion":false})
}
pub async fn submit(
    State(s): State<AppState>,
    h: HeaderMap,
    Json(b): Json<Submit>,
) -> ApiResult<Json<Value>> {
    let who = auth::identity(&s, &h, true).await?;
    auth::limit(&s, &format!("writing:{}", who.id), 20).await?;
    if !["tr", "ru"].contains(&b.locale.as_str())
        || !(20..=6000).contains(&b.text.chars().count())
        || b.text.trim().chars().count() < 20
    {
        return Err(bad("invalid_writing_submission"));
    }
    crate::test_fixture::gate(&s, &b.lesson_id)?;
    let fp = auth::hash(
        &json!([
            b.lesson_id,
            b.content_version,
            b.question_id,
            b.locale,
            b.text
        ])
        .to_string(),
    );
    let mut tx = s.pool.begin().await?;
    let active: Option<Uuid> =
        sqlx::query_scalar("SELECT id FROM users WHERE id=$1 AND deleting_at IS NULL FOR UPDATE")
            .bind(who.id)
            .fetch_optional(&mut *tx)
            .await?;
    if active.is_none() {
        return Err(ApiError(
            StatusCode::UNAUTHORIZED,
            "authentication_required",
        ));
    }
    if let Some(row) =
        sqlx::query("SELECT * FROM writing_submissions WHERE user_id=$1 AND operation_id=$2")
            .bind(who.id)
            .bind(b.operation_id)
            .fetch_optional(&mut *tx)
            .await?
    {
        if row.get::<String, _>("fingerprint") != fp {
            return Err(conflict());
        }
        return Ok(Json(row.get("submit_response")));
    }
    let l = content::localized(
        content::get_tx(&mut tx, &b.lesson_id, Some(&b.content_version)).await?,
        &b.locale,
    );
    if !l
        .questions
        .iter()
        .any(|q| q.id == b.question_id && q.kind == "write" && q.availability == "requires_review")
    {
        return Err(bad("writing_question_required"));
    }
    let feedback = crate::writing_feedback::evaluate(b.text.clone(), b.locale.clone()).await?;
    let r=sqlx::query("INSERT INTO writing_submissions(id,user_id,lesson_id,content_version,question_id,locale,body,operation_id,fingerprint,feedback) VALUES($1,$2,$3,$4,$5,$6,$7,$8,$9,$10) RETURNING *")
 .bind(Uuid::new_v4()).bind(who.id).bind(b.lesson_id).bind(b.content_version).bind(b.question_id).bind(b.locale).bind(b.text).bind(b.operation_id).bind(fp).bind(feedback).fetch_one(&mut *tx).await?;
    let response = public(&r);
    sqlx::query("UPDATE writing_submissions SET submit_response=$2 WHERE id=$1")
        .bind(r.get::<Uuid, _>("id"))
        .bind(&response)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(Json(response))
}
pub async fn mine(State(s): State<AppState>, h: HeaderMap) -> ApiResult<Json<Value>> {
    let who = auth::identity(&s, &h, false).await?;
    let rows = sqlx::query(
        "SELECT * FROM writing_submissions WHERE user_id=$1 ORDER BY created_at DESC LIMIT 100",
    )
    .bind(who.id)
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
    let row = sqlx::query("SELECT * FROM writing_submissions WHERE id=$1 AND user_id=$2")
        .bind(id)
        .bind(who.id)
        .fetch_optional(&s.pool)
        .await?
        .ok_or_else(missing)?;
    Ok(Json(public(&row)))
}
pub async fn queue(State(s): State<AppState>, h: HeaderMap) -> ApiResult<Json<Value>> {
    let who = auth::identity(&s, &h, false).await?;
    staff(&who.role)?;
    let rows = sqlx::query(
        "SELECT * FROM writing_submissions ORDER BY reviewed_at NULLS FIRST,created_at LIMIT 100",
    )
    .fetch_all(&s.pool)
    .await?;
    let mut items = Vec::new();
    for row in rows {
        let mut v = public(&row);
        let lesson = content::localized(
            content::get(
                &s.pool,
                &row.get::<String, _>("lesson_id"),
                Some(&row.get::<String, _>("content_version")),
            )
            .await?,
            &row.get::<String, _>("locale"),
        );
        v["prompt"] = json!(
            lesson
                .questions
                .iter()
                .find(|q| q.id == row.get::<String, _>("question_id"))
                .map(|q| q.prompt.clone())
        );
        v["own_submission"] = json!(row.get::<Uuid, _>("user_id") == who.id);
        items.push(v);
    }
    Ok(Json(json!({"items":items})))
}
pub async fn review(
    State(s): State<AppState>,
    h: HeaderMap,
    Path(id): Path<Uuid>,
    Json(b): Json<Review>,
) -> ApiResult<Json<Value>> {
    let who = auth::identity(&s, &h, true).await?;
    staff(&who.role)?;
    if b.strengths.trim().chars().count() < 10
        || b.improvements.trim().chars().count() < 10
        || b.revised_example.trim().chars().count() < 10
        || [&b.strengths, &b.improvements, &b.revised_example]
            .iter()
            .any(|x| x.chars().count() > 2000)
    {
        return Err(bad("substantive_writing_feedback_required"));
    }
    let feedback = json!({"strengths":b.strengths,"improvements":b.improvements,"revised_example":b.revised_example,"reviewer_type":"human_staff","expert_certification":false});
    let mut tx = s.pool.begin().await?;
    let row = sqlx::query("SELECT * FROM writing_submissions WHERE id=$1 FOR UPDATE")
        .bind(id)
        .fetch_optional(&mut *tx)
        .await?
        .ok_or_else(missing)?;
    if row.get::<Uuid, _>("user_id") == who.id {
        return Err(ApiError(
            StatusCode::FORBIDDEN,
            "independent_reviewer_required",
        ));
    }
    if row
        .get::<Option<chrono::DateTime<chrono::Utc>>, _>("reviewed_at")
        .is_some()
    {
        if row.get::<Option<Value>, _>("feedback").as_ref() != Some(&feedback) {
            return Err(conflict());
        }
        return Ok(Json(public(&row)));
    }
    let r=sqlx::query("UPDATE writing_submissions SET feedback=$2,reviewer_id=$3,reviewed_at=now() WHERE id=$1 RETURNING *").bind(id).bind(feedback).bind(who.id).fetch_one(&mut *tx).await?;
    tx.commit().await?;
    Ok(Json(public(&r)))
}

/// Upgrade pending legacy submissions with the same real local feedback as new work.
/// Never replaces staff feedback, submission text, fingerprints, or rewards.
pub async fn backfill(s: &AppState) -> ApiResult<u64> {
    let rows=sqlx::query("SELECT id,body,locale FROM writing_submissions WHERE reviewed_at IS NULL AND feedback IS NULL ORDER BY created_at").fetch_all(&s.pool).await?;
    let mut count = 0;
    for row in rows {
        let feedback =
            crate::writing_feedback::evaluate(row.get("body"), row.get("locale")).await?;
        count+=sqlx::query("UPDATE writing_submissions SET feedback=$2 WHERE id=$1 AND reviewed_at IS NULL AND feedback IS NULL").bind(row.get::<Uuid,_>("id")).bind(feedback).execute(&s.pool).await?.rows_affected();
    }
    Ok(count)
}
