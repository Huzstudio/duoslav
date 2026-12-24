//! Disposable PostgreSQL checks for immutable media activation, isolation and reminder dedupe.
use axum::{
    Router,
    body::Body,
    http::{Request, StatusCode},
};
use duoslav_api::{auth, config::Config, content, ready_audio};
use http_body_util::BodyExt;
use serde_json::{Value, json};
use sqlx::{
    Row,
    postgres::{PgConnectOptions, PgPoolOptions},
};
use std::{str::FromStr, sync::Arc};
use tower::ServiceExt;
use uuid::Uuid;
async fn req(
    app: &Router,
    method: &str,
    path: &str,
    cookie: &str,
    value: Value,
) -> (StatusCode, Value) {
    let r = app
        .clone()
        .oneshot(
            Request::builder()
                .method(method)
                .uri(format!("/api/v1{path}"))
                .header("origin", "http://localhost:3000")
                .header("content-type", "application/json")
                .header("cookie", format!("lingo_session={cookie}"))
                .header("x-csrf-token", "csrf")
                .body(Body::from(value.to_string()))
                .unwrap(),
        )
        .await
        .unwrap();
    let status = r.status();
    let value = serde_json::from_slice(&r.into_body().collect().await.unwrap().to_bytes()).unwrap();
    (status, value)
}
#[tokio::test]
#[ignore = "requires disposable TEST_DATABASE_URL ending in _test"]
async fn media_activation_preserves_old_sessions_and_private_work_is_isolated() {
    let url = std::env::var("TEST_DATABASE_URL").unwrap();
    assert!(url.ends_with("_test"));
    let base = PgPoolOptions::new().connect(&url).await.unwrap();
    let schema = format!("readiness_{}", Uuid::new_v4().simple());
    sqlx::query(&format!("CREATE SCHEMA {schema}"))
        .execute(&base)
        .await
        .unwrap();
    let opts = PgConnectOptions::from_str(&url)
        .unwrap()
        .options([("search_path", schema.as_str())]);
    let pool = PgPoolOptions::new()
        .max_connections(8)
        .connect_with(opts)
        .await
        .unwrap();
    sqlx::migrate!().run(&pool).await.unwrap();
    content::import(&pool).await.unwrap();
    let config = Config::from_values(|k| match k {
        "DATABASE_URL" => Some(url.clone()),
        "EMAIL_DELIVERY_MODE" => Some("outbox".into()),
        _ => None,
    })
    .unwrap();
    let mut state = duoslav_api::state(pool.clone(), config).await;
    let root = std::env::temp_dir().join(format!("duoslav-readiness-fixture-{}", Uuid::new_v4()));
    std::fs::create_dir(&root).unwrap();
    use sha2::{Digest, Sha256};
    let bytes = vec![10u8; 128];
    let sha = hex::encode(Sha256::digest(&bytes));
    let file = format!("{sha}.mp3");
    std::fs::write(root.join(&file), bytes).unwrap();
    let entries:serde_json::Map<String,Value>=["af_heart","bf_emma"].into_iter().map(|voice|(ready_audio::lookup_key(voice,"Hello"),json!({"text":"Hello","language":"en","voice":voice,"provider":"kokoro","normal":{"file":file,"sha256":sha,"bytes":128},"slow":null}))).collect();
    std::fs::write(
        root.join("catalogue.json"),
        json!({"version":1,"complete":true,"entries":entries}).to_string(),
    )
    .unwrap();
    state.ready_audio = Arc::new(ready_audio::Catalog::load(root.clone()).unwrap());
    let mut users = vec![];
    let zone:String=sqlx::query_scalar("SELECT name FROM pg_timezone_names WHERE EXTRACT(HOUR FROM now() AT TIME ZONE name)=19 AND name LIKE 'Etc/GMT%' LIMIT 1").fetch_one(&pool).await.unwrap();
    for locale in ["tr", "ru"] {
        let id = Uuid::new_v4();
        let cookie = auth::token();
        sqlx::query("INSERT INTO users(id,email,password_hash,locale,email_verified,reminders,timezone) VALUES($1,$2,$3,$4,true,true,$5)").bind(id).bind(format!("{id}@example.test")).bind(state.dummy_hash.to_string()).bind(locale).bind(&zone).execute(&pool).await.unwrap();
        sqlx::query("INSERT INTO auth_sessions VALUES($1,$2,'csrf',now()+interval '1 hour')")
            .bind(auth::hash(&cookie))
            .bind(id)
            .execute(&pool)
            .await
            .unwrap();
        users.push((id, cookie));
    }
    let app = duoslav_api::app(state.clone());
    let q = |id: &str, kind: &str, answer: &str, availability: &str| content::Question {
        id: id.into(),
        kind: kind.into(),
        prompt: "TEST ONLY".into(),
        answers: vec![answer.into()],
        explanation: "Synthetic transport check".into(),
        options: vec![],
        words: vec![],
        strict_spelling: false,
        availability: availability.into(),
        ru: Value::Null,
        source_prompt: None,
    };
    let lesson = content::Lesson {
        id: "__readiness__".into(),
        legacy_id: 0,
        level: "P0".into(),
        title: "TEST ONLY media transport".into(),
        recall: "Synthetic".into(),
        explanation: "Synthetic".into(),
        content_version: "synthetic-ready-v1".into(),
        translation_status: "unreviewed".into(),
        questions: vec![
            q("ready-control", "fill", "test", "ready"),
            q("ready-dict", "dict", "Hello", "requires_media"),
        ],
        material: json!({}),
        ru_material: None,
    };
    sqlx::query("INSERT INTO lesson_versions(lesson_id,content_version,payload) VALUES($1,$2,$3)")
        .bind(&lesson.id)
        .bind(&lesson.content_version)
        .bind(serde_json::to_value(&lesson).unwrap())
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query("INSERT INTO current_lessons(lesson_id,content_version,source_version,position) VALUES($1,$2,$2,99999)").bind(&lesson.id).bind(&lesson.content_version).execute(&pool).await.unwrap();
    let old = Uuid::new_v4();
    sqlx::query("INSERT INTO lesson_sessions(id,user_id,lesson_id,content_version,locale) VALUES($1,$2,$3,$4,'tr')").bind(old).bind(users[0].0).bind(&lesson.id).bind(&lesson.content_version).execute(&pool).await.unwrap();
    let (status, old_session) = req(
        &app,
        "GET",
        &format!("/lesson-sessions/{old}"),
        &users[0].1,
        Value::Null,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        old_session["questions"][1]["availability"],
        "requires_media"
    );
    let start = json!({"operation_id":Uuid::new_v4(),"content_version":lesson.content_version,"locale":"tr"});
    let path = format!("/lessons/{}/sessions", lesson.id);
    let (status, new) = req(&app, "POST", &path, &users[0].1, start.clone()).await;
    assert_eq!(status, StatusCode::OK, "{new}");
    assert_eq!(req(&app, "POST", &path, &users[0].1, start).await.1, new);
    let id = new["id"].as_str().unwrap();
    assert_eq!(new["questions"][1]["availability"], "ready");
    assert!(new["questions"][1]["audio"].get("speech_text").is_none());
    assert!(new["questions"][1]["audio"]["variants"]["uk"]["url"].is_string());
    assert_eq!(
        req(
            &app,
            "GET",
            &format!("/lesson-sessions/{id}"),
            &users[1].1,
            Value::Null
        )
        .await
        .0,
        StatusCode::NOT_FOUND
    );
    let answer =
        json!({"operation_id":Uuid::new_v4(),"question_id":"ready-control","value":"test"});
    assert_eq!(
        req(
            &app,
            "POST",
            &format!("/lesson-sessions/{id}/answers"),
            &users[0].1,
            answer
        )
        .await
        .0,
        StatusCode::OK
    );
    let skip =
        json!({"operation_id":Uuid::new_v4(),"question_id":"ready-dict","reason":"cannot_listen"});
    assert_eq!(
        req(
            &app,
            "POST",
            &format!("/lesson-sessions/{id}/skip"),
            &users[0].1,
            skip.clone()
        )
        .await
        .0,
        StatusCode::OK
    );
    assert_eq!(
        req(
            &app,
            "POST",
            &format!("/lesson-sessions/{id}/skip"),
            &users[0].1,
            skip
        )
        .await
        .0,
        StatusCode::OK
    );
    assert_eq!(
        req(
            &app,
            "POST",
            &format!("/lesson-sessions/{id}/answers"),
            &users[0].1,
            json!({"operation_id":Uuid::new_v4(),"question_id":"ready-dict","value":"Hello"})
        )
        .await
        .0,
        StatusCode::CONFLICT
    );
    let (status, result) = req(
        &app,
        "POST",
        &format!("/lesson-sessions/{id}/complete"),
        &users[0].1,
        json!({"operation_id":Uuid::new_v4()}),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{result}");
    assert_eq!(result["question_count"], 1);
    assert_eq!(result["skipped_count"], 1);
    assert_eq!(result["listening_assessed"], false);
    let start =
        json!({"operation_id":Uuid::new_v4(),"level":"L0","exercise":"meaning","locale":"ru"});
    let (status, session) = req(
        &app,
        "POST",
        "/listening/sessions",
        &users[1].1,
        start.clone(),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{session}");
    assert_eq!(session["mode"], "listening");
    assert_eq!(
        req(
            &app,
            "POST",
            "/listening/sessions",
            &users[1].1,
            start.clone()
        )
        .await
        .1,
        session
    );
    let mut conflicting = start;
    conflicting["level"] = json!("L1");
    assert_eq!(
        req(
            &app,
            "POST",
            "/listening/sessions",
            &users[1].1,
            conflicting
        )
        .await
        .0,
        StatusCode::CONFLICT
    );
    for q in session["questions"].as_array().unwrap() {
        assert!(q.get("answers").is_none());
        assert!(q.get("explanation").is_none());
    }
    let speech = Uuid::new_v4();
    sqlx::query("INSERT INTO speech_jobs(id,user_id,operation_id,fingerprint,target,content_type,status,result) VALUES($1,$2,$3,'synthetic','Hello','audio/wav','completed',$4)").bind(speech).bind(users[0].0).bind(Uuid::new_v4()).bind(duoslav_api::speech::compare("Hello","Hello")).execute(&pool).await.unwrap();
    assert_eq!(
        req(
            &app,
            "GET",
            &format!("/speech-jobs/{speech}"),
            &users[0].1,
            Value::Null
        )
        .await
        .0,
        StatusCode::OK
    );
    assert_eq!(
        req(
            &app,
            "GET",
            &format!("/speech-jobs/{speech}"),
            &users[1].1,
            Value::Null
        )
        .await
        .0,
        StatusCode::NOT_FOUND
    );
    // Learner A practised today, B did not answer the new listening session yet.
    assert_eq!(
        duoslav_api::email::enqueue_reminders(&state).await.unwrap(),
        1
    );
    assert_eq!(
        duoslav_api::email::enqueue_reminders(&state).await.unwrap(),
        0
    );
    let row = sqlx::query(
        "SELECT user_id,payload FROM email_jobs WHERE dedupe_key LIKE 'daily-reminder:%'",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(row.get::<Uuid, _>("user_id"), users[1].0);
    assert!(
        row.get::<Value, _>("payload")["subject"]
            .as_str()
            .unwrap()
            .contains("английского")
    );
    assert!(!duoslav_api::email::deliver_one(&state).await.unwrap());
    let legacy_writing = Uuid::new_v4();
    sqlx::query("INSERT INTO writing_submissions(id,user_id,lesson_id,content_version,question_id,locale,body,operation_id,fingerprint) VALUES($1,$2,$3,$4,'legacy-writing','tr','I recieve a letter every day.',$5,'synthetic')").bind(legacy_writing).bind(users[0].0).bind(&lesson.id).bind(&lesson.content_version).bind(Uuid::new_v4()).execute(&pool).await.unwrap();
    assert_eq!(duoslav_api::writing::backfill(&state).await.unwrap(), 1);
    assert_eq!(duoslav_api::writing::backfill(&state).await.unwrap(), 0);
    let legacy =
        sqlx::query("SELECT body,feedback,reviewed_at FROM writing_submissions WHERE id=$1")
            .bind(legacy_writing)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(
        legacy.get::<String, _>("body"),
        "I recieve a letter every day."
    );
    assert_eq!(
        legacy.get::<Value, _>("feedback")["reviewer_type"],
        "local_automatic"
    );
    assert!(
        legacy
            .get::<Option<chrono::DateTime<chrono::Utc>>, _>("reviewed_at")
            .is_none()
    );
    pool.close().await;
    sqlx::query(&format!("DROP SCHEMA {schema} CASCADE"))
        .execute(&base)
        .await
        .unwrap();
    base.close().await;
    std::fs::remove_dir_all(root).unwrap();
}
