//! Adaptive engine against real PostgreSQL: attempts, error classification, topic state, daily
//! plan/session with follow-ups, profile, isolation and replay. Disposable `_test` database only.
use axum::{
    Router,
    body::Body,
    http::{Request, StatusCode},
};
use duoslav_api::{app, auth, config::Config, content, learning, state};
use http_body_util::BodyExt;
use serde_json::{Value, json};
use sqlx::{
    Row,
    postgres::{PgConnectOptions, PgPoolOptions},
};
use std::str::FromStr;
use tower::ServiceExt;
use uuid::Uuid;
static TRACE: std::sync::Mutex<Vec<Value>> = std::sync::Mutex::new(Vec::new());

async fn send(
    router: Router,
    method: &str,
    path: &str,
    cookie: &str,
    body: Value,
) -> (StatusCode, Value) {
    let r = Request::builder()
        .method(method)
        .uri(format!("/api/v1{path}"))
        .header("origin", "http://localhost:3000")
        .header("content-type", "application/json")
        .header("cookie", format!("lingo_session={cookie}"))
        .header("x-csrf-token", "csrf");
    let response = router
        .oneshot(r.body(Body::from(body.to_string())).unwrap())
        .await
        .unwrap();
    let status = response.status();
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    let payload: Value = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
    TRACE
        .lock()
        .unwrap()
        .push(json!({"method":method,"path":path,"status":status.as_u16(),"body":payload.clone()}));
    (status, payload)
}

