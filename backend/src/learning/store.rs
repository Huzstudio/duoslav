//! Persistence for the learning engine: attempt rows, topic state and timing baselines.
use super::topic::{Attempt, TopicState};
use crate::{content::Lesson, error::*};
use chrono::{DateTime, NaiveDate, Utc};
use serde_json::Value;
use sqlx::{PgPool, Postgres, Row, Transaction, postgres::PgRow};
use std::collections::{BTreeMap, HashMap};
use uuid::Uuid;

/// Timing baselines need this many recent correct, timed answers of one question type.
pub const MIN_BASELINE_SAMPLES: usize = 8;
/// Only the most recent answers of a type form the baseline, so it follows the learner's progress.
pub const BASELINE_WINDOW: i64 = 200;
/// Longest plausible thinking time; anything longer (an idle tab) is stored as untimed.
pub const MAX_RESPONSE_MS: i32 = 600_000;

pub struct Record<'a> {
    pub user: Uuid,
    pub source: &'a str,
    pub session: Uuid,
    pub lesson_id: &'a str,
    pub question_id: &'a str,
    pub question_type: &'a str,
    pub correct: bool,
    pub response_ms: Option<i32>,
    pub error_type: Option<&'a str>,
    pub skill: &'a str,
    pub concept: Option<&'a str>,
    pub study_day: NaiveDate,
    /// Vocabulary items keep their own review intervals and do not change the lesson topic.
    pub update_topic: bool,
}

pub fn response_ms(raw: Option<i64>) -> Option<i32> {
    raw.filter(|ms| (0..=i64::from(MAX_RESPONSE_MS)).contains(ms))
        .map(|ms| ms as i32)
}

fn median(mut v: Vec<i32>) -> Option<f64> {
    if v.len() < MIN_BASELINE_SAMPLES {
        return None;
    }
    v.sort_unstable();
    let n = v.len();
    Some(if n % 2 == 1 {
        f64::from(v[n / 2])
    } else {
        (f64::from(v[n / 2 - 1]) + f64::from(v[n / 2])) / 2.0
    })
}

pub async fn baseline(
    tx: &mut Transaction<'_, Postgres>,
    user: Uuid,
    question_type: &str,
) -> ApiResult<Option<f64>> {
    let rows: Vec<i32> = sqlx::query_scalar(
        "SELECT response_ms FROM exercise_attempts WHERE user_id=$1 AND question_type=$2 AND correct AND response_ms IS NOT NULL ORDER BY id DESC LIMIT $3",
    )
    .bind(user)
    .bind(question_type)
    .bind(BASELINE_WINDOW)
    .fetch_all(&mut **tx)
    .await?;
    Ok(median(rows))
}

pub fn state_from_row(r: &PgRow) -> TopicState {
    let errors: serde_json::Value = r.get("error_counts");
    TopicState {
        mastery: f64::from(r.get::<f32, _>("mastery")),
        attempts: r.get("attempts"),
        correct: r.get("correct"),
        recent_accuracy: f64::from(r.get::<f32, _>("recent_accuracy")),
        fluency: r.get::<Option<f32>, _>("fluency").map(f64::from),
        avg_response_ms: r.get("avg_response_ms"),
        timed_attempts: r.get("timed_attempts"),
        consecutive_correct: r.get("consecutive_correct"),
        consecutive_wrong: r.get("consecutive_wrong"),
        stage: r.get("stage"),
        next_review_at: r.get("next_review_at"),
        last_practiced_at: r.get("last_practiced_at"),
        success_days: r.get("success_days"),
        last_success_day: r.get("last_success_day"),
        last_lapse_day: r.get("last_lapse_day"),
        correct_types: r.get("correct_types"),
        error_counts: serde_json::from_value(errors).unwrap_or_default(),
        last_error_type: r.get("last_error_type"),
    }
}

