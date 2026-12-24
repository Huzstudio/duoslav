//! Immutable course media only. Learner uploads never enter this catalogue.
use crate::{AppState, error::*, study::normalized};
use axum::{
    Json,
    body::Body,
    extract::{Path, State},
    http::{HeaderMap, StatusCode, header},
    response::Response,
};
use serde::Deserialize;
use serde_json::{Value, json};
use std::{collections::HashMap, path::PathBuf};
#[derive(Clone, Deserialize)]
pub struct Clip {
    pub file: String,
    pub sha256: String,
    pub bytes: u64,
}
#[derive(Clone, Deserialize)]
pub struct Entry {
    pub text: String,
    pub language: String,
    pub voice: String,
    pub provider: String,
    pub normal: Clip,
    pub slow: Option<Clip>,
}
#[derive(Deserialize)]
struct Manifest {
    version: u32,
    complete: bool,
    entries: HashMap<String, Entry>,
    #[serde(default)]
    retired_clips: HashMap<String, Clip>,
}
#[derive(Default)]
pub struct Catalog {
    root: PathBuf,
    entries: HashMap<String, Entry>,
    clips: HashMap<String, Clip>,
}
pub fn lookup_key(voice: &str, text: &str) -> String {
    use sha2::{Digest, Sha256};
    hex::encode(Sha256::digest(
        format!("{voice}\n{}", normalized(text)).as_bytes(),
    ))
}
fn checksum(s: &str) -> bool {
    s.len() == 64
        && s.bytes()
            .all(|v| v.is_ascii_digit() || (b'a'..=b'f').contains(&v))
}
impl Catalog {
    pub fn from_env() -> Result<Self, String> {
        let Some(path) = std::env::var("READY_AUDIO_DIR")
            .ok()
            .filter(|v| !v.is_empty())
        else {
            return Ok(Self::default());
        };
        Self::load(PathBuf::from(path))
    }
    pub fn load(path: PathBuf) -> Result<Self, String> {
        let root = path
            .canonicalize()
            .map_err(|_| "ready audio directory missing")?;
        let data = std::fs::read(root.join("catalogue.json"))
            .map_err(|_| "ready audio catalogue missing")?;
        if data.len() > 40 * 1024 * 1024 {
            return Err("ready audio catalogue too large".into());
        }
        let m: Manifest =
            serde_json::from_slice(&data).map_err(|_| "invalid ready audio catalogue")?;
        if m.version != 1 || !m.complete {
            return Err("unsupported ready audio catalogue".into());
        }
        let mut clips = HashMap::new();
        for (key, e) in &m.entries {
            if *key != lookup_key(&e.voice, &e.text)
                || !["en", "tr", "ru"].contains(&e.language.as_str())
            {
                return Err("invalid ready audio identity".into());
            }
            for clip in std::iter::once(&e.normal).chain(e.slow.iter()) {
                if !checksum(&clip.sha256)
                    || clip.file != format!("{}.mp3", clip.sha256)
                    || !(100..=16 * 1024 * 1024).contains(&clip.bytes)
                {
                    return Err("invalid ready audio clip".into());
                }
                let meta = std::fs::symlink_metadata(root.join(&clip.file))
                    .map_err(|_| "ready audio clip missing")?;
                if !meta.is_file() || meta.len() != clip.bytes {
                    return Err("invalid ready audio file".into());
                }
                clips.insert(clip.sha256.clone(), clip.clone());
            }
        }
        for (sha, clip) in m.retired_clips {
            let meta = std::fs::symlink_metadata(root.join(&clip.file))
                .map_err(|_| "retired course audio missing")?;
            if sha != clip.sha256
                || !checksum(&sha)
                || clip.file != format!("{sha}.mp3")
                || !meta.is_file()
                || meta.len() != clip.bytes
                || !(100..=16 * 1024 * 1024).contains(&clip.bytes)
            {
                return Err("invalid retired course audio".into());
            }
            clips.insert(sha, clip);
        }
        Ok(Self {
            root,
            entries: m.entries,
            clips,
        })
    }
    pub fn resolve(&self, text: &str, voice: &str) -> Option<Value> {
        let e = self.entries.get(&lookup_key(voice, text))?;
        let mut audio = json!({"provider":e.provider,"language":e.language,"voice":e.voice,"status":"verified","url":format!("/api/v1/audio/{}.mp3",e.normal.sha256),"slow_url":e.slow.as_ref().map(|c|format!("/api/v1/audio/{}.mp3",c.sha256))});
        if e.language == "en" {
            let secondary = ["am_michael", "bm_george"].contains(&e.voice.as_str());
            for (accent, voice) in [
                ("us", if secondary { "am_michael" } else { "af_heart" }),
                ("uk", if secondary { "bm_george" } else { "bf_emma" }),
            ] {
                if let Some(variant) = self.entries.get(&lookup_key(voice, text)) {
                    audio["variants"][accent] = json!({"url":format!("/api/v1/audio/{}.mp3",variant.normal.sha256),"slow_url":null});
                }
            }
        }
        Some(audio)
    }
    pub fn attach_study(&self, items: &mut [Value]) {
        for i in items {
            for (lang, voice) in [("tr", "tr_TR-dfki-medium"), ("ru", "ru_RU-denis-medium")] {
                if let Some(audio) = i["translations"][lang]["text"]
                    .as_str()
                    .and_then(|t| self.resolve(t, voice))
                {
                    i["translations"][lang]["audio"] = audio;
                }
            }
        }
    }
    pub fn project(&self, l: &crate::content::Lesson, p: &mut Value) {
        for q in p["questions"].as_array_mut().into_iter().flatten() {
            if let Some(source) = l
                .questions
                .iter()
                .find(|x| x.id == q["id"].as_str().unwrap_or(""))
            {
                if source.kind == "dict" {
                    if let Some(audio) = source
                        .answers
                        .first()
                        .and_then(|t| self.resolve(t, "af_heart"))
                    {
                        q["audio"] = audio;
                        q["availability"] = json!("ready");
                    }
                }
            }
        }
    }
}
#[derive(Deserialize)]
pub struct Resolve {
    text: String,
    voice: String,
}
pub async fn resolve(State(s): State<AppState>, Json(r): Json<Resolve>) -> ApiResult<Json<Value>> {
    if r.text.len() > 16000
        || ![
            "af_heart",
            "bf_emma",
            "am_michael",
            "bm_george",
            "tr_TR-dfki-medium",
            "ru_RU-denis-medium",
        ]
        .contains(&r.voice.as_str())
    {
        return Err(bad("invalid_audio_request"));
    }
    Ok(Json(
        s.ready_audio
            .resolve(&r.text, &r.voice)
            .ok_or_else(missing)?,
    ))
}
fn range(value: &str, size: usize) -> Option<(usize, usize)> {
    let (start, end) = value.strip_prefix("bytes=")?.split_once('-')?;
    if start.is_empty() {
        let n = end.parse::<usize>().ok()?.min(size);
        return (n > 0).then_some((size - n, size - 1));
    }
    let start = start.parse::<usize>().ok()?;
    let end = if end.is_empty() {
        size - 1
    } else {
        end.parse::<usize>().ok()?.min(size - 1)
    };
    (start <= end && start < size).then_some((start, end))
}
pub async fn audio(
    State(s): State<AppState>,
    Path(file): Path<String>,
    h: HeaderMap,
) -> ApiResult<Response> {
    let sha = file
        .strip_suffix(".mp3")
        .filter(|s| checksum(s))
        .ok_or_else(missing)?;
    let clip = s.ready_audio.clips.get(sha).ok_or_else(missing)?;
    let etag = format!("\"{sha}\"");
    let mut r = Response::builder()
        .header(header::CONTENT_TYPE, "audio/mpeg")
        .header(header::CACHE_CONTROL, "public, max-age=31536000, immutable")
        .header(header::ETAG, &etag)
        .header(header::ACCEPT_RANGES, "bytes")
        .header("x-content-type-options", "nosniff");
    if h.get(header::IF_NONE_MATCH).and_then(|v| v.to_str().ok()) == Some(&etag) {
        return r
            .status(StatusCode::NOT_MODIFIED)
            .body(Body::empty())
            .map_err(|_| unavailable());
    }
    let bytes = tokio::fs::read(s.ready_audio.root.join(&clip.file))
        .await
        .map_err(|_| unavailable())?;
    use sha2::{Digest, Sha256};
    if bytes.len() as u64 != clip.bytes || hex::encode(Sha256::digest(&bytes)) != sha {
        return Err(unavailable());
    }
    let size = bytes.len();
    if let Some(raw) = h
        .get(header::RANGE)
        .filter(|_| h.get(header::IF_RANGE).is_none_or(|v| v == etag.as_str()))
    {
        if let Some((a, b)) = raw.to_str().ok().and_then(|v| range(v, size)) {
            r = r
                .status(StatusCode::PARTIAL_CONTENT)
                .header(header::CONTENT_RANGE, format!("bytes {a}-{b}/{size}"))
                .header(header::CONTENT_LENGTH, b - a + 1);
            return r
                .body(Body::from(bytes[a..=b].to_vec()))
                .map_err(|_| unavailable());
        }
        // Keep the normal API error envelope and no-store policy for invalid ranges.
        return Err(ApiError(
            StatusCode::RANGE_NOT_SATISFIABLE,
            "invalid_audio_range",
        ));
    }
    r.header(header::CONTENT_LENGTH, size)
        .body(Body::from(bytes))
        .map_err(|_| unavailable())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn identity_and_ranges_are_bounded() {
        assert_eq!(
            lookup_key("af_heart", " hello  world "),
            lookup_key("af_heart", "hello world")
        );
        assert_ne!(lookup_key("af_heart", "x"), lookup_key("bf_emma", "x"));
        assert_eq!(range("bytes=2-5", 10), Some((2, 5)));
        assert_eq!(range("bytes=-3", 10), Some((7, 9)));
        assert_eq!(range("bytes=9-", 10), Some((9, 9)));
        assert_eq!(range("bytes=20-", 10), None);
        assert_eq!(range("bytes=0-2,4-6", 10), None);
        assert_eq!(range("bytes=-0", 10), None);
    }
}

