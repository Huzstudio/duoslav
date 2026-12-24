//! Calls real Cloudflare Siteverify using public official test keys; never uses real customer keys.
use axum::{
    Router,
    body::Body,
    http::{Request, StatusCode},
};
use duoslav_api::{
    app,
    config::{Config, TEST_SECRETS},
    state,
};
use http_body_util::BodyExt;
use serde_json::{Value, json};
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};
use std::str::FromStr;
use tower::ServiceExt;
use uuid::Uuid;
async fn send(
    router: Router,
    path: &str,
    body: Value,
) -> (StatusCode, axum::http::HeaderMap, Value) {
    let r = router
        .oneshot(
            Request::builder()
                .method("POST")
                .uri(format!("/api/v1{path}"))
                .header("origin", "http://localhost:3300")
                .header("content-type", "application/json")
                .body(Body::from(body.to_string()))
                .unwrap(),
        )
        .await
        .unwrap();
    let code = r.status();
    let h = r.headers().clone();
    let v = serde_json::from_slice(&r.into_body().collect().await.unwrap().to_bytes()).unwrap();
    (code, h, v)
}
async fn mutation(
    router: Router,
    path: &str,
    cookie: &str,
    csrf: &str,
    body: Value,
) -> (StatusCode, Value) {
    let r = router
        .oneshot(
            Request::builder()
                .method("POST")
                .uri(format!("/api/v1{path}"))
                .header("origin", "http://localhost:3300")
                .header("cookie", cookie)
                .header("x-csrf-token", csrf)
                .header("content-type", "application/json")
                .body(Body::from(body.to_string()))
                .unwrap(),
        )
        .await
        .unwrap();
    let status = r.status();
    let v = serde_json::from_slice(&r.into_body().collect().await.unwrap().to_bytes()).unwrap();
    (status, v)
}
#[tokio::test]
#[ignore = "requires disposable TEST_DATABASE_URL and live Cloudflare access; official dummy keys only"]
async fn official_keys_enable_api_registration_login_without_auth_seeding() {
    let url = std::env::var("TEST_DATABASE_URL").expect("TEST_DATABASE_URL");
    assert!(url.split('?').next().unwrap().ends_with("_test"));
    let schema = format!("test_{}", Uuid::new_v4().simple());
    let base = PgPoolOptions::new().connect(&url).await.unwrap();
    sqlx::query(&format!("CREATE SCHEMA {schema}"))
        .execute(&base)
        .await
        .unwrap();
    let opts = PgConnectOptions::from_str(&url)
        .unwrap()
        .options([("search_path", schema.as_str())]);
    let pool = PgPoolOptions::new().connect_with(opts).await.unwrap();
    sqlx::migrate!().run(&pool).await.unwrap();
    let config = |secret: &str| {
        let values = std::collections::HashMap::from([
            ("DATABASE_URL", url.as_str()),
            ("APP_ENV", "test"),
            ("TEST_AUDIO_FIXTURE", "true"),
            ("APP_BASE_URL", "http://localhost:3300"),
            ("TURNSTILE_MODE", "official-test"),
            ("TURNSTILE_SECRET_KEY", secret),
            ("TURNSTILE_EXPECTED_HOSTNAME", "example.com"),
            ("EMAIL_DELIVERY_MODE", "outbox"),
        ]);
        Config::from_values(|key| values.get(key).map(|s| s.to_string())).unwrap()
    };
    let success_state = state(pool.clone(), config(TEST_SECRETS[0])).await;
    let router = app(success_state.clone());
    let email = format!("turnstile-{}@example.test", Uuid::new_v4());
    let credentials = json!({"email":email,"password":"a-real-test-password","locale":"tr","turnstile_token":"XXXX.DUMMY.TOKEN.XXXX"});
    let mut missing = credentials.clone();
    missing.as_object_mut().unwrap().remove("turnstile_token");
    assert_eq!(
        send(router.clone(), "/auth/register", missing).await.0,
        StatusCode::UNPROCESSABLE_ENTITY
    );
    for value in ["", "not-a-dummy-token"] {
        let mut bad = credentials.clone();
        bad["turnstile_token"] = json!(value);
        assert_eq!(
            send(router.clone(), "/auth/register", bad).await.0,
            StatusCode::BAD_REQUEST
        );
    }
    for secret in &TEST_SECRETS[1..] {
        let denied = app(state(pool.clone(), config(secret)).await);
        let (code, _, v) = send(denied, "/auth/register", credentials.clone()).await;
        assert_eq!(code, StatusCode::FORBIDDEN, "{v}");
        assert_eq!(v["error"]["code"], "invalid_turnstile");
    }
    let count: i64 = sqlx::query_scalar("SELECT count(*) FROM users")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(count, 0);
    let (code, headers, registered) =
        send(router.clone(), "/auth/register", credentials.clone()).await;
    assert_eq!(code, StatusCode::OK, "{registered}");
    assert_eq!(registered["email_delivery"], "outbox_not_sent");
    assert_eq!(registered["user"]["email_verified"], false);
    let cookie = headers["set-cookie"].to_str().unwrap();
    assert!(cookie.contains("HttpOnly") && cookie.contains("SameSite=Lax"));
    let hash: String = sqlx::query_scalar("SELECT password_hash FROM users WHERE email=$1")
        .bind(&email)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert!(hash.starts_with("$argon2"));
    assert_ne!(hash, "a-real-test-password");
    let jobs:i64=sqlx::query_scalar("SELECT count(*) FROM email_jobs WHERE status='pending' AND attempts=0 AND provider_id IS NULL").fetch_one(&pool).await.unwrap();
    assert_eq!(jobs, 1);
    assert!(
        !duoslav_api::email::deliver_one(&success_state)
            .await
            .unwrap()
    );
    let mut wrong = credentials.clone();
    wrong["password"] = json!("the-wrong-password");
    assert_eq!(
        send(router.clone(), "/auth/login", wrong).await.0,
        StatusCode::UNAUTHORIZED
    );
    // Challenge failures must also deny password login for an existing real account.
    let mut missing = credentials.clone();
    missing.as_object_mut().unwrap().remove("turnstile_token");
    assert_eq!(
        send(router.clone(), "/auth/login", missing).await.0,
        StatusCode::UNPROCESSABLE_ENTITY
    );
    for token in ["", "not-a-dummy-token"] {
        let mut bad = credentials.clone();
        bad["turnstile_token"] = json!(token);
        let (code, headers, _) = send(router.clone(), "/auth/login", bad).await;
        assert_eq!(code, StatusCode::BAD_REQUEST);
        assert!(!headers.contains_key("set-cookie"));
    }
    let sessions_before: i64 = sqlx::query_scalar("SELECT count(*) FROM auth_sessions")
        .fetch_one(&pool)
        .await
        .unwrap();
    for secret in &TEST_SECRETS[1..] {
        let denied = app(state(pool.clone(), config(secret)).await);
        let (code, headers, value) = send(denied, "/auth/login", credentials.clone()).await;
        assert_eq!(code, StatusCode::FORBIDDEN, "{value}");
        assert_eq!(value["error"]["code"], "invalid_turnstile");
        assert!(!headers.contains_key("set-cookie"));
    }
    let sessions_after: i64 = sqlx::query_scalar("SELECT count(*) FROM auth_sessions")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(sessions_before, sessions_after);
    // Official pass tokens deliberately repeat; the spent key above exercises timeout-or-duplicate.
    let (code, login_headers, logged) =
        send(router.clone(), "/auth/login", credentials.clone()).await;
    assert_eq!(code, StatusCode::OK, "{logged}");
    assert_eq!(logged["user"]["id"], registered["user"]["id"]);
    let cookie = login_headers["set-cookie"]
        .to_str()
        .unwrap()
        .split(';')
        .next()
        .unwrap();
    let me = router
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api/v1/auth/me")
                .header("cookie", cookie)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(me.status(), StatusCode::OK);
    duoslav_api::content::import(&pool).await.unwrap();
    duoslav_api::test_fixture::seed(&success_state)
        .await
        .unwrap();
    duoslav_api::test_fixture::seed(&success_state)
        .await
        .unwrap();
    let get = |uri: &str| {
        Request::builder()
            .uri(uri)
            .header("cookie", cookie)
            .body(Body::empty())
            .unwrap()
    };
    let response = router
        .clone()
        .oneshot(get("/api/v1/lessons/__test_listening__"))
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let fixture: Value =
        serde_json::from_slice(&response.into_body().collect().await.unwrap().to_bytes()).unwrap();
    assert_eq!(fixture["test_only"], true);
    assert_eq!(
        fixture["questions"][1]["audio"]["provenance"],
        "synthetic_test_fixture"
    );
    let response = router
        .clone()
        .oneshot(get("/api/v1/curriculum"))
        .await
        .unwrap();
    let curriculum: Value =
        serde_json::from_slice(&response.into_body().collect().await.unwrap().to_bytes()).unwrap();
    assert_eq!(curriculum["lessons"].as_array().unwrap().len(), 254);
    assert!(!curriculum.to_string().contains("__test_listening__"));
    let wave = router
        .clone()
        .oneshot(get("/api/v1/test-fixtures/listening.wav"))
        .await
        .unwrap();
    assert_eq!(wave.status(), StatusCode::OK);
    assert_eq!(wave.headers()["content-type"], "audio/wav");
    assert_eq!(
        wave.headers()["x-lingo-test-only"],
        "synthetic-non-curriculum"
    );
    assert!(
        wave.into_body()
            .collect()
            .await
            .unwrap()
            .to_bytes()
            .starts_with(b"RIFF")
    );
    let csrf = logged["csrf_token"].as_str().unwrap();
    let (code, session) = mutation(
        router.clone(),
        "/lessons/__test_listening__/sessions",
        cookie,
        csrf,
        json!({"operation_id":Uuid::new_v4(),"content_version":"synthetic-listening-v1"}),
    )
    .await;
    assert_eq!(code, StatusCode::OK, "{session}");
    let sid = session["id"].as_str().unwrap();
    let (code, feedback) = mutation(
        router.clone(),
        &format!("/lesson-sessions/{sid}/answers"),
        cookie,
        csrf,
        json!({"operation_id":Uuid::new_v4(),"question_id":"fixture-control","value":"test"}),
    )
    .await;
    assert_eq!(code, StatusCode::OK);
    assert_eq!(feedback["xp_awarded"], 0);
    assert_eq!(
        mutation(
            router.clone(),
            &format!("/lesson-sessions/{sid}/answers"),
            cookie,
            csrf,
            json!({"operation_id":Uuid::new_v4(),"question_id":"fixture-listening","value":"tone"})
        )
        .await
        .0,
        StatusCode::UNPROCESSABLE_ENTITY
    );
    let skip = json!({"operation_id":Uuid::new_v4(),"question_id":"fixture-listening","reason":"cannot_listen"});
    let path = format!("/lesson-sessions/{sid}/skip");
    let (code, skipped) = mutation(router.clone(), &path, cookie, csrf, skip.clone()).await;
    assert_eq!(code, StatusCode::OK);
    assert_eq!(skipped["result"], "skipped");
    assert_eq!(skipped["xp_awarded"], 0);
    assert_eq!(
        mutation(router.clone(), &path, cookie, csrf, skip).await.1,
        skipped
    );
    let (code, result) = mutation(
        router.clone(),
        &format!("/lesson-sessions/{sid}/complete"),
        cookie,
        csrf,
        json!({"operation_id":Uuid::new_v4()}),
    )
    .await;
    assert_eq!(code, StatusCode::OK);
    assert_eq!(result["skipped_count"], 1);
    assert_eq!(result["xp_awarded"], 0);
    assert_eq!(result["listening_assessed"], false);
    assert_eq!(
        sqlx::query_scalar::<_, i64>("SELECT count(*) FROM completions")
            .fetch_one(&pool)
            .await
            .unwrap(),
        0
    );
    let mut disabled = success_state.config.clone();
    disabled.tests.audio_fixture = false;
    let disabled = app(state(pool.clone(), disabled).await);
    assert_eq!(
        disabled
            .clone()
            .oneshot(get("/api/v1/lessons/__test_listening__"))
            .await
            .unwrap()
            .status(),
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        disabled
            .clone()
            .oneshot(get("/api/v1/test-fixtures/listening.wav"))
            .await
            .unwrap()
            .status(),
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        disabled
            .oneshot(get(&format!("/api/v1/lesson-sessions/{sid}")))
            .await
            .unwrap()
            .status(),
        StatusCode::NOT_FOUND
    );
    let spent = app(state(pool.clone(), config(TEST_SECRETS[2])).await);
    assert_eq!(
        send(spent, "/auth/login", credentials).await.0,
        StatusCode::FORBIDDEN
    );
    pool.close().await;
    base.close().await;
}
