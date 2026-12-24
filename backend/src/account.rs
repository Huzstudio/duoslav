use crate::{AppState, auth, error::*};
use axum::{Json, extract::State, http::HeaderMap};
use serde::Deserialize;
use serde_json::{Value, json};
use sqlx::Row;
use uuid::Uuid;
pub fn display_name(value: &str) -> ApiResult<String> {
    let v = value.trim();
    if v.is_empty() || v.chars().count() > 80 || v.chars().any(char::is_control) {
        return Err(bad("invalid_display_name"));
    }
    Ok(v.into())
}
pub async fn user(s: &AppState, id: Uuid) -> ApiResult<Value> {
    let r=sqlx::query("SELECT id,email,locale,email_verified,display_name,role,onboarded,created_at,placement_result FROM users WHERE id=$1").bind(id).fetch_one(&s.pool).await?;
    Ok(
        json!({"id":id,"email":r.get::<String,_>("email"),"locale":r.get::<String,_>("locale"),"email_verified":r.get::<bool,_>("email_verified"),"display_name":r.get::<Option<String>,_>("display_name"),"role":r.get::<String,_>("role"),"roles":[r.get::<String,_>("role")],"onboarded":r.get::<bool,_>("onboarded"),"created_at":r.get::<chrono::DateTime<chrono::Utc>,_>("created_at"),"placement":r.get::<Option<Value>,_>("placement_result")}),
    )
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Profile {
    display_name: String,
}
pub async fn profile(
    State(s): State<AppState>,
    h: HeaderMap,
    Json(p): Json<Profile>,
) -> ApiResult<Json<Value>> {
    let who = auth::identity(&s, &h, true).await?;
    let name = display_name(&p.display_name)?;
    sqlx::query("UPDATE users SET display_name=$2 WHERE id=$1")
        .bind(who.id)
        .bind(name)
        .execute(&s.pool)
        .await?;
    Ok(Json(user(&s, who.id).await?))
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Onboarding {
    goal: String,
    study_minutes: i32,
    daily_goal: i32,
    english_variant: String,
    timezone: String,
    start: String,
}
pub async fn onboard(
    State(s): State<AppState>,
    h: HeaderMap,
    Json(p): Json<Onboarding>,
) -> ApiResult<Json<Value>> {
    let who = auth::identity(&s, &h, true).await?;
    if !["daily", "travel", "work", "study", "exam", "culture"].contains(&p.goal.as_str())
        || ![5, 10, 15, 20, 30, 60].contains(&p.study_minutes)
        || ![20, 30, 50].contains(&p.daily_goal)
        || !["american", "british"].contains(&p.english_variant.as_str())
        || p.timezone.parse::<chrono_tz::Tz>().is_err()
        || !["beginning", "placement"].contains(&p.start.as_str())
    {
        return Err(bad("invalid_onboarding"));
    }
    sqlx::query("UPDATE users SET onboarded=true,learning_goal=$2,study_minutes=$3,daily_goal=$4,english_variant=$5,timezone=$6,start_point=$7 WHERE id=$1").bind(who.id).bind(p.goal).bind(p.study_minutes).bind(p.daily_goal).bind(p.english_variant).bind(p.timezone).bind(p.start).execute(&s.pool).await?;
    Ok(Json(user(&s, who.id).await?))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Delete {
    password: String,
}
pub async fn delete(
    State(s): State<AppState>,
    h: HeaderMap,
    Json(b): Json<Delete>,
) -> ApiResult<(HeaderMap, Json<Value>)> {
    use argon2::{Argon2, PasswordVerifier, password_hash::PasswordHash};
    let who = auth::identity(&s, &h, true).await?;
    auth::limit(&s, &format!("account-delete:{}", who.id), 5).await?;
    if b.password.len() > 128 {
        return Err(bad("invalid_password"));
    }
    let encoded: String = sqlx::query_scalar("SELECT password_hash FROM users WHERE id=$1")
        .bind(who.id)
        .fetch_one(&s.pool)
        .await?;
    let verified = tokio::task::spawn_blocking(move || {
        PasswordHash::new(&encoded).ok().is_some_and(|h| {
            Argon2::default()
                .verify_password(b.password.as_bytes(), &h)
                .is_ok()
        })
    })
    .await
    .map_err(|_| unavailable())?;
    if !verified {
        return Err(crate::error::ApiError(
            axum::http::StatusCode::UNAUTHORIZED,
            "invalid_credentials",
        ));
    }
    let mut tx = s.pool.begin().await?;
    sqlx::query("SELECT id FROM users WHERE id=$1 FOR UPDATE")
        .bind(who.id)
        .fetch_one(&mut *tx)
        .await?;
    let objects:Vec<Value>=sqlx::query_scalar("SELECT jsonb_build_object('bucket',bucket,'id',id) FROM media_uploads WHERE user_id=$1 AND status<>'deleted'").bind(who.id).fetch_all(&mut *tx).await?;
    sqlx::query(
        "INSERT INTO account_cleanup(user_id,objects,available_at) VALUES($1,$2,now()+interval '6 minutes') ON CONFLICT DO NOTHING",
    )
    .bind(who.id)
    .bind(json!(objects))
    .execute(&mut *tx)
    .await?;
    sqlx::query("UPDATE users SET deleting_at=now(),email=$2,display_name=NULL,password_hash=$3,placement_result=NULL,learning_goal=NULL,onboarded=false,locale='tr',timezone='UTC',role='learner',theme='system',sound=true,reduced_motion=false,slow_audio=false,reminders=false,daily_goal=30,english_variant='american',study_minutes=10,start_point='beginning' WHERE id=$1").bind(who.id).bind(format!("deleted-{}@invalid",who.id)).bind(auth::token()).execute(&mut *tx).await?;
    sqlx::query("DELETE FROM new_lesson_drafts WHERE author_id=$1 AND published_at IS NULL")
        .bind(who.id)
        .execute(&mut *tx)
        .await?;
    sqlx::query("DELETE FROM writing_submissions WHERE user_id=$1")
        .bind(who.id)
        .execute(&mut *tx)
        .await?;
    sqlx::query("DELETE FROM auth_sessions WHERE user_id=$1")
        .bind(who.id)
        .execute(&mut *tx)
        .await?;
    sqlx::query("DELETE FROM account_tokens WHERE user_id=$1")
        .bind(who.id)
        .execute(&mut *tx)
        .await?;
    sqlx::query("DELETE FROM email_events WHERE provider_id IN (SELECT provider_id FROM email_jobs WHERE user_id=$1)").bind(who.id).execute(&mut *tx).await?;
    sqlx::query("DELETE FROM speech_jobs WHERE user_id=$1")
        .bind(who.id)
        .execute(&mut *tx)
        .await?;
    sqlx::query("DELETE FROM email_jobs WHERE user_id=$1")
        .bind(who.id)
        .execute(&mut *tx)
        .await?;
    // Reports may contain learner text; delete rather than retain private submissions.
    sqlx::query("DELETE FROM content_reports WHERE user_id=$1")
        .bind(who.id)
        .execute(&mut *tx)
        .await?;
    sqlx::query("DELETE FROM content_drafts WHERE author_id=$1 AND published_at IS NULL")
        .bind(who.id)
        .execute(&mut *tx)
        .await?;
    sqlx::query("UPDATE content_drafts SET reason='Deleted account',review_note=NULL WHERE author_id=$1 OR published_by=$1").bind(who.id).execute(&mut *tx).await?;
    sqlx::query("DELETE FROM completions WHERE user_id=$1")
        .bind(who.id)
        .execute(&mut *tx)
        .await?;
    sqlx::query("DELETE FROM xp_ledger WHERE user_id=$1")
        .bind(who.id)
        .execute(&mut *tx)
        .await?;
    sqlx::query("DELETE FROM lesson_sessions WHERE user_id=$1")
        .bind(who.id)
        .execute(&mut *tx)
        .await?;
    sqlx::query("DELETE FROM practice_sessions WHERE user_id=$1")
        .bind(who.id)
        .execute(&mut *tx)
        .await?;
    sqlx::query("DELETE FROM exercise_attempts WHERE user_id=$1")
        .bind(who.id)
        .execute(&mut *tx)
        .await?;
    sqlx::query("DELETE FROM topic_progress WHERE user_id=$1")
        .bind(who.id)
        .execute(&mut *tx)
        .await?;
    sqlx::query("DELETE FROM reviews WHERE user_id=$1")
        .bind(who.id)
        .execute(&mut *tx)
        .await?;
    sqlx::query("DELETE FROM vocabulary_reviews WHERE user_id=$1")
        .bind(who.id)
        .execute(&mut *tx)
        .await?;
    sqlx::query("DELETE FROM operations WHERE user_id=$1")
        .bind(who.id)
        .execute(&mut *tx)
        .await?;
    if objects.is_empty() {
        sqlx::query("DELETE FROM users WHERE id=$1")
            .bind(who.id)
            .execute(&mut *tx)
            .await?;
        sqlx::query("DELETE FROM account_cleanup WHERE user_id=$1")
            .bind(who.id)
            .execute(&mut *tx)
            .await?;
    }
    tx.commit().await?;
    let mut headers = HeaderMap::new();
    headers.insert(
        axum::http::header::SET_COOKIE,
        "lingo_session=; Path=/api/v1; HttpOnly; SameSite=Lax; Max-Age=0"
            .parse()
            .unwrap(),
    );
    Ok((
        headers,
        Json(json!({"accepted":true,"cleanup_pending":!objects.is_empty()})),
    ))
}
pub async fn cleanup_one(s: &AppState) -> ApiResult<bool> {
    let mut tx = s.pool.begin().await?;
    let r=sqlx::query("SELECT user_id,objects FROM account_cleanup WHERE available_at<=now() ORDER BY created_at FOR UPDATE SKIP LOCKED LIMIT 1").fetch_optional(&mut *tx).await?;
    let Some(r) = r else { return Ok(false) };
    let id: Uuid = r.get("user_id");
    let objects: Value = r.get("objects");
    for object in objects.as_array().ok_or_else(unavailable)? {
        if crate::media::delete_account_object(s, id, object)
            .await
            .is_err()
        {
            sqlx::query("UPDATE account_cleanup SET attempts=attempts+1,available_at=now()+interval '5 minutes' WHERE user_id=$1").bind(id).execute(&mut *tx).await?;
            tx.commit().await?;
            return Err(unavailable());
        }
    }
    sqlx::query("DELETE FROM users WHERE id=$1 AND deleting_at IS NOT NULL")
        .bind(id)
        .execute(&mut *tx)
        .await?;
    sqlx::query("DELETE FROM account_cleanup WHERE user_id=$1")
        .bind(id)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(true)
}
