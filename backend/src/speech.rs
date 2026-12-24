//! Private, temporary recordings processed by bounded local Whisper inference.
use crate::{AppState, auth, error::*};
use axum::{
    Json,
    body::Bytes,
    extract::{Path, State},
    http::{HeaderMap, StatusCode},
};
use base64::{Engine, engine::general_purpose::STANDARD};
use serde::Deserialize;
use serde_json::{Value, json};
use sqlx::Row;
use std::{
    path::{Path as FsPath, PathBuf},
    process::Stdio,
    time::Duration,
};
use uuid::Uuid;
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Start {
    operation_id: Uuid,
    target: String,
    content_type: String,
    audio_base64: String,
}
fn format(kind: &str, bytes: &[u8]) -> Option<&'static str> {
    match kind.split(';').next()?.trim() {
        "audio/webm" if bytes.starts_with(&[0x1a, 0x45, 0xdf, 0xa3]) => Some("matroska,webm"),
        "audio/ogg" if bytes.starts_with(b"OggS") => Some("ogg"),
        "audio/mp4" if bytes.get(4..8) == Some(b"ftyp") => Some("mov"),
        "audio/wav" if bytes.starts_with(b"RIFF") && bytes.get(8..12) == Some(b"WAVE") => {
            Some("wav")
        }
        _ => None,
    }
}
pub async fn start(
    State(s): State<AppState>,
    h: HeaderMap,
    Json(b): Json<Start>,
) -> ApiResult<Json<Value>> {
    let who = auth::identity(&s, &h, true).await?;
    auth::limit(&s, &format!("speech:{}", who.id), 20).await?;
    if std::env::var("WHISPER_MODEL").is_err() {
        return Err(unavailable());
    }
    if b.target.trim().is_empty()
        || b.target.chars().count() > 600
        || b.audio_base64.len() > 4194304
    {
        return Err(bad("invalid_speech_recording"));
    }
    let bytes = STANDARD
        .decode(&b.audio_base64)
        .map_err(|_| bad("invalid_speech_recording"))?;
    if !(100..=3145728).contains(&bytes.len()) || format(&b.content_type, &bytes).is_none() {
        return Err(bad("invalid_speech_recording"));
    }
    let fp =
        auth::hash(&json!([b.target, b.content_type, auth::hash(&b.audio_base64)]).to_string());
    let mut tx = s.pool.begin().await?;
    sqlx::query("SELECT id FROM users WHERE id=$1 AND deleting_at IS NULL FOR UPDATE")
        .bind(who.id)
        .fetch_optional(&mut *tx)
        .await?
        .ok_or_else(|| ApiError(StatusCode::UNAUTHORIZED, "unauthorized"))?;
    if let Some(row) =
        sqlx::query("SELECT id,fingerprint FROM speech_jobs WHERE user_id=$1 AND operation_id=$2")
            .bind(who.id)
            .bind(b.operation_id)
            .fetch_optional(&mut *tx)
            .await?
    {
        if row.get::<String, _>("fingerprint") != fp {
            return Err(conflict());
        }
        return Ok(Json(json!({"id":row.get::<Uuid,_>("id")})));
    }
    let pending: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM speech_jobs WHERE status IN ('queued','processing')",
    )
    .fetch_one(&mut *tx)
    .await?;
    if pending >= 20 {
        return Err(unavailable());
    }
    let id = Uuid::new_v4();
    sqlx::query("INSERT INTO speech_jobs(id,user_id,operation_id,fingerprint,target,content_type,recording) VALUES($1,$2,$3,$4,$5,$6,$7)").bind(id).bind(who.id).bind(b.operation_id).bind(fp).bind(b.target).bind(b.content_type).bind(bytes).execute(&mut *tx).await?;
    tx.commit().await?;
    Ok(Json(json!({"id":id})))
}
pub async fn get(
    State(s): State<AppState>,
    h: HeaderMap,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<Value>> {
    let who = auth::identity(&s, &h, false).await?;
    let r = sqlx::query("SELECT status,result,error FROM speech_jobs WHERE id=$1 AND user_id=$2")
        .bind(id)
        .bind(who.id)
        .fetch_optional(&s.pool)
        .await?
        .ok_or_else(missing)?;
    Ok(Json(
        json!({"id":id,"status":r.get::<String,_>("status"),"result":r.get::<Option<Value>,_>("result"),"error":r.get::<Option<String>,_>("error")}),
    ))
}
fn words(s: &str) -> Vec<String> {
    s.to_lowercase()
        .split_whitespace()
        .map(|w| {
            w.trim_matches(|c: char| !c.is_alphanumeric() && c != '\'')
                .to_string()
        })
        .filter(|s| !s.is_empty())
        .collect()
}
pub fn compare(target: &str, transcript: &str) -> Value {
    let a = words(target);
    let b = words(transcript);
    // Longest common subsequence preserves order and repeated words.
    let mut dp = vec![vec![0usize; b.len() + 1]; a.len() + 1];
    for i in (0..a.len()).rev() {
        for j in (0..b.len()).rev() {
            dp[i][j] = if a[i] == b[j] {
                dp[i + 1][j + 1] + 1
            } else {
                dp[i + 1][j].max(dp[i][j + 1])
            };
        }
    }
    let (mut i, mut j) = (0, 0);
    let (mut matched, mut missing, mut extra) = (vec![], vec![], vec![]);
    while i < a.len() && j < b.len() {
        if a[i] == b[j] {
            matched.push(a[i].clone());
            i += 1;
            j += 1;
        } else if dp[i + 1][j] >= dp[i][j + 1] {
            missing.push(a[i].clone());
            i += 1;
        } else {
            extra.push(b[j].clone());
            j += 1;
        }
    }
    missing.extend_from_slice(&a[i..]);
    extra.extend_from_slice(&b[j..]);
    json!({"transcript":transcript,"matched_words":matched,"missing_words":missing,"extra_words":extra,"assessment_mode":"local_word_recognition","pronunciation_score":null,"engine":"whisper.cpp-v1.8.3-base.en-q5_1","recording_retained":false})
}
struct TempDir(PathBuf);
impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}
async fn run(program: &str, args: &[&str], seconds: u64) -> Result<(), ()> {
    let mut c = tokio::process::Command::new(program);
    c.args(args)
        .env_clear()
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .kill_on_drop(true);
    tokio::time::timeout(Duration::from_secs(seconds), c.status())
        .await
        .map_err(|_| ())?
        .map_err(|_| ())?
        .success()
        .then_some(())
        .ok_or(())
}
async fn transcribe(bytes: Bytes, kind: &str, target: &str) -> Result<Value, ()> {
    let model = std::env::var("WHISPER_MODEL").map_err(|_| ())?;
    if !FsPath::new(&model).is_file() {
        return Err(());
    }
    let fmt = format(kind, &bytes).ok_or(())?;
    let root = std::env::temp_dir().join(format!("duoslav-speech-{}", Uuid::new_v4()));
    use std::os::unix::fs::DirBuilderExt;
    std::fs::DirBuilder::new()
        .mode(0o700)
        .create(&root)
        .map_err(|_| ())?;
    let _guard = TempDir(root.clone());
    let input = root.join("input");
    let wav = root.join("decoded.wav");
    let output = root.join("transcript");
    tokio::fs::write(&input, bytes).await.map_err(|_| ())?;
    run(
        "/usr/bin/ffmpeg",
        &[
            "-nostdin",
            "-hide_banner",
            "-loglevel",
            "error",
            "-threads",
            "1",
            "-protocol_whitelist",
            "file,pipe",
            "-f",
            fmt,
            "-i",
            input.to_str().ok_or(())?,
            "-vn",
            "-t",
            "31",
            "-ar",
            "16000",
            "-ac",
            "1",
            "-c:a",
            "pcm_s16le",
            wav.to_str().ok_or(())?,
        ],
        12,
    )
    .await?;
    let decoded = tokio::fs::read(&wav).await.map_err(|_| ())?;
    if !(6400..=960100).contains(&decoded.len()) || !decoded.iter().skip(100).any(|v| *v != 0) {
        return Err(());
    }
    run(
        "/usr/local/bin/whisper-cli",
        &[
            "-m",
            &model,
            "-f",
            wav.to_str().ok_or(())?,
            "-l",
            "en",
            "-t",
            "2",
            "-bs",
            "1",
            "-bo",
            "1",
            "-nt",
            "-np",
            "-oj",
            "-of",
            output.to_str().ok_or(())?,
        ],
        90,
    )
    .await?;
    let data = tokio::fs::read(output.with_extension("json"))
        .await
        .map_err(|_| ())?;
    if data.len() > 1024 * 1024 {
        return Err(());
    }
    let raw: Value = serde_json::from_slice(&data).map_err(|_| ())?;
    let transcript = raw["transcription"]
        .as_array()
        .ok_or(())?
        .iter()
        .filter_map(|v| v["text"].as_str())
        .collect::<Vec<_>>()
        .join(" ")
        .trim()
        .to_string();
    if transcript.is_empty() || transcript.chars().count() > 2000 {
        return Err(());
    }
    Ok(compare(target, &transcript))
}
pub async fn worker_one(s: &AppState) -> ApiResult<bool> {
    if std::env::var("WHISPER_MODEL").is_err() {
        return Ok(false);
    }
    // One local worker processes a lease at a time. A crash never leaves raw bytes indefinitely.
    sqlx::query("UPDATE speech_jobs SET status='failed',recording=NULL,error='speech_processing_failed' WHERE status='processing' AND locked_at<now()-interval '3 minutes'").execute(&s.pool).await?;
    sqlx::query("UPDATE speech_jobs SET status='failed',recording=NULL,error='speech_processing_expired' WHERE status='queued' AND created_at<now()-interval '30 minutes'").execute(&s.pool).await?;
    sqlx::query("DELETE FROM speech_jobs WHERE created_at<now()-interval '7 days'")
        .execute(&s.pool)
        .await?;
    let r=sqlx::query("WITH next AS (SELECT id FROM speech_jobs WHERE status='queued' ORDER BY created_at FOR UPDATE SKIP LOCKED LIMIT 1) UPDATE speech_jobs SET status='processing',locked_at=now() WHERE id=(SELECT id FROM next) RETURNING id,recording,content_type,target").fetch_optional(&s.pool).await?;
    let Some(r) = r else { return Ok(false) };
    let id: Uuid = r.get("id");
    let bytes: Vec<u8> = r.get("recording");
    let result = transcribe(
        Bytes::from(bytes),
        &r.get::<String, _>("content_type"),
        &r.get::<String, _>("target"),
    )
    .await;
    let (status, result, error) = match result {
        Ok(v) => ("completed", Some(v), None),
        Err(_) => ("failed", None, Some("speech_processing_failed")),
    };
    sqlx::query("UPDATE speech_jobs SET status=$2,result=$3,error=$4,recording=NULL WHERE id=$1 AND status='processing'").bind(id).bind(status).bind(result).bind(error).execute(&s.pool).await?;
    Ok(true)
}
pub async fn worker(s: AppState) {
    use sha2::{Digest, Sha256};
    let expected: Value = serde_json::from_str(include_str!("../content/speech-model.json"))
        .expect("pinned speech model");
    let valid = std::env::var("WHISPER_MODEL")
        .ok()
        .and_then(|p| std::fs::read(p).ok())
        .is_some_and(|b| hex::encode(Sha256::digest(&b)) == expected["sha256"].as_str().unwrap());
    if !valid {
        tracing::error!("pinned local speech model missing or invalid");
        return;
    }

    let mut tick = tokio::time::interval(Duration::from_secs(2));
    loop {
        tick.tick().await;
        if worker_one(&s).await.is_err() {
            tracing::warn!("local speech worker unavailable");
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn alignment_keeps_order_and_repeated_words() {
        let v = compare("I like tea and tea", "I like tea tea");
        assert_eq!(v["missing_words"], json!(["and"]));
        assert_eq!(v["matched_words"], json!(["i", "like", "tea", "tea"]));
        assert!(v["pronunciation_score"].is_null());
    }
    #[test]
    fn rejects_mismatched_recording_types() {
        assert!(format("audio/webm", b"not webm").is_none());
        assert!(format("audio/wav", b"RIFF1234WAVE").is_some());
    }
}
