use duoslav_api::{app, config::Config, content, state};
use sqlx::postgres::PgPoolOptions;
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    if std::env::args().nth(1).as_deref() == Some("publish-ready-audio") {
        let path = std::env::args()
            .nth(2)
            .ok_or("ready audio directory required")?;
        return duoslav_api::ready_audio::publish(path.into()).await;
    }
    if std::env::args().any(|a| a == "export-study") {
        let exported = if std::env::args().any(|a| a == "--current-database") {
            // Read the published curriculum in one read-only snapshot; do not run migrations.
            let pool = PgPoolOptions::new()
                .max_connections(1)
                .connect(&std::env::var("DATABASE_URL")?)
                .await?;
            let mut tx = pool.begin().await?;
            sqlx::query("SET TRANSACTION ISOLATION LEVEL REPEATABLE READ, READ ONLY")
                .execute(&mut *tx)
                .await?;
            let query = format!(
                "SELECT payload FROM lesson_versions JOIN current_lessons USING(lesson_id,content_version) ORDER BY {}",
                content::LESSON_ORDER
            );
            let raw: Vec<serde_json::Value> =
                sqlx::query_scalar(&query).fetch_all(&mut *tx).await?;
            let lessons = raw
                .into_iter()
                .map(serde_json::from_value)
                .collect::<Result<Vec<content::Lesson>, _>>()?;
            tx.commit().await?;
            duoslav_api::study::export_lessons(&lessons)
        } else {
            duoslav_api::study::export()
        };
        println!("{exported}");
        return Ok(());
    }
    tracing_subscriber::fmt()
        .json()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .init();
    let config = Config::from_env().map_err(std::io::Error::other)?;
    if config.tests.turnstile == duoslav_api::config::TurnstileMode::OfficialTest {
        tracing::warn!(
            "official Turnstile test mode active on loopback; not production verification"
        );
    }
    if config.tests.email == duoslav_api::config::EmailMode::Outbox {
        tracing::warn!("local email outbox active; queued messages are NOT sent");
    }
    let pool = PgPoolOptions::new()
        .max_connections(10)
        .acquire_timeout(std::time::Duration::from_secs(5))
        .connect(&config.database_url)
        .await?;
    sqlx::migrate!().run(&pool).await?;
    if std::env::args().any(|a| a == "import-expansion") {
        let report =
            duoslav_api::expansion::import(&pool, std::env::args().any(|a| a == "--dry-run"))
                .await
                .map_err(|_| std::io::Error::other("original content import failed"))?;
        println!("{report}");
        return Ok(());
    }
    if std::env::args().any(|a| a == "import-content") {
        let report = content::preview(&pool)
            .await
            .map_err(|_| std::io::Error::other("content preview failed"))?;
        println!("{report}");
        if std::env::args().any(|a| a == "--dry-run") {
            return Ok(());
        }
        let n = content::import(&pool)
            .await
            .map_err(|_| std::io::Error::other("content import failed"))?;
        println!("Processed {n} lessons idempotently; editorial corrections preserved");
        return Ok(());
    }
    if std::env::args().any(|a| a == "rebuild-learning-state") {
        let n = duoslav_api::learning::store::rebuild(&pool)
            .await
            .map_err(|_| std::io::Error::other("learning state rebuild failed"))?;
        println!("Rebuilt {n} topic states from stored attempts");
        return Ok(());
    }
    let state = state(pool, config).await;
    if std::env::args().any(|a| a == "seed-test-audio-fixture") {
        duoslav_api::test_fixture::seed(&state).await.map_err(|_| {
            std::io::Error::other("test fixture requires explicit test configuration")
        })?;
        return Ok(());
    }
    if std::env::args().any(|a| a == "backfill-writing-feedback") {
        let n = duoslav_api::writing::backfill(&state)
            .await
            .map_err(|_| std::io::Error::other("local writing backfill failed"))?;
        println!("{}", serde_json::json!({"automatically_checked":n}));
        return Ok(());
    }
    if std::env::args().any(|a| a == "speech-worker") {
        duoslav_api::speech::worker(state).await;
        return Ok(());
    }
    if std::env::args().any(|a| a == "worker") {
        duoslav_api::email::worker(state).await;
        return Ok(());
    }
    // Warm local language resources before readiness can accept learner requests.
    duoslav_api::writing_feedback::evaluate(
        "This is a short warm-up sentence.".into(),
        "tr".into(),
    )
    .await
    .map_err(|_| std::io::Error::other("local writing engine unavailable"))?;
    let listener = tokio::net::TcpListener::bind(
        std::env::var("BIND_ADDR").unwrap_or_else(|_| "127.0.0.1:8080".into()),
    )
    .await?;
    tracing::info!("API listening");
    axum::serve(listener, app(state))
        .with_graceful_shutdown(async {
            let _ = tokio::signal::ctrl_c().await;
        })
        .await?;
    Ok(())
}
