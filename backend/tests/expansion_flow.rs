//! Real PostgreSQL coverage for original content; never touches production data.
use axum::{
    Router,
    body::Body,
    http::{Request, StatusCode},
};
use duoslav_api::{app, auth, config::Config, content, expansion, state};
use http_body_util::BodyExt;
use serde_json::{Value, json};
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};
use std::str::FromStr;
use tower::ServiceExt;
use uuid::Uuid;
static TRACE: std::sync::Mutex<Vec<Value>> = std::sync::Mutex::new(Vec::new());
async fn send(
    router: Router,
    method: &str,
    path: &str,
    cookie: Option<&str>,
    body: Value,
) -> (StatusCode, Value) {
    let mut r = Request::builder()
        .method(method)
        .uri(format!("/api/v1{path}"))
        .header("origin", "http://localhost:3000")
        .header("content-type", "application/json");
    if let Some(c) = cookie {
        r = r
            .header("cookie", format!("lingo_session={c}"))
            .header("x-csrf-token", "csrf");
    }
    let response = router
        .oneshot(r.body(Body::from(body.to_string())).unwrap())
        .await
        .unwrap();
    let status = response.status();
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    let payload: Value = serde_json::from_slice(&bytes).unwrap();
    TRACE
        .lock()
        .unwrap()
        .push(json!({"method":method,"path":path,"status":status.as_u16(),"body":payload.clone()}));
    (status, payload)
}
#[tokio::test]
#[ignore = "requires disposable TEST_DATABASE_URL ending in _test"]
async fn original_courses_import_assess_resume_and_preserve_legacy() {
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
    let original = content::get(&pool, "83", None).await.unwrap();
    assert_eq!(
        expansion::import(&pool, true).await.unwrap()["added"]
            .as_array()
            .unwrap()
            .len(),
        81
    );
    let count: i64 = sqlx::query_scalar("SELECT count(*) FROM current_lessons")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(count, 254);
    expansion::import(&pool, false).await.unwrap();
    assert_eq!(
        expansion::import(&pool, false).await.unwrap()["added"],
        json!([])
    );
    assert_eq!(
        content::get(&pool, "83", None)
            .await
            .unwrap()
            .content_version,
        original.content_version
    );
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
    let mut cookies = vec![];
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
        cookies.push(cookie);
    }
    let router = app(st);
    let (status, cur) = send(
        router.clone(),
        "GET",
        "/curriculum?locale=ru",
        None,
        json!(null),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(cur["lessons"].as_array().unwrap().len(), 335);
    let newmodules = cur["modules"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|m| m["id"].as_str().unwrap().starts_with("skills-"))
        .count();
    assert_eq!(newmodules, 17);
    // Original lessons follow their own level's legacy lessons instead of trailing after C1.
    let order = ["P0", "L0", "L1", "L2", "L3", "L4", "L5"];
    let ranks: Vec<usize> = cur["lessons"]
        .as_array()
        .unwrap()
        .iter()
        .map(|l| order.iter().position(|v| l["level"] == *v).unwrap())
        .collect();
    assert!(ranks.windows(2).all(|w| w[0] <= w[1]));
    let lessons = cur["lessons"].as_array().unwrap();
    let first_a2 = lessons.iter().position(|l| l["level"] == "L1").unwrap();
    assert_eq!(lessons[first_a2 - 1]["id"], "skills-a1-yesterday-visit");
    let bundle = expansion::bundle();
    for (index, locale) in [(0, "tr"), (74, "ru")] {
        let lesson: content::Lesson =
            serde_json::from_value(bundle["lessons"][index].clone()).unwrap();
        let id = &lesson.id;
        let (code, public) = send(
            router.clone(),
            "GET",
            &format!("/lessons/{id}?locale={locale}"),
            None,
            json!(null),
        )
        .await;
        assert_eq!(code, StatusCode::OK);
        assert_eq!(
            public["teaching"]["editorial_status"],
            "original_unreviewed"
        );
        assert!(public["teaching"]["sources"].as_array().unwrap().len() >= 3);
        let start = json!({"operation_id":Uuid::new_v4(),"content_version":lesson.content_version,"locale":locale});
        let (code, session) = send(
            router.clone(),
            "POST",
            &format!("/lessons/{id}/sessions"),
            Some(&cookies[0]),
            start.clone(),
        )
        .await;
        assert_eq!(code, StatusCode::OK);
        assert_eq!(
            send(
                router.clone(),
                "POST",
                &format!("/lessons/{id}/sessions"),
                Some(&cookies[0]),
                start
            )
            .await
            .1,
            session
        );
        let sid = session["id"].as_str().unwrap();
        assert_eq!(
            send(
                router.clone(),
                "GET",
                &format!("/lesson-sessions/{sid}"),
                Some(&cookies[1]),
                json!(null)
            )
            .await
            .0,
            StatusCode::NOT_FOUND
        );
        let l = content::localized(lesson.clone(), locale);
        for q in &l.questions {
            if q.availability != "ready" {
                continue;
            }
            let body =
                json!({"operation_id":Uuid::new_v4(),"question_id":q.id,"value":q.answers[0]});
            let (code, feedback) = send(
                router.clone(),
                "POST",
                &format!("/lesson-sessions/{sid}/answers"),
                Some(&cookies[0]),
                body.clone(),
            )
            .await;
            assert_eq!(code, StatusCode::OK, "{feedback}");
            assert_eq!(feedback["result"], "correct", "{feedback}");
            assert_eq!(
                send(
                    router.clone(),
                    "POST",
                    &format!("/lesson-sessions/{sid}/answers"),
                    Some(&cookies[0]),
                    body
                )
                .await
                .1,
                feedback
            );
        }
        let complete = json!({"operation_id":Uuid::new_v4()});
        let (code, result) = send(
            router.clone(),
            "POST",
            &format!("/lesson-sessions/{sid}/complete"),
            Some(&cookies[0]),
            complete.clone(),
        )
        .await;
        assert_eq!(code, StatusCode::OK, "{result}");
        assert_eq!(result["unassessed_count"], 2);
        assert_eq!(
            send(
                router.clone(),
                "POST",
                &format!("/lesson-sessions/{sid}/complete"),
                Some(&cookies[0]),
                complete
            )
            .await
            .1,
            result
        );
        assert!(
            send(
                router.clone(),
                "GET",
                "/progress",
                Some(&cookies[0]),
                json!(null)
            )
            .await
            .1["completed_lesson_ids"]
                .as_array()
                .unwrap()
                .contains(&json!(id))
        );
    }
    assert_eq!(
        send(
            router.clone(),
            "GET",
            "/learning-insights",
            Some(&cookies[0]),
            json!(null)
        )
        .await
        .1["items"],
        json!([])
    );
    let first = &bundle["lessons"][0];
    let start = json!({"operation_id":Uuid::new_v4(),"content_version":first["content_version"],"locale":"tr"});
    let session = send(
        router.clone(),
        "POST",
        &format!("/lessons/{}/sessions", first["id"].as_str().unwrap()),
        Some(&cookies[0]),
        start,
    )
    .await
    .1;
    let answer_path = format!(
        "/lesson-sessions/{}/answers",
        session["id"].as_str().unwrap()
    );
    send(router.clone(),"POST",&answer_path,Some(&cookies[0]),json!({"operation_id":Uuid::new_v4(),"question_id":first["questions"][0]["id"],"value":"a deliberately incorrect synthetic answer"})).await;
    let insights = send(
        router.clone(),
        "GET",
        "/learning-insights",
        Some(&cookies[0]),
        json!(null),
    )
    .await
    .1;
    assert_eq!(insights["proficiency_assessment"], false);
    assert_eq!(insights["items"][0]["latest_incorrect"], 1);
    assert_eq!(
        send(
            router.clone(),
            "GET",
            "/learning-insights",
            Some(&cookies[1]),
            json!(null)
        )
        .await
        .1["items"],
        json!([])
    );
    let session=send(router.clone(),"POST",&format!("/lessons/{}/sessions",first["id"].as_str().unwrap()),Some(&cookies[0]),json!({"operation_id":Uuid::new_v4(),"content_version":first["content_version"],"locale":"tr"})).await.1;
    let answer_path = format!(
        "/lesson-sessions/{}/answers",
        session["id"].as_str().unwrap()
    );
    send(router.clone(),"POST",&answer_path,Some(&cookies[0]),json!({"operation_id":Uuid::new_v4(),"question_id":first["questions"][0]["id"],"value":first["questions"][0]["answers"][0]})).await;
    assert_eq!(
        send(
            router.clone(),
            "GET",
            "/learning-insights",
            Some(&cookies[0]),
            json!(null)
        )
        .await
        .1["items"],
        json!([])
    );
    // Open writing is persisted privately and reviewed independently, never auto-scored.
    let first = &bundle["lessons"][0];
    let task = first["questions"]
        .as_array()
        .unwrap()
        .iter()
        .find(|q| q["type"] == "write")
        .unwrap();
    let writing = json!({"operation_id":Uuid::new_v4(),"lesson_id":first["id"],"content_version":first["content_version"],"question_id":task["id"],"locale":"tr","text":"My name is a fictional learner. I live in a fictional town and work in a library."});
    let xp_before = send(
        router.clone(),
        "GET",
        "/progress",
        Some(&cookies[0]),
        json!(null),
    )
    .await
    .1["xp"]
        .clone();
    let (code, submitted) = send(
        router.clone(),
        "POST",
        "/writing-submissions",
        Some(&cookies[0]),
        writing.clone(),
    )
    .await;
    assert_eq!(code, StatusCode::OK, "{submitted}");
    assert_eq!(submitted["status"], "automatically_checked");
    assert_eq!(submitted["feedback"]["reviewer_type"], "local_automatic");
    assert_eq!(submitted["xp_awarded"], 0);
    assert_eq!(submitted["counts_toward_lesson_completion"], false);
    assert_eq!(
        send(
            router.clone(),
            "POST",
            "/writing-submissions",
            Some(&cookies[0]),
            writing.clone()
        )
        .await
        .1,
        submitted
    );
    let wid = submitted["id"].as_str().unwrap();
    assert_eq!(
        send(
            router.clone(),
            "GET",
            &format!("/writing-submissions/{wid}"),
            Some(&cookies[1]),
            json!(null)
        )
        .await
        .0,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        send(
            router.clone(),
            "GET",
            "/writing-submissions",
            Some(&cookies[1]),
            json!(null)
        )
        .await
        .1["items"],
        json!([])
    );
    assert_eq!(
        send(
            router.clone(),
            "GET",
            "/admin/writing-submissions",
            Some(&cookies[0]),
            json!(null)
        )
        .await
        .0,
        StatusCode::FORBIDDEN
    );
    let mut changed = writing.clone();
    changed["text"] =
        json!("This changed text must conflict with the original operation identity.");
    assert_eq!(
        send(
            router.clone(),
            "POST",
            "/writing-submissions",
            Some(&cookies[0]),
            changed
        )
        .await
        .0,
        StatusCode::CONFLICT
    );
    let mut short = writing.clone();
    short["operation_id"] = json!(Uuid::new_v4());
    short["text"] = json!("too short");
    assert_eq!(
        send(
            router.clone(),
            "POST",
            "/writing-submissions",
            Some(&cookies[0]),
            short
        )
        .await
        .0,
        StatusCode::BAD_REQUEST
    );
    let mut notwriting = writing.clone();
    notwriting["operation_id"] = json!(Uuid::new_v4());
    notwriting["question_id"] = first["questions"][0]["id"].clone();
    assert_eq!(
        send(
            router.clone(),
            "POST",
            "/writing-submissions",
            Some(&cookies[0]),
            notwriting
        )
        .await
        .0,
        StatusCode::BAD_REQUEST
    );
    let mut new_payload = first.clone();
    new_payload["id"] = json!("custom-integration-course");
    for (i, q) in new_payload["questions"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .enumerate()
    {
        q["id"] = json!(format!("custom-integration-course-{i}"));
    }
    let new_body = json!({"operation_id":Uuid::new_v4(),"payload":new_payload,"reason":"Original bilingual lesson for isolated integration verification."});
    assert_eq!(
        send(
            router.clone(),
            "POST",
            "/admin/new-lessons",
            Some(&cookies[0]),
            new_body.clone()
        )
        .await
        .0,
        StatusCode::FORBIDDEN
    );
    for c in &cookies {
        sqlx::query("UPDATE users SET role='admin' WHERE id=(SELECT user_id FROM auth_sessions WHERE token_hash=$1)").bind(auth::hash(c)).execute(&pool).await.unwrap();
    }
    let review = json!({"strengths":"The fictional identity and location are clear.","improvements":"Add one specific detail about your work, keeping the present simple consistent.","revised_example":"I work in a library and help visitors find books."});
    assert_eq!(
        send(
            router.clone(),
            "POST",
            &format!("/admin/writing-submissions/{wid}/review"),
            Some(&cookies[0]),
            review.clone()
        )
        .await
        .0,
        StatusCode::FORBIDDEN
    );
    let (code, reviewed) = send(
        router.clone(),
        "POST",
        &format!("/admin/writing-submissions/{wid}/review"),
        Some(&cookies[1]),
        review.clone(),
    )
    .await;
    assert_eq!(code, StatusCode::OK, "{reviewed}");
    assert_eq!(reviewed["status"], "reviewed");
    assert_eq!(reviewed["feedback"]["reviewer_type"], "human_staff");
    assert_eq!(
        send(
            router.clone(),
            "POST",
            &format!("/admin/writing-submissions/{wid}/review"),
            Some(&cookies[1]),
            review
        )
        .await
        .1,
        reviewed
    );
    // Submission retry stays the original pending response even after later human review.
    assert_eq!(
        send(
            router.clone(),
            "POST",
            "/writing-submissions",
            Some(&cookies[0]),
            writing
        )
        .await
        .1,
        submitted
    );
    assert_eq!(
        send(
            router.clone(),
            "GET",
            &format!("/writing-submissions/{wid}"),
            Some(&cookies[0]),
            json!(null)
        )
        .await
        .1,
        reviewed
    );
    assert_eq!(
        send(
            router.clone(),
            "GET",
            "/progress",
            Some(&cookies[0]),
            json!(null)
        )
        .await
        .1["xp"],
        xp_before
    );
    let (code, new_draft) = send(
        router.clone(),
        "POST",
        "/admin/new-lessons",
        Some(&cookies[0]),
        new_body.clone(),
    )
    .await;
    assert_eq!(code, StatusCode::OK, "{new_draft}");
    assert_eq!(new_draft["published"], false);
    assert_eq!(
        send(
            router.clone(),
            "POST",
            "/admin/new-lessons",
            Some(&cookies[0]),
            new_body.clone()
        )
        .await
        .1,
        new_draft
    );
    assert_eq!(
        send(
            router.clone(),
            "GET",
            "/lessons/custom-integration-course",
            None,
            json!(null)
        )
        .await
        .0,
        StatusCode::NOT_FOUND
    );
    let draftid = new_draft["draft_id"].as_str().unwrap();
    let reviewnote = json!({"review_note":"Reviewed the bilingual questions and source references for the synthetic test."});
    assert_eq!(
        send(
            router.clone(),
            "POST",
            &format!("/admin/new-lessons/{draftid}/publish"),
            Some(&cookies[0]),
            reviewnote.clone()
        )
        .await
        .0,
        StatusCode::OK
    );
    let (code, published) = send(
        router.clone(),
        "POST",
        &format!("/admin/new-lessons/{draftid}/publish"),
        Some(&cookies[1]),
        reviewnote.clone(),
    )
    .await;
    assert_eq!(code, StatusCode::OK, "{published}");
    assert_eq!(published["published"], true);
    assert_eq!(
        send(
            router.clone(),
            "POST",
            &format!("/admin/new-lessons/{draftid}/publish"),
            Some(&cookies[1]),
            reviewnote
        )
        .await
        .1,
        published
    );
    assert_eq!(
        send(
            router.clone(),
            "POST",
            "/admin/new-lessons",
            Some(&cookies[0]),
            new_body.clone()
        )
        .await
        .1,
        new_draft
    );
    let (code, created) = send(
        router.clone(),
        "GET",
        "/lessons/custom-integration-course?locale=ru",
        None,
        json!(null),
    )
    .await;
    assert_eq!(code, StatusCode::OK);
    assert!(created["legacy_id"].as_i64().unwrap() >= 200000);
    assert_ne!(
        created["content_version"],
        new_body["payload"]["content_version"]
    );
    let mut conflict_body = new_body.clone();
    conflict_body["reason"] = json!("Changed reason under the same operation must conflict.");
    assert_eq!(
        send(
            router.clone(),
            "POST",
            "/admin/new-lessons",
            Some(&cookies[0]),
            conflict_body
        )
        .await
        .0,
        StatusCode::CONFLICT
    );
    let (_, refreshed) = send(router.clone(), "GET", "/curriculum", None, json!(null)).await;
    assert_eq!(refreshed["lessons"].as_array().unwrap().len(), 336);
    assert!(
        refreshed["lessons"]
            .as_array()
            .unwrap()
            .iter()
            .any(|l| l["id"] == "custom-integration-course")
    );
    let (_, russian) = send(
        router.clone(),
        "GET",
        "/curriculum?locale=ru",
        None,
        json!(null),
    )
    .await;
    assert_ne!(
        refreshed["lessons"][0]["title"],
        russian["lessons"][0]["title"]
    );
    let mut invalid = new_body.clone();
    invalid["operation_id"] = json!(Uuid::new_v4());
    invalid["payload"]["id"] = json!("custom-invalid-course");
    invalid["payload"]["level"] = json!("C2");
    assert_eq!(
        send(
            router.clone(),
            "POST",
            "/admin/new-lessons",
            Some(&cookies[0]),
            invalid
        )
        .await
        .0,
        StatusCode::BAD_REQUEST
    );
    for (field, value, expected) in [
        ("text", json!("Too short."), "substantive_teaching_required"),
        ("vocab", json!([]), "substantive_teaching_required"),
        (
            "ex",
            json!(vec![json!({"en":"", "tr":""}); 3]),
            "bilingual_examples_required",
        ),
        (
            "sources",
            json!([{"publisher":"Example", "title":"Invalid local reference", "url":"http://localhost/private"}]),
            "invalid_source_url",
        ),
    ] {
        let mut invalid = new_body.clone();
        invalid["operation_id"] = json!(Uuid::new_v4());
        invalid["payload"]["material"][field] = value;
        let (status, error) = send(
            router.clone(),
            "POST",
            "/admin/new-lessons",
            Some(&cookies[0]),
            invalid,
        )
        .await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{error}");
        assert_eq!(error["error"]["code"], expected);
    }
    let mut pending = new_body.clone();
    pending["operation_id"] = json!(Uuid::new_v4());
    pending["payload"]["id"] = json!("custom-private-pending");
    for (i, q) in pending["payload"]["questions"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .enumerate()
    {
        q["id"] = json!(format!("custom-private-pending-{i}"));
    }
    assert_eq!(
        send(
            router.clone(),
            "POST",
            "/admin/new-lessons",
            Some(&cookies[0]),
            pending
        )
        .await
        .0,
        StatusCode::OK
    );
    // A real editorial branch must not be overwritten by later source imports.
    let id = bundle["lessons"][0]["id"].as_str().unwrap();
    let mut edited = bundle["lessons"][0].clone();
    edited["content_version"] = json!("editorial-test-version");
    sqlx::query("INSERT INTO lesson_versions(lesson_id,content_version,payload) VALUES($1,'editorial-test-version',$2)").bind(id).bind(&edited).execute(&pool).await.unwrap();
    sqlx::query(
        "UPDATE current_lessons SET content_version='editorial-test-version' WHERE lesson_id=$1",
    )
    .bind(id)
    .execute(&pool)
    .await
    .unwrap();
    assert!(
        expansion::import(&pool, false).await.unwrap()["protected_editorial"]
            .as_array()
            .unwrap()
            .contains(&json!(id))
    );
    assert_eq!(
        content::get(&pool, id, None).await.unwrap().content_version,
        "editorial-test-version"
    );
    let delete_password = "writing-private-cleanup-password";
    let encoded = {
        use argon2::{
            Argon2, PasswordHasher,
            password_hash::{SaltString, rand_core::OsRng},
        };
        Argon2::default()
            .hash_password(
                delete_password.as_bytes(),
                &SaltString::generate(&mut OsRng),
            )
            .unwrap()
            .to_string()
    };
    sqlx::query("UPDATE users SET password_hash=$1 WHERE id=(SELECT user_id FROM auth_sessions WHERE token_hash=$2)").bind(encoded).bind(auth::hash(&cookies[0])).execute(&pool).await.unwrap();
    assert_eq!(
        send(
            router.clone(),
            "DELETE",
            "/account",
            Some(&cookies[0]),
            json!({"password":delete_password})
        )
        .await
        .0,
        StatusCode::OK
    );
    let remaining: i64 = sqlx::query_scalar("SELECT count(*) FROM writing_submissions")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(remaining, 0);
    let pending_count: i64 =
        sqlx::query_scalar("SELECT count(*) FROM new_lesson_drafts WHERE published_at IS NULL")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(pending_count, 0);
    assert!(
        content::get(&pool, "custom-integration-course", None)
            .await
            .is_ok()
    );
    if let Ok(path) = std::env::var("TEST_EXPANSION_TRACE_PATH") {
        std::fs::write(path, serde_json::to_vec(&*TRACE.lock().unwrap()).unwrap()).unwrap();
    }
    pool.close().await;
    sqlx::query(&format!("DROP SCHEMA {schema} CASCADE"))
        .execute(&base)
        .await
        .unwrap();
    base.close().await;
}
