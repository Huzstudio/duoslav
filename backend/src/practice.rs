//! Diagnostic placement and bounded, immutable practice snapshots; never expose keys before assessment.
use crate::{
    AppState, assessment, auth,
    content::{self, Question},
    error::*,
};
use axum::{
    Json,
    extract::{Path, Query, State},
    http::HeaderMap,
};
use serde::Deserialize;
use serde_json::{Value, json};
use sqlx::{Postgres, Row, Transaction};
use uuid::Uuid;
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Start {
    operation_id: Uuid,
    locale: Option<String>,
    level: Option<String>,
    lesson_id: Option<String>,
    exercise: Option<String>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Answer {
    operation_id: Uuid,
    question_id: String,
    value: String,
    /// Milliseconds from showing the question to submitting; excluded from the retry fingerprint.
    response_ms: Option<i64>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Operation {
    operation_id: Uuid,
}
#[derive(Deserialize)]
pub struct Search {
    search: Option<String>,
    due_only: Option<bool>,
}
async fn lock(s: &AppState, user: Uuid) -> ApiResult<Transaction<'_, Postgres>> {
    let mut tx = s.pool.begin().await?;
    sqlx::query("SELECT id FROM users WHERE id=$1 FOR UPDATE")
        .bind(user)
        .fetch_one(&mut *tx)
        .await?;
    Ok(tx)
}
async fn cached(
    tx: &mut Transaction<'_, Postgres>,
    user: Uuid,
    op: Uuid,
    fp: &str,
) -> ApiResult<Option<Value>> {
    let r = sqlx::query(
        "SELECT fingerprint,response FROM operations WHERE user_id=$1 AND operation_id=$2",
    )
    .bind(user)
    .bind(op)
    .fetch_optional(&mut **tx)
    .await?;
    if let Some(r) = r {
        if r.get::<String, _>("fingerprint") != fp {
            return Err(conflict());
        }
        return Ok(Some(r.get("response")));
    }
    Ok(None)
}
async fn save(
    tx: &mut Transaction<'_, Postgres>,
    user: Uuid,
    op: Uuid,
    fp: &str,
    v: &Value,
) -> ApiResult<()> {
    sqlx::query("INSERT INTO operations VALUES($1,$2,$3,$4)")
        .bind(user)
        .bind(op)
        .bind(fp)
        .bind(v)
        .execute(&mut **tx)
        .await?;
    Ok(())
}
fn public(items: &Value, s: &AppState) -> Vec<Value> {
    let project_audio = |item: &Value| {
        let old = item
            .get("audio")
            .filter(|v| v.is_object())
            .cloned()
            .unwrap_or_else(|| json!({"status":"not_applicable","url":null,"slow_url":null}));
        if let Some(text) = old["speech_text"].as_str() {
            if let Some(audio) = s.ready_audio.resolve(text, "af_heart") {
                return audio;
            }
            if s.config.production {
                return json!({"status":"unverified","url":null,"slow_url":null});
            }
        }
        old
    };
    items.as_array().unwrap().iter().map(|item|{let q=&item["question"];json!({"id":q["id"],"type":q["type"],"prompt":q["prompt"],"options":q["options"],"words":q["words"],"availability":q["availability"],"assessment_mode":"automatic","audio":project_audio(item),"can_skip_listening":false,"focus":item.get("focus").cloned().unwrap_or(Value::Null)})}).collect()
}
async fn snapshot(
    tx: &mut Transaction<'_, Postgres>,
    id: Uuid,
    user: Uuid,
    s: &AppState,
) -> ApiResult<Value> {
    let r=sqlx::query("SELECT mode,locale,status,questions,result FROM practice_sessions WHERE id=$1 AND user_id=$2").bind(id).bind(user).fetch_optional(&mut **tx).await?.ok_or_else(missing)?;
    let items: Value = r.get("questions");
    let feedback: Vec<Value> = sqlx::query_scalar(
        "SELECT feedback FROM practice_answers WHERE session_id=$1 ORDER BY question_id",
    )
    .bind(id)
    .fetch_all(&mut **tx)
    .await?;
    Ok(
        json!({"id":id,"mode":r.get::<String,_>("mode"),"locale":r.get::<String,_>("locale"),"status":r.get::<String,_>("status"),"questions":public(&items,s),"answers":feedback,"result":r.get::<Option<Value>,_>("result")}),
    )
}
async fn vocab_items(s: &AppState, locale: &str) -> ApiResult<Vec<Value>> {
    let sql = format!(
        "SELECT payload FROM lesson_versions JOIN current_lessons USING(lesson_id,content_version) ORDER BY {}",
        content::LESSON_ORDER
    );
    let rows: Vec<Value> = sqlx::query_scalar(&sql).fetch_all(&s.pool).await?;
    vocabulary_rows(rows, locale)
}
pub(crate) fn vocabulary_rows(rows: Vec<Value>, locale: &str) -> ApiResult<Vec<Value>> {
    let mut out = vec![];
    for raw in rows {
        let source: content::Lesson = serde_json::from_value(raw).map_err(|_| unavailable())?;
        let teaching = crate::study::items(&source);
        let l = content::localized(source, locale);
        if let Some(words) = l.material["vocab"].as_array() {
            for (i, v) in words.iter().enumerate() {
                let matches: Vec<&Value> = teaching
                    .iter()
                    .filter(|t| {
                        t["kind"] == "vocabulary"
                            && v["word"]
                                .as_str()
                                .is_some_and(|word| crate::study::matches_english(t, word))
                    })
                    .collect();
                let source_index = (matches.len() == 1).then(|| matches[0]["index"].clone());
                let study: Vec<&Value> = teaching
                    .iter()
                    .filter(|t| {
                        source_index.as_ref() == Some(&t["index"])
                            && ["vocabulary", "vocabulary_example"]
                                .contains(&t["kind"].as_str().unwrap_or(""))
                    })
                    .collect();
                out.push(json!({"id":format!("{}:v:{i}",l.id),"lesson_id":l.id,"content_version":l.content_version,"lesson_title":l.title,"level":l.level,"word":v["word"],"meaning":v["meaning"],"example":v["example"],"collocations":v["colloc"],"note":v["note"],"study":study}));
            }
        }
    }
    Ok(out)
}
/// A vocabulary item as a recall question: the meaning is shown, the English word is typed.
pub(crate) fn vocab_question(v: &Value) -> ApiResult<Question> {
    let word = v["word"].as_str().ok_or_else(unavailable)?;
    Ok(Question {
        id: v["id"].as_str().ok_or_else(unavailable)?.into(),
        kind: "tr".into(),
        prompt: v["meaning"].as_str().unwrap_or("").into(),
        answers: word.split(" / ").map(str::to_string).collect(),
        explanation: v["example"].as_str().unwrap_or(word).into(),
        options: vec![],
        words: vec![],
        strict_spelling: false,
        availability: "ready".into(),
        ru: Value::Null,
        source_prompt: None,
    })
}
pub async fn vocabulary(
    State(s): State<AppState>,
    h: HeaderMap,
    Query(search): Query<Search>,
) -> ApiResult<Json<Value>> {
    let who = auth::identity(&s, &h, false).await?;
    let term = search.search.unwrap_or_default().to_lowercase();
    if term.len() > 200 {
        return Err(bad("invalid_search"));
    }
    let rows=sqlx::query("SELECT item_id,interval_days,due_at<=now() AS due FROM vocabulary_reviews WHERE user_id=$1").bind(who.id).fetch_all(&s.pool).await?;
    let mut items = vec![];
    for mut item in vocab_items(&s, &who.locale).await? {
        let state = rows
            .iter()
            .find(|r| r.get::<String, _>("item_id") == item["id"].as_str().unwrap());
        let due = state.is_none_or(|r| r.get::<bool, _>("due"));
        if let Some(study) = item["study"].as_array_mut() {
            s.study_audio.attach(study);
            s.ready_audio.attach_study(study);
        }
        item["due"] = json!(due);
        item["interval_days"] = json!(state.map(|r| r.get::<i32, _>("interval_days")).unwrap_or(0));
        if (!search.due_only.unwrap_or(false) || due)
            && (term.is_empty()
                || format!("{} {}", item["word"], item["meaning"])
                    .to_lowercase()
                    .contains(&term))
        {
            items.push(item)
        }
    }
    let total = items.len();
    items.truncate(100);
    Ok(Json(json!({"items":items,"total":total,"limit":100})))
}
pub async fn start_placement(
    State(s): State<AppState>,
    h: HeaderMap,
    Json(b): Json<Start>,
) -> ApiResult<Json<Value>> {
    start(s, h, b, "placement").await
}
pub async fn start_review(
    State(s): State<AppState>,
    h: HeaderMap,
    Json(b): Json<Start>,
) -> ApiResult<Json<Value>> {
    start(s, h, b, "review").await
}
pub async fn start_daily(
    State(s): State<AppState>,
    h: HeaderMap,
    Json(b): Json<Start>,
) -> ApiResult<Json<Value>> {
    start(s, h, b, "daily").await
}
pub async fn start_dialogue(
    State(s): State<AppState>,
    h: HeaderMap,
    Path(id): Path<String>,
    Json(b): Json<Start>,
) -> ApiResult<Json<Value>> {
    start(s, h, b, &format!("dialogue:{id}")).await
}
pub async fn start_listening(
    State(s): State<AppState>,
    h: HeaderMap,
    Json(b): Json<Start>,
) -> ApiResult<Json<Value>> {
    start(s, h, b, "listening").await
}
pub async fn start_vocabulary_group(
    State(s): State<AppState>,
    h: HeaderMap,
    Path(group): Path<String>,
    Json(b): Json<Start>,
) -> ApiResult<Json<Value>> {
    if group.len() > 16 || !group.chars().all(|c| c.is_ascii_alphanumeric() || c == '-') {
        return Err(bad("invalid_group"));
    }
    start(s, h, b, &format!("vocabulary-group:{group}")).await
}
pub async fn start_vocabulary(
    State(s): State<AppState>,
    h: HeaderMap,
    Json(b): Json<Start>,
) -> ApiResult<Json<Value>> {
    start(s, h, b, "vocabulary").await
}
async fn start(s: AppState, h: HeaderMap, b: Start, mode: &str) -> ApiResult<Json<Value>> {
    let who = auth::identity(&s, &h, true).await?;
    auth::limit(&s, &format!("practice:{}", who.id), 60).await?;
    let locale = b.locale.as_deref().unwrap_or(&who.locale);
    if !["tr", "ru"].contains(&locale) {
        return Err(bad("invalid_locale"));
    }
    if mode != "listening" && (b.level.is_some() || b.lesson_id.is_some() || b.exercise.is_some()) {
        return Err(bad("invalid_practice_options"));
    }
    let exercise = b.exercise.as_deref().unwrap_or("mixed");
    if mode == "listening"
        && (!b.level.as_deref().is_none_or(crate::listening::valid_level)
            || !["mixed", "meaning", "dictation", "gap"].contains(&exercise))
    {
        return Err(bad("invalid_listening_filter"));
    }
    // Preserve previous operation fingerprints for callers with no new options.
    let fp = if mode == "listening" {
        auth::hash(&json!([mode, b.locale, b.level, b.lesson_id, exercise]).to_string())
    } else {
        auth::hash(&format!(
            "practice-start:{mode}:{}",
            b.locale.as_deref().unwrap_or("")
        ))
    };
    let mut tx = lock(&s, who.id).await?;
    if let Some(v) = cached(&mut tx, who.id, b.operation_id, &fp).await? {
        return Ok(Json(v));
    }
    let mut items = vec![];
    // A word-group session is stored as vocabulary practice; the group only selects the words.
    let stored_mode = if mode.starts_with("vocabulary-group:") {
        "vocabulary"
    } else if mode.starts_with("dialogue:") {
        "dialogue"
    } else {
        mode
    };
    if let Some(group) = mode.strip_prefix("vocabulary-group:") {
        let words = crate::learning::vocab::all_words(&mut tx, locale).await?;
        let groups = crate::learning::vocab::groups(&words);
        let (_, chosen) = groups
            .iter()
            .find(|(id, _)| id == group)
            .ok_or_else(missing)?;
        let ru = locale == "ru";
        let number = group.rsplit('-').next().unwrap_or(group);
        items = crate::learning::vocab::group_items(chosen, |a, b| {
            format!("{} {number} · {a}–{b}", if ru { "Группа" } else { "Grup" })
        })?;
    } else if let Some(dialogue) = mode.strip_prefix("dialogue:") {
        items = crate::dialogues::items(dialogue, locale)?;
    } else if mode == "listening" {
        let query = format!(
            "SELECT payload FROM lesson_versions JOIN current_lessons USING(lesson_id,content_version) ORDER BY {}",
            content::LESSON_ORDER
        );
        let rows: Vec<Value> = sqlx::query_scalar(&query).fetch_all(&mut *tx).await?;
        let mut all = vec![];
        for raw in rows {
            let l = content::localized(
                serde_json::from_value(raw).map_err(|_| unavailable())?,
                locale,
            );
            if b.level.as_deref().is_some_and(|level| l.level != level)
                || b.lesson_id.as_deref().is_some_and(|id| l.id != id)
            {
                continue;
            }
            all.extend(crate::listening::pool(&l));
        }
        items = crate::listening::choose(all, &format!("{}:{}", who.id, b.operation_id), exercise);
    } else if mode == "placement" {
        let rows:Vec<Value>=sqlx::query_scalar("SELECT payload FROM lesson_versions JOIN current_lessons USING(lesson_id,content_version) ORDER BY position").fetch_all(&mut *tx).await?;
        for level in ["P0", "L0", "L1", "L2", "L3", "L4", "L5"] {
            let mut n = 0;
            for raw in &rows {
                let l = content::localized(
                    serde_json::from_value(raw.clone()).map_err(|_| unavailable())?,
                    locale,
                );
                if l.level != level {
                    continue;
                }
                for q in l.questions.iter().filter(|q| {
                    q.availability == "ready" && ["mc", "fill", "tr"].contains(&q.kind.as_str())
                }) {
                    if n >= 3 {
                        break;
                    }
                    items.push(json!({"lesson_id":l.id,"content_version":l.content_version,"level":level,"question":q}));
                    n += 1;
                }
                if n == 3 {
                    break;
                }
            }
        }
    } else if mode == "daily" {
        items = crate::learning::api::daily_items(&mut tx, who.id, locale).await?;
    } else if mode == "review" {
        let rows=sqlx::query("SELECT question_id,lesson_id,content_version FROM reviews WHERE user_id=$1 AND due_at<=now() ORDER BY due_at,question_id LIMIT 20").bind(who.id).fetch_all(&mut *tx).await?;
        for r in rows {
            let lesson: String = r.get("lesson_id");
            let version: String = r.get("content_version");
            let l = content::localized(
                content::get_tx(&mut tx, &lesson, Some(&version)).await?,
                locale,
            );
            if let Some(q) = l.questions.iter().find(|q| {
                q.id == r.get::<String, _>("question_id")
                    && (q.availability == "ready"
                        || (q.kind == "dict"
                            && q.answers
                                .first()
                                .is_some_and(|t| s.ready_audio.resolve(t, "af_heart").is_some())))
            }) {
                let mut q = q.clone();
                q.availability = "ready".into();
                let audio = if q.kind == "dict" {
                    q.answers
                        .first()
                        .map(|t| crate::learning::generate::speech(t))
                } else {
                    None
                };
                items.push(json!({"lesson_id":l.id,"content_version":l.content_version,"level":l.level,"question":q,"audio":audio}));
            }
        }
    } else {
        // Snapshot vocabulary through the transaction connection to avoid pool starvation.
        let sql = format!(
            "SELECT payload FROM lesson_versions JOIN current_lessons USING(lesson_id,content_version) ORDER BY {}",
            content::LESSON_ORDER
        );
        let rows: Vec<Value> = sqlx::query_scalar(&sql).fetch_all(&mut *tx).await?;
        let words = vocabulary_rows(rows, locale)?;
        let due: Vec<String> = sqlx::query_scalar(
            "SELECT item_id FROM vocabulary_reviews WHERE user_id=$1 AND due_at>now()",
        )
        .bind(who.id)
        .fetch_all(&mut *tx)
        .await?;
        for v in words
            .into_iter()
            .filter(|v| !due.iter().any(|id| Some(id.as_str()) == v["id"].as_str()))
            .take(20)
        {
            let q = vocab_question(&v)?;
            items.push(json!({"lesson_id":v["lesson_id"],"content_version":v["content_version"],"level":v["level"],"question":q}));
        }
    }
    if items.is_empty() {
        return Err(ApiError(axum::http::StatusCode::CONFLICT, "no_due_items"));
    }
    let id = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO practice_sessions(id,user_id,mode,locale,questions) VALUES($1,$2,$3,$4,$5)",
    )
    .bind(id)
    .bind(who.id)
    .bind(stored_mode)
    .bind(locale)
    .bind(json!(items))
    .execute(&mut *tx)
    .await?;
    let v = snapshot(&mut tx, id, who.id, &s).await?;
    save(&mut tx, who.id, b.operation_id, &fp, &v).await?;
    tx.commit().await?;
    Ok(Json(v))
}
pub async fn get(
    State(s): State<AppState>,
    h: HeaderMap,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<Value>> {
    let who = auth::identity(&s, &h, false).await?;
    let mut tx = s.pool.begin().await?;
    Ok(Json(snapshot(&mut tx, id, who.id, &s).await?))
}
pub async fn answer(
    State(s): State<AppState>,
    h: HeaderMap,
    Path(id): Path<Uuid>,
    Json(b): Json<Answer>,
) -> ApiResult<Json<Value>> {
    let who = auth::identity(&s, &h, true).await?;
    auth::limit(&s, &format!("practice-answer:{}", who.id), 120).await?;
    if b.value.trim().is_empty() || b.value.len() > 4000 {
        return Err(bad("invalid_answer"));
    }
    let fp = auth::hash(&format!(
        "practice-answer:{id}:{}:{}",
        b.question_id, b.value
    ));
    let mut tx = lock(&s, who.id).await?;
    if let Some(v) = cached(&mut tx, who.id, b.operation_id, &fp).await? {
        return Ok(Json(v));
    }
    let r = sqlx::query(
        "SELECT mode,status,questions FROM practice_sessions WHERE id=$1 AND user_id=$2",
    )
    .bind(id)
    .bind(who.id)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or_else(missing)?;
    if let Some(v) = sqlx::query_scalar::<_, Value>(
        "SELECT feedback FROM practice_answers WHERE session_id=$1 AND question_id=$2",
    )
    .bind(id)
    .bind(&b.question_id)
    .fetch_optional(&mut *tx)
    .await?
    {
        if v["submitted"] != b.value {
            return Err(conflict());
        }
        save(&mut tx, who.id, b.operation_id, &fp, &v).await?;
        tx.commit().await?;
        return Ok(Json(v));
    }
    if r.get::<String, _>("status") != "active" {
        return Err(conflict());
    }
    let items: Value = r.get("questions");
    let mut items: Vec<Value> = items.as_array().cloned().unwrap_or_default();
    let index = items
        .iter()
        .position(|q| q["question"]["id"] == b.question_id)
        .ok_or_else(missing)?;
    let item = items[index].clone();
    let q: Question =
        serde_json::from_value(item["question"].clone()).map_err(|_| unavailable())?;
    let correct = assessment::correct(&b.value, &q);
    let mode: String = r.get("mode");
    let locale: String = sqlx::query_scalar("SELECT locale FROM practice_sessions WHERE id=$1")
        .bind(id)
        .fetch_one(&mut *tx)
        .await?;
    // Spoken answers are not scored: a few feedback points and the model answer, nothing recorded
    // as an attempt and no audio stored (only the transcript, like any typed answer).
    if q.kind == "speak" {
        let lesson = content::localized(
            content::get_tx(
                &mut tx,
                item["lesson_id"].as_str().unwrap_or(""),
                item["content_version"].as_str(),
            )
            .await?,
            &locale,
        );
        let spoken =
            crate::learning::speaking::feedback(&b.value, &lesson, &q.answers[0], &locale, None);
        let v = json!({"question_id":q.id,"submitted":b.value,"result":"needs_review","canonical_answer":q.answers[0],"explanation":q.explanation,"guidance":"","xp_awarded":0,"speaking_feedback":spoken});
        sqlx::query("INSERT INTO practice_answers VALUES($1,$2,$3,false)")
            .bind(id)
            .bind(&q.id)
            .bind(&v)
            .execute(&mut *tx)
            .await?;
        save(&mut tx, who.id, b.operation_id, &fp, &v).await?;
        tx.commit().await?;
        return Ok(Json(v));
    }
    // Multi-item exercises report per-item results instead of one error type.
    let items_ok = assessment::item_results(&b.value, &q);
    let error = (!correct && items_ok.is_none() && q.kind != "listen_choose")
        .then(|| crate::learning::errors::classify(&b.value, &q.answers))
        .flatten();
    let vocabulary = mode == "vocabulary"
        || item["topic"]
            .as_str()
            .is_some_and(|t| t.starts_with("vocab:"));
    // Device-voice listening items measure listening; they do not change a lesson topic.
    let listening = item["topic"]
        .as_str()
        .is_some_and(|t| t.starts_with("listen:"));
    // A mistake in the daily session brings a different question on the same point a few items later.
    let mut follow_up = Value::Null;
    if mode == "daily"
        && !correct
        && let Some(extra) =
            crate::learning::api::follow_up(&mut tx, who.id, &locale, &items, &item, error).await?
    {
        follow_up = extra["question"]["id"].clone();
        // The closing speaking question stays last.
        let end = items
            .iter()
            .position(|i| i["question"]["type"] == "speak")
            .unwrap_or(items.len());
        let at = crate::learning::plan::follow_up_position(index, end).max(index + 1);
        items.insert(at, extra);
        sqlx::query("UPDATE practice_sessions SET questions=$2 WHERE id=$1")
            .bind(id)
            .bind(json!(items))
            .execute(&mut *tx)
            .await?;
    }
    let mut v = json!({"question_id":q.id,"submitted":b.value,"result":if correct{"correct"}else{"incorrect"},"canonical_answer":q.answers[0],"explanation":q.explanation,"guidance":"","xp_awarded":0,"error_type":error.map(|e|e.code()),"error_hint":error.map(|e|crate::learning::hint(e,&locale)),"follow_up_question_id":follow_up,"item_results":items_ok});
    if mode == "dialogue" {
        v["study_item"] = crate::dialogues::reply(&q.answers[0], &s.ready_audio);
    }
    let tz: chrono_tz::Tz = who.timezone.parse().map_err(|_| unavailable())?;
    // Daily items drawn from a related lesson still count toward the topic being practised.
    let source_lesson = item["lesson_id"].as_str().unwrap_or("");
    let topic = item["topic"]
        .as_str()
        .filter(|t| !t.starts_with("vocab:"))
        .unwrap_or(source_lesson);
    let (skill, concept) = if vocabulary {
        ("vocabulary", None)
    } else if mode == "dialogue" {
        ("grammar", None)
    } else if listening {
        ("listening", None)
    } else {
        let lesson =
            content::get_tx(&mut tx, source_lesson, item["content_version"].as_str()).await?;
        let tags = crate::learning::tags::tag(&lesson, &q);
        (tags.skill.code(), tags.concept)
    };
    crate::learning::store::record(
        &mut tx,
        crate::learning::store::Record {
            user: who.id,
            source: "practice",
            session: id,
            lesson_id: topic,
            question_id: &q.id,
            question_type: if vocabulary {
                "vocabulary"
            } else if listening {
                "listening"
            } else {
                &q.kind
            },
            correct,
            response_ms: crate::learning::store::response_ms(b.response_ms),
            error_type: error.map(|e| e.code()),
            skill,
            concept,
            study_day: chrono::Utc::now().with_timezone(&tz).date_naive(),
            update_topic: !vocabulary && !listening && mode != "dialogue",
        },
    )
    .await?;
    sqlx::query("INSERT INTO practice_answers VALUES($1,$2,$3,$4)")
        .bind(id)
        .bind(&q.id)
        .bind(&v)
        .bind(correct)
        .execute(&mut *tx)
        .await?;
    if vocabulary {
        let ids: Vec<String> = item["vocab_ids"]
            .as_array()
            .map(|a| {
                a.iter()
                    .filter_map(|v| v.as_str().map(str::to_string))
                    .collect()
            })
            .unwrap_or_else(|| vec![q.id.clone()]);
        let results = items_ok.clone().unwrap_or_else(|| vec![correct; ids.len()]);
        for (word, ok) in ids.iter().zip(results) {
            if items_ok.is_some() {
                // Recognition (matching, word bank) schedules a same-day recall but never
                // lengthens an interval; only spelling or typing a word from memory does.
                sqlx::query("INSERT INTO vocabulary_reviews VALUES($1,$2,0,now()) ON CONFLICT(user_id,item_id) DO UPDATE SET interval_days=CASE WHEN $3 THEN vocabulary_reviews.interval_days ELSE 0 END,due_at=CASE WHEN $3 THEN vocabulary_reviews.due_at ELSE now() END").bind(who.id).bind(word).bind(ok).execute(&mut *tx).await?;
            } else {
                // A correct recall lengthens the interval only when the word was due, so seeing it
                // twice in one session does not count as two spaced reviews.
                sqlx::query("INSERT INTO vocabulary_reviews VALUES($1,$2,$3,now()+make_interval(days=>$3)) ON CONFLICT(user_id,item_id) DO UPDATE SET interval_days=CASE WHEN NOT $4 THEN 0 WHEN vocabulary_reviews.due_at<=now() THEN LEAST(60,GREATEST(1,vocabulary_reviews.interval_days*2)) ELSE vocabulary_reviews.interval_days END,due_at=CASE WHEN NOT $4 THEN now() WHEN vocabulary_reviews.due_at<=now() THEN now()+make_interval(days=>LEAST(60,GREATEST(1,vocabulary_reviews.interval_days*2))) ELSE vocabulary_reviews.due_at END").bind(who.id).bind(word).bind(if ok{1}else{0}).bind(ok).execute(&mut *tx).await?;
            }
        }
    }
    if mode == "review" || (mode == "daily" && !vocabulary && !listening) {
        sqlx::query("UPDATE reviews SET interval_days=CASE WHEN $3 THEN LEAST(60,GREATEST(1,interval_days*2)) ELSE 0 END,due_at=now()+make_interval(days=>CASE WHEN $3 THEN LEAST(60,GREATEST(1,interval_days*2)) ELSE 0 END) WHERE user_id=$1 AND question_id=$2").bind(who.id).bind(&q.id).bind(correct).execute(&mut *tx).await?;
    }
    save(&mut tx, who.id, b.operation_id, &fp, &v).await?;
    tx.commit().await?;
    Ok(Json(v))
}
pub async fn complete(
    State(s): State<AppState>,
    h: HeaderMap,
    Path(id): Path<Uuid>,
    Json(b): Json<Operation>,
) -> ApiResult<Json<Value>> {
    let who = auth::identity(&s, &h, true).await?;
    let fp = auth::hash(&format!("practice-complete:{id}"));
    let mut tx = lock(&s, who.id).await?;
    if let Some(v) = cached(&mut tx, who.id, b.operation_id, &fp).await? {
        return Ok(Json(v));
    }
    let session = snapshot(&mut tx, id, who.id, &s).await?;
    if session["status"] == "abandoned" {
        return Err(conflict());
    }
    if !session["result"].is_null() {
        let v = session["result"].clone();
        save(&mut tx, who.id, b.operation_id, &fp, &v).await?;
        tx.commit().await?;
        return Ok(Json(v));
    }
    let total = session["questions"].as_array().unwrap().len();
    let answers = session["answers"].as_array().unwrap();
    if answers.len() != total {
        return Err(ApiError(
            axum::http::StatusCode::CONFLICT,
            "session_incomplete",
        ));
    }
    let correct = answers.iter().filter(|a| a["result"] == "correct").count();
    // Unscored spoken answers do not count against accuracy.
    let total = total
        - answers
            .iter()
            .filter(|a| a["result"] == "needs_review")
            .count();
    let mut placement = Value::Null;
    if session["mode"] == "placement" {
        let items: Value =
            sqlx::query_scalar("SELECT questions FROM practice_sessions WHERE id=$1")
                .bind(id)
                .fetch_one(&mut *tx)
                .await?;
        let mut recommended = "P0";
        for (level, next) in [
            ("P0", "L0"),
            ("L0", "L1"),
            ("L1", "L2"),
            ("L2", "L3"),
            ("L3", "L4"),
            ("L4", "L5"),
        ] {
            let qs: Vec<_> = items
                .as_array()
                .unwrap()
                .iter()
                .filter(|q| q["level"] == level)
                .collect();
            let hits = qs
                .iter()
                .filter(|q| {
                    answers.iter().any(|a| {
                        a["question_id"] == q["question"]["id"] && a["result"] == "correct"
                    })
                })
                .count();
            if hits >= 2
                && items
                    .as_array()
                    .unwrap()
                    .iter()
                    .any(|item| item["level"] == next)
            {
                recommended = next
            } else {
                break;
            }
        }
        let start:Option<String>=sqlx::query_scalar("SELECT lesson_id FROM current_lessons JOIN lesson_versions USING(lesson_id,content_version) WHERE payload->>'level'=$1 ORDER BY position LIMIT 1").bind(recommended).fetch_optional(&mut *tx).await?;
        placement = json!({"level":recommended,"start_lesson_id":start,"diagnostic_only":true,"method":"three source questions per level; advance through consecutive levels with at least two correct"});
        sqlx::query("UPDATE users SET placement_result=$2 WHERE id=$1")
            .bind(who.id)
            .bind(&placement)
            .execute(&mut *tx)
            .await?;
    }
    let v = json!({"session_id":id,"mode":session["mode"],"correct_count":correct,"question_count":total,"xp_awarded":0,"placement":placement});
    sqlx::query(
        "UPDATE practice_sessions SET status='completed',result=$2 WHERE id=$1 AND user_id=$3",
    )
    .bind(id)
    .bind(&v)
    .bind(who.id)
    .execute(&mut *tx)
    .await?;
    save(&mut tx, who.id, b.operation_id, &fp, &v).await?;
    tx.commit().await?;
    Ok(Json(v))
}