#[tokio::test]
#[ignore = "requires disposable TEST_DATABASE_URL ending in _test"]
async fn attempts_mastery_daily_plan_follow_ups_and_isolation() {
    let url = std::env::var("TEST_DATABASE_URL").unwrap();
    assert!(url.split('?').next().unwrap().ends_with("_test"));
    let base = PgPoolOptions::new().connect(&url).await.unwrap();
    let schema = format!("test_{}", Uuid::new_v4().simple());
    sqlx::query(&format!("CREATE SCHEMA {schema}"))
        .execute(&base)
        .await
        .unwrap();
    let pool = PgPoolOptions::new()
        .connect_with(
            PgConnectOptions::from_str(&url)
                .unwrap()
                .options([("search_path", schema.as_str())]),
        )
        .await
        .unwrap();
    sqlx::migrate!().run(&pool).await.unwrap();
    content::import(&pool).await.unwrap();
    let config = Config {
        database_url: url,
        origin: "http://localhost:3000".into(),
        production: false,
        tests: Default::default(),
        turnstile_secret: None,
        turnstile_hostname: None,
        resend_key: None,
        resend_from: None,
        resend_webhook_secret: None,
    };
    let st = state(pool.clone(), config).await;
    let mut users = vec![];
    for _ in 0..2 {
        let user = Uuid::new_v4();
        let cookie = auth::token();
        sqlx::query("INSERT INTO users(id,email,password_hash,locale) VALUES($1,$2,$3,'tr')")
            .bind(user)
            .bind(format!("{user}@example.test"))
            .bind(st.dummy_hash.to_string())
            .execute(&pool)
            .await
            .unwrap();
        sqlx::query("INSERT INTO auth_sessions VALUES($1,$2,'csrf',now()+interval '1 hour')")
            .bind(auth::hash(&cookie))
            .bind(user)
            .execute(&pool)
            .await
            .unwrap();
        users.push((user, cookie));
    }
    let router = app(st);
    let (a, a_cookie) = (users[0].0, users[0].1.as_str());
    let b_cookie = users[1].1.as_str();

    // A new learner has no practice yet: the plan offers the first lesson only.
    let (code, plan) = send(router.clone(), "GET", "/daily", a_cookie, json!(null)).await;
    assert_eq!(code, StatusCode::OK);
    assert_eq!(plan["lesson"]["lesson_id"], "83");
    assert_eq!(plan["lesson"]["in_progress"], false);
    assert_eq!(plan["practice"]["available_items"], 0);
    let (code, _) = send(
        router.clone(),
        "POST",
        "/daily/sessions",
        a_cookie,
        json!({"operation_id":Uuid::new_v4()}),
    )
    .await;
    assert_eq!(code, StatusCode::CONFLICT);

    // Lesson answers record timing and a classified error with a short hint.
    let lesson = content::get(&pool, "105", None).await.unwrap();
    let (code, session) = send(
        router.clone(),
        "POST",
        "/lessons/105/sessions",
        a_cookie,
        json!({"operation_id":Uuid::new_v4(),"content_version":lesson.content_version}),
    )
    .await;
    assert_eq!(code, StatusCode::OK);
    let sid = session["id"].as_str().unwrap().to_string();
    let wrong = json!({"operation_id":Uuid::new_v4(),"question_id":"105-0","value":"Are","response_ms":4000});
    let (code, feedback) = send(
        router.clone(),
        "POST",
        &format!("/lesson-sessions/{sid}/answers"),
        a_cookie,
        wrong.clone(),
    )
    .await;
    assert_eq!(code, StatusCode::OK);
    assert_eq!(feedback["result"], "incorrect");
    assert_eq!(feedback["error_type"], "TO_BE_VS_DO");
    assert!(feedback["error_hint"].as_str().unwrap().contains("do/does"));
    // A retried request with a different timing is the same operation and records nothing new.
    let mut retry = wrong.clone();
    retry["response_ms"] = json!(9000);
    let (code, again) = send(
        router.clone(),
        "POST",
        &format!("/lesson-sessions/{sid}/answers"),
        a_cookie,
        retry,
    )
    .await;
    assert_eq!((code, &again), (StatusCode::OK, &feedback));
    let (code, ok) = send(router.clone(), "POST", &format!("/lesson-sessions/{sid}/answers"), a_cookie, json!({"operation_id":Uuid::new_v4(),"question_id":"105-1","value":"Does","response_ms":3000})).await;
    assert_eq!(
        (code, ok["result"].as_str(), ok["error_type"].clone()),
        (StatusCode::OK, Some("correct"), Value::Null)
    );
    let rows = sqlx::query("SELECT question_id,correct,response_ms,error_type,attempt_number,skill,concept FROM exercise_attempts WHERE user_id=$1 ORDER BY id")
        .bind(a)
        .fetch_all(&pool)
        .await
        .unwrap();
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0].get::<Option<i32>, _>("response_ms"), Some(4000));
    assert_eq!(
        rows[0].get::<Option<String>, _>("error_type").as_deref(),
        Some("TO_BE_VS_DO")
    );
    assert_eq!(rows[1].get::<i32, _>("attempt_number"), 1);
    assert_eq!(
        rows[0].get::<Option<String>, _>("skill").as_deref(),
        Some("grammar")
    );
    assert_eq!(
        rows[0].get::<Option<String>, _>("concept").as_deref(),
        Some("present_simple")
    );
    let topic = sqlx::query("SELECT attempts,correct,stage,error_counts,next_review_at>now()+interval '3 hours' AS later_today FROM topic_progress WHERE user_id=$1 AND lesson_id='105'")
        .bind(a)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(
        (
            topic.get::<i32, _>("attempts"),
            topic.get::<i32, _>("correct"),
            topic.get::<i16, _>("stage")
        ),
        (2, 1, 0)
    );
    assert_eq!(
        topic.get::<Value, _>("error_counts"),
        json!({"TO_BE_VS_DO":1})
    );
    assert!(topic.get::<bool, _>("later_today"));

    // The profile reflects only the owner's evidence.
    let (_, profile) = send(
        router.clone(),
        "GET",
        "/learning/profile",
        a_cookie,
        json!(null),
    )
    .await;
    assert_eq!(profile["totals"]["answered"], 2);
    assert_eq!(profile["totals"]["accuracy"], 0.5);
    assert_eq!(
        profile["errors"][0],
        json!({"type":"TO_BE_VS_DO","count":1})
    );
    assert_eq!(profile["skills"]["listening"], Value::Null);
    let (_, other) = send(
        router.clone(),
        "GET",
        "/learning/profile",
        b_cookie,
        json!(null),
    )
    .await;
    assert_eq!(other["totals"]["answered"], 0);
    assert_eq!(other["errors"], json!([]));
    // A third answer gives enough evidence to call the concept weak across lessons.
    let (code, _) = send(
        router.clone(),
        "POST",
        &format!("/lesson-sessions/{sid}/answers"),
        a_cookie,
        json!({"operation_id":Uuid::new_v4(),"question_id":"105-2","value":"are"}),
    )
    .await;
    assert_eq!(code, StatusCode::OK);
    let (_, profile) = send(
        router.clone(),
        "GET",
        "/learning/profile",
        a_cookie,
        json!(null),
    )
    .await;
    assert_eq!(
        profile["weak_concepts"][0]["id"], "present_simple",
        "{profile}"
    );
    assert_eq!(profile["weak_concepts"][0]["attempts"], 3);

    // Once the same-day check is due, the daily session repeats the topic without the questions
    // just answered correctly, and inserts a follow-up a few items after a mistake.
    sqlx::query(
        "UPDATE topic_progress SET next_review_at=now()-interval '1 minute' WHERE user_id=$1",
    )
    .bind(a)
    .execute(&pool)
    .await
    .unwrap();
    let (_, plan) = send(router.clone(), "GET", "/daily", a_cookie, json!(null)).await;
    assert_eq!(plan["due_topic_count"], 1);
    // The unfinished lesson 105 session is today's lesson step, ahead of the first open lesson.
    assert_eq!(plan["lesson"]["lesson_id"], "105");
    assert_eq!(plan["lesson"]["in_progress"], true);
    // No evidence about to be or pronouns: no prerequisite warning is invented.
    assert_eq!(plan["prerequisite_gaps"], json!([]));
    let planned = plan["practice"]["available_items"].as_u64().unwrap();
    assert!(planned >= 2, "{plan}");
    let start = json!({"operation_id":Uuid::new_v4()});
    let (code, daily) = send(
        router.clone(),
        "POST",
        "/daily/sessions",
        a_cookie,
        start.clone(),
    )
    .await;
    assert_eq!(code, StatusCode::OK, "{daily}");
    assert_eq!(daily["mode"], "daily");
    let (_, same) = send(router.clone(), "POST", "/daily/sessions", a_cookie, start).await;
    assert_eq!(same["id"], daily["id"]);
    let did = daily["id"].as_str().unwrap().to_string();
    let questions = daily["questions"].as_array().unwrap().clone();
    assert_eq!(questions.len() as u64, planned);
    // Writing needs a human reviewer; dictation appears only as a device-voice listening item.
    assert!(questions.iter().all(|q| q["type"] != "write"));
    assert!(
        questions
            .iter()
            .filter(|q| q["type"] == "dict")
            .all(|q| q["focus"]["kind"] == "listening" && q["audio"]["status"] == "synthesized")
    );
    assert!(questions.iter().all(|q| q["focus"]["kind"].is_string()));
    assert!(
        !questions.iter().any(|q| q["id"] == "105-1"),
        "a just-mastered question is not repeated"
    );
    let first = questions
        .iter()
        .position(|q| ["recent", "review", "weak"].contains(&q["focus"]["kind"].as_str().unwrap()))
        .unwrap();
    let qid = questions[first]["id"].as_str().unwrap();
    let (code, missed) = send(
        router.clone(),
        "POST",
        &format!("/practice-sessions/{did}/answers"),
        a_cookie,
        json!({"operation_id":Uuid::new_v4(),"question_id":qid,"value":"zzz","response_ms":5000}),
    )
    .await;
    assert_eq!(code, StatusCode::OK);
    let follow = missed["follow_up_question_id"]
        .as_str()
        .expect("follow-up for a lesson topic");
    assert_ne!(follow, qid);
    let (_, after) = send(
        router.clone(),
        "GET",
        &format!("/practice-sessions/{did}"),
        a_cookie,
        json!(null),
    )
    .await;
    let ids: Vec<&str> = after["questions"]
        .as_array()
        .unwrap()
        .iter()
        .map(|q| q["id"].as_str().unwrap())
        .collect();
    assert_eq!(ids.len(), questions.len() + 1);
    let at = (first + 4).min(questions.len());
    assert_eq!(ids[at], follow, "follow-up is never immediate");
    assert_eq!(after["questions"][at]["focus"]["kind"], "follow_up");

    // Listening items are voiced by the device, measure listening and leave the topic alone.
    let heard = after["questions"]
        .as_array()
        .unwrap()
        .iter()
        .find(|q| q["focus"]["kind"] == "listening")
        .cloned()
        .expect("a listening item");
    assert_eq!(heard["audio"]["status"], "synthesized");
    assert!(!heard["audio"]["speech_text"].as_str().unwrap().is_empty());
    assert!(["listen_choose", "dict", "listen_gap"].contains(&heard["type"].as_str().unwrap()));
    let stored: Value =
        sqlx::query_scalar("SELECT questions FROM practice_sessions WHERE id=$1::uuid")
            .bind(&did)
            .fetch_one(&pool)
            .await
            .unwrap();
    let key = stored
        .as_array()
        .unwrap()
        .iter()
        .find(|i| i["question"]["id"] == heard["id"])
        .unwrap()["question"]["answers"][0]
        .clone();
    let topic_attempts = || {
        sqlx::query_scalar::<_, i32>(
            "SELECT attempts FROM topic_progress WHERE user_id=$1 AND lesson_id='105'",
        )
        .bind(a)
        .fetch_one(&pool)
    };
    let before = topic_attempts().await.unwrap();
    let (code, r) = send(
        router.clone(),
        "POST",
        &format!("/practice-sessions/{did}/answers"),
        a_cookie,
        json!({"operation_id":Uuid::new_v4(),"question_id":heard["id"],"value":key}),
    )
    .await;
    assert_eq!(
        (code, r["result"].as_str()),
        (StatusCode::OK, Some("correct")),
        "{r}"
    );
    assert_eq!(topic_attempts().await.unwrap(), before);
    let skill: String = sqlx::query_scalar(
        "SELECT skill FROM exercise_attempts WHERE user_id=$1 AND question_id=$2",
    )
    .bind(a)
    .bind(heard["id"].as_str().unwrap())
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(skill, "listening");

    // New words of the practised lesson are introduced by matching, assessed item by item, and
    // scheduled for a same-day recall.
    let matching = after["questions"]
        .as_array()
        .unwrap()
        .iter()
        .find(|q| q["type"] == "match")
        .cloned()
        .expect("a matching exercise for new words");
    assert!(matching["words"].as_array().unwrap().len() >= 3);
    let stored: Value =
        sqlx::query_scalar("SELECT questions FROM practice_sessions WHERE id=$1::uuid")
            .bind(&did)
            .fetch_one(&pool)
            .await
            .unwrap();
    let key = stored
        .as_array()
        .unwrap()
        .iter()
        .find(|i| i["question"]["id"] == matching["id"])
        .unwrap()
        .clone();
    let (code, matched) = send(router.clone(), "POST", &format!("/practice-sessions/{did}/answers"), a_cookie, json!({"operation_id":Uuid::new_v4(),"question_id":matching["id"],"value":key["question"]["answers"][0]})).await;
    assert_eq!(code, StatusCode::OK);
    assert_eq!(matched["result"], "correct", "{matched}");
    assert!(
        matched["item_results"]
            .as_array()
            .unwrap()
            .iter()
            .all(|r| r == true)
    );
    let scheduled: i64 = sqlx::query_scalar("SELECT count(*) FROM vocabulary_reviews WHERE user_id=$1 AND interval_days=0 AND item_id=ANY($2)")
        .bind(a)
        .bind(key["vocab_ids"].as_array().unwrap().iter().map(|v| v.as_str().unwrap().to_string()).collect::<Vec<_>>())
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(
        scheduled as usize,
        matching["words"].as_array().unwrap().len()
    );

    // Word groups: ten per level in learning order, studied in stages.
    let (_, groups) = send(
        router.clone(),
        "GET",
        "/vocabulary/groups",
        b_cookie,
        json!(null),
    )
    .await;
    assert_eq!(groups["groups"][0]["id"], "P0-1");
    assert_eq!(groups["groups"][0]["size"], 10);
    assert_eq!(groups["groups"][0]["new"], 10);
    let (_, group) = send(
        router.clone(),
        "GET",
        "/vocabulary/groups/P0-1",
        b_cookie,
        json!(null),
    )
    .await;
    assert_eq!(group["words"].as_array().unwrap().len(), 10);
    assert_eq!(
        group["words"][0]["example_translation"],
        Value::Null,
        "never machine-filled"
    );
    let (code, _) = send(
        router.clone(),
        "GET",
        "/vocabulary/groups/P0-999",
        b_cookie,
        json!(null),
    )
    .await;
    assert_eq!(code, StatusCode::NOT_FOUND);
    let (code, study) = send(
        router.clone(),
        "POST",
        "/vocabulary/groups/P0-1/sessions",
        b_cookie,
        json!({"operation_id":Uuid::new_v4()}),
    )
    .await;
    assert_eq!(code, StatusCode::OK, "{study}");
    assert_eq!(study["mode"], "vocabulary");
    let types: Vec<&str> = study["questions"]
        .as_array()
        .unwrap()
        .iter()
        .map(|q| q["type"].as_str().unwrap())
        .collect();
    assert_eq!(types.iter().filter(|t| **t == "match").count(), 2);
    assert!(types.iter().filter(|t| **t == "tr").count() >= 10);
    let sid_b = study["id"].as_str().unwrap().to_string();
    let stored: Value =
        sqlx::query_scalar("SELECT questions FROM practice_sessions WHERE id=$1::uuid")
            .bind(&sid_b)
            .fetch_one(&pool)
            .await
            .unwrap();
    let stored = stored.as_array().unwrap();
    // Spell a word, then recall it again later in the same session: one spaced step, not two.
    let first = stored
        .iter()
        .find(|i| i["question"]["type"] != "match")
        .unwrap();
    let word_id = first["vocab_ids"][0].as_str().unwrap().to_string();
    let again = stored
        .iter()
        .rev()
        .find(|i| {
            i["vocab_ids"][0] == word_id.as_str() && i["question"]["id"] != first["question"]["id"]
        })
        .unwrap();
    for i in [first, again] {
        let (code, r) = send(router.clone(), "POST", &format!("/practice-sessions/{sid_b}/answers"), b_cookie, json!({"operation_id":Uuid::new_v4(),"question_id":i["question"]["id"],"value":i["question"]["answers"][0]})).await;
        assert_eq!(
            (code, r["result"].as_str()),
            (StatusCode::OK, Some("correct")),
            "{r}"
        );
    }
    let interval: i32 = sqlx::query_scalar(
        "SELECT interval_days FROM vocabulary_reviews WHERE user_id=$1 AND item_id=$2",
    )
    .bind(users[1].0)
    .bind(&word_id)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(interval, 1);
    let (_, groups) = send(
        router.clone(),
        "GET",
        "/vocabulary/groups",
        b_cookie,
        json!(null),
    )
    .await;
    assert_eq!(
        (
            groups["groups"][0]["new"].as_u64(),
            groups["groups"][0]["learning"].as_u64()
        ),
        (Some(9), Some(1))
    );

    // The session ends with a spoken (or typed) answer: feedback points, never a score.
    let spoken = after["questions"]
        .as_array()
        .unwrap()
        .last()
        .unwrap()
        .clone();
    // A late mistake must not push a follow-up behind the closing speaking question.
    let (_, current) = send(
        router.clone(),
        "GET",
        &format!("/practice-sessions/{did}"),
        a_cookie,
        json!(null),
    )
    .await;
    let answered: Vec<&Value> = current["answers"]
        .as_array()
        .unwrap()
        .iter()
        .map(|a| &a["question_id"])
        .collect();
    if let Some(late) = current["questions"]
        .as_array()
        .unwrap()
        .iter()
        .rev()
        .find(|q| {
            ["recent", "review", "weak", "follow_up"]
                .contains(&q["focus"]["kind"].as_str().unwrap())
                && !answered.contains(&&q["id"])
        })
    {
        let (code, _) = send(
            router.clone(),
            "POST",
            &format!("/practice-sessions/{did}/answers"),
            a_cookie,
            json!({"operation_id":Uuid::new_v4(),"question_id":late["id"],"value":"zzz"}),
        )
        .await;
        assert_eq!(code, StatusCode::OK);
    }
    let (_, current) = send(
        router.clone(),
        "GET",
        &format!("/practice-sessions/{did}"),
        a_cookie,
        json!(null),
    )
    .await;
    assert_eq!(
        current["questions"].as_array().unwrap().last().unwrap()["type"],
        "speak"
    );
    assert_eq!(
        (spoken["type"].as_str(), spoken["focus"]["kind"].as_str()),
        (Some("speak"), Some("speaking"))
    );
    let attempts_before: i64 =
        sqlx::query_scalar("SELECT count(*) FROM exercise_attempts WHERE user_id=$1")
            .bind(a)
            .fetch_one(&pool)
            .await
            .unwrap();
    let (code, said) = send(router.clone(), "POST", &format!("/practice-sessions/{did}/answers"), a_cookie, json!({"operation_id":Uuid::new_v4(),"question_id":spoken["id"],"value":"No she work in a hospital"})).await;
    assert_eq!(code, StatusCode::OK, "{said}");
    assert_eq!(said["result"], "needs_review");
    assert_eq!(
        said["speaking_feedback"]["issues"][0]["code"],
        "third_person_s"
    );
    assert_eq!(
        said["speaking_feedback"]["not_assessed"],
        json!(["pronunciation", "fluency"])
    );
    let attempts_after: i64 =
        sqlx::query_scalar("SELECT count(*) FROM exercise_attempts WHERE user_id=$1")
            .bind(a)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(
        attempts_after, attempts_before,
        "spoken answers are not scored attempts"
    );

    // Speaking after a lesson: dialogue questions and stateless feedback.
    let (_, prompts) = send(
        router.clone(),
        "GET",
        "/speaking/prompts?lesson_id=83",
        b_cookie,
        json!(null),
    )
    .await;
    let first = prompts["prompts"][0].clone();
    assert_eq!(first["question"], "How are you?");
    let (code, fb) = send(
        router.clone(),
        "POST",
        "/speaking/feedback",
        b_cookie,
        json!({"prompt_id":first["id"],"transcript":"I am fine, thank you.","duration_ms":3000}),
    )
    .await;
    assert_eq!(code, StatusCode::OK, "{fb}");
    assert_eq!(fb["issues"], json!([]));
    assert_eq!(fb["words_per_minute"], 100);
    let (code, _) = send(
        router.clone(),
        "POST",
        "/speaking/feedback",
        b_cookie,
        json!({"prompt_id":"83:speak:99","transcript":"Hello"}),
    )
    .await;
    assert_eq!(code, StatusCode::NOT_FOUND);

    // Questions asking for the learner's own city accept any city, without "standard" guidance.
    let lesson98 = content::get(&pool, "98", None).await.unwrap();
    let (_, s98) = send(
        router.clone(),
        "POST",
        "/lessons/98/sessions",
        b_cookie,
        json!({"operation_id":Uuid::new_v4(),"content_version":lesson98.content_version}),
    )
    .await;
    let s98 = s98["id"].as_str().unwrap().to_string();
    let (code, mine) = send(
        router.clone(),
        "POST",
        &format!("/lesson-sessions/{s98}/answers"),
        b_cookie,
        json!({"operation_id":Uuid::new_v4(),"question_id":"98-15","value":"I'm from bursa"}),
    )
    .await;
    assert_eq!(
        (code, mine["result"].as_str(), mine["guidance"].as_str()),
        (StatusCode::OK, Some("correct"), Some("")),
        "{mine}"
    );

    // Other learners cannot see or answer the session.
    let (code, _) = send(
        router.clone(),
        "GET",
        &format!("/practice-sessions/{did}"),
        b_cookie,
        json!(null),
    )
    .await;
    assert_eq!(code, StatusCode::NOT_FOUND);

    // Replaying stored attempts reproduces the stored topic state.
    let before: Vec<(String, i32, i32, f32)> = sqlx::query_as("SELECT lesson_id,attempts,correct,mastery FROM topic_progress WHERE user_id=$1 ORDER BY lesson_id")
        .bind(a)
        .fetch_all(&pool)
        .await
        .unwrap();
    sqlx::query("UPDATE exercise_attempts SET skill=NULL,concept=NULL WHERE user_id=$1")
        .bind(a)
        .execute(&pool)
        .await
        .unwrap();
    learning::store::rebuild(&pool).await.unwrap();
    let concept: Option<String> = sqlx::query_scalar("SELECT concept FROM exercise_attempts WHERE user_id=$1 AND question_id='105-0' ORDER BY id LIMIT 1")
        .bind(a)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(
        concept.as_deref(),
        Some("present_simple"),
        "rebuild tags older attempts"
    );
    let rebuilt: Vec<(String, i32, i32, f32)> = sqlx::query_as("SELECT lesson_id,attempts,correct,mastery FROM topic_progress WHERE user_id=$1 ORDER BY lesson_id")
        .bind(a)
        .fetch_all(&pool)
        .await
        .unwrap();
    assert_eq!(before.len(), rebuilt.len());
    for (x, y) in before.iter().zip(&rebuilt) {
        assert_eq!((&x.0, x.1, x.2), (&y.0, y.1, y.2));
        assert!((x.3 - y.3).abs() < 0.01);
    }
    if let Ok(path) = std::env::var("TEST_LEARNING_TRACE_PATH") {
        std::fs::write(path, serde_json::to_vec(&*TRACE.lock().unwrap()).unwrap()).unwrap();
    }
    sqlx::query(&format!("DROP SCHEMA {schema} CASCADE"))
        .execute(&base)
        .await
        .unwrap();
}
