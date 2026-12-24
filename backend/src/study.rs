//! Aligned teaching translations, deliberately separate from assessment keys and progress.
use crate::{AppState, content::Lesson, error::*};
use axum::{
    body::Body,
    extract::{Path, State},
    http::{StatusCode, header},
    response::Response,
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{collections::HashMap, path::PathBuf, sync::LazyLock};

pub fn normalized(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}
pub fn source_hash(text: &str) -> String {
    hex::encode(Sha256::digest(normalized(text).as_bytes()))
}
pub fn audio_key(language: &str, text: &str) -> String {
    hex::encode(Sha256::digest(
        format!("{language}\n{}", normalized(text)).as_bytes(),
    ))
}

static TRANSLATIONS: LazyLock<Value> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../content/study-translations.json"))
        .expect("validated study translations")
});

static VOCABULARY_EXAMPLES: LazyLock<Value> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../content/vocabulary-examples.json"))
        .expect("validated vocabulary examples")
});
pub fn vocabulary_example(lesson: &str, index: usize, word: &str) -> Option<&'static Value> {
    VOCABULARY_EXAMPLES["items"]
        .get(format!("{lesson}:{index}"))
        .filter(|v| v["source_word_sha256"] == source_hash(word))
}
pub fn enrich_vocabulary(lesson: &str, material: &mut Value) {
    if let Some(rows) = material["vocab"].as_array_mut() {
        for (i, row) in rows.iter_mut().enumerate() {
            if row["example"].as_str().is_none_or(|v| v.trim().is_empty()) {
                if let Some(v) = row["word"]
                    .as_str()
                    .and_then(|w| vocabulary_example(lesson, i, w))
                {
                    row["example"] = v["en"].clone();
                }
            }
        }
    }
}

fn translated(text: Option<&str>, source: &str) -> Value {
    match text.map(str::trim).filter(|s| !s.is_empty()) {
        Some(t) => json!({"text":t,"status":"unreviewed","source":source,"audio":null}),
        None => json!({"text":null,"status":"missing","source":null,"audio":null}),
    }
}
fn list<'a>(m: &'a Value, key: &str) -> &'a [Value] {
    m[key].as_array().map(Vec::as_slice).unwrap_or(&[])
}
// Align by the English source, never by array position: translated material can be reordered.
fn counterpart<'a>(
    m: &'a Value,
    key: &str,
    field: &str,
    en: &str,
    target: &str,
) -> Option<&'a str> {
    let found: Vec<&Value> = list(m, key)
        .iter()
        .filter(|v| {
            v[field]
                .as_str()
                .is_some_and(|s| normalized(s) == normalized(en))
        })
        .collect();
    if found.len() == 1 {
        found[0][target].as_str()
    } else {
        None
    }
}

