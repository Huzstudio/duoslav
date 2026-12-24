//! Provider API acceptance is never reported as delivery. Job bodies are never logged.
use crate::{AppState, auth, error::*};
use axum::{Json, body::Bytes, extract::State, http::HeaderMap};
use base64::{Engine, engine::general_purpose::STANDARD};
use chrono::Utc;
use hmac::{Hmac, Mac};
use serde_json::{Value, json};
use sha2::Sha256;
use sqlx::Row;
use uuid::Uuid;
pub async fn deliver_one(state: &AppState) -> ApiResult<bool> {
    if state.config.tests.email == crate::config::EmailMode::Outbox {
        return Ok(false);
    }
    let key = state.config.resend_key.as_ref().ok_or_else(unavailable)?;
    let from = state.config.resend_from.as_ref().ok_or_else(unavailable)?;
    // Lease can be reclaimed after a worker crash. Provider idempotency is tied to the persistent job UUID.
    let row=sqlx::query("WITH candidate AS (SELECT id FROM email_jobs WHERE ((status='pending' AND available_at<=now()) OR (status='processing' AND locked_at<now()-interval '2 minutes')) AND attempts<5 ORDER BY available_at FOR UPDATE SKIP LOCKED LIMIT 1) UPDATE email_jobs SET status='processing',attempts=attempts+1,locked_at=now() WHERE id=(SELECT id FROM candidate) RETURNING id,user_id,dedupe_key,payload,attempts,created_at").fetch_optional(&state.pool).await?;
    let Some(row) = row else { return Ok(false) };
    let id: Uuid = row.get("id");
    let attempts: i32 = row.get("attempts");
    let created: chrono::DateTime<Utc> = row.get("created_at");
    if Utc::now().signed_duration_since(created).num_minutes() >= 25 {
        sqlx::query("UPDATE email_jobs SET status='failed',payload='{}'::jsonb WHERE id=$1")
            .bind(id)
            .execute(&state.pool)
            .await?;
        return Ok(true);
    }
    if row
        .get::<String, _>("dedupe_key")
        .starts_with("daily-reminder:")
    {
        let allowed:bool=sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM users WHERE id=$1 AND reminders AND email_verified AND deleting_at IS NULL)").bind(row.get::<Uuid,_>("user_id")).fetch_one(&state.pool).await?;
        if !allowed {
            sqlx::query("UPDATE email_jobs SET status='failed',payload='{}'::jsonb WHERE id=$1")
                .bind(id)
                .execute(&state.pool)
                .await?;
            return Ok(true);
        }
    }
    let mut payload: Value = row.get("payload");
    payload["from"] = json!(from);
    let response = state
        .http
        .post("https://api.resend.com/emails")
        .bearer_auth(key)
        .header("Idempotency-Key", format!("lingo-{id}"))
        .json(&payload)
        .send()
        .await;
    let mut provider = None;
    let mut retry = true;
    if let Ok(r) = response {
        if r.status().is_success() {
            if let Ok(v) = r.json::<Value>().await {
                provider = v["id"].as_str().map(str::to_string)
            }
        } else {
            retry = r.status().as_u16() == 429 || r.status().is_server_error();
        }
    }
    if let Some(provider) = provider {
        sqlx::query("UPDATE email_jobs SET status='accepted',provider_id=$2,payload='{}'::jsonb WHERE id=$1").bind(id).bind(provider).execute(&state.pool).await?;
        reconcile_delivery(&state.pool).await?;
    } else {
        let failed = !retry || attempts >= 5;
        sqlx::query("UPDATE email_jobs SET status=$2,available_at=now()+make_interval(secs=>$3),payload=CASE WHEN $4 THEN '{}'::jsonb ELSE payload END WHERE id=$1").bind(id).bind(if failed{"failed"}else{"pending"}).bind((2_i32.pow(attempts as u32)*5)as f64).bind(failed).execute(&state.pool).await?;
    }
    Ok(true)
}
pub async fn worker(state: AppState) {
    let mut interval = tokio::time::interval(std::time::Duration::from_secs(2));
    let mut last_reminder = std::time::Instant::now() - std::time::Duration::from_secs(61);
    loop {
        interval.tick().await;
        if last_reminder.elapsed().as_secs() >= 60 {
            if enqueue_reminders(&state).await.is_err() {
                tracing::warn!("daily reminder scheduling unavailable");
            }
            last_reminder = std::time::Instant::now();
        }
        if crate::account::cleanup_one(&state).await.is_err() {
            tracing::warn!("account object cleanup pending");
        }
        if deliver_one(&state).await.is_err() {
            tracing::warn!("email worker unavailable; pending jobs retained");
            tokio::time::sleep(std::time::Duration::from_secs(30)).await;
        }
        let _ = reconcile_delivery(&state.pool).await;
        // Bound stale provider leases and retain no bearer token once retries are exhausted.
        let _=sqlx::query("UPDATE email_jobs SET status='failed',payload='{}'::jsonb WHERE status='processing' AND attempts>=5 AND locked_at<now()-interval '2 minutes'").execute(&state.pool).await;
        let _ = sqlx::query("DELETE FROM rate_limits WHERE window_start<now()-interval '1 day'")
            .execute(&state.pool)
            .await;
    }
}
/// Explicitly opted-in, verified learners only; no practice today, one job per local date.
pub async fn enqueue_reminders(s: &AppState) -> ApiResult<u64> {
    if s.config.resend_key.is_none() && s.config.tests.email != crate::config::EmailMode::Outbox {
        return Ok(0);
    }
    let rows=sqlx::query("SELECT u.id,u.email,u.locale,(now() AT TIME ZONE u.timezone)::date AS local_day FROM users u JOIN pg_timezone_names z ON z.name=u.timezone WHERE u.reminders AND u.email_verified AND u.deleting_at IS NULL AND EXTRACT(HOUR FROM now() AT TIME ZONE u.timezone)=19 AND NOT EXISTS(SELECT 1 FROM xp_ledger x WHERE x.user_id=u.id AND x.study_day=(now() AT TIME ZONE u.timezone)::date) AND NOT EXISTS(SELECT 1 FROM exercise_attempts a WHERE a.user_id=u.id AND a.study_day=(now() AT TIME ZONE u.timezone)::date) AND NOT EXISTS(SELECT 1 FROM email_jobs e WHERE e.user_id=u.id AND (e.delivery_status IN ('bounced','complained') OR e.dedupe_key='daily-reminder:'||u.id::text||':'||(now() AT TIME ZONE u.timezone)::date::text)) LIMIT 200").fetch_all(&s.pool).await?;
    let mut count = 0;
    for r in rows {
        let user: Uuid = r.get("id");
        let day: chrono::NaiveDate = r.get("local_day");
        let locale: String = r.get("locale");
        let key = format!("daily-reminder:{user}:{day}");
        let (subject, text) = if locale == "ru" {
            (
                "Время для английского",
                format!(
                    "Продолжите сегодняшнее занятие: {}/home\nОтключить напоминания можно в настройках: {}/settings",
                    s.config.origin, s.config.origin
                ),
            )
        } else {
            (
                "İngilizce çalışma zamanı",
                format!(
                    "Bugünkü çalışmana devam et: {}/home\nHatırlatmaları ayarlardan kapatabilirsin: {}/settings",
                    s.config.origin, s.config.origin
                ),
            )
        };
        count+=sqlx::query("INSERT INTO email_jobs(id,user_id,dedupe_key,payload) VALUES($1,$2,$3,$4) ON CONFLICT(dedupe_key) DO NOTHING").bind(Uuid::new_v4()).bind(user).bind(key).bind(json!({"to":[r.get::<String,_>("email")],"subject":subject,"text":text})).execute(&s.pool).await?.rows_affected();
    }
    Ok(count)
}

