pub mod account;
pub mod admin;
pub mod assessment;
pub mod auth;
pub mod authoring;
pub mod config;
pub mod content;
pub mod dialogues;
pub mod email;
pub mod error;
pub mod expansion;
pub mod http;
pub mod insights;
pub mod learning;
pub mod lessons;
pub mod listening;
pub mod media;
pub mod practice;
pub mod progress;
pub mod ready_audio;
pub mod reports;
pub mod speech;
pub mod study;
pub mod test_fixture;
pub mod writing;
pub mod writing_feedback;
use axum::{
    Json, Router,
    extract::State,
    http::{HeaderValue, StatusCode, header},
    routing::{get, post},
};
use serde_json::{Value, json};
use sqlx::PgPool;
use std::sync::Arc;
#[derive(Clone)]
pub struct AppState {
    pub study_audio: Arc<study::AudioCatalog>,
    pub ready_audio: Arc<ready_audio::Catalog>,
    pub pool: PgPool,
    pub config: config::Config,
    pub http: reqwest::Client,
    pub dummy_hash: Arc<String>,
    pub curriculum_cache:
        Arc<tokio::sync::RwLock<std::collections::HashMap<String, (Value, Value)>>>,
}
pub async fn state(pool: PgPool, config: config::Config) -> AppState {
    AppState {
        ready_audio: Arc::new(ready_audio::Catalog::from_env().expect("valid READY_AUDIO_DIR")),
        study_audio: Arc::new(
            study::AudioCatalog::from_env().expect("valid STUDY_AUDIO_DIR audio pack"),
        ),
        pool,
        config,
        http: reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(10))
            .build()
            .unwrap(),
        dummy_hash: Arc::new(auth::dummy_hash().await),
        curriculum_cache: Default::default(),
    }
}
async fn ready(State(s): State<AppState>) -> Result<Json<Value>, error::ApiError> {
    sqlx::query("SELECT 1").execute(&s.pool).await?;
    Ok(Json(json!({"status":"ready"})))
}
pub fn app(state: AppState) -> Router {
    Router::new()
        .route(
            "/api/v1/health/live",
            get(|| async { Json(json!({"status":"alive"})) }),
        )
        .route("/api/v1/health/ready", get(ready))
        .route("/api/v1/study-audio/{key}/{speed}", get(study::audio))
        .route("/api/v1/audio/resolve", post(ready_audio::resolve))
        .route("/api/v1/audio/{file}", get(ready_audio::audio))
        .route(
            "/api/v1/speech-jobs",
            post(speech::start).layer(axum::extract::DefaultBodyLimit::max(4_250_000)),
        )
        .route("/api/v1/speech-jobs/{id}", get(speech::get))
        .route(
            "/api/v1/test-fixtures/listening.wav",
            get(test_fixture::audio),
        )
        .route("/api/v1/auth/register", post(auth::register))
        .route("/api/v1/auth/login", post(auth::login))
        .route("/api/v1/auth/me", get(auth::me))
        .route("/api/v1/profile", axum::routing::patch(account::profile))
        .route("/api/v1/account", axum::routing::delete(account::delete))
        .route(
            "/api/v1/writing-submissions",
            get(writing::mine).post(writing::submit),
        )
        .route(
            "/api/v1/writing-submissions/{submission_id}",
            get(writing::get),
        )
        .route("/api/v1/admin/writing-submissions", get(writing::queue))
        .route(
            "/api/v1/admin/writing-submissions/{submission_id}/review",
            post(writing::review),
        )
        .route("/api/v1/reports", get(reports::mine).post(reports::create))
        .route("/api/v1/admin/reports", get(reports::admin_reports))
        .route(
            "/api/v1/admin/reports/{report_id}",
            axum::routing::patch(reports::resolve),
        )
        .route(
            "/api/v1/admin/new-lessons",
            get(authoring::list)
                .post(authoring::create)
                .layer(axum::extract::DefaultBodyLimit::max(262144)),
        )
        .route("/api/v1/admin/new-lessons/{draft_id}", get(authoring::get))
        .route(
            "/api/v1/admin/new-lessons/{draft_id}/publish",
            post(authoring::publish),
        )
        .route("/api/v1/admin/lessons", get(reports::admin_lessons))
        .route("/api/v1/onboarding/complete", post(account::onboard))
        .route("/api/v1/auth/logout", post(auth::logout))
        .route("/api/v1/auth/password-reset", post(auth::recovery))
        .route("/api/v1/auth/verification-resend", post(auth::resend))
        .route("/api/v1/auth/verify", post(auth::verify))
        .route("/api/v1/auth/password-reset/consume", post(auth::reset))
        .route("/api/v1/curriculum", get(lessons::curriculum))
        .route("/api/v1/listening", get(listening::catalogue))
        .route("/api/v1/dialogues", get(dialogues::catalogue))
        .route("/api/v1/irregular-verbs", get(dialogues::verbs))
        .route(
            "/api/v1/dialogues/{id}/sessions",
            post(practice::start_dialogue),
        )
        .route(
            "/api/v1/listening/sessions",
            post(practice::start_listening),
        )
        .route("/api/v1/admin/lessons/{lesson_id}", get(admin::get))
        .route("/api/v1/admin/drafts/{draft_id}", get(admin::get_draft))
        .route(
            "/api/v1/admin/lessons/{lesson_id}/drafts",
            post(admin::draft).layer(axum::extract::DefaultBodyLimit::max(262144)),
        )
        .route(
            "/api/v1/admin/drafts/{draft_id}/publish",
            post(admin::publish),
        )
        .route("/api/v1/lessons/{lesson_id}", get(lessons::lesson))
        .route("/api/v1/lessons/{lesson_id}/sessions", post(lessons::start))
        .route(
            "/api/v1/lesson-sessions/{session_id}",
            get(lessons::get_session),
        )
        .route(
            "/api/v1/lesson-sessions/{session_id}/answers",
            post(lessons::answer),
        )
        .route(
            "/api/v1/lesson-sessions/{session_id}/complete",
            post(lessons::complete),
        )
        .route(
            "/api/v1/lesson-sessions/{session_id}/skip",
            post(lessons::skip),
        )
        .route("/api/v1/progress", get(lessons::progress))
        .route("/api/v1/learning-insights", get(insights::get))
        .route(
            "/api/v1/preferences",
            get(progress::preferences)
                .put(progress::set_preferences)
                .patch(progress::patch_preferences),
        )
        .route("/api/v1/reviews", get(progress::reviews))
        .route("/api/v1/vocabulary", get(practice::vocabulary))
        .route(
            "/api/v1/placement/sessions",
            post(practice::start_placement),
        )
        .route("/api/v1/review/sessions", post(practice::start_review))
        .route("/api/v1/daily", get(learning::api::today))
        .route("/api/v1/daily/sessions", post(practice::start_daily))
        .route("/api/v1/learning/profile", get(learning::api::profile))
        .route(
            "/api/v1/speaking/prompts",
            get(learning::speaking::lesson_prompts),
        )
        .route("/api/v1/speaking/feedback", post(learning::speaking::check))
        .route("/api/v1/vocabulary/groups", get(learning::vocab::list))
        .route(
            "/api/v1/vocabulary/groups/{group_id}",
            get(learning::vocab::get),
        )
        .route(
            "/api/v1/vocabulary/groups/{group_id}/sessions",
            post(practice::start_vocabulary_group),
        )
        .route(
            "/api/v1/vocabulary/sessions",
            post(practice::start_vocabulary),
        )
        .route("/api/v1/practice-sessions/{session_id}", get(practice::get))
        .route(
            "/api/v1/practice-sessions/{session_id}/answers",
            post(practice::answer),
        )
        .route(
            "/api/v1/practice-sessions/{session_id}/complete",
            post(practice::complete),
        )
        .route("/api/v1/media/uploads", post(media::initiate))
        .route(
            "/api/v1/media/{upload_id}",
            axum::routing::delete(media::delete),
        )
        .route(
            "/api/v1/media/uploads/{upload_id}/complete",
            post(media::finalize),
        )
        .route("/api/v1/media/{upload_id}/download", get(media::download))
        .route("/api/v1/webhooks/resend", post(email::webhook))
        .fallback(|| async { error::ApiError(StatusCode::NOT_FOUND, "not_found") })
        .layer(axum::extract::DefaultBodyLimit::max(32768))
        .layer(
            tower_http::set_header::SetResponseHeaderLayer::if_not_present(
                header::CACHE_CONTROL,
                HeaderValue::from_static("no-store"),
            ),
        )
        .layer(axum::middleware::from_fn(http::envelope))
        .with_state(state)
}
