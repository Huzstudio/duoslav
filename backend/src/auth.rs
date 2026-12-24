use crate::{AppState, error::*};
use argon2::{
    Argon2, PasswordHasher, PasswordVerifier,
    password_hash::{PasswordHash, SaltString, rand_core::OsRng},
};
use axum::{
    Json,
    extract::State,
    http::{HeaderMap, StatusCode, header},
};
use serde::Deserialize;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use sqlx::Row;
use uuid::Uuid;
pub fn hash(s: &str) -> String {
    hex::encode(Sha256::digest(s.as_bytes()))
}
pub fn token() -> String {
    format!("{}{}", Uuid::new_v4().simple(), Uuid::new_v4().simple())
}
#[derive(Clone)]
pub struct Identity {
    pub id: Uuid,
    pub csrf: String,
    pub role: String,
    pub timezone: String,
    pub locale: String,
}
pub fn origin(state: &AppState, h: &HeaderMap) -> ApiResult<()> {
    if h.get(header::ORIGIN).and_then(|v| v.to_str().ok()) != Some(state.config.origin.as_str()) {
        return Err(ApiError(StatusCode::FORBIDDEN, "invalid_origin"));
    }
    Ok(())
}
pub async fn identity(state: &AppState, h: &HeaderMap, mutation: bool) -> ApiResult<Identity> {
    let cookie = h
        .get(header::COOKIE)
        .and_then(|v| v.to_str().ok())
        .and_then(|c| {
            c.split(';')
                .find_map(|p| p.trim().strip_prefix("lingo_session="))
        })
        .ok_or(ApiError(
            StatusCode::UNAUTHORIZED,
            "authentication_required",
        ))?;
    let row=sqlx::query("SELECT u.id,u.role,u.timezone,u.locale,s.csrf_token FROM auth_sessions s JOIN users u ON u.id=s.user_id WHERE s.token_hash=$1 AND s.expires_at>now() AND u.deleting_at IS NULL").bind(hash(cookie)).fetch_optional(&state.pool).await?.ok_or(ApiError(StatusCode::UNAUTHORIZED,"authentication_required"))?;
    let who = Identity {
        id: row.get("id"),
        role: row.get("role"),
        timezone: row.get("timezone"),
        locale: row.get("locale"),
        csrf: row.get("csrf_token"),
    };
    if mutation {
        origin(state, h)?;
        if h.get("x-csrf-token").and_then(|v| v.to_str().ok()) != Some(who.csrf.as_str()) {
            return Err(ApiError(StatusCode::FORBIDDEN, "invalid_csrf"));
        }
    }
    Ok(who)
}
pub async fn limit(state: &AppState, bucket: &str, max: i32) -> ApiResult<()> {
    let n:i32=sqlx::query_scalar("INSERT INTO rate_limits(bucket,window_start) VALUES($1,date_trunc('minute',now())) ON CONFLICT(bucket,window_start) DO UPDATE SET hits=rate_limits.hits+1 RETURNING hits").bind(bucket).fetch_one(&state.pool).await?;
    if n > max {
        return Err(ApiError(StatusCode::TOO_MANY_REQUESTS, "rate_limited"));
    }
    Ok(())
}
#[derive(Deserialize)]
struct Challenge {
    success: bool,
    hostname: Option<String>,
    action: Option<String>,
}
pub async fn turnstile(state: &AppState, value: &str, action: &str) -> ApiResult<()> {
    if value.trim().is_empty() || value.len() > 2048 {
        return Err(bad("invalid_turnstile"));
    }
    if state.config.tests.turnstile == crate::config::TurnstileMode::OfficialTest
        && (state.config.production
            || value != "XXXX.DUMMY.TOKEN.XXXX"
            || !crate::config::TEST_SECRETS
                .contains(&state.config.turnstile_secret.as_deref().unwrap_or("")))
    {
        return Err(bad("invalid_turnstile"));
    }
    let secret = state
        .config
        .turnstile_secret
        .as_ref()
        .ok_or_else(unavailable)?;
    let host = state
        .config
        .turnstile_hostname
        .as_ref()
        .ok_or_else(unavailable)?;
    let r = state
        .http
        .post("https://challenges.cloudflare.com/turnstile/v0/siteverify")
        .form(&[("secret", secret.as_str()), ("response", value)])
        .send()
        .await
        .map_err(|_| unavailable())?;
    if !r.status().is_success() {
        return Err(unavailable());
    }
    let c: Challenge = r.json().await.map_err(|_| unavailable())?;
    validate_challenge_mode(
        &c,
        host,
        action,
        state.config.tests.turnstile,
        state.config.production,
    )
}
fn validate_challenge_mode(
    c: &Challenge,
    host: &str,
    action: &str,
    mode: crate::config::TurnstileMode,
    production: bool,
) -> ApiResult<()> {
    if mode == crate::config::TurnstileMode::OfficialTest {
        if production
            || !c.success
            || host != "example.com"
            || c.hostname.as_deref() != Some(host)
            || c.action.as_deref().is_some_and(|v| v != action)
        {
            return Err(ApiError(StatusCode::FORBIDDEN, "invalid_turnstile"));
        }
        return Ok(());
    }

    if !c.success || c.hostname.as_deref() != Some(host) || c.action.as_deref() != Some(action) {
        return Err(ApiError(StatusCode::FORBIDDEN, "invalid_turnstile"));
    }
    Ok(())
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Credentials {
    pub email: String,
    pub password: String,
    pub turnstile_token: String,
    pub locale: Option<String>,
    pub display_name: Option<String>,
    pub timezone: Option<String>,
}
fn email(s: &str) -> ApiResult<String> {
    let s = s.trim().to_lowercase();
    if s.len() > 254
        || s.contains(['\r', '\n', ' '])
        || !s.contains('@')
        || s.starts_with('@')
        || s.ends_with('@')
    {
        return Err(bad("invalid_email"));
    }
    Ok(s)
}
async fn password_hash(password: String) -> ApiResult<String> {
    tokio::task::spawn_blocking(move || {
        Argon2::default()
            .hash_password(password.as_bytes(), &SaltString::generate(&mut OsRng))
            .map(|h| h.to_string())
    })
    .await
    .map_err(|_| unavailable())?
    .map_err(|_| unavailable())
}
async fn session(state: &AppState, id: Uuid) -> ApiResult<(HeaderMap, Json<Value>)> {
    let value = token();
    let csrf = token();
    sqlx::query("INSERT INTO auth_sessions VALUES($1,$2,$3,now()+interval '30 days')")
        .bind(hash(&value))
        .bind(id)
        .bind(&csrf)
        .execute(&state.pool)
        .await?;
    let user = crate::account::user(state, id).await?;
    let mut headers = HeaderMap::new();
    headers.insert(
        header::SET_COOKIE,
        format!(
            "lingo_session={value}; Path=/api/v1; HttpOnly; SameSite=Lax; Max-Age=2592000{}",
            if state.config.production {
                "; Secure"
            } else {
                ""
            }
        )
        .parse()
        .unwrap(),
    );
    Ok((
        headers,
        Json(
            json!({"user":user,"csrf_token":csrf,"email_delivery":if state.config.tests.email==crate::config::EmailMode::Outbox{"outbox_not_sent"}else{"resend_queued"}}),
        ),
    ))
}
pub async fn register(
    State(state): State<AppState>,
    h: HeaderMap,
    Json(c): Json<Credentials>,
) -> ApiResult<(HeaderMap, Json<Value>)> {
    origin(&state, &h)?;
    limit(&state, "auth:global", 30).await?;
    let address = email(&c.email)?;
    let locale = c.locale.as_deref().unwrap_or("tr");
    if !["tr", "ru"].contains(&locale) || c.password.chars().count() < 12 || c.password.len() > 128
    {
        return Err(bad("invalid_credentials"));
    }
    let name = c
        .display_name
        .as_deref()
        .map(crate::account::display_name)
        .transpose()?;
    let timezone = c.timezone.as_deref().unwrap_or("Europe/Istanbul");
    if timezone.parse::<chrono_tz::Tz>().is_err() {
        return Err(bad("invalid_timezone"));
    }
    turnstile(&state, &c.turnstile_token, "register").await?;
    // Registration depends on queued verification delivery; missing providers never simulate success.
    if !state.config.email_available() {
        return Err(unavailable());
    }
    let password = password_hash(c.password).await?;
    let id = Uuid::new_v4();
    let mut tx = state.pool.begin().await?;
    let inserted=sqlx::query("INSERT INTO users(id,email,password_hash,locale,display_name,timezone) VALUES($1,$2,$3,$4,$5,$6) ON CONFLICT(email) DO NOTHING").bind(id).bind(&address).bind(password).bind(locale).bind(name).bind(timezone).execute(&mut *tx).await?;
    if inserted.rows_affected() == 0 {
        return Err(ApiError(StatusCode::CONFLICT, "registration_unavailable"));
    }
    enqueue_token(
        &mut tx,
        id,
        &address,
        locale,
        "verify",
        &state.config.origin,
    )
    .await?;
    tx.commit().await?;
    session(&state, id).await
}
pub async fn login(
    State(state): State<AppState>,
    h: HeaderMap,
    Json(c): Json<Credentials>,
) -> ApiResult<(HeaderMap, Json<Value>)> {
    origin(&state, &h)?;
    limit(&state, "auth:global", 30).await?;
    let address = email(&c.email)?;
    if c.password.len() > 128 {
        return Err(bad("invalid_credentials"));
    }
    turnstile(&state, &c.turnstile_token, "login").await?;
    limit(&state, &format!("login:{}", hash(&address)), 5).await?;
    let row = sqlx::query("SELECT id,password_hash FROM users WHERE email=$1")
        .bind(address)
        .fetch_optional(&state.pool)
        .await?;
    let encoded = if let Some(r) = &row {
        r.get::<String, _>("password_hash")
    } else {
        state.dummy_hash.to_string()
    };
    let verified = tokio::task::spawn_blocking(move || {
        PasswordHash::new(&encoded).ok().is_some_and(|h| {
            Argon2::default()
                .verify_password(c.password.as_bytes(), &h)
                .is_ok()
        })
    })
    .await
    .map_err(|_| unavailable())?;
    if !verified || row.is_none() {
        return Err(ApiError(StatusCode::UNAUTHORIZED, "invalid_credentials"));
    }
    session(&state, row.unwrap().get("id")).await
}
pub async fn me(State(state): State<AppState>, h: HeaderMap) -> ApiResult<Json<Value>> {
    let who = identity(&state, &h, false).await?;
    Ok(Json(
        json!({"user":crate::account::user(&state,who.id).await?,"csrf_token":who.csrf}),
    ))
}

pub async fn logout(
    State(state): State<AppState>,
    h: HeaderMap,
) -> ApiResult<(HeaderMap, Json<Value>)> {
    identity(&state, &h, true).await?;
    let cookie = h
        .get(header::COOKIE)
        .unwrap()
        .to_str()
        .unwrap()
        .split(';')
        .find_map(|s| s.trim().strip_prefix("lingo_session="))
        .unwrap();
    sqlx::query("DELETE FROM auth_sessions WHERE token_hash=$1")
        .bind(hash(cookie))
        .execute(&state.pool)
        .await?;
    let mut headers = HeaderMap::new();
    headers.insert(
        header::SET_COOKIE,
        "lingo_session=; Path=/api/v1; HttpOnly; SameSite=Lax; Max-Age=0"
            .parse()
            .unwrap(),
    );
    Ok((headers, Json(json!({"accepted":true}))))
}
#[derive(Deserialize)]
pub struct Recovery {
    email: String,
    turnstile_token: String,
    locale: Option<String>,
}
pub async fn recovery(
    State(state): State<AppState>,
    h: HeaderMap,
    Json(c): Json<Recovery>,
) -> ApiResult<Json<Value>> {
    recover(&state, &h, c, "reset").await
}
pub async fn resend(
    State(state): State<AppState>,
    h: HeaderMap,
    Json(c): Json<Recovery>,
) -> ApiResult<Json<Value>> {
    recover(&state, &h, c, "verify").await
}
async fn recover(
    state: &AppState,
    h: &HeaderMap,
    c: Recovery,
    purpose: &str,
) -> ApiResult<Json<Value>> {
    origin(state, h)?;
    limit(state, "auth:global", 30).await?;
    let address = email(&c.email)?;
    turnstile(
        state,
        &c.turnstile_token,
        if purpose == "reset" {
            "password_reset"
        } else {
            "verification_resend"
        },
    )
    .await?;
    if !state.config.email_available() {
        return Err(unavailable());
    }
    let _ = c.locale;
    let row = sqlx::query("SELECT id,locale,email_verified FROM users WHERE email=$1")
        .bind(&address)
        .fetch_optional(&state.pool)
        .await?;
    // Neutral responses even for duplicate/suppressed jobs.
    if let Some(row) = row
        && (purpose == "reset" || !row.get::<bool, _>("email_verified"))
    {
        let mut tx = state.pool.begin().await?;
        sqlx::query("SELECT id FROM users WHERE id=$1 FOR UPDATE")
            .bind(row.get::<Uuid, _>("id"))
            .fetch_one(&mut *tx)
            .await?;
        enqueue_token(
            &mut tx,
            row.get("id"),
            &address,
            &row.get::<String, _>("locale"),
            purpose,
            &state.config.origin,
        )
        .await?;
        tx.commit().await?;
    }
    Ok(Json(json!({"accepted":true})))
}
async fn enqueue_token(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    id: Uuid,
    address: &str,
    locale: &str,
    purpose: &str,
    origin: &str,
) -> ApiResult<()> {
    let recent:bool=sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM email_jobs WHERE user_id=$1 AND dedupe_key LIKE $2 AND created_at>now()-interval '5 minutes')").bind(id).bind(format!("{purpose}:%")).fetch_one(&mut **tx).await?;
    if recent {
        return Ok(());
    }
    let value = token();
    let job = Uuid::new_v4();
    sqlx::query("INSERT INTO account_tokens VALUES($1,$2,$3,now()+interval '30 minutes',NULL)")
        .bind(hash(&value))
        .bind(id)
        .bind(purpose)
        .execute(&mut **tx)
        .await?;
    // Fragment avoids placing bearer token in proxy access logs. Frontend must consume and POST it.
    let link = format!(
        "{origin}/auth/{}#token={value}",
        if purpose == "reset" {
            "reset-password"
        } else {
            "verify-email"
        }
    );
    let (subject, text) = match (locale, purpose) {
        ("ru", "reset") => (
            "Сброс пароля",
            format!("Для сброса пароля откройте: {link}"),
        ),
        ("ru", _) => ("Подтвердите email", format!("Подтвердите email: {link}")),
        (_, "reset") => (
            "Şifre sıfırlama",
            format!("Şifrenizi sıfırlamak için: {link}"),
        ),
        _ => (
            "E-posta doğrulama",
            format!("E-postanızı doğrulayın: {link}"),
        ),
    };
    let payload =
        json!({"to":[address],"subject":subject,"text":text,"html":format!("<p>{text}</p>")});
    sqlx::query("INSERT INTO email_jobs(id,user_id,dedupe_key,payload) VALUES($1,$2,$3,$4)")
        .bind(job)
        .bind(id)
        .bind(format!("{purpose}:{job}"))
        .bind(payload)
        .execute(&mut **tx)
        .await?;
    Ok(())
}
#[derive(Deserialize)]
pub struct Consume {
    token: String,
    password: Option<String>,
}
pub async fn verify(
    State(state): State<AppState>,
    h: HeaderMap,
    Json(c): Json<Consume>,
) -> ApiResult<Json<Value>> {
    consume(&state, &h, c, "verify").await
}
pub async fn reset(
    State(state): State<AppState>,
    h: HeaderMap,
    Json(c): Json<Consume>,
) -> ApiResult<Json<Value>> {
    consume(&state, &h, c, "reset").await
}
async fn consume(
    state: &AppState,
    h: &HeaderMap,
    c: Consume,
    purpose: &str,
) -> ApiResult<Json<Value>> {
    origin(state, h)?;
    limit(state, "tokens:global", 30).await?;
    let password = if purpose == "reset" {
        let p = c.password.ok_or_else(|| bad("password_required"))?;
        if p.len() < 12 || p.len() > 128 {
            return Err(bad("invalid_password"));
        }
        Some(password_hash(p).await?)
    } else {
        None
    };
    let mut tx = state.pool.begin().await?;
    let id:Uuid=sqlx::query_scalar("UPDATE account_tokens SET consumed_at=now() WHERE token_hash=$1 AND purpose=$2 AND expires_at>now() AND consumed_at IS NULL RETURNING user_id").bind(hash(&c.token)).bind(purpose).fetch_optional(&mut *tx).await?.ok_or_else(||bad("invalid_or_expired_token"))?;
    if let Some(p) = password {
        sqlx::query("UPDATE users SET password_hash=$1 WHERE id=$2")
            .bind(p)
            .bind(id)
            .execute(&mut *tx)
            .await?;
        sqlx::query("DELETE FROM auth_sessions WHERE user_id=$1")
            .bind(id)
            .execute(&mut *tx)
            .await?;
        sqlx::query("UPDATE account_tokens SET consumed_at=now() WHERE user_id=$1 AND purpose='reset' AND consumed_at IS NULL").bind(id).execute(&mut *tx).await?;
    } else {
        sqlx::query("UPDATE users SET email_verified=true WHERE id=$1")
            .bind(id)
            .execute(&mut *tx)
            .await?;
    }
    tx.commit().await?;
    Ok(Json(json!({"accepted":true})))
}
pub async fn dummy_hash() -> String {
    password_hash(token()).await.expect("Argon2 supported")
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn strict_and_test_verification_boundaries() {
        use crate::config::TurnstileMode::{OfficialTest, Strict};
        let good = Challenge {
            success: true,
            hostname: Some("duoslav.example".into()),
            action: Some("login".into()),
        };
        assert!(validate_challenge_mode(&good, "duoslav.example", "login", Strict, true).is_ok());
        for value in [
            json!({"success":true,"hostname":"duoslav.example"}),
            json!({"success":true,"hostname":"evil.example","action":"login"}),
            json!({"success":true,"hostname":"duoslav.example","action":"register"}),
            json!({"success":false,"hostname":"duoslav.example","action":"login","error-codes":["invalid-input-response"]}),
            json!({"success":false,"error-codes":["timeout-or-duplicate"]}),
        ] {
            let c: Challenge = serde_json::from_value(value).unwrap();
            assert!(validate_challenge_mode(&c, "duoslav.example", "login", Strict, true).is_err());
            assert!(
                validate_challenge_mode(&c, "example.com", "login", OfficialTest, false).is_err()
            );
        }
        let documented_test = Challenge {
            success: true,
            hostname: Some("example.com".into()),
            action: None,
        };
        assert!(
            validate_challenge_mode(
                &documented_test,
                "example.com",
                "login",
                OfficialTest,
                false
            )
            .is_ok()
        );
        assert!(
            validate_challenge_mode(&documented_test, "example.com", "login", OfficialTest, true)
                .is_err()
        );
        assert!(
            validate_challenge_mode(&documented_test, "example.com", "login", Strict, true)
                .is_err()
        );
    }
    #[test]
    fn challenge_fails_closed() {
        for c in [
            Challenge {
                success: false,
                hostname: Some("duoslav.test".into()),
                action: Some("login".into()),
            },
            Challenge {
                success: true,
                hostname: Some("evil.test".into()),
                action: Some("login".into()),
            },
            Challenge {
                success: true,
                hostname: Some("duoslav.test".into()),
                action: Some("register".into()),
            },
        ] {
            assert!(
                validate_challenge_mode(
                    &c,
                    "duoslav.test",
                    "login",
                    crate::config::TurnstileMode::Strict,
                    true
                )
                .is_err()
            );
        }
    }
}