async fn save(
    tx: &mut Transaction<'_, Postgres>,
    user: Uuid,
    lesson: &str,
    s: &TopicState,
) -> ApiResult<()> {
    sqlx::query(
        "INSERT INTO topic_progress(user_id,lesson_id,mastery,attempts,correct,recent_accuracy,fluency,avg_response_ms,timed_attempts,consecutive_correct,consecutive_wrong,stage,next_review_at,last_practiced_at,success_days,last_success_day,last_lapse_day,correct_types,error_counts,last_error_type) VALUES($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11,$12,$13,$14,$15,$16,$17,$18,$19,$20) ON CONFLICT(user_id,lesson_id) DO UPDATE SET mastery=EXCLUDED.mastery,attempts=EXCLUDED.attempts,correct=EXCLUDED.correct,recent_accuracy=EXCLUDED.recent_accuracy,fluency=EXCLUDED.fluency,avg_response_ms=EXCLUDED.avg_response_ms,timed_attempts=EXCLUDED.timed_attempts,consecutive_correct=EXCLUDED.consecutive_correct,consecutive_wrong=EXCLUDED.consecutive_wrong,stage=EXCLUDED.stage,next_review_at=EXCLUDED.next_review_at,last_practiced_at=EXCLUDED.last_practiced_at,success_days=EXCLUDED.success_days,last_success_day=EXCLUDED.last_success_day,last_lapse_day=EXCLUDED.last_lapse_day,correct_types=EXCLUDED.correct_types,error_counts=EXCLUDED.error_counts,last_error_type=EXCLUDED.last_error_type",
    )
    .bind(user)
    .bind(lesson)
    .bind(s.mastery as f32)
    .bind(s.attempts)
    .bind(s.correct)
    .bind(s.recent_accuracy as f32)
    .bind(s.fluency.map(|f| f as f32))
    .bind(s.avg_response_ms)
    .bind(s.timed_attempts)
    .bind(s.consecutive_correct)
    .bind(s.consecutive_wrong)
    .bind(s.stage)
    .bind(s.next_review_at)
    .bind(s.last_practiced_at)
    .bind(s.success_days)
    .bind(s.last_success_day)
    .bind(s.last_lapse_day)
    .bind(&s.correct_types)
    .bind(serde_json::to_value(&s.error_counts).unwrap())
    .bind(&s.last_error_type)
    .execute(&mut **tx)
    .await?;
    Ok(())
}

/// Stores one assessed answer and folds it into the topic state, in the caller's transaction.
pub async fn record(tx: &mut Transaction<'_, Postgres>, r: Record<'_>) -> ApiResult<()> {
    let now = Utc::now();
    let attempt_number: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM exercise_attempts WHERE user_id=$1 AND question_id=$2",
    )
    .bind(r.user)
    .bind(r.question_id)
    .fetch_one(&mut **tx)
    .await?;
    let baseline = match r.response_ms {
        Some(_) if r.correct && r.update_topic => baseline(tx, r.user, r.question_type).await?,
        _ => None,
    };
    sqlx::query("INSERT INTO exercise_attempts(user_id,source,session_id,lesson_id,question_id,question_type,correct,response_ms,error_type,attempt_number,study_day,created_at,skill,concept) VALUES($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11,$12,$13,$14)")
        .bind(r.user)
        .bind(r.source)
        .bind(r.session)
        .bind(r.lesson_id)
        .bind(r.question_id)
        .bind(r.question_type)
        .bind(r.correct)
        .bind(r.response_ms)
        .bind(r.error_type)
        .bind(attempt_number as i32 + 1)
        .bind(r.study_day)
        .bind(now)
        .bind(r.skill)
        .bind(r.concept)
        .execute(&mut **tx)
        .await?;
    if !r.update_topic {
        return Ok(());
    }
    let mut state =
        sqlx::query("SELECT * FROM topic_progress WHERE user_id=$1 AND lesson_id=$2 FOR UPDATE")
            .bind(r.user)
            .bind(r.lesson_id)
            .fetch_optional(&mut **tx)
            .await?
            .map(|row| state_from_row(&row))
            .unwrap_or_else(|| TopicState::new(now));
    state.record(&Attempt {
        correct: r.correct,
        question_type: r.question_type,
        response_ms: r.response_ms,
        baseline_ms: baseline,
        error_type: r.error_type,
        at: now,
        study_day: r.study_day,
    });
    save(tx, r.user, r.lesson_id, &state).await
}

