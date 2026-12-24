//! Explicitly run against a disposable database ending in `_test`; no production auth bypass exists.
use axum::{
    Router,
    body::Body,
    http::{Request, StatusCode},
};
use duoslav_api::{app, auth, config::Config, content, state};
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
async fn request(
    app: Router,
    method: &str,
    path: &str,
    cookie: Option<&str>,
    csrf: Option<&str>,
    body: Value,
) -> (StatusCode, Value) {
    let mut r = Request::builder()
        .method(method)
        .uri(format!("/api/v1{path}"))
        .header("origin", "http://localhost:3000")
        .header("content-type", "application/json");
    if let Some(v) = cookie {
        r = r.header("cookie", format!("lingo_session={v}"));
    }
    if let Some(v) = csrf {
        r = r.header("x-csrf-token", v);
    }
    let response = app
        .oneshot(r.body(Body::from(body.to_string())).unwrap())
        .await
        .unwrap();
    let status = response.status();
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    let value = serde_json::from_slice(&bytes)
        .unwrap_or_else(|_| json!({"unstructured":String::from_utf8_lossy(&bytes)}));
    TRACE
        .lock()
        .unwrap()
        .push(json!({"method":method,"path":path,"status":status.as_u16(),"body":value}));
    (status, value)
}
async fn webhook_request(router: Router, id: &str, value: Value) -> StatusCode {
    use base64::Engine;
    use hmac::Mac;
    let raw = value.to_string();
    let time = chrono::Utc::now().timestamp().to_string();
    let mut mac = hmac::Hmac::<sha2::Sha256>::new_from_slice(b"synthetic-test-secret").unwrap();
    mac.update(format!("{id}.{time}.{raw}").as_bytes());
    let sig = base64::engine::general_purpose::STANDARD.encode(mac.finalize().into_bytes());
    router
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v1/webhooks/resend")
                .header("svix-id", id)
                .header("svix-timestamp", time)
                .header("svix-signature", format!("v1,{sig}"))
                .header("content-type", "application/json")
                .body(Body::from(raw))
                .unwrap(),
        )
        .await
        .unwrap()
        .status()
}
#[tokio::test]
#[ignore = "requires TEST_DATABASE_URL pointing to a disposable PostgreSQL database ending in _test"]
async fn real_lesson_isolation_retries_and_persistence() {
    let url = std::env::var("TEST_DATABASE_URL").expect("TEST_DATABASE_URL required");
    assert!(
        url.split('?').next().unwrap().ends_with("_test"),
        "disposable test database required"
    );
    let schema = format!("test_{}", Uuid::new_v4().simple());
    let base = PgPoolOptions::new().connect(&url).await.unwrap();
    sqlx::query(&format!("CREATE SCHEMA {schema}"))
        .execute(&base)
        .await
        .unwrap();
    let opts = PgConnectOptions::from_str(&url)
        .unwrap()
        .options([("search_path", schema.as_str())]);
    let pool = PgPoolOptions::new()
        .max_connections(10)
        .connect_with(opts.clone())
        .await
        .unwrap();
    sqlx::migrate!().run(&pool).await.unwrap();
    assert_eq!(content::import(&pool).await.unwrap(), 254);
    assert_eq!(content::import(&pool).await.unwrap(), 254);
    let preview = content::preview(&pool).await.unwrap();
    assert_eq!(preview["new_version_lesson_ids"], json!([]));
    assert_eq!(preview["current_pointer_update_ids"], json!([]));
    assert_eq!(
        preview["unchanged_lesson_ids"].as_array().unwrap().len(),
        254
    );
    let count: i64 = sqlx::query_scalar("SELECT count(*) FROM lesson_versions")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(count, 254);
    let c = Config {
        database_url: url,
        origin: "http://localhost:3000".into(),
        production: false,
        tests: Default::default(),
        turnstile_secret: None,
        turnstile_hostname: None,
        resend_key: None,
        resend_from: None,
        resend_webhook_secret: Some("whsec_c3ludGhldGljLXRlc3Qtc2VjcmV0".into()),
    };
    let s = state(pool.clone(), c.clone()).await;
    let mut cookies = vec![];
    let csrf = "test-csrf";
    for _ in 0..2 {
        let id = Uuid::new_v4();
        let token = auth::token();
        sqlx::query("INSERT INTO users(id,email,password_hash,locale) VALUES($1,$2,$3,'tr')")
            .bind(id)
            .bind(format!("{id}@example.test"))
            .bind(s.dummy_hash.to_string())
            .execute(&pool)
            .await
            .unwrap();
        sqlx::query("INSERT INTO auth_sessions VALUES($1,$2,$3,now()+interval '1 hour')")
            .bind(auth::hash(&token))
            .bind(id)
            .bind(csrf)
            .execute(&pool)
            .await
            .unwrap();
        cookies.push(token);
    }
    let router = app(s);
    assert_eq!(
        request(router.clone(), "GET", "/progress", None, None, json!({}))
            .await
            .0,
        StatusCode::UNAUTHORIZED
    );
    let (_, path) = request(router.clone(), "GET", "/curriculum", None, None, json!({})).await;
    assert_eq!(path["lessons"][0]["id"], "83");
    assert_eq!(path["lessons"].as_array().unwrap().len(), 254);
    let lesson = content::bundled()
        .lessons
        .into_iter()
        .find(|l| l.id == "83")
        .unwrap();
    let (code, payload) =
        request(router.clone(), "GET", "/lessons/83", None, None, json!({})).await;
    assert_eq!(code, StatusCode::OK);
    assert!(payload["questions"][0].get("answers").is_none());
    let body = json!({"operation_id":Uuid::new_v4(),"content_version":lesson.content_version});
    assert_eq!(
        request(
            router.clone(),
            "POST",
            "/lessons/83/sessions",
            Some(&cookies[0]),
            None,
            body.clone()
        )
        .await
        .0,
        StatusCode::FORBIDDEN
    );
    let (code, session) = request(
        router.clone(),
        "POST",
        "/lessons/83/sessions",
        Some(&cookies[0]),
        Some(csrf),
        body.clone(),
    )
    .await;
    assert_eq!(code, StatusCode::OK, "{session}");
    let sid = session["id"].as_str().unwrap();
    assert_eq!(
        request(
            router.clone(),
            "POST",
            "/lessons/83/sessions",
            Some(&cookies[0]),
            Some(csrf),
            body.clone()
        )
        .await
        .1,
        session
    );
    assert_eq!(
        request(
            router.clone(),
            "GET",
            &format!("/lesson-sessions/{sid}"),
            Some(&cookies[1]),
            None,
            json!({})
        )
        .await
        .0,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        request(
            router.clone(),
            "POST",
            &format!("/lesson-sessions/{sid}/complete"),
            Some(&cookies[0]),
            Some(csrf),
            json!({"operation_id":Uuid::new_v4()})
        )
        .await
        .0,
        StatusCode::CONFLICT
    );
    let listening = lesson.questions.iter().find(|q| q.kind == "dict").unwrap();
    let skip =
        json!({"operation_id":Uuid::new_v4(),"question_id":listening.id,"reason":"cannot_listen"});
    let skip_path = format!("/lesson-sessions/{sid}/skip");
    assert_eq!(
        request(
            router.clone(),
            "POST",
            &skip_path,
            Some(&cookies[1]),
            Some(csrf),
            skip.clone()
        )
        .await
        .0,
        StatusCode::NOT_FOUND
    );
    let (code, skipped) = request(
        router.clone(),
        "POST",
        &skip_path,
        Some(&cookies[0]),
        Some(csrf),
        skip.clone(),
    )
    .await;
    assert_eq!(code, StatusCode::OK, "{skipped}");
    assert_eq!(skipped["result"], "skipped");
    assert_eq!(skipped["xp_awarded"], 0);
    assert_eq!(
        request(
            router.clone(),
            "POST",
            &skip_path,
            Some(&cookies[0]),
            Some(csrf),
            skip
        )
        .await
        .1,
        skipped
    );
    assert_eq!(
        request(
            router.clone(),
            "POST",
            &skip_path,
            Some(&cookies[0]),
            Some(csrf),
            json!({"operation_id":Uuid::new_v4(),"question_id":"83-0","reason":"cannot_listen"})
        )
        .await
        .0,
        StatusCode::BAD_REQUEST
    );
    let resumed = request(
        router.clone(),
        "GET",
        &format!("/lesson-sessions/{sid}"),
        Some(&cookies[0]),
        None,
        json!({}),
    )
    .await
    .1;
    assert_eq!(resumed["skipped_question_ids"], json!([listening.id]));
    assert!(resumed["questions"][0].get("answers").is_none());
    let audio = resumed["questions"]
        .as_array()
        .unwrap()
        .iter()
        .find(|q| q["id"] == listening.id)
        .unwrap();
    assert_eq!(audio["audio"]["status"], "unverified");
    assert_eq!(audio["audio"]["url"], Value::Null);
    let q = lesson
        .questions
        .iter()
        .find(|q| q.availability == "ready")
        .unwrap();
    let path = format!("/lesson-sessions/{sid}/answers");
    let answer = json!({"operation_id":Uuid::new_v4(),"question_id":q.id,"value":q.answers[0]});
    assert_eq!(
        request(
            router.clone(),
            "POST",
            &path,
            Some(&cookies[1]),
            Some(csrf),
            answer.clone()
        )
        .await
        .0,
        StatusCode::NOT_FOUND
    );
    let (a, b) = tokio::join!(
        request(
            router.clone(),
            "POST",
            &path,
            Some(&cookies[0]),
            Some(csrf),
            answer.clone()
        ),
        request(
            router.clone(),
            "POST",
            &path,
            Some(&cookies[0]),
            Some(csrf),
            answer.clone()
        )
    );
    assert_eq!(a.0, StatusCode::OK, "{}", a.1);
    assert_eq!(a, b);
    assert_eq!(a.1["xp_awarded"], 10);
    let mut altered = answer.clone();
    altered["value"] = json!("different answer");
    assert_eq!(
        request(
            router.clone(),
            "POST",
            &path,
            Some(&cookies[0]),
            Some(csrf),
            altered
        )
        .await
        .0,
        StatusCode::CONFLICT
    );
    let mut same_answer = answer.clone();
    same_answer["operation_id"] = json!(Uuid::new_v4());
    assert_eq!(
        request(
            router.clone(),
            "POST",
            &path,
            Some(&cookies[0]),
            Some(csrf),
            same_answer
        )
        .await
        .1,
        a.1
    );
    for other in lesson
        .questions
        .iter()
        .filter(|other| other.availability == "ready" && other.id != q.id)
    {
        let (code, v) = request(
            router.clone(),
            "POST",
            &path,
            Some(&cookies[0]),
            Some(csrf),
            json!({"operation_id":Uuid::new_v4(),"question_id":other.id,"value":other.answers[0]}),
        )
        .await;
        assert_eq!(code, StatusCode::OK, "{v}");
        assert_eq!(v["result"], "correct");
    }
    let complete_path = format!("/lesson-sessions/{sid}/complete");
    let completion = json!({"operation_id":Uuid::new_v4()});
    let (code, v) = request(
        router.clone(),
        "POST",
        &complete_path,
        Some(&cookies[0]),
        Some(csrf),
        completion.clone(),
    )
    .await;
    assert_eq!(code, StatusCode::OK, "{v}");
    assert_eq!(v["completed"], true);
    assert_eq!(
        request(
            router.clone(),
            "POST",
            &complete_path,
            Some(&cookies[0]),
            Some(csrf),
            completion
        )
        .await
        .1,
        v
    );
    let progress = request(
        router.clone(),
        "GET",
        "/progress",
        Some(&cookies[0]),
        None,
        json!({}),
    )
    .await
    .1;
    assert_eq!(progress["completed_lesson_ids"], json!(["83"]));
    let ready_count = lesson
        .questions
        .iter()
        .filter(|q| q.availability == "ready")
        .count();
    assert_eq!(progress["xp"], ready_count * 10);
    assert_eq!(
        request(
            router.clone(),
            "GET",
            "/progress",
            Some(&cookies[1]),
            None,
            json!({})
        )
        .await
        .1["xp"],
        0
    );
    let pool2 = PgPoolOptions::new()
        .connect_with(opts.clone())
        .await
        .unwrap();
    let restarted = app(state(pool2.clone(), c.clone()).await);
    assert_eq!(
        request(
            restarted,
            "GET",
            "/progress",
            Some(&cookies[0]),
            None,
            json!({})
        )
        .await
        .1,
        progress
    );
    let (code, ru_lesson) = request(
        router.clone(),
        "GET",
        "/lessons/83?locale=ru",
        None,
        None,
        json!({}),
    )
    .await;
    assert_eq!(code, StatusCode::OK);
    assert_eq!(ru_lesson["locale"], "ru");
    assert!(ru_lesson["teaching"]["vocabulary"].is_array());
    let (_,ru_session)=request(router.clone(),"POST","/lessons/83/sessions",Some(&cookies[0]),Some(csrf),json!({"operation_id":Uuid::new_v4(),"content_version":lesson.content_version,"locale":"ru"})).await;
    assert_eq!(ru_session["locale"], "ru");
    let ru_sid = ru_session["id"].as_str().unwrap();
    let (code, ru_feedback) = request(
        router.clone(),
        "POST",
        &format!("/lesson-sessions/{ru_sid}/answers"),
        Some(&cookies[0]),
        Some(csrf),
        json!({"operation_id":Uuid::new_v4(),"question_id":"83-13","value":"Увидимся позже!"}),
    )
    .await;
    assert_eq!(code, StatusCode::OK, "{ru_feedback}");
    assert_eq!(ru_feedback["result"], "correct");
    let small_pool = PgPoolOptions::new()
        .max_connections(1)
        .acquire_timeout(std::time::Duration::from_secs(2))
        .connect_with(opts)
        .await
        .unwrap();
    let small_router = app(state(small_pool.clone(), c).await);
    let (code, small_session) = request(
        small_router.clone(),
        "POST",
        "/lessons/83/sessions",
        Some(&cookies[0]),
        Some(csrf),
        json!({"operation_id":Uuid::new_v4(),"content_version":lesson.content_version}),
    )
    .await;
    assert_eq!(code, StatusCode::OK, "{small_session}");
    assert_eq!(
        request(
            small_router,
            "GET",
            "/progress",
            Some(&cookies[0]),
            None,
            json!({})
        )
        .await
        .0,
        StatusCode::OK
    );
    small_pool.close().await;
    // Provider absence returns explicit 503 and does not create an account.
    let (code,v)=request(router.clone(),"POST","/auth/register",None,None,json!({"email":"new@example.test","password":"long-test-password","turnstile_token":"unverified"})).await;
    assert_eq!(code, StatusCode::SERVICE_UNAVAILABLE, "{v}");
    let rows = sqlx::query("SELECT question_id,interval_days FROM reviews")
        .fetch_all(&pool)
        .await
        .unwrap();
    assert!(rows.iter().all(|r| r.get::<i32, _>("interval_days")
        == if r.get::<String, _>("question_id") == "83-13" {
            2
        } else {
            1
        }));
    assert_eq!(
        request(
            router.clone(),
            "GET",
            "/reviews",
            Some(&cookies[1]),
            None,
            json!({})
        )
        .await
        .1["items"],
        json!([])
    );
    let pref = json!({"locale":"ru","timezone":"Europe/Moscow","daily_goal":50,"english_variant":"british","study_minutes":15});
    assert_eq!(
        request(
            router.clone(),
            "PUT",
            "/preferences",
            Some(&cookies[0]),
            None,
            pref.clone()
        )
        .await
        .0,
        StatusCode::FORBIDDEN
    );
    let updated = request(
        router.clone(),
        "PUT",
        "/preferences",
        Some(&cookies[0]),
        Some(csrf),
        pref.clone(),
    )
    .await;
    assert_eq!(updated.0, StatusCode::OK);
    for (k, v) in pref.as_object().unwrap() {
        assert_eq!(&updated.1[k], v);
    }
    assert_eq!(
        request(
            router.clone(),
            "GET",
            "/preferences",
            Some(&cookies[1]),
            None,
            json!({})
        )
        .await
        .1["locale"],
        "tr"
    );
    let mut invalid = pref.clone();
    invalid["timezone"] = json!("Not/A_Zone");
    assert_eq!(
        request(
            router.clone(),
            "PUT",
            "/preferences",
            Some(&cookies[0]),
            Some(csrf),
            invalid
        )
        .await
        .0,
        StatusCode::BAD_REQUEST
    );
    let (code, v) = request(
        router.clone(),
        "GET",
        "/lesson-sessions/not-a-uuid",
        Some(&cookies[0]),
        None,
        json!({}),
    )
    .await;
    assert_eq!(code, StatusCode::BAD_REQUEST);
    assert!(v["error"]["request_id"].is_string());
    // Explicit wrong-origin request cannot mutate an owned session.
    let response = router
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri(format!("/api/v1/lesson-sessions/{sid}/complete"))
                .header("origin", "https://evil.example")
                .header("cookie", format!("lingo_session={}", cookies[0]))
                .header("x-csrf-token", csrf)
                .header("content-type", "application/json")
                .body(Body::from(
                    json!({"operation_id":Uuid::new_v4()}).to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::FORBIDDEN);
    let owner: Uuid = sqlx::query_scalar("SELECT user_id FROM auth_sessions WHERE token_hash=$1")
        .bind(auth::hash(&cookies[0]))
        .fetch_one(&pool)
        .await
        .unwrap();
    let media = Uuid::new_v4();
    sqlx::query("INSERT INTO media_uploads(id,user_id,operation_id,fingerprint,bucket,purpose,content_type,size_bytes,sha256,status) VALUES($1,$2,$3,'fixture','private','recording','audio/webm',100,$4,'ready')").bind(media).bind(owner).bind(Uuid::new_v4()).bind("a".repeat(64)).execute(&pool).await.unwrap();
    assert_eq!(
        request(
            router.clone(),
            "GET",
            &format!("/media/{media}/download"),
            Some(&cookies[1]),
            None,
            json!({})
        )
        .await
        .0,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        request(
            router.clone(),
            "POST",
            &format!("/media/uploads/{media}/complete"),
            Some(&cookies[1]),
            Some(csrf),
            json!({})
        )
        .await
        .0,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        request(
            router.clone(),
            "DELETE",
            &format!("/media/{media}"),
            Some(&cookies[1]),
            Some(csrf),
            json!({})
        )
        .await
        .0,
        StatusCode::NOT_FOUND
    );
    let(code,_)=request(router.clone(),"POST","/media/uploads",Some(&cookies[0]),Some(csrf),json!({"operation_id":Uuid::new_v4(),"purpose":"lesson","content_type":"audio/mpeg","size_bytes":100,"sha256":"a".repeat(64)})).await;
    assert_eq!(code, StatusCode::FORBIDDEN);
    assert_eq!(
        request(
            router.clone(),
            "GET",
            "/admin/lessons/83",
            Some(&cookies[0]),
            None,
            json!({})
        )
        .await
        .0,
        StatusCode::FORBIDDEN
    );
    let admin_id: Uuid =
        sqlx::query_scalar("SELECT user_id FROM auth_sessions WHERE token_hash=$1")
            .bind(auth::hash(&cookies[1]))
            .fetch_one(&pool)
            .await
            .unwrap();
    sqlx::query("UPDATE users SET role='editor' WHERE id=$1")
        .bind(owner)
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query("UPDATE users SET role='admin' WHERE id=$1")
        .bind(admin_id)
        .execute(&pool)
        .await
        .unwrap();
    let (_, old_session) = request(
        router.clone(),
        "POST",
        "/lessons/83/sessions",
        Some(&cookies[0]),
        Some(csrf),
        json!({"operation_id":Uuid::new_v4(),"content_version":lesson.content_version}),
    )
    .await;
    let (_, mut raw) = request(
        router.clone(),
        "GET",
        "/admin/lessons/83",
        Some(&cookies[0]),
        None,
        json!({}),
    )
    .await;
    raw["questions"][0]["answers"] = json!(["Reviewed canonical greeting"]);
    if !raw["questions"][0]["options"]
        .as_array()
        .unwrap()
        .is_empty()
    {
        raw["questions"][0]["options"] = json!(["Reviewed canonical greeting", "Wrong choice"]);
    }
    let(code,draft)=request(router.clone(),"POST","/admin/lessons/83/drafts",Some(&cookies[0]),Some(csrf),json!({"base_version":lesson.content_version,"payload":raw,"reason":"Test correction with a preserved source reference"})).await;
    assert_eq!(code, StatusCode::OK, "{draft}");
    let draft_id = draft["draft_id"].as_str().unwrap();
    let publish_path = format!("/admin/drafts/{draft_id}/publish");
    let review = json!({"review_note":"Reviewed correction in an isolated test fixture"});
    assert_eq!(
        request(
            router.clone(),
            "POST",
            &publish_path,
            Some(&cookies[0]),
            Some(csrf),
            review.clone()
        )
        .await
        .0,
        StatusCode::FORBIDDEN
    );
    assert_eq!(
        request(
            router.clone(),
            "GET",
            &format!("/admin/drafts/{draft_id}"),
            Some(&cookies[1]),
            None,
            json!({})
        )
        .await
        .0,
        StatusCode::OK
    );
    let (code, published) = request(
        router.clone(),
        "POST",
        &publish_path,
        Some(&cookies[1]),
        Some(csrf),
        review.clone(),
    )
    .await;
    assert_eq!(code, StatusCode::OK, "{published}");
    assert_eq!(
        request(
            router.clone(),
            "POST",
            &publish_path,
            Some(&cookies[1]),
            Some(csrf),
            review
        )
        .await
        .1,
        published
    );
    assert_eq!(
        content::preview(&pool).await.unwrap()["protected_editorial_lesson_ids"],
        json!(["83"])
    );
    content::import(&pool).await.unwrap();
    let current = content::get(&pool, "83", None).await.unwrap();
    assert_eq!(current.content_version, published["content_version"]);
    assert_ne!(current.content_version, lesson.content_version);
    assert_eq!(
        request(
            router.clone(),
            "POST",
            "/lessons/83/sessions",
            Some(&cookies[0]),
            Some(csrf),
            json!({"operation_id":Uuid::new_v4(),"content_version":lesson.content_version})
        )
        .await
        .0,
        StatusCode::CONFLICT
    );
    let old_sid = old_session["id"].as_str().unwrap();
    let first = &lesson.questions[0];
    let (code, assessment) = request(
        router.clone(),
        "POST",
        &format!("/lesson-sessions/{old_sid}/answers"),
        Some(&cookies[0]),
        Some(csrf),
        json!({"operation_id":Uuid::new_v4(),"question_id":first.id,"value":first.answers[0]}),
    )
    .await;
    assert_eq!(code, StatusCode::OK, "{assessment}");
    assert_eq!(assessment["result"], "correct");
    let delivery = json!({"type":"email.delivered","created_at":"2026-11-01T10:00:00Z","data":{"email_id":"synthetic-provider-id"}});
    assert_eq!(
        webhook_request(router.clone(), "synthetic-event-1", delivery.clone()).await,
        StatusCode::OK
    );
    assert_eq!(
        webhook_request(router.clone(), "synthetic-event-1", delivery.clone()).await,
        StatusCode::OK
    );
    let mut changed = delivery.clone();
    changed["type"] = json!("email.bounced");
    assert_eq!(
        webhook_request(router.clone(), "synthetic-event-1", changed).await,
        StatusCode::CONFLICT
    );
    let job = Uuid::new_v4();
    sqlx::query("INSERT INTO email_jobs(id,user_id,dedupe_key,payload,status,provider_id) VALUES($1,$2,$3,'{}'::jsonb,'accepted','synthetic-provider-id')").bind(job).bind(owner).bind(format!("test:{job}")).execute(&pool).await.unwrap();
    duoslav_api::email::reconcile_delivery(&pool).await.unwrap();
    let status: String = sqlx::query_scalar("SELECT delivery_status FROM email_jobs WHERE id=$1")
        .bind(job)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(status, "delivered");
    let earlier = json!({"type":"email.bounced","created_at":"2026-11-01T09:00:00Z","data":{"email_id":"synthetic-provider-id"}});
    assert_eq!(
        webhook_request(router.clone(), "synthetic-event-2", earlier).await,
        StatusCode::OK
    );
    duoslav_api::email::reconcile_delivery(&pool).await.unwrap();
    let status: String = sqlx::query_scalar("SELECT delivery_status FROM email_jobs WHERE id=$1")
        .bind(job)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(status, "delivered");
    let (_, large) = request(
        router.clone(),
        "GET",
        "/admin/lessons/251",
        Some(&cookies[0]),
        None,
        json!({}),
    )
    .await;
    let large_draft = json!({"base_version":large["content_version"],"payload":large,"reason":"Review the preserved source content and explanation. ".repeat(30)});
    assert!(large_draft.to_string().len() > 32768);
    let (code, result) = request(
        router.clone(),
        "POST",
        "/admin/lessons/251/drafts",
        Some(&cookies[0]),
        Some(csrf),
        large_draft,
    )
    .await;
    assert_eq!(code, StatusCode::OK, "{result}");
    let account = request(
        router.clone(),
        "GET",
        "/auth/me",
        Some(&cookies[0]),
        None,
        json!({}),
    )
    .await
    .1;
    assert_eq!(account["user"]["onboarded"], false);
    assert_eq!(account["user"]["role"], "editor");
    assert!(account["user"]["created_at"].is_string());
    assert_eq!(
        request(
            router.clone(),
            "PATCH",
            "/profile",
            Some(&cookies[0]),
            Some(csrf),
            json!({"display_name":"  Ada  "})
        )
        .await
        .1["display_name"],
        "Ada"
    );
    assert_eq!(
        request(
            router.clone(),
            "PATCH",
            "/profile",
            Some(&cookies[0]),
            Some(csrf),
            json!({"display_name":"Ada","role":"admin"})
        )
        .await
        .0,
        StatusCode::UNPROCESSABLE_ENTITY
    );
    let onboarding = json!({"goal":"travel","study_minutes":15,"daily_goal":30,"english_variant":"british","timezone":"Europe/Istanbul","start":"beginning"});
    assert_eq!(
        request(
            router.clone(),
            "POST",
            "/onboarding/complete",
            Some(&cookies[0]),
            None,
            onboarding.clone()
        )
        .await
        .0,
        StatusCode::FORBIDDEN
    );
    assert_eq!(
        request(
            router.clone(),
            "POST",
            "/onboarding/complete",
            Some(&cookies[0]),
            Some(csrf),
            onboarding
        )
        .await
        .1["onboarded"],
        true
    );
    let presentation = json!({"theme":"dark","sound":false,"reduced_motion":true,"slow_audio":true,"reminders":true});
    assert_eq!(
        request(
            router.clone(),
            "PATCH",
            "/preferences",
            Some(&cookies[0]),
            Some(csrf),
            presentation
        )
        .await
        .1["theme"],
        "dark"
    );
    assert_eq!(
        request(
            router.clone(),
            "PATCH",
            "/preferences",
            Some(&cookies[0]),
            Some(csrf),
            json!({"theme":"invalid"})
        )
        .await
        .0,
        StatusCode::BAD_REQUEST
    );
    let fresh = app(state(
        pool.clone(),
        Config {
            database_url: String::new(),
            origin: "http://localhost:3000".into(),
            production: false,
            tests: Default::default(),
            turnstile_secret: None,
            turnstile_hostname: None,
            resend_key: None,
            resend_from: None,
            resend_webhook_secret: None,
        },
    )
    .await);
    assert_eq!(
        request(
            fresh,
            "GET",
            "/preferences",
            Some(&cookies[0]),
            None,
            json!({})
        )
        .await
        .1["reduced_motion"],
        true
    );
    assert_eq!(
        request(
            router.clone(),
            "GET",
            "/auth/me",
            Some(&cookies[1]),
            None,
            json!({})
        )
        .await
        .1["user"]["display_name"],
        Value::Null
    );
    for mode in ["placement", "vocabulary", "review"] {
        // Each scenario represents a separate practice visit, not 160 requests in one minute.
        sqlx::query("DELETE FROM rate_limits WHERE bucket=$1")
            .bind(format!("practice-answer:{owner}"))
            .execute(&pool)
            .await
            .unwrap();
        if mode == "review" {
            sqlx::query("UPDATE reviews SET due_at=now()-interval '1 day' WHERE user_id=$1")
                .bind(owner)
                .execute(&pool)
                .await
                .unwrap();
        }
        let body = json!({"operation_id":Uuid::new_v4(),"locale":"tr"});
        let path = match mode {
            "placement" => "/placement/sessions",
            "vocabulary" => "/vocabulary/sessions",
            _ => "/review/sessions",
        };
        let (code, session) = request(
            router.clone(),
            "POST",
            path,
            Some(&cookies[0]),
            Some(csrf),
            body.clone(),
        )
        .await;
        assert_eq!(code, StatusCode::OK, "{session}");
        assert_eq!(
            request(
                router.clone(),
                "POST",
                path,
                Some(&cookies[0]),
                Some(csrf),
                body
            )
            .await
            .1,
            session
        );
        let sid = session["id"].as_str().unwrap();
        assert!(!session["questions"].as_array().unwrap().is_empty());
        assert!(session["questions"][0].get("answers").is_none());
        assert_eq!(
            request(
                router.clone(),
                "GET",
                &format!("/practice-sessions/{sid}"),
                Some(&cookies[1]),
                None,
                json!({})
            )
            .await
            .0,
            StatusCode::NOT_FOUND
        );
        assert_eq!(
            request(
                router.clone(),
                "POST",
                &format!("/practice-sessions/{sid}/complete"),
                Some(&cookies[0]),
                Some(csrf),
                json!({"operation_id":Uuid::new_v4()})
            )
            .await
            .0,
            StatusCode::CONFLICT
        );
        let items: Value =
            sqlx::query_scalar("SELECT questions FROM practice_sessions WHERE id=$1")
                .bind(Uuid::parse_str(sid).unwrap())
                .fetch_one(&pool)
                .await
                .unwrap();
        for item in items.as_array().unwrap() {
            let q = &item["question"];
            let answer = json!({"operation_id":Uuid::new_v4(),"question_id":q["id"],"value":q["answers"][0]});
            let path = format!("/practice-sessions/{sid}/answers");
            let (code, result) = request(
                router.clone(),
                "POST",
                &path,
                Some(&cookies[0]),
                Some(csrf),
                answer.clone(),
            )
            .await;
            assert_eq!(code, StatusCode::OK, "{result}");
            assert_eq!(result["result"], "correct");
            assert_eq!(
                request(
                    router.clone(),
                    "POST",
                    &path,
                    Some(&cookies[0]),
                    Some(csrf),
                    answer.clone()
                )
                .await
                .1,
                result
            );
            let mut changed = answer;
            changed["value"] = json!("changed");
            assert_eq!(
                request(
                    router.clone(),
                    "POST",
                    &path,
                    Some(&cookies[0]),
                    Some(csrf),
                    changed
                )
                .await
                .0,
                StatusCode::CONFLICT
            );
        }
        let complete = json!({"operation_id":Uuid::new_v4()});
        let path = format!("/practice-sessions/{sid}/complete");
        let (code, result) = request(
            router.clone(),
            "POST",
            &path,
            Some(&cookies[0]),
            Some(csrf),
            complete.clone(),
        )
        .await;
        assert_eq!(code, StatusCode::OK, "{result}");
        assert_eq!(result["xp_awarded"], 0);
        assert_eq!(
            request(
                router.clone(),
                "POST",
                &path,
                Some(&cookies[0]),
                Some(csrf),
                complete
            )
            .await
            .1,
            result
        );
        if mode == "placement" {
            assert_eq!(result["placement"]["level"], "L4");
            assert_eq!(result["placement"]["diagnostic_only"], true);
        }
    }
    let (code, vocab) = request(
        router.clone(),
        "GET",
        "/vocabulary?search=married",
        Some(&cookies[0]),
        None,
        json!({}),
    )
    .await;
    assert_eq!(code, StatusCode::OK);
    assert!(vocab["total"].as_i64().unwrap() > 0);
    assert_eq!(
        request(
            router.clone(),
            "GET",
            "/auth/me",
            Some(&cookies[0]),
            None,
            json!({})
        )
        .await
        .1["user"]["placement"]["level"],
        "L4"
    );
    let count: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM vocabulary_reviews WHERE user_id=$1 AND interval_days=1",
    )
    .bind(owner)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(count, 20);
    let put = json!({"locale":"ru","timezone":"Europe/Moscow","daily_goal":50,"english_variant":"british","study_minutes":15,"theme":"light","sound":true,"goal":"work"});
    let (code, p) = request(
        router.clone(),
        "PUT",
        "/preferences",
        Some(&cookies[0]),
        Some(csrf),
        put,
    )
    .await;
    assert_eq!(code, StatusCode::OK, "{p}");
    assert_eq!(p["theme"], "light");
    assert_eq!(p["goal"], "work");
    assert_eq!(p["onboarded"], true);
    let report = json!({"operation_id":Uuid::new_v4(),"lesson_id":"83","content_version":lesson.content_version,"question_id":"83-0","kind":"answer_rejected","message":"Please review this accepted greeting alternative","submitted":"Hello"});
    let (code, reported) = request(
        router.clone(),
        "POST",
        "/reports",
        Some(&cookies[0]),
        Some(csrf),
        report.clone(),
    )
    .await;
    assert_eq!(code, StatusCode::OK, "{reported}");
    assert_eq!(
        request(
            router.clone(),
            "POST",
            "/reports",
            Some(&cookies[0]),
            Some(csrf),
            report.clone()
        )
        .await
        .1,
        reported
    );
    let mut changed = report;
    changed["message"] = json!("Different message");
    assert_eq!(
        request(
            router.clone(),
            "POST",
            "/reports",
            Some(&cookies[0]),
            Some(csrf),
            changed
        )
        .await
        .0,
        StatusCode::CONFLICT
    );
    assert_eq!(
        request(
            router.clone(),
            "GET",
            "/reports",
            Some(&cookies[1]),
            None,
            json!({})
        )
        .await
        .1["items"],
        json!([])
    );
    let path = format!("/admin/reports/{}", reported["id"].as_str().unwrap());
    sqlx::query("UPDATE users SET role='learner' WHERE id=$1")
        .bind(owner)
        .execute(&pool)
        .await
        .unwrap();
    assert_eq!(
        request(
            router.clone(),
            "GET",
            "/admin/lessons",
            Some(&cookies[0]),
            None,
            json!({})
        )
        .await
        .0,
        StatusCode::FORBIDDEN
    );
    assert_eq!(
        request(
            router.clone(),
            "PATCH",
            &path,
            Some(&cookies[0]),
            Some(csrf),
            json!({"status":"resolved","resolution":"Reviewed source answer"})
        )
        .await
        .0,
        StatusCode::FORBIDDEN
    );
    assert_eq!(
        request(
            router.clone(),
            "PATCH",
            &path,
            Some(&cookies[1]),
            Some(csrf),
            json!({"status":"resolved","resolution":"Reviewed source answer"})
        )
        .await
        .1["status"],
        "resolved"
    );
    assert_eq!(
        request(
            router.clone(),
            "GET",
            "/admin/lessons",
            Some(&cookies[1]),
            None,
            json!({})
        )
        .await
        .1["items"]
            .as_array()
            .unwrap()
            .len(),
        254
    );
    let verify_token = auth::token();
    sqlx::query(
        "INSERT INTO account_tokens VALUES($1,$2,'verify',now()+interval '10 minutes',NULL)",
    )
    .bind(auth::hash(&verify_token))
    .bind(owner)
    .execute(&pool)
    .await
    .unwrap();
    assert_eq!(
        request(
            router.clone(),
            "POST",
            "/auth/verify",
            None,
            None,
            json!({"token":verify_token})
        )
        .await
        .0,
        StatusCode::OK
    );
    assert_eq!(
        request(
            router.clone(),
            "POST",
            "/auth/verify",
            None,
            None,
            json!({"token":verify_token})
        )
        .await
        .0,
        StatusCode::BAD_REQUEST
    );
    let expired = auth::token();
    sqlx::query("INSERT INTO account_tokens VALUES($1,$2,'reset',now()-interval '1 minute',NULL)")
        .bind(auth::hash(&expired))
        .bind(owner)
        .execute(&pool)
        .await
        .unwrap();
    assert_eq!(
        request(
            router.clone(),
            "POST",
            "/auth/password-reset/consume",
            None,
            None,
            json!({"token":expired,"password":"a-new-test-password"})
        )
        .await
        .0,
        StatusCode::BAD_REQUEST
    );
    let reset_token = auth::token();
    sqlx::query(
        "INSERT INTO account_tokens VALUES($1,$2,'reset',now()+interval '10 minutes',NULL)",
    )
    .bind(auth::hash(&reset_token))
    .bind(owner)
    .execute(&pool)
    .await
    .unwrap();
    assert_eq!(
        request(
            router.clone(),
            "POST",
            "/auth/password-reset/consume",
            None,
            None,
            json!({"token":reset_token,"password":"a-new-test-password"})
        )
        .await
        .0,
        StatusCode::OK
    );
    assert_eq!(
        request(
            router.clone(),
            "GET",
            "/auth/me",
            Some(&cookies[0]),
            None,
            json!({})
        )
        .await
        .0,
        StatusCode::UNAUTHORIZED
    );
    assert_eq!(
        request(
            router.clone(),
            "POST",
            "/auth/password-reset/consume",
            None,
            None,
            json!({"token":reset_token,"password":"a-new-test-password"})
        )
        .await
        .0,
        StatusCode::BAD_REQUEST
    );
    // Establish a fresh cookie after password reset, then exercise authenticated deletion.
    let delete_cookie = auth::token();
    sqlx::query("INSERT INTO auth_sessions VALUES($1,$2,$3,now()+interval '1 hour')")
        .bind(auth::hash(&delete_cookie))
        .bind(owner)
        .bind(csrf)
        .execute(&pool)
        .await
        .unwrap();
    assert_eq!(
        request(
            router.clone(),
            "DELETE",
            "/account",
            Some(&delete_cookie),
            Some(csrf),
            json!({"password":"wrong-password"})
        )
        .await
        .0,
        StatusCode::UNAUTHORIZED
    );
    assert_eq!(
        request(
            router.clone(),
            "DELETE",
            "/account",
            Some(&delete_cookie),
            None,
            json!({"password":"a-new-test-password"})
        )
        .await
        .0,
        StatusCode::FORBIDDEN
    );
    // A pending synthetic object proves missing R2 credentials retain durable cleanup, not false deletion.
    let (code, deleted) = request(
        router.clone(),
        "DELETE",
        "/account",
        Some(&delete_cookie),
        Some(csrf),
        json!({"password":"a-new-test-password"}),
    )
    .await;
    assert_eq!(code, StatusCode::OK, "{deleted}");
    assert_eq!(deleted["cleanup_pending"], true);
    assert_eq!(
        request(
            router.clone(),
            "GET",
            "/auth/me",
            Some(&delete_cookie),
            None,
            json!({})
        )
        .await
        .0,
        StatusCode::UNAUTHORIZED
    );
    let cooling: bool = sqlx::query_scalar(
        "SELECT available_at>now()+interval '5 minutes' FROM account_cleanup WHERE user_id=$1",
    )
    .bind(owner)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert!(cooling);
    sqlx::query("UPDATE account_cleanup SET available_at=now() WHERE user_id=$1")
        .bind(owner)
        .execute(&pool)
        .await
        .unwrap();
    assert!(
        duoslav_api::account::cleanup_one(
            &state(
                pool.clone(),
                Config {
                    database_url: String::new(),
                    origin: "http://localhost:3000".into(),
                    production: false,
                    tests: Default::default(),
                    turnstile_secret: None,
                    turnstile_hostname: None,
                    resend_key: None,
                    resend_from: None,
                    resend_webhook_secret: None
                }
            )
            .await
        )
        .await
        .is_err()
    );
    let count: i64 = sqlx::query_scalar("SELECT count(*) FROM lesson_sessions WHERE user_id=$1")
        .bind(owner)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(count, 0);
    let count: i64 = sqlx::query_scalar("SELECT count(*) FROM content_reports WHERE user_id=$1")
        .bind(owner)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(count, 0);
    let email: String = sqlx::query_scalar("SELECT email FROM users WHERE id=$1")
        .bind(owner)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert!(email.ends_with("@invalid"));
    let tombstone:Value=sqlx::query_scalar("SELECT jsonb_build_object('placement',placement_result,'goal',learning_goal,'name',display_name,'role',role) FROM users WHERE id=$1").bind(owner).fetch_one(&pool).await.unwrap();
    assert_eq!(
        tombstone,
        json!({"placement":null,"goal":null,"name":null,"role":"learner"})
    );
    // Synthetic-only test cleanup marks object work complete, then verifies cascade/audit compatibility.
    sqlx::query("UPDATE account_cleanup SET objects='[]',available_at=now() WHERE user_id=$1")
        .bind(owner)
        .execute(&pool)
        .await
        .unwrap();
    duoslav_api::account::cleanup_one(
        &state(
            pool.clone(),
            Config {
                database_url: String::new(),
                origin: "http://localhost:3000".into(),
                production: false,
                tests: Default::default(),
                turnstile_secret: None,
                turnstile_hostname: None,
                resend_key: None,
                resend_from: None,
                resend_webhook_secret: None,
            },
        )
        .await,
    )
    .await
    .unwrap();
    assert_eq!(
        sqlx::query_scalar::<_, i64>("SELECT count(*) FROM users WHERE id=$1")
            .bind(owner)
            .fetch_one(&pool)
            .await
            .unwrap(),
        0
    );
    assert_eq!(
        request(
            router.clone(),
            "GET",
            "/auth/me",
            Some(&cookies[1]),
            None,
            json!({})
        )
        .await
        .0,
        StatusCode::OK
    );
    if let Ok(path) = std::env::var("TEST_API_TRACE_PATH") {
        std::fs::write(path, serde_json::to_vec(&*TRACE.lock().unwrap()).unwrap()).unwrap();
    }
    pool2.close().await;
    pool.close().await;
    base.close().await;
}