pub async fn reconcile_delivery(pool: &sqlx::PgPool) -> ApiResult<()> {
    sqlx::query("WITH latest AS (SELECT DISTINCT ON (provider_id) provider_id,event_type,event_at FROM email_events WHERE event_type IN ('email.delivered','email.bounced','email.complained','email.failed') ORDER BY provider_id,event_at DESC,event_id DESC) UPDATE email_jobs j SET delivery_status=CASE latest.event_type WHEN 'email.delivered' THEN 'delivered' WHEN 'email.bounced' THEN 'bounced' WHEN 'email.complained' THEN 'complained' ELSE 'failed' END,delivery_event_at=latest.event_at FROM latest WHERE j.provider_id=latest.provider_id AND (j.delivery_event_at IS NULL OR j.delivery_event_at<latest.event_at)").execute(pool).await?;
    Ok(())
}
fn verify_signature(
    secret: &str,
    id: &str,
    timestamp: &str,
    signatures: &str,
    body: &[u8],
    now: i64,
) -> ApiResult<()> {
    let time: i64 = timestamp.parse().map_err(|_| bad("invalid_webhook"))?;
    if now.abs_diff(time) > 300 {
        return Err(bad("expired_webhook"));
    }
    let key = STANDARD
        .decode(secret.strip_prefix("whsec_").ok_or_else(unavailable)?)
        .map_err(|_| unavailable())?;
    let mut mac = Hmac::<Sha256>::new_from_slice(&key).map_err(|_| unavailable())?;
    mac.update(format!("{id}.{timestamp}.").as_bytes());
    mac.update(body);
    for sig in signatures.split_whitespace() {
        if let Some(sig) = sig.strip_prefix("v1,")
            && let Ok(bytes) = STANDARD.decode(sig)
            && mac.clone().verify_slice(&bytes).is_ok()
        {
            return Ok(());
        }
    }
    Err(bad("invalid_webhook"))
}
pub async fn webhook(
    State(state): State<AppState>,
    h: HeaderMap,
    body: Bytes,
) -> ApiResult<Json<Value>> {
    let secret = state
        .config
        .resend_webhook_secret
        .as_ref()
        .ok_or_else(unavailable)?;
    let header = |name: &str| {
        h.get(name)
            .and_then(|v| v.to_str().ok())
            .ok_or_else(|| bad("invalid_webhook"))
    };
    let id = header("svix-id")?;
    verify_signature(
        secret,
        id,
        header("svix-timestamp")?,
        header("svix-signature")?,
        &body,
        Utc::now().timestamp(),
    )?;
    let v: Value = serde_json::from_slice(&body).map_err(|_| bad("invalid_webhook"))?;
    let provider = v["data"]["email_id"]
        .as_str()
        .ok_or_else(|| bad("invalid_webhook"))?;
    let kind = v["type"].as_str().ok_or_else(|| bad("invalid_webhook"))?;
    let at = chrono::DateTime::parse_from_rfc3339(
        v["created_at"]
            .as_str()
            .ok_or_else(|| bad("invalid_webhook"))?,
    )
    .map_err(|_| bad("invalid_webhook"))?
    .with_timezone(&Utc);
    let mut tx = state.pool.begin().await?;
    let fp = auth::hash(std::str::from_utf8(&body).map_err(|_| bad("invalid_webhook"))?);
    let inserted=sqlx::query("INSERT INTO email_events(event_id,fingerprint,provider_id,event_type,event_at) VALUES($1,$2,$3,$4,$5) ON CONFLICT DO NOTHING").bind(id).bind(&fp).bind(provider).bind(kind).bind(at).execute(&mut *tx).await?;
    if inserted.rows_affected() == 0 {
        let old: String =
            sqlx::query_scalar("SELECT fingerprint FROM email_events WHERE event_id=$1")
                .bind(id)
                .fetch_one(&mut *tx)
                .await?;
        if old != fp {
            return Err(conflict());
        }
    }
    let status = match kind {
        "email.delivered" => Some("delivered"),
        "email.bounced" => Some("bounced"),
        "email.complained" => Some("complained"),
        "email.failed" => Some("failed"),
        _ => None,
    };
    if let Some(status) = status {
        sqlx::query("UPDATE email_jobs SET delivery_status=$2,delivery_event_at=$3 WHERE provider_id=$1 AND (delivery_event_at IS NULL OR delivery_event_at<$3)").bind(provider).bind(status).bind(at).execute(&mut *tx).await?;
    }
    tx.commit().await?;
    Ok(Json(json!({"accepted":true})))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn official_svix_vector_and_tampering() {
        let secret = "whsec_plJ3nmyCDGBKInavdOK15jsl";
        let id = "msg_loFOjxBNrRLzqYUf";
        let t = "1731705121";
        let sig = "v1,rAvfW3dJ/X/qxhsaXPOyyCGmRKsaKWcsNccKXlIktD0=";
        let body = br#"{"event_type":"ping","data":{"success":true}}"#;
        assert!(verify_signature(secret, id, t, sig, body, 1731705121).is_ok());
        assert!(verify_signature(secret, id, t, sig, b"tampered", 1731705121).is_err());
        assert!(verify_signature(secret, id, t, sig, body, 1731705500).is_err());
    }
}