pub fn matches_english(item: &Value, text: &str) -> bool {
    item["en"]
        .as_str()
        .is_some_and(|s| normalized(s) == normalized(text))
        || item["en_aliases"].as_array().is_some_and(|a| {
            a.iter().any(|v| {
                v.as_str()
                    .is_some_and(|s| normalized(s) == normalized(text))
            })
        })
}
pub fn items(l: &Lesson) -> Vec<Value> {
    items_with(l, &TRANSLATIONS)
}
fn items_with(l: &Lesson, overrides: &Value) -> Vec<Value> {
    let m = &l.material;
    let ru = l.ru_material.as_ref().unwrap_or(&Value::Null);
    let mut out = vec![];
    let mut add = |kind: &str, index: usize, en: &str, tr: Option<&str>, rus: Option<&str>| {
        if en.trim().is_empty() {
            return;
        }
        let id = format!("{}:{kind}:{index}", l.id);
        let hash = source_hash(en);
        let mut en_aliases = json!([]);
        let mut translations =
            json!({"tr":translated(tr,"curriculum"),"ru":translated(rus,"curriculum")});
        if let Some(entry) = overrides["items"]
            .get(&id)
            .filter(|e| e["source_sha256"] == hash)
        {
            en_aliases = entry
                .get("en_aliases")
                .cloned()
                .unwrap_or_else(|| json!([]));
            for language in ["tr", "ru"] {
                if let Some(text) = entry[language].as_str() {
                    let source = match entry["methods"][language].as_str() {
                        Some("machine_translation" | "model_assisted_edit") => "machine_draft",
                        _ => "authored_draft",
                    };
                    translations[language] = translated(Some(text), source);
                }
            }
        }
        out.push(json!({"id":id,"kind":kind,"index":index,"en":en,"en_aliases":en_aliases,"source_sha256":hash,"translations":translations}));
    };
    for (i, e) in list(m, "ex").iter().enumerate() {
        if let Some(en) = e["en"].as_str() {
            add(
                "example",
                i,
                en,
                e["tr"].as_str(),
                counterpart(ru, "ex", "en", en, "tr"),
            );
        }
    }
    for (i, v) in list(m, "vocab").iter().enumerate() {
        if let Some(en) = v["word"].as_str() {
            add(
                "vocabulary",
                i,
                en,
                v["meaning"].as_str(),
                counterpart(ru, "vocab", "word", en, "meaning"),
            );
        }
        let supplement = v["word"]
            .as_str()
            .and_then(|word| vocabulary_example(&l.id, i, word));
        if let Some(en) = v["example"].as_str().filter(|s| !s.trim().is_empty()) {
            let matching = supplement.filter(|s| s["en"] == en);
            add(
                "vocabulary_example",
                i,
                en,
                matching.and_then(|s| s["tr"].as_str()),
                matching.and_then(|s| s["ru"].as_str()),
            );
        } else if let Some(extra) = supplement {
            add(
                "vocabulary_example",
                i,
                extra["en"].as_str().unwrap(),
                extra["tr"].as_str(),
                extra["ru"].as_str(),
            );
        }
    }
    for (i, line) in list(m, "real").iter().enumerate() {
        if let Some(en) = line.as_str() {
            add("dialogue", i, en, None, None);
        }
    }
    if let Some(text) = m["text"].as_str() {
        for (i, line) in text
            .lines()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .enumerate()
        {
            if line.chars().any(char::is_alphanumeric) {
                add("reading", i, line, None, None);
            }
        }
    }
    // Explanations are authored in the support languages, not an invented English translation.
    let tr = l.explanation.as_str();
    let rus = ru["rule"].as_str();
    if !tr.trim().is_empty() || rus.is_some() {
        out.push(json!({"id":format!("{}:explanation:0",l.id),"kind":"explanation","index":0,"en":"","source_sha256":source_hash(&format!("{tr}\n{}",rus.unwrap_or(""))),"translations":{"tr":translated(Some(tr),"curriculum"),"ru":translated(rus,"curriculum")}}));
    }
    out
}

#[derive(Clone, Deserialize, Serialize)]
pub struct Clip {
    pub file: String,
    pub sha256: String,
}
#[derive(Clone, Deserialize, Serialize)]
pub struct Asset {
    pub language: String,
    pub text: String,
    pub voice: String,
    pub normal: Clip,
    pub slow: Clip,
}
#[derive(Default)]
pub struct AudioCatalog {
    root: PathBuf,
    assets: HashMap<String, Asset>,
}
#[derive(Deserialize)]
struct Manifest {
    version: u32,
    assets: HashMap<String, Asset>,
}
impl AudioCatalog {
    pub fn from_env() -> Result<Self, String> {
        match std::env::var("STUDY_AUDIO_DIR")
            .ok()
            .filter(|s| !s.is_empty())
        {
            Some(path) => Self::load(PathBuf::from(path)),
            None => Ok(Self::default()),
        }
    }
    pub fn load(root: PathBuf) -> Result<Self, String> {
        let root = root
            .canonicalize()
            .map_err(|_| "study audio directory missing")?;
        let bytes = std::fs::read(root.join("manifest.json"))
            .map_err(|_| "study audio manifest missing")?;
        if bytes.len() > 16 * 1024 * 1024 {
            return Err("study audio manifest too large".into());
        }
        let manifest: Manifest =
            serde_json::from_slice(&bytes).map_err(|_| "invalid study audio manifest")?;
        if manifest.version != 1 {
            return Err("unsupported study audio manifest version".into());
        }
        for (key, asset) in &manifest.assets {
            if !["tr", "ru"].contains(&asset.language.as_str())
                || *key != audio_key(&asset.language, &asset.text)
            {
                return Err("invalid study audio key".into());
            }
            for (speed, clip) in [("normal", &asset.normal), ("slow", &asset.slow)] {
                if clip.file != format!("{key}-{speed}.wav") {
                    return Err("invalid study audio filename".into());
                }
                let meta = std::fs::symlink_metadata(root.join(&clip.file))
                    .map_err(|_| "study audio file missing")?;
                if !meta.is_file() || !(44..=16 * 1024 * 1024).contains(&meta.len()) {
                    return Err("invalid study audio file".into());
                }
                if clip.sha256.len() != 64 || !clip.sha256.bytes().all(|c| c.is_ascii_hexdigit()) {
                    return Err("invalid study audio checksum".into());
                }
                // The pack builder verified the complete corpus. Recheck WAV bytes and hash
                // before each response, rather than hashing gigabytes during API startup.
            }
        }
        Ok(Self {
            root,
            assets: manifest.assets,
        })
    }
    pub fn attach(&self, items: &mut [Value]) {
        for item in items {
            for language in ["tr", "ru"] {
                let t = &mut item["translations"][language];
                if let Some(text) = t["text"].as_str() {
                    let key = audio_key(language, text);
                    if let Some(asset) = self.assets.get(&key) {
                        t["audio"] = json!({"provider":"piper","language":language,"voice":asset.voice,"url":format!("/api/v1/study-audio/{key}/normal"),"slow_url":format!("/api/v1/study-audio/{key}/slow")});
                    }
                }
            }
        }
    }
}
fn validate_clip(bytes: &[u8], checksum: &str) -> Result<(), ()> {
    if bytes.len() < 44
        || bytes.len() > 16 * 1024 * 1024
        || &bytes[..4] != b"RIFF"
        || &bytes[8..12] != b"WAVE"
        || hex::encode(Sha256::digest(bytes)) != checksum
    {
        return Err(());
    }
    Ok(())
}
pub async fn audio(
    State(s): State<AppState>,
    Path((key, speed)): Path<(String, String)>,
) -> ApiResult<Response> {
    let asset = s.study_audio.assets.get(&key).ok_or_else(missing)?;
    let clip = match speed.as_str() {
        "normal" => &asset.normal,
        "slow" => &asset.slow,
        _ => return Err(missing()),
    };
    let path = s
        .study_audio
        .root
        .join(&clip.file)
        .canonicalize()
        .map_err(|_| missing())?;
    if path.parent() != Some(s.study_audio.root.as_path()) {
        return Err(missing());
    }
    let bytes = tokio::fs::read(path).await.map_err(|_| missing())?;
    validate_clip(&bytes, &clip.sha256).map_err(|_| unavailable())?;
    Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, "audio/wav")
        .header(header::CONTENT_LENGTH, bytes.len())
        .header("x-content-type-options", "nosniff")
        .body(Body::from(bytes))
        .map_err(|_| unavailable())
}