/// Server-side publisher uses its existing R2 environment; secrets never enter generated assets.
pub async fn publish(root: PathBuf) -> Result<(), Box<dyn std::error::Error>> {
    let catalogue = Catalog::load(root).map_err(std::io::Error::other)?;
    let http = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(90))
        .build()?;
    let parallelism = std::env::var("COURSE_AUDIO_UPLOAD_CONCURRENCY")
        .ok()
        .and_then(|v| v.parse::<usize>().ok())
        .unwrap_or(24)
        .clamp(1, 32);
    let mut tasks: tokio::task::JoinSet<ApiResult<bool>> = tokio::task::JoinSet::new();
    let (mut verified, mut uploaded) = (0usize, 0usize);
    use sha2::{Digest, Sha256};
    for (sha, clip) in catalogue.clips {
        while tasks.len() >= parallelism {
            let added: bool = tasks
                .join_next()
                .await
                .unwrap()?
                .map_err(|e| std::io::Error::other(e.1))?;
            verified += 1;
            uploaded += usize::from(added);
            if verified % 250 == 0 {
                println!("{}", json!({"verified":verified,"uploaded":uploaded}));
            }
        }
        let path = catalogue.root.join(clip.file);
        let http = http.clone();
        tasks.spawn(async move {
            let data = tokio::fs::read(path).await.map_err(|_| unavailable())?;
            if hex::encode(Sha256::digest(&data)) != sha {
                return Err(unavailable());
            }
            crate::media::publish_course_clip(&http, &sha, data).await
        });
    }
    while let Some(result) = tasks.join_next().await {
        let added = result?.map_err(|e| std::io::Error::other(e.1))?;
        verified += 1;
        uploaded += usize::from(added);
    }
    println!(
        "{}",
        json!({"complete":true,"verified":verified,"uploaded":uploaded,"prefix":"course-audio/v1/"})
    );
    Ok(())
}

