use crate::{AppState, assessment, auth, content, error::*, learning};
use axum::{
    Json,
    extract::{Path, State},
    http::HeaderMap,
};
use chrono::Utc;
use serde::Deserialize;
use serde_json::{Value, json};
use sqlx::{Postgres, Row, Transaction};
use uuid::Uuid;
#[derive(Deserialize)]
pub struct Start {
    operation_id: Uuid,
    content_version: String,
    locale: Option<String>,
}
#[derive(Deserialize)]
pub struct Answer {
    operation_id: Uuid,
    question_id: String,
    value: String,
    /// Milliseconds from showing the question to submitting; excluded from the retry fingerprint.
    response_ms: Option<i64>,
}
#[derive(Deserialize)]
pub struct Operation {
    operation_id: Uuid,
}
async fn lock<'a>(state: &'a AppState, id: Uuid) -> ApiResult<Transaction<'a, Postgres>> {
    let mut tx = state.pool.begin().await?;
    sqlx::query("SELECT id FROM users WHERE id=$1 FOR UPDATE")
        .bind(id)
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
    value: &Value,
) -> ApiResult<()> {
    sqlx::query("INSERT INTO operations VALUES($1,$2,$3,$4)")
        .bind(user)
        .bind(op)
        .bind(fp)
        .bind(value)
        .execute(&mut **tx)
        .await?;
    Ok(())
}
async fn session_value(
    tx: &mut Transaction<'_, Postgres>,
    id: Uuid,
    user: Uuid,
    state: &AppState,
) -> ApiResult<Value> {
    let r = sqlx::query(
        "SELECT lesson_id,content_version,status,locale,question_ids FROM lesson_sessions WHERE id=$1 AND user_id=$2",
    )
    .bind(id)
    .bind(user)
    .fetch_optional(&mut **tx)
    .await?
    .ok_or_else(missing)?;
    crate::test_fixture::gate(state, &r.get::<String, _>("lesson_id"))?;
    let answers: Vec<String> = sqlx::query_scalar(
        "SELECT question_id FROM answers WHERE session_id=$1 ORDER BY question_id",
    )
    .bind(id)
    .fetch_all(&mut **tx)
    .await?;
    let skipped: Vec<String> = sqlx::query_scalar(
        "SELECT question_id FROM lesson_skips WHERE session_id=$1 ORDER BY question_id",
    )
    .bind(id)
    .fetch_all(&mut **tx)
    .await?;
    let feedback: Vec<Value> =
        sqlx::query_scalar("SELECT feedback FROM answers WHERE session_id=$1 ORDER BY question_id")
            .bind(id)
            .fetch_all(&mut **tx)
            .await?;
    let l = content::localized(
        content::get_tx(
            tx,
            &r.get::<String, _>("lesson_id"),
            Some(&r.get::<String, _>("content_version")),
        )
        .await?,
        &r.get::<String, _>("locale"),
    );
    let mut payload = content::public(&l);
    state.ready_audio.project(&l, &mut payload);
    let required: Vec<String> = r
        .get::<Option<Value>, _>("question_ids")
        .and_then(|v| serde_json::from_value(v).ok())
        .unwrap_or_else(|| {
            l.questions
                .iter()
                .filter(|q| q.availability == "ready")
                .map(|q| q.id.clone())
                .collect()
        });
    for q in payload["questions"].as_array_mut().unwrap() {
        if q["type"] == "dict" && !required.iter().any(|id| q["id"] == *id) {
            q["availability"] = json!("requires_media");
        }
    }
    Ok(
        json!({"id":id,"lesson_id":l.id,"content_version":l.content_version,"status":r.get::<String,_>("status"),"locale":r.get::<String,_>("locale"),"answered_question_ids":answers,"skipped_question_ids":skipped,"questions":payload["questions"],"answers":feedback}),
    )
}
pub async fn curriculum(
    State(state): State<AppState>,
    axum::extract::Query(query): axum::extract::Query<LocaleQuery>,
) -> ApiResult<Json<Value>> {
    let locale = query.locale.as_deref().unwrap_or("tr");
    if !["tr", "ru"].contains(&locale) {
        return Err(bad("invalid_locale"));
    }
    // Revalidate against small current-pointer rows on every request: imports/publications
    // invalidate immediately, while immutable full teaching payloads need not be reread.
    let revision: Value = sqlx::query_scalar("SELECT COALESCE(jsonb_agg(jsonb_build_array(lesson_id,content_version,position) ORDER BY position,lesson_id),'[]'::jsonb) FROM current_lessons")
        .fetch_one(&state.pool).await?;
    if let Some((cached_revision, response)) = state.curriculum_cache.read().await.get(locale)
        && *cached_revision == revision
    {
        return Ok(Json(response.clone()));
    }
    let sql = format!(
        "SELECT jsonb_build_object('id',payload->'id','legacy_id',payload->'legacy_id','title',CASE WHEN $1='ru' THEN COALESCE(payload->'ru_material'->'title',payload->'title') ELSE payload->'title' END,'level',payload->'level','kind',COALESCE(payload->'material'->'kind','\"grammar\"'::jsonb),'recall',payload->'recall','content_version',payload->'content_version','question_count',jsonb_array_length(payload->'questions')) FROM lesson_versions JOIN current_lessons USING(lesson_id,content_version) ORDER BY {}",
        content::LESSON_ORDER
    );
    let lessons: Vec<Value> = sqlx::query_scalar(&sql)
        .bind(locale)
        .fetch_all(&state.pool)
        .await?;
    let mut modules = content::modules(locale).as_array().unwrap().clone();
    modules.extend(crate::expansion::modules(&state.pool, locale).await?);
    let response = json!({"levels":content::levels(),"modules":modules,"lessons":lessons});
    state
        .curriculum_cache
        .write()
        .await
        .insert(locale.to_string(), (revision, response.clone()));
    Ok(Json(response))
}
#[derive(Deserialize)]
pub struct LocaleQuery {
    locale: Option<String>,
}
pub async fn lesson(
    State(state): State<AppState>,
    Path(id): Path<String>,
    axum::extract::Query(query): axum::extract::Query<LocaleQuery>,
) -> ApiResult<Json<Value>> {
    let locale = query.locale.as_deref().unwrap_or("tr");
    if !["tr", "ru"].contains(&locale) {
        return Err(bad("invalid_locale"));
    }
    crate::test_fixture::gate(&state, &id)?;
    let version = if id == crate::test_fixture::ID {
        Some(crate::test_fixture::VERSION)
    } else {
        None
    };
    let raw = content::get(&state.pool, &id, version).await?;
    let mut multilingual = crate::study::items(&raw);
    state.study_audio.attach(&mut multilingual);
    state.ready_audio.attach_study(&mut multilingual);
    let lesson = content::localized(raw, locale);
    let mut public = content::public(&lesson);
    state.ready_audio.project(&lesson, &mut public);
    public["locale"] = json!(locale);
    if !multilingual.is_empty()
        && multilingual.iter().all(|item| {
            ["tr", "ru"].iter().all(|lang| {
                item["translations"][lang]["audio"]["url"]
                    .as_str()
                    .is_some_and(|url| url.starts_with("/api/v1/audio/"))
            })
        })
    {
        if public["teaching"].get("audio_status").is_some() {
            public["teaching"]["audio_status"] = json!("pre_generated");
        }
    }
    if public["teaching"]["review_rubric"].is_object() {
        public["teaching"]["review_rubric"]["policy"] =
            json!("Local automatic language feedback; no CEFR or pronunciation certification.");
    }
    public["teaching"]["multilingual"] = json!(multilingual);
    Ok(Json(public))
}
pub async fn start(
    State(state): State<AppState>,
    h: HeaderMap,
    Path(id): Path<String>,
    Json(body): Json<Start>,
) -> ApiResult<Json<Value>> {
    crate::test_fixture::gate(&state, &id)?;
    let who = auth::identity(&state, &h, true).await?;
    auth::limit(&state, &format!("lesson:{}", who.id), 120).await?;
    let locale = body.locale.as_deref().unwrap_or(&who.locale);
    if !["tr", "ru"].contains(&locale) {
        return Err(bad("invalid_locale"));
    }
    let fp = auth::hash(&format!(
        "start:{id}:{}:{}",
        body.content_version,
        body.locale.as_deref().unwrap_or("")
    ));
    let mut tx = lock(&state, who.id).await?;
    if let Some(v) = cached(&mut tx, who.id, body.operation_id, &fp).await? {
        return Ok(Json(v));
    }
    let version = if id == crate::test_fixture::ID {
        Some(crate::test_fixture::VERSION)
    } else {
        None
    };
    let l = content::get_tx(&mut tx, &id, version).await?;
    if l.content_version != body.content_version {
        return Err(conflict());
    }
    let mut projected = content::public(&l);
    state.ready_audio.project(&l, &mut projected);
    let required: Vec<Value> = projected["questions"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|q| q["availability"] == "ready")
        .map(|q| q["id"].clone())
        .collect();
    let sid = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO lesson_sessions(id,user_id,lesson_id,content_version,locale,question_ids) VALUES($1,$2,$3,$4,$5,$6)",
    )
    .bind(sid)
    .bind(who.id)
    .bind(&id)
    .bind(&body.content_version)
    .bind(locale)
    .bind(json!(required))
    .execute(&mut *tx)
    .await?;
    let v = session_value(&mut tx, sid, who.id, &state).await?;
    save(&mut tx, who.id, body.operation_id, &fp, &v).await?;
    tx.commit().await?;
    Ok(Json(v))
}
pub async fn get_session(
    State(state): State<AppState>,
    h: HeaderMap,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<Value>> {
    let who = auth::identity(&state, &h, false).await?;
    let mut tx = state.pool.begin().await?;
    Ok(Json(session_value(&mut tx, id, who.id, &state).await?))
}
pub async fn answer(
    State(state): State<AppState>,
    h: HeaderMap,
    Path(id): Path<Uuid>,
    Json(body): Json<Answer>,
) -> ApiResult<Json<Value>> {
    let who = auth::identity(&state, &h, true).await?;
    auth::limit(&state, &format!("lesson:{}", who.id), 120).await?;
    if body.value.trim().is_empty() || body.value.len() > 4000 {
        return Err(bad("invalid_answer"));
    }
    let fp = auth::hash(&format!("answer:{id}:{}:{}", body.question_id, body.value));
    let mut tx = lock(&state, who.id).await?;
    if let Some(v) = cached(&mut tx, who.id, body.operation_id, &fp).await? {
        return Ok(Json(v));
    }
    let session = session_value(&mut tx, id, who.id, &state).await?;
    if let Some(r) =
        sqlx::query("SELECT submitted,feedback FROM answers WHERE session_id=$1 AND question_id=$2")
            .bind(id)
            .bind(&body.question_id)
            .fetch_optional(&mut *tx)
            .await?
    {
        if r.get::<String, _>("submitted") != body.value {
            return Err(conflict());
        }
        let v: Value = r.get("feedback");
        save(&mut tx, who.id, body.operation_id, &fp, &v).await?;
        tx.commit().await?;
        return Ok(Json(v));
    }
    if session["status"] != "active"
        || session["skipped_question_ids"]
            .as_array()
            .unwrap()
            .iter()
            .any(|id| *id == body.question_id)
    {
        return Err(conflict());
    }
    let l = content::get_tx(
        &mut tx,
        session["lesson_id"].as_str().unwrap(),
        session["content_version"].as_str(),
    )
    .await?;
    let l = content::localized(l, session["locale"].as_str().unwrap_or("tr"));
    let q = l
        .questions
        .iter()
        .find(|q| q.id == body.question_id)
        .ok_or_else(missing)?;
    if q.answers.is_empty()
        || (q.availability != "ready"
            && !(q.kind == "dict"
                && q.answers
                    .first()
                    .and_then(|text| state.ready_audio.resolve(text, "af_heart"))
                    .is_some()))
    {
        return Err(ApiError(
            axum::http::StatusCode::UNPROCESSABLE_ENTITY,
            "activity_unavailable",
        ));
    }
    if !session["questions"]
        .as_array()
        .unwrap()
        .iter()
        .any(|v| v["id"] == q.id && v["availability"] == "ready")
    {
        return Err(crate::error::ApiError(
            axum::http::StatusCode::UNPROCESSABLE_ENTITY,
            "activity_unavailable",
        ));
    }
    let correct = assessment::correct(&body.value, q);
    let error = (!correct)
        .then(|| learning::errors::classify(&body.value, &q.answers))
        .flatten();
    let locale = session["locale"].as_str().unwrap_or("tr");
    let previous: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM xp_ledger WHERE user_id=$1 AND question_id=$2 AND amount>0)",
    )
    .bind(who.id)
    .bind(&q.id)
    .fetch_one(&mut *tx)
    .await?;
    let xp = if l.id == crate::test_fixture::ID {
        0
    } else if correct {
        if previous { 2 } else { 10 }
    } else {
        0
    };
    let v = json!({"question_id":q.id,"submitted":body.value,"result":if correct{"correct"}else{"incorrect"},"canonical_answer":q.answers[0],"explanation":q.explanation,"guidance":if correct&&body.value!=q.answers[0]&&!assessment::is_open(q){format!("{}: {}",if session["locale"]=="ru"{"Стандартное написание"}else{"Standart yazım"},q.answers[0])}else{String::new()},"xp_awarded":xp,"error_type":error.map(|e|e.code()),"error_hint":error.map(|e|learning::hint(e,locale))});
    sqlx::query("INSERT INTO answers(session_id,question_id,submitted,correct,feedback) VALUES($1,$2,$3,$4,$5)").bind(id).bind(&q.id).bind(&body.value).bind(correct).bind(&v).execute(&mut *tx).await?;
    let tz: chrono_tz::Tz = who.timezone.parse().map_err(|_| unavailable())?;
    let day = Utc::now().with_timezone(&tz).date_naive();
    sqlx::query("INSERT INTO xp_ledger VALUES($1,$2,$3,$4,$5)")
        .bind(who.id)
        .bind(id)
        .bind(&q.id)
        .bind(xp)
        .bind(day)
        .execute(&mut *tx)
        .await?;
    if l.id != crate::test_fixture::ID {
        let tags = learning::tags::tag(&l, q);
        learning::store::record(
            &mut tx,
            learning::store::Record {
                user: who.id,
                source: "lesson",
                session: id,
                lesson_id: &l.id,
                question_id: &q.id,
                question_type: &q.kind,
                correct,
                response_ms: learning::store::response_ms(body.response_ms),
                error_type: error.map(|e| e.code()),
                skill: tags.skill.code(),
                concept: tags.concept,
                study_day: day,
                update_topic: true,
            },
        )
        .await?;
        sqlx::query("INSERT INTO reviews VALUES($1,$2,$3,$4,$5,now()+make_interval(days=>$5)) ON CONFLICT(user_id,question_id) DO UPDATE SET interval_days=CASE WHEN $6 THEN LEAST(60,GREATEST(1,reviews.interval_days*2)) ELSE 0 END,due_at=now()+make_interval(days=>CASE WHEN $6 THEN LEAST(60,GREATEST(1,reviews.interval_days*2)) ELSE 0 END),content_version=EXCLUDED.content_version").bind(who.id).bind(&q.id).bind(&l.id).bind(&l.content_version).bind(if correct{1}else{0}).bind(correct).execute(&mut *tx).await?;
    }
    save(&mut tx, who.id, body.operation_id, &fp, &v).await?;
    tx.commit().await?;
    Ok(Json(v))
}
pub async fn complete(
    State(state): State<AppState>,
    h: HeaderMap,
    Path(id): Path<Uuid>,
    Json(body): Json<Operation>,
) -> ApiResult<Json<Value>> {
    let who = auth::identity(&state, &h, true).await?;
    let fp = auth::hash(&format!("complete:{id}"));
    let mut tx = lock(&state, who.id).await?;
    if let Some(v) = cached(&mut tx, who.id, body.operation_id, &fp).await? {
        return Ok(Json(v));
    }
    let s = session_value(&mut tx, id, who.id, &state).await?;
    let l = content::get_tx(
        &mut tx,
        s["lesson_id"].as_str().unwrap(),
        s["content_version"].as_str(),
    )
    .await?;
    let required: Vec<&Value> = s["questions"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|q| q["availability"] == "ready")
        .collect();
    let count = required
        .iter()
        .filter(|q| {
            !s["skipped_question_ids"]
                .as_array()
                .unwrap()
                .iter()
                .any(|id| *id == q["id"])
        })
        .count() as i64;
    let total: i64 = sqlx::query_scalar("SELECT count(*) FROM answers WHERE session_id=$1")
        .bind(id)
        .fetch_one(&mut *tx)
        .await?;
    if count == 0 || total != count {
        return Err(ApiError(
            axum::http::StatusCode::CONFLICT,
            "lesson_incomplete",
        ));
    }
    let correct: i64 =
        sqlx::query_scalar("SELECT count(*) FROM answers WHERE session_id=$1 AND correct")
            .bind(id)
            .fetch_one(&mut *tx)
            .await?;
    let passed = correct * 5 >= count * 4;
    if passed && l.id != crate::test_fixture::ID {
        sqlx::query("INSERT INTO completions VALUES($1,$2,$3,now()) ON CONFLICT DO NOTHING")
            .bind(who.id)
            .bind(&l.id)
            .bind(id)
            .execute(&mut *tx)
            .await?;
    }
    sqlx::query("UPDATE lesson_sessions SET status='completed',completed_at=now() WHERE id=$1 AND user_id=$2").bind(id).bind(who.id).execute(&mut *tx).await?;
    let xp: i64 = sqlx::query_scalar(
        "SELECT COALESCE(sum(amount),0)::bigint FROM xp_ledger WHERE session_id=$1 AND user_id=$2",
    )
    .bind(id)
    .bind(who.id)
    .fetch_one(&mut *tx)
    .await?;
    let v = json!({"session_id":id,"completed":passed,"correct_count":correct,"question_count":count,"xp_awarded":xp,"skipped_count":s["skipped_question_ids"].as_array().unwrap().len(),"unassessed_count":l.questions.len()-count as usize,"listening_assessed":required.iter().any(|q|q["type"]=="dict" && s["answers"].as_array().unwrap().iter().any(|a|a["question_id"]==q["id"])),"mistakes":s["answers"].as_array().unwrap().iter().filter(|a|a["result"]=="incorrect").collect::<Vec<_>>()});
    save(&mut tx, who.id, body.operation_id, &fp, &v).await?;
    tx.commit().await?;
    Ok(Json(v))
}
pub async fn progress(State(state): State<AppState>, h: HeaderMap) -> ApiResult<Json<Value>> {
    let who = auth::identity(&state, &h, false).await?;
    let xp: i64 = sqlx::query_scalar(
        "SELECT COALESCE(sum(amount),0)::bigint FROM xp_ledger WHERE user_id=$1",
    )
    .bind(who.id)
    .fetch_one(&state.pool)
    .await?;
    let completed: Vec<String> =
        sqlx::query_scalar("SELECT lesson_id FROM completions WHERE user_id=$1 ORDER BY lesson_id")
            .bind(who.id)
            .fetch_all(&state.pool)
            .await?;
    let ids: Vec<Uuid> = sqlx::query_scalar(
        "SELECT id FROM lesson_sessions WHERE user_id=$1 AND status='active' ORDER BY created_at",
    )
    .bind(who.id)
    .fetch_all(&state.pool)
    .await?;
    let mut sessions = vec![];
    let mut tx = state.pool.begin().await?;
    for id in ids {
        sessions.push(session_value(&mut tx, id, who.id, &state).await?)
    }
    let due: i64 =
        sqlx::query_scalar("SELECT count(*) FROM reviews WHERE user_id=$1 AND due_at<=now()")
            .bind(who.id)
            .fetch_one(&mut *tx)
            .await?;
    let mut value = json!({"xp":xp,"completed_lesson_ids":completed,"active_sessions":sessions,"due_review_count":due});
    tx.commit().await?;
    let calendar = crate::progress::calendar(&state, who.id, &who.timezone).await?;
    value
        .as_object_mut()
        .unwrap()
        .extend(calendar.as_object().unwrap().clone());
    Ok(Json(value))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Skip {
    operation_id: Uuid,
    question_id: String,
    reason: String,
}
pub async fn skip(
    State(state): State<AppState>,
    h: HeaderMap,
    Path(id): Path<Uuid>,
    Json(b): Json<Skip>,
) -> ApiResult<Json<Value>> {
    let who = auth::identity(&state, &h, true).await?;
    if b.reason != "cannot_listen" {
        return Err(bad("invalid_skip_reason"));
    }
    let fp = auth::hash(&format!("skip:{id}:{}:{}", b.question_id, b.reason));
    let mut tx = lock(&state, who.id).await?;
    if let Some(v) = cached(&mut tx, who.id, b.operation_id, &fp).await? {
        return Ok(Json(v));
    }
    let session = session_value(&mut tx, id, who.id, &state).await?;
    let q = session["questions"]
        .as_array()
        .unwrap()
        .iter()
        .find(|q| q["id"] == b.question_id)
        .ok_or_else(missing)?;
    if session["answered_question_ids"]
        .as_array()
        .unwrap()
        .iter()
        .any(|id| *id == b.question_id)
    {
        return Err(conflict());
    }
    if q["type"] != "dict" {
        return Err(bad("activity_not_listening"));
    }
    let exists: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM lesson_skips WHERE session_id=$1 AND question_id=$2)",
    )
    .bind(id)
    .bind(&b.question_id)
    .fetch_one(&mut *tx)
    .await?;
    if !exists && session["status"] != "active" {
        return Err(conflict());
    }
    sqlx::query("INSERT INTO lesson_skips(session_id,question_id,reason) VALUES($1,$2,$3) ON CONFLICT DO NOTHING").bind(id).bind(&b.question_id).bind(&b.reason).execute(&mut *tx).await?;
    let v = json!({"question_id":b.question_id,"result":"skipped","reason":"cannot_listen","xp_awarded":0,"counts_toward_accuracy":false,"listening_assessed":false});
    save(&mut tx, who.id, b.operation_id, &fp, &v).await?;
    tx.commit().await?;
    Ok(Json(v))
}
