//! Quarantine uploads; validate bytes before conditional copy into an immutable serving key.
use crate::{AppState, auth, error::*};
use aws_credential_types::Credentials;
use aws_sigv4::{
    http_request::{SignableBody, SignableRequest, SignatureLocation, SigningSettings, sign},
    sign::v4,
};
use axum::{
    Json,
    extract::{Path, State},
    http::{HeaderMap, StatusCode},
};
use serde::Deserialize;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use sqlx::Row;
use uuid::Uuid;
struct R2 {
    account: String,
    access: String,
    secret: String,
    public_bucket: String,
    private_bucket: String,
}
impl R2 {
    fn load() -> ApiResult<Self> {
        let get = |k| {
            std::env::var(k)
                .ok()
                .filter(|v| !v.is_empty())
                .ok_or_else(unavailable)
        };
        let c = Self {
            account: get("R2_ACCOUNT_ID")?,
            access: get("R2_ACCESS_KEY_ID")?,
            secret: get("R2_SECRET_ACCESS_KEY")?,
            public_bucket: get("R2_BUCKET")?,
            private_bucket: get("R2_PRIVATE_BUCKET")?,
        };
        if c.account.len() != 32
            || !c.account.chars().all(|c| c.is_ascii_hexdigit())
            || c.public_bucket == c.private_bucket
            || ![&c.public_bucket, &c.private_bucket].iter().all(|v| {
                v.chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' || c == '.')
            })
        {
            return Err(unavailable());
        }
        Ok(c)
    }
    fn signed(
        &self,
        method: &str,
        bucket: &str,
        key: &str,
        headers: &[(&str, String)],
        seconds: u64,
    ) -> ApiResult<String> {
        let url = format!(
            "https://{}.r2.cloudflarestorage.com/{bucket}/{key}",
            self.account
        );
        let identity = Credentials::new(&self.access, &self.secret, None, None, "r2-config").into();
        let mut settings = SigningSettings::default();
        settings.signature_location = SignatureLocation::QueryParams;
        settings.expires_in = Some(std::time::Duration::from_secs(seconds));
        let params = v4::SigningParams::builder()
            .identity(&identity)
            .region("auto")
            .name("s3")
            .time(std::time::SystemTime::now())
            .settings(settings)
            .build()
            .map_err(|_| unavailable())?
            .into();
        let request = SignableRequest::new(
            method,
            &url,
            headers.iter().map(|(k, v)| (*k, v.as_str())),
            SignableBody::UnsignedPayload,
        )
        .map_err(|_| unavailable())?;
        let (instructions, _) = sign(request, &params)
            .map_err(|_| unavailable())?
            .into_parts();
        let mut request = axum::http::Request::builder()
            .method(method)
            .uri(url)
            .body(())
            .map_err(|_| unavailable())?;
        instructions.apply_to_request_http1x(&mut request);
        Ok(request.uri().to_string())
    }
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Upload {
    operation_id: Uuid,
    purpose: String,
    content_type: String,
    size_bytes: i64,
    sha256: String,
}
fn validate(u: &Upload, role: &str) -> ApiResult<()> {
    if u.purpose == "lesson" && !matches!(role, "editor" | "admin") {
        return Err(ApiError(StatusCode::FORBIDDEN, "editor_required"));
    }
    if !["lesson", "recording"].contains(&u.purpose.as_str())
        || !(1..=10_485_760).contains(&u.size_bytes)
        || u.sha256.len() != 64
        || !u.sha256.chars().all(|c| c.is_ascii_hexdigit())
        || ![
            "image/png",
            "image/jpeg",
            "image/webp",
            "audio/mpeg",
            "audio/wav",
            "audio/ogg",
            "audio/webm",
        ]
        .contains(&u.content_type.as_str())
        || (u.purpose == "recording" && !u.content_type.starts_with("audio/"))
    {
        return Err(bad("invalid_upload"));
    }
    Ok(())
}
pub async fn initiate(
    State(s): State<AppState>,
    h: HeaderMap,
    Json(u): Json<Upload>,
) -> ApiResult<Json<Value>> {
    let who = auth::identity(&s, &h, true).await?;
    auth::limit(&s, &format!("media:{}", who.id), 10).await?;
    validate(&u, &who.role)?;
    let r2 = R2::load()?;
    let bucket = if u.purpose == "lesson" {
        &r2.public_bucket
    } else {
        &r2.private_bucket
    };
    let fp = auth::hash(&format!(
        "{}:{}:{}:{}",
        u.purpose,
        u.content_type,
        u.size_bytes,
        u.sha256.to_lowercase()
    ));
    let mut tx = s.pool.begin().await?;
    sqlx::query("SELECT id FROM users WHERE id=$1 AND deleting_at IS NULL FOR UPDATE")
        .bind(who.id)
        .fetch_one(&mut *tx)
        .await?;
    let row = sqlx::query(
        "SELECT id,fingerprint,status FROM media_uploads WHERE user_id=$1 AND operation_id=$2",
    )
    .bind(who.id)
    .bind(u.operation_id)
    .fetch_optional(&mut *tx)
    .await?;
    let id = if let Some(row) = row {
        if row.get::<String, _>("fingerprint") != fp || row.get::<String, _>("status") != "pending"
        {
            return Err(conflict());
        }
        row.get("id")
    } else {
        let id = Uuid::new_v4();
        sqlx::query("INSERT INTO media_uploads(id,user_id,operation_id,fingerprint,bucket,purpose,content_type,size_bytes,sha256) VALUES($1,$2,$3,$4,$5,$6,$7,$8,$9)").bind(id).bind(who.id).bind(u.operation_id).bind(fp).bind(bucket).bind(&u.purpose).bind(&u.content_type).bind(u.size_bytes).bind(u.sha256.to_lowercase()).execute(&mut *tx).await?;
        id
    };
    let headers = [
        ("content-type", u.content_type.clone()),
        ("content-length", u.size_bytes.to_string()),
    ];
    let url = r2.signed(
        "PUT",
        bucket,
        &format!("quarantine/{}/{id}", who.id),
        &headers,
        300,
    )?;
    tx.commit().await?;
    Ok(Json(
        json!({"upload_id":id,"upload_url":url,"expires_in":300,"content_type":u.content_type,"size_bytes":u.size_bytes}),
    ))
}
fn matches_type(mime: &str, b: &[u8]) -> bool {
    match mime {
        "image/png" => b.starts_with(b"\x89PNG\r\n\x1a\n"),
        "image/jpeg" => b.starts_with(b"\xff\xd8\xff"),
        "image/webp" => b.starts_with(b"RIFF") && b.get(8..12) == Some(b"WEBP"),
        "audio/wav" => b.starts_with(b"RIFF") && b.get(8..12) == Some(b"WAVE"),
        "audio/ogg" => b.starts_with(b"OggS"),
        "audio/webm" => b.starts_with(b"\x1a\x45\xdf\xa3"),
        "audio/mpeg" => {
            b.starts_with(b"ID3") || (b.len() > 1 && b[0] == 255 && b[1] & 0xe0 == 0xe0)
        }
        _ => false,
    }
}
pub async fn finalize(
    State(s): State<AppState>,
    h: HeaderMap,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<Value>> {
    let who = auth::identity(&s, &h, true).await?;
    auth::limit(&s, &format!("media:{}", who.id), 10).await?;
    let mut tx = s.pool.begin().await?;
    let r=sqlx::query("SELECT bucket,content_type,size_bytes,sha256,status FROM media_uploads WHERE id=$1 AND user_id=$2 FOR UPDATE").bind(id).bind(who.id).fetch_optional(&mut *tx).await?.ok_or_else(missing)?;
    let status: String = r.get("status");
    if status == "ready" {
        return Ok(Json(json!({"upload_id":id,"status":"ready"})));
    }
    if status != "pending" {
        return Err(conflict());
    }
    let r2 = R2::load()?;
    let bucket: String = r.get("bucket");
    let key = format!("quarantine/{}/{id}", who.id);
    let size: i64 = r.get("size_bytes");
    let mime: String = r.get("content_type");
    let expected: String = r.get("sha256");
    let mut response = s
        .http
        .get(r2.signed("GET", &bucket, &key, &[], 60)?)
        .send()
        .await
        .map_err(|_| unavailable())?;
    if !response.status().is_success() {
        return Err(unavailable());
    }
    if response.content_length() != Some(size as u64) {
        return Err(bad("upload_size_mismatch"));
    }
    let etag = response
        .headers()
        .get("etag")
        .and_then(|v| v.to_str().ok())
        .ok_or_else(unavailable)?
        .to_string();
    let mut hasher = Sha256::new();
    let mut length = 0;
    let mut prefix = vec![];
    while let Some(chunk) = response.chunk().await.map_err(|_| unavailable())? {
        length += chunk.len();
        if length > size as usize {
            return Err(bad("upload_size_mismatch"));
        }
        if prefix.len() < 16 {
            prefix.extend_from_slice(&chunk[..chunk.len().min(16 - prefix.len())]);
        }
        hasher.update(&chunk);
    }
    if length != size as usize
        || hex::encode(hasher.finalize()) != expected
        || !matches_type(&mime, &prefix)
    {
        return Err(bad("upload_validation_failed"));
    }
    // Conditional copy prevents mutation between checksum validation and promotion. The client only has a quarantine PUT URL.
    let final_key = format!("verified/{}/{id}", who.id);
    let headers = [
        ("x-amz-copy-source", format!("/{bucket}/{key}")),
        ("x-amz-copy-source-if-match", etag),
    ];
    let response = s
        .http
        .put(r2.signed("PUT", &bucket, &final_key, &headers, 60)?)
        .headers(
            headers
                .iter()
                .map(|(k, v)| {
                    (
                        axum::http::HeaderName::from_bytes(k.as_bytes()).unwrap(),
                        v.parse().unwrap(),
                    )
                })
                .collect::<HeaderMap>(),
        )
        .send()
        .await
        .map_err(|_| unavailable())?;
    if !response.status().is_success() {
        return Err(unavailable());
    }
    let xml = response.text().await.map_err(|_| unavailable())?;
    if xml.contains("<Error>") || !xml.contains("CopyObjectResult") {
        return Err(unavailable());
    }
    sqlx::query("UPDATE media_uploads SET status='ready' WHERE id=$1 AND user_id=$2")
        .bind(id)
        .bind(who.id)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(Json(json!({"upload_id":id,"status":"ready"})))
}
pub async fn download(
    State(s): State<AppState>,
    h: HeaderMap,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<Value>> {
    let who = auth::identity(&s, &h, false).await?;
    let bucket: String = sqlx::query_scalar(
        "SELECT bucket FROM media_uploads WHERE id=$1 AND user_id=$2 AND status='ready'",
    )
    .bind(id)
    .bind(who.id)
    .fetch_optional(&s.pool)
    .await?
    .ok_or_else(missing)?;
    let r2 = R2::load()?;
    Ok(Json(
        json!({"download_url":r2.signed("GET",&bucket,&format!("verified/{}/{id}",who.id),&[],60)?,"expires_in":60}),
    ))
}
pub async fn delete(
    State(s): State<AppState>,
    h: HeaderMap,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<Value>> {
    let who = auth::identity(&s, &h, true).await?;
    let mut tx = s.pool.begin().await?;
    let row = sqlx::query(
        "SELECT bucket,status FROM media_uploads WHERE id=$1 AND user_id=$2 FOR UPDATE",
    )
    .bind(id)
    .bind(who.id)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or_else(missing)?;
    if row.get::<String, _>("status") == "deleted" {
        return Ok(Json(json!({"accepted":true})));
    }
    let r2 = R2::load()?;
    let bucket: String = row.get("bucket");
    for prefix in ["verified", "quarantine"] {
        let response = s
            .http
            .delete(r2.signed(
                "DELETE",
                &bucket,
                &format!("{prefix}/{}/{id}", who.id),
                &[],
                60,
            )?)
            .send()
            .await
            .map_err(|_| unavailable())?;
        if !response.status().is_success() && response.status() != StatusCode::NOT_FOUND {
            return Err(unavailable());
        }
    }
    sqlx::query("UPDATE media_uploads SET status='deleted' WHERE id=$1 AND user_id=$2")
        .bind(id)
        .bind(who.id)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(Json(json!({"accepted":true})))
}
pub async fn delete_account_object(s: &AppState, user: Uuid, object: &Value) -> ApiResult<()> {
    let r2 = R2::load()?;
    let bucket = object["bucket"].as_str().ok_or_else(unavailable)?;
    let id = object["id"].as_str().ok_or_else(unavailable)?;
    Uuid::parse_str(id).map_err(|_| unavailable())?;
    if bucket != r2.public_bucket && bucket != r2.private_bucket {
        return Err(unavailable());
    }
    for prefix in ["verified", "quarantine"] {
        let response = s
            .http
            .delete(r2.signed("DELETE", bucket, &format!("{prefix}/{user}/{id}"), &[], 60)?)
            .send()
            .await
            .map_err(|_| unavailable())?;
        if !response.status().is_success() && response.status() != StatusCode::NOT_FOUND {
            return Err(unavailable());
        }
    }
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn upload_validation() {
        let mut u = Upload {
            operation_id: Uuid::new_v4(),
            purpose: "recording".into(),
            content_type: "audio/webm".into(),
            size_bytes: 100,
            sha256: "a".repeat(64),
        };
        assert!(validate(&u, "learner").is_ok());
        u.purpose = "lesson".into();
        assert!(validate(&u, "learner").is_err());
        u.size_bytes = 20_000_000;
        assert!(validate(&u, "editor").is_err());
        assert!(!matches_type("image/png", b"not an image"));
        assert!(matches_type("audio/webm", b"\x1a\x45\xdf\xa3data"));
    }
    #[test]
    fn presign_binds_method_size_type_and_expiry() {
        let r = R2 {
            account: "a".repeat(32),
            access: "example-access".into(),
            secret: "example-secret".into(),
            public_bucket: "lesson".into(),
            private_bucket: "private".into(),
        };
        let u = r
            .signed(
                "PUT",
                "private",
                "quarantine/test",
                &[
                    ("content-type", "audio/webm".into()),
                    ("content-length", "100".into()),
                ],
                300,
            )
            .unwrap();
        assert!(u.contains("X-Amz-Expires=300"));
        assert!(u.contains("X-Amz-SignedHeaders=content-length%3Bcontent-type%3Bhost"));
        assert!(u.contains("X-Amz-Signature="));
    }
}

/// Publish only a validated, immutable course clip. Never accepts a learner upload key.
pub async fn publish_course_clip(
    http: &reqwest::Client,
    sha: &str,
    bytes: Vec<u8>,
) -> ApiResult<bool> {
    let r2 = R2::load()?;
    let key = format!("course-audio/v1/{sha}.mp3");
    let size = bytes.len() as u64;
    let check = |r: &reqwest::Response| {
        r.status().is_success()
            && r.headers()
                .get("x-amz-meta-sha256")
                .and_then(|h| h.to_str().ok())
                == Some(sha)
            && r.headers()
                .get("content-length")
                .and_then(|h| h.to_str().ok())
                .and_then(|h| h.parse::<u64>().ok())
                == Some(size)
    };
    let head = r2.signed("HEAD", &r2.public_bucket, &key, &[], 120)?;
    let response = http.head(head).send().await.map_err(|_| unavailable())?;
    if check(&response) {
        return Ok(false);
    }
    if response.status() != StatusCode::NOT_FOUND {
        return Err(unavailable());
    }
    let headers = [
        ("x-amz-meta-sha256", sha.to_string()),
        ("content-type", "audio/mpeg".into()),
        (
            "cache-control",
            "public, max-age=31536000, immutable".into(),
        ),
    ];
    let url = r2.signed("PUT", &r2.public_bucket, &key, &headers, 120)?;
    let mut request = http.put(url);
    for (key, value) in headers {
        request = request.header(key, value)
    }
    if !request
        .body(bytes)
        .send()
        .await
        .map_err(|_| unavailable())?
        .status()
        .is_success()
    {
        return Err(unavailable());
    }
    let head = r2.signed("HEAD", &r2.public_bucket, &key, &[], 120)?;
    if !check(&http.head(head).send().await.map_err(|_| unavailable())?) {
        return Err(unavailable());
    }
    Ok(true)
}