#[cfg(test)]
mod transport_tests {
    use super::*;
    use axum::{body::Body, http::Request};
    use http_body_util::BodyExt;
    use tower::ServiceExt;
    #[tokio::test]
    async fn only_catalogued_bytes_are_public_cacheable_and_range_safe() {
        use sha2::{Digest, Sha256};
        let root =
            std::env::temp_dir().join(format!("duoslav-ready-test-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir(&root).unwrap();
        let data = vec![21u8; 128];
        let sha = hex::encode(Sha256::digest(&data));
        let file = format!("{sha}.mp3");
        std::fs::write(root.join(&file), &data).unwrap();
        let e = json!({"text":"Hello","language":"en","voice":"af_heart","provider":"kokoro","normal":{"file":file,"sha256":sha,"bytes":128},"slow":null});
        std::fs::write(
            root.join("catalogue.json"),
            json!({"version":1,"complete":true,"entries":{lookup_key("af_heart","Hello"):e}})
                .to_string(),
        )
        .unwrap();
        let catalogue = Catalog::load(root.clone()).unwrap();
        let config = crate::config::Config::from_values(|k| {
            (k == "DATABASE_URL").then(|| "postgres://localhost/duoslav_test".into())
        })
        .unwrap();
        let pool = sqlx::postgres::PgPoolOptions::new()
            .connect_lazy(&config.database_url)
            .unwrap();
        let mut state = crate::state(pool, config).await;
        state.ready_audio = std::sync::Arc::new(catalogue);
        let router = crate::app(state);
        let path = format!("/api/v1/audio/{file}");
        let r = router
            .clone()
            .oneshot(
                Request::builder()
                    .uri(&path)
                    .header(header::RANGE, "bytes=4-11")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(r.status(), StatusCode::PARTIAL_CONTENT);
        assert_eq!(r.headers()[header::CONTENT_RANGE], "bytes 4-11/128");
        assert_eq!(
            r.headers()[header::CACHE_CONTROL],
            "public, max-age=31536000, immutable"
        );
        assert_eq!(
            r.into_body().collect().await.unwrap().to_bytes().as_ref(),
            &data[4..12]
        );
        let r = router
            .clone()
            .oneshot(
                Request::builder()
                    .uri(&path)
                    .header(header::IF_NONE_MATCH, format!("\"{sha}\""))
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(r.status(), StatusCode::NOT_MODIFIED);
        let r = router
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/api/v1/auth/me")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(r.headers()[header::CACHE_CONTROL], "no-store");
        std::fs::write(root.join(&file), vec![22u8; 128]).unwrap();
        let r = router
            .oneshot(Request::builder().uri(path).body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(r.status(), StatusCode::SERVICE_UNAVAILABLE);
        assert_eq!(r.headers()[header::CACHE_CONTROL], "no-store");
        std::fs::remove_dir_all(root).unwrap();
    }
}