/// Fills skill/concept for attempts recorded before tagging existed, from current content.
async fn tag_attempts(tx: &mut Transaction<'_, Postgres>) -> ApiResult<()> {
    let rows: Vec<Value> = sqlx::query_scalar(
        "SELECT payload FROM lesson_versions JOIN current_lessons USING(lesson_id,content_version)",
    )
    .fetch_all(&mut **tx)
    .await?;
    let lessons: Vec<Lesson> = rows
        .into_iter()
        .filter_map(|r| serde_json::from_value(r).ok())
        .collect();
    let mut tags: HashMap<&str, (&'static str, Option<&'static str>)> = HashMap::new();
    for l in &lessons {
        for q in &l.questions {
            let t = super::tags::tag(l, q);
            tags.insert(q.id.as_str(), (t.skill.code(), t.concept));
        }
    }
    let untagged = sqlx::query(
        "SELECT id,question_id,question_type FROM exercise_attempts WHERE skill IS NULL",
    )
    .fetch_all(&mut **tx)
    .await?;
    let (mut ids, mut skills, mut concepts) = (vec![], vec![], vec![]);
    for r in &untagged {
        let question: String = r.get("question_id");
        let qtype: String = r.get("question_type");
        let (skill, concept) = if qtype == "vocabulary" || qtype == "listening" {
            (
                if qtype == "vocabulary" {
                    "vocabulary"
                } else {
                    "listening"
                },
                None,
            )
        } else {
            tags.get(question.as_str())
                .copied()
                .unwrap_or(("grammar", None))
        };
        ids.push(r.get::<i64, _>("id"));
        skills.push(skill.to_string());
        concepts.push(concept.map(str::to_string));
    }
    sqlx::query("UPDATE exercise_attempts e SET skill=t.skill,concept=t.concept FROM unnest($1::bigint[],$2::text[],$3::text[]) AS t(id,skill,concept) WHERE e.id=t.id")
        .bind(&ids)
        .bind(&skills)
        .bind(&concepts)
        .execute(&mut **tx)
        .await?;
    Ok(())
}

/// Recomputes every topic state from stored attempts (used after the backfill migration or a
/// change of engine constants). Replays answers in order with the same baseline rule.
pub async fn rebuild(pool: &PgPool) -> ApiResult<usize> {
    let mut tx = pool.begin().await?;
    tag_attempts(&mut tx).await?;
    sqlx::query("DELETE FROM topic_progress")
        .execute(&mut *tx)
        .await?;
    let rows = sqlx::query("SELECT user_id,lesson_id,question_type,correct,response_ms,error_type,study_day,created_at FROM exercise_attempts WHERE question_type NOT IN ('vocabulary','listening') ORDER BY user_id,id")
        .fetch_all(&mut *tx)
        .await?;
    let mut states: BTreeMap<(Uuid, String), TopicState> = BTreeMap::new();
    let mut timings: HashMap<(Uuid, String), Vec<i32>> = HashMap::new();
    for r in &rows {
        let user: Uuid = r.get("user_id");
        let lesson: String = r.get("lesson_id");
        let qtype: String = r.get("question_type");
        let correct: bool = r.get("correct");
        let ms: Option<i32> = r.get("response_ms");
        let at: DateTime<Utc> = r.get("created_at");
        let error: Option<String> = r.get("error_type");
        let history = timings.entry((user, qtype.clone())).or_default();
        let window = history
            .iter()
            .rev()
            .take(BASELINE_WINDOW as usize)
            .copied()
            .collect();
        let base = if correct && ms.is_some() {
            median(window)
        } else {
            None
        };
        states
            .entry((user, lesson))
            .or_insert_with(|| TopicState::new(at))
            .record(&Attempt {
                correct,
                question_type: &qtype,
                response_ms: ms,
                baseline_ms: base,
                error_type: error.as_deref(),
                at,
                study_day: r.get("study_day"),
            });
        if let (true, Some(v)) = (correct, ms) {
            history.push(v);
        }
    }
    for ((user, lesson), s) in &states {
        save(&mut tx, *user, lesson, s).await?;
    }
    tx.commit().await?;
    Ok(states.len())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn baseline_needs_enough_samples_and_uses_the_median() {
        assert_eq!(median(vec![1000; MIN_BASELINE_SAMPLES - 1]), None);
        let mut v: Vec<i32> = (1..=MIN_BASELINE_SAMPLES as i32)
            .map(|i| i * 1000)
            .collect();
        v.push(60_000);
        assert_eq!(median(v), Some(5000.0));
        assert_eq!(response_ms(Some(-1)), None);
        assert_eq!(response_ms(Some(i64::from(MAX_RESPONSE_MS) + 1)), None);
        assert_eq!(response_ms(Some(2500)), Some(2500));
    }
}