pub fn export() -> Value {
    let mut lessons = crate::content::bundled().lessons;
    lessons.extend(
        serde_json::from_value::<Vec<Lesson>>(crate::expansion::bundle()["lessons"].clone())
            .unwrap(),
    );
    export_lessons(&lessons)
}
pub fn export_lessons(lessons: &[Lesson]) -> Value {
    let formatting_only: Vec<Value> = lessons.iter().flat_map(|l| {
        l.material["text"].as_str().unwrap_or("").lines().map(str::trim).filter(|s|!s.is_empty()).enumerate()
            .filter(|(_,s)|!s.chars().any(char::is_alphanumeric))
            .map(|(i,s)|json!({"id":format!("{}:reading:{i}",l.id),"text":s,"reason":"formatting_only_preserved_in_lesson_text"})).collect::<Vec<_>>()
    }).collect();
    json!({"version":1,"supplemental_items":crate::dialogues::study_items(),"formatting_only":formatting_only,"lessons":lessons.iter().map(|l|json!({"id":l.id,"content_version":l.content_version,"items":items(l)})).collect::<Vec<_>>()})
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn aligns_both_languages_without_keys_or_positional_guessing() {
        let mut l = crate::content::bundled()
            .lessons
            .into_iter()
            .find(|l| list(&l.material, "ex").len() > 2 && l.ru_material.is_some())
            .unwrap();
        let before = items(&l);
        l.ru_material.as_mut().unwrap()["ex"]
            .as_array_mut()
            .unwrap()
            .reverse();
        assert_eq!(before, items(&l));
        for item in before {
            assert!(item.get("answers").is_none());
            assert!(item["kind"] == "explanation" || !item["en"].as_str().unwrap().is_empty());
        }
    }
    #[test]
    fn missing_languages_and_stale_overrides_never_fall_back() {
        let mut l = crate::content::bundled()
            .lessons
            .into_iter()
            .find(|l| !list(&l.material, "ex").is_empty())
            .unwrap();
        l.ru_material = None;
        let out = items_with(
            &l,
            &json!({"items":{format!("{}:example:0",l.id):{"source_sha256":"stale","ru":"Wrong"}}}),
        );
        assert_eq!(out[0]["translations"]["ru"]["status"], "missing");
        assert!(out[0]["translations"]["ru"]["text"].is_null());
    }
    #[test]
    fn normalization_and_language_are_part_of_audio_identity() {
        assert_eq!(
            audio_key("tr", " Merhaba   dünya "),
            audio_key("tr", "Merhaba dünya")
        );
        assert_ne!(audio_key("tr", "test"), audio_key("ru", "test"));
    }
    #[test]
    fn localized_vocabulary_cards_keep_their_own_translation_when_reordered() {
        let mut l = crate::content::bundled()
            .lessons
            .into_iter()
            .find(|l| list(&l.material, "vocab").len() > 2 && l.ru_material.is_some())
            .unwrap();
        l.ru_material.as_mut().unwrap()["vocab"]
            .as_array_mut()
            .unwrap()
            .reverse();
        let words =
            crate::practice::vocabulary_rows(vec![serde_json::to_value(l).unwrap()], "ru").unwrap();
        for word in words {
            for item in word["study"]
                .as_array()
                .unwrap()
                .iter()
                .filter(|i| i["kind"] == "vocabulary")
            {
                assert_eq!(item["en"], word["word"]);
                assert_eq!(item["translations"]["ru"]["text"], word["meaning"]);
            }
        }
    }
    #[test]
    fn authored_translations_reference_current_sources() {
        let exported = export();
        let all: HashMap<&str, &Value> = exported["lessons"]
            .as_array()
            .unwrap()
            .iter()
            .flat_map(|l| l["items"].as_array().unwrap())
            .map(|i| (i["id"].as_str().unwrap(), i))
            .collect();
        for (id, entry) in TRANSLATIONS["items"].as_object().unwrap() {
            assert_eq!(
                all[id.as_str()]["source_sha256"],
                entry["source_sha256"],
                "{id}"
            );
        }
    }
    #[test]
    fn bundled_teaching_has_complete_native_text_with_honest_provenance() {
        let exported = export();
        assert_eq!(exported["lessons"].as_array().unwrap().len(), 335);
        let mut counts = std::collections::BTreeMap::new();
        let mut machine_drafts = 0;
        for lesson in exported["lessons"].as_array().unwrap() {
            for item in lesson["items"].as_array().unwrap() {
                *counts.entry(item["kind"].as_str().unwrap()).or_insert(0) += 1;
                for language in ["tr", "ru"] {
                    let t = &item["translations"][language];
                    assert!(
                        !t["text"].as_str().unwrap_or("").trim().is_empty(),
                        "{} {language}",
                        item["id"]
                    );
                    assert_eq!(t["status"], "unreviewed");
                    if t["source"] == "machine_draft" {
                        machine_drafts += 1;
                    }
                }
            }
        }
        assert_eq!(
            counts,
            std::collections::BTreeMap::from([
                ("example", 719),
                ("vocabulary", 1326),
                ("vocabulary_example", 1326),
                ("dialogue", 841),
                ("reading", 134),
                ("explanation", 297),
            ])
        );
        assert!(
            machine_drafts > 2000,
            "machine output must never masquerade as human approval"
        );
    }
    #[test]
    fn reading_separators_keep_their_text_and_indices_without_speech_items() {
        let l = crate::content::bundled()
            .lessons
            .into_iter()
            .find(|l| l.id == "179")
            .unwrap();
        assert!(
            l.material["text"]
                .as_str()
                .unwrap()
                .lines()
                .any(|line| line.trim() == "—")
        );
        let readings: Vec<Value> = items(&l)
            .into_iter()
            .filter(|i| i["kind"] == "reading")
            .collect();
        assert!(!readings.iter().any(|i| i["index"] == 7));
        assert!(readings.iter().any(|i| i["index"] == 8));
        let exported = export();
        assert_eq!(exported["formatting_only"].as_array().unwrap().len(), 1);
        assert_eq!(exported["formatting_only"][0]["id"], "179:reading:7");
    }
    #[test]
    fn beginner_translation_drafts_keep_spelling_surnames_and_currency_distinct() {
        let exported = export();
        let all: HashMap<&str, &Value> = exported["lessons"]
            .as_array()
            .unwrap()
            .iter()
            .flat_map(|l| l["items"].as_array().unwrap())
            .map(|i| (i["id"].as_str().unwrap(), i))
            .collect();
        assert!(
            all["84:vocabulary_example:0"]["translations"]["tr"]["text"]
                .as_str()
                .unwrap()
                .contains("harf")
        );
        assert!(
            all["84:vocabulary_example:0"]["translations"]["ru"]["text"]
                .as_str()
                .unwrap()
                .contains("букв")
        );
        assert!(
            all["84:vocabulary_example:2"]["translations"]["ru"]["text"]
                .as_str()
                .unwrap()
                .contains("фамил")
        );
        assert!(
            all["113:dialogue:1"]["translations"]["tr"]["text"]
                .as_str()
                .unwrap()
                .contains("sterlin")
        );
        assert!(
            !all["113:dialogue:1"]["translations"]["tr"]["text"]
                .as_str()
                .unwrap()
                .contains("kilo")
        );
    }
    #[test]
    fn translated_grammar_annotations_have_explicit_source_bound_aliases() {
        for id in ["174", "184"] {
            let l = crate::content::bundled()
                .lessons
                .into_iter()
                .find(|l| l.id == id)
                .unwrap();
            let words =
                crate::practice::vocabulary_rows(vec![serde_json::to_value(l).unwrap()], "ru")
                    .unwrap();
            let annotated = words
                .iter()
                .find(|w| {
                    w["word"].as_str().unwrap().contains(if id == "174" {
                        "предложении"
                    } else {
                        "время"
                    })
                })
                .unwrap();
            assert!(
                annotated["study"].as_array().unwrap().iter().any(
                    |s| s["kind"] == "vocabulary" && !s["translations"]["tr"]["text"].is_null()
                )
            );
        }
    }

    #[tokio::test]
    async fn audio_pack_serves_only_catalogued_bytes_and_rejects_tampering() {
        use axum::{body::Body, http::Request};
        use http_body_util::BodyExt;
        use tower::ServiceExt;
        let root = std::env::temp_dir().join(format!("duoslav-study-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir(&root).unwrap();
        let key = audio_key("tr", "Merhaba");
        let mut wav = vec![0; 46];
        wav[..4].copy_from_slice(b"RIFF");
        wav[4..8].copy_from_slice(&38u32.to_le_bytes());
        wav[8..16].copy_from_slice(b"WAVEfmt ");
        wav[16..20].copy_from_slice(&16u32.to_le_bytes());
        wav[20..24].copy_from_slice(&[1, 0, 1, 0]);
        wav[24..28].copy_from_slice(&22050u32.to_le_bytes());
        wav[28..32].copy_from_slice(&44100u32.to_le_bytes());
        wav[32..36].copy_from_slice(&[2, 0, 16, 0]);
        wav[36..40].copy_from_slice(b"data");
        wav[40..44].copy_from_slice(&2u32.to_le_bytes());
        wav[44..46].copy_from_slice(&1000i16.to_le_bytes());
        let checksum = hex::encode(Sha256::digest(&wav));
        let mut asset = json!({"language":"tr","text":"Merhaba","voice":"tr_TR-dfki-medium","normal":{"file":format!("{key}-normal.wav"),"sha256":checksum},"slow":{"file":format!("{key}-slow.wav"),"sha256":checksum}});
        for speed in ["normal", "slow"] {
            std::fs::write(root.join(format!("{key}-{speed}.wav")), &wav).unwrap();
        }
        let write_manifest = |a: &Value| {
            std::fs::write(
                root.join("manifest.json"),
                json!({"version":1,"assets":{key.clone():a}}).to_string(),
            )
            .unwrap()
        };
        write_manifest(&asset);
        let catalog = AudioCatalog::load(root.clone()).unwrap();
        let config = crate::config::Config::from_values(|k| match k {
            "DATABASE_URL" => Some("postgres://localhost/duoslav_test".into()),
            _ => None,
        })
        .unwrap();
        let pool = sqlx::postgres::PgPoolOptions::new()
            .connect_lazy(&config.database_url)
            .unwrap();
        let mut state = crate::state(pool, config).await;
        state.study_audio = std::sync::Arc::new(catalog);
        let router = crate::app(state);
        let response = router
            .clone()
            .oneshot(
                Request::builder()
                    .uri(format!("/api/v1/study-audio/{key}/normal"))
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(response.headers()[header::CONTENT_TYPE], "audio/wav");
        assert_eq!(
            response.into_body().collect().await.unwrap().to_bytes(),
            wav
        );
        let missing = router
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/api/v1/study-audio/unknown/normal")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(missing.status(), StatusCode::NOT_FOUND);
        std::fs::write(root.join(format!("{key}-normal.wav")), b"tampered").unwrap();
        assert!(AudioCatalog::load(root.clone()).is_err());
        let invalid = router
            .oneshot(
                Request::builder()
                    .uri(format!("/api/v1/study-audio/{key}/normal"))
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(invalid.status(), StatusCode::SERVICE_UNAVAILABLE);
        asset["normal"]["file"] = json!("../private.wav");
        write_manifest(&asset);
        assert!(AudioCatalog::load(root.clone()).is_err());
        std::fs::remove_dir_all(root).unwrap();
    }
}
