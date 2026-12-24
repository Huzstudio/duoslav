//! HTTP-facing parts of the engine: the learner profile, today's plan and the daily session
//! snapshot. Selection itself is delegated to the pure `plan` and `topic` modules.
use super::{
    errors::ErrorType,
    generate,
    plan::{self, Candidate, Kind},
    speaking, store, tags,
    topic::{self, Band, TopicState},
};
use crate::{
    AppState, auth,
    content::{self, Lesson, Question},
    error::*,
};
use axum::{Json, extract::State, http::HeaderMap};
use chrono::{Datelike, NaiveDate, Utc};
use serde_json::{Value, json};
use sqlx::{Postgres, Row, Transaction};
use std::collections::{HashMap, HashSet};
use uuid::Uuid;

/// Questions answered correctly this recently are used again only when nothing fresher exists.
pub const RECENT_CORRECT_DAYS: i32 = 3;
/// A topic needs this many attempts before it can be called weak.
pub const MIN_WEAK_ATTEMPTS: i32 = 3;
/// A repeated error type (this many occurrences) marks a topic for contrast practice.
pub const RECURRING_ERROR: i32 = 2;
/// Skill and error statistics look back this many days.
pub const PROFILE_WINDOW_DAYS: i32 = 90;
/// Fewer vocabulary answers than this do not yield a vocabulary score.
pub const MIN_SKILL_ATTEMPTS: i64 = 5;
/// A word counts as learned once its review interval reaches this many days.
pub const WORD_LEARNED_INTERVAL: i32 = 7;
/// Length of each topic list in the profile.
pub const LIST_LIMIT: usize = 5;
/// Other lessons teaching the same concept that practice may borrow questions from.
pub const MAX_RELATED_LESSONS: usize = 4;
const LEVELS: [&str; 7] = ["P0", "L0", "L1", "L2", "L3", "L4", "L5"];

fn level_rank(level: &str) -> usize {
    LEVELS
        .iter()
        .position(|l| *l == level)
        .unwrap_or(LEVELS.len())
}

/// Lessons at or below this lesson's level that teach one of its concepts, same level first.
fn related_lessons(lesson_id: &str, level: &str) -> Vec<String> {
    let rank = level_rank(level);
    let mut found: Vec<(usize, String)> = vec![];
    for c in tags::lesson_concepts(lesson_id) {
        for (l, _, lv) in tags::CONCEPT_QUESTIONS
            .get(c.id.as_str())
            .into_iter()
            .flatten()
        {
            let r = level_rank(lv);
            if l != lesson_id && r <= rank && !found.iter().any(|(_, x)| x == l) {
                found.push((rank - r, l.clone()));
            }
        }
    }
    found.sort_by_key(|f| f.0);
    found
        .into_iter()
        .take(MAX_RELATED_LESSONS)
        .map(|(_, l)| l)
        .collect()
}

/// Plannable questions for a topic: its own, plus (when `related`) questions of its concepts
/// from related lessons, so practice is not limited to sentences the learner has already seen.
fn topic_candidates<'a>(
    l: &'a Lesson,
    loaded: &'a HashMap<String, Lesson>,
    related: bool,
) -> Vec<(Candidate, &'a Lesson, &'a Question)> {
    let concepts: HashSet<&str> = tags::lesson_concepts(&l.id)
        .iter()
        .map(|c| c.id.as_str())
        .collect();
    let concepts = &concepts;
    let mut sources: Vec<&Lesson> = vec![l];
    if related {
        sources.extend(
            related_lessons(&l.id, &l.level)
                .iter()
                .filter_map(|id| loaded.get(id)),
        );
    }
    sources
        .into_iter()
        .flat_map(|src| {
            src.questions
                .iter()
                .filter(move |q| {
                    plannable(q)
                        && (src.id == l.id
                            || tags::question_concept(src, q)
                                .is_some_and(|c| concepts.contains(c.id.as_str())))
                })
                .map(move |q| {
                    (
                        Candidate {
                            id: q.id.clone(),
                            kind: q.kind.clone(),
                            answers: q.answers.clone(),
                        },
                        src,
                        q,
                    )
                })
        })
        .collect()
}

/// Concept-level evidence: mastery of the lessons mapped to it and accuracy over all its
/// tagged answers (including mixed checkpoint questions).
pub struct ConceptScore {
    pub concept: &'static tags::Concept,
    pub mastery: Option<f64>,
    pub attempts: i64,
    pub accuracy: f64,
}
impl ConceptScore {
    pub fn score(&self) -> f64 {
        self.mastery.unwrap_or(100.0 * self.accuracy)
    }
}
async fn concept_scores(
    tx: &mut Transaction<'_, Postgres>,
    user: Uuid,
    topics: &[(String, TopicState)],
) -> ApiResult<Vec<ConceptScore>> {
    let now = Utc::now();
    let rows = sqlx::query("SELECT concept,count(*) AS n,count(*) FILTER(WHERE correct) AS ok FROM exercise_attempts WHERE user_id=$1 AND concept IS NOT NULL AND created_at>now()-make_interval(days=>$2) GROUP BY concept")
        .bind(user)
        .bind(PROFILE_WINDOW_DAYS)
        .fetch_all(&mut **tx)
        .await?;
    Ok(rows
        .iter()
        .filter_map(|r| {
            let concept = tags::concept(&r.get::<String, _>("concept"))?;
            let (n, ok): (i64, i64) = (r.get("n"), r.get("ok"));
            let mapped: Vec<&(String, TopicState)> = topics
                .iter()
                .filter(|(id, _)| concept.lessons.contains(id))
                .collect();
            Some(ConceptScore {
                concept,
                mastery: weighted(&mapped, now),
                attempts: n,
                accuracy: (ok as f64 + 1.0) / (n as f64 + 2.0),
            })
        })
        .collect())
}

/// Writing tasks need human review and dictations need verified audio; neither can be planned.
fn plannable(q: &Question) -> bool {
    q.availability == "ready" && !["write", "dict"].contains(&q.kind.as_str())
}

pub struct Meta {
    pub title: String,
    pub level: String,
    pub kind: String,
}

pub async fn topic_states(
    tx: &mut Transaction<'_, Postgres>,
    user: Uuid,
) -> ApiResult<Vec<(String, TopicState)>> {
    let rows = sqlx::query("SELECT * FROM topic_progress WHERE user_id=$1 ORDER BY lesson_id")
        .bind(user)
        .fetch_all(&mut **tx)
        .await?;
    Ok(rows
        .iter()
        .map(|r| (r.get("lesson_id"), store::state_from_row(r)))
        .collect())
}

async fn meta(
    tx: &mut Transaction<'_, Postgres>,
    ids: &[String],
    locale: &str,
) -> ApiResult<HashMap<String, Meta>> {
    let rows = sqlx::query("SELECT lesson_id,payload->>'level' AS level,COALESCE(payload->'material'->>'kind','grammar') AS kind,CASE WHEN $2='ru' THEN COALESCE(payload->'ru_material'->>'title',payload->>'title') ELSE payload->>'title' END AS title FROM lesson_versions JOIN current_lessons USING(lesson_id,content_version) WHERE lesson_id=ANY($1)")
        .bind(ids)
        .bind(locale)
        .fetch_all(&mut **tx)
        .await?;
    Ok(rows
        .iter()
        .map(|r| {
            (
                r.get("lesson_id"),
                Meta {
                    title: r.get("title"),
                    level: r.get("level"),
                    kind: r.get("kind"),
                },
            )
        })
        .collect())
}

async fn lessons(
    tx: &mut Transaction<'_, Postgres>,
    ids: &[String],
    locale: &str,
) -> ApiResult<HashMap<String, Lesson>> {
    let rows: Vec<Value> = sqlx::query_scalar("SELECT payload FROM lesson_versions JOIN current_lessons USING(lesson_id,content_version) WHERE lesson_id=ANY($1)")
        .bind(ids)
        .fetch_all(&mut **tx)
        .await?;
    rows.into_iter()
        .map(|raw| {
            let l = content::localized(
                serde_json::from_value(raw).map_err(|_| unavailable())?,
                locale,
            );
            Ok((l.id.clone(), l))
        })
        .collect()
}

/// Attempt-weighted mean of current (decayed) topic mastery.
fn weighted(topics: &[&(String, TopicState)], now: chrono::DateTime<Utc>) -> Option<f64> {
    let weight: i32 = topics.iter().map(|(_, s)| s.attempts).sum();
    (weight > 0).then(|| {
        topics
            .iter()
            .map(|(_, s)| s.effective_mastery(now) * f64::from(s.attempts))
            .sum::<f64>()
            / f64::from(weight)
    })
}

/// Grammar and vocabulary scores (0–100). Vocabulary blends vocabulary-lesson mastery with
/// accuracy on word-recall practice.
async fn skills(
    tx: &mut Transaction<'_, Postgres>,
    user: Uuid,
    topics: &[(String, TopicState)],
    meta: &HashMap<String, Meta>,
) -> ApiResult<Skills> {
    let now = Utc::now();
    let is_vocab = |id: &String| meta.get(id).is_some_and(|m| m.kind == "vocab");
    let grammar: Vec<_> = topics.iter().filter(|(id, _)| !is_vocab(id)).collect();
    let vocab: Vec<_> = topics.iter().filter(|(id, _)| is_vocab(id)).collect();
    // Untagged rows predate tagging; their vocabulary practice is still recognisable by type.
    let rows = sqlx::query("SELECT COALESCE(skill,CASE WHEN question_type='vocabulary' THEN 'vocabulary' END) AS skill,count(*) AS n,count(*) FILTER(WHERE correct) AS ok FROM exercise_attempts WHERE user_id=$1 AND created_at>now()-make_interval(days=>$2) GROUP BY 1")
        .bind(user)
        .bind(PROFILE_WINDOW_DAYS)
        .fetch_all(&mut **tx)
        .await?;
    let accuracy = |skill: &str| {
        rows.iter()
            .find(|r| r.get::<Option<String>, _>("skill").as_deref() == Some(skill))
            .and_then(|r| {
                let (n, ok): (i64, i64) = (r.get("n"), r.get("ok"));
                (n >= MIN_SKILL_ATTEMPTS).then(|| 100.0 * ok as f64 / n as f64)
            })
    };
    let recall = accuracy("vocabulary");
    let lessons = weighted(&vocab, now);
    let vocabulary = match (lessons, recall) {
        (Some(a), Some(b)) => Some((a + b) / 2.0),
        (a, b) => a.or(b),
    };
    Ok(Skills {
        grammar: weighted(&grammar, now),
        vocabulary,
        reading: accuracy("reading"),
        listening: accuracy("listening"),
    })
}
pub struct Skills {
    pub grammar: Option<f64>,
    pub vocabulary: Option<f64>,
    pub reading: Option<f64>,
    /// Measured with device-voice items (D-028), not reviewed recordings.
    pub listening: Option<f64>,
}

fn topic_json(id: &str, s: &TopicState, m: Option<&Meta>, now: chrono::DateTime<Utc>) -> Value {
    let mastery = s.effective_mastery(now);
    json!({"lesson_id":id,"title":m.map(|m|m.title.as_str()),"level":m.map(|m|m.level.as_str()),"mastery":mastery.round() as i64,"band":topic::band(mastery),"learned":s.is_learned(),"due":s.next_review_at<=now,"next_review_at":s.next_review_at,"attempts":s.attempts,"accuracy":f64::from(s.correct)/f64::from(s.attempts.max(1)),"avg_response_ms":s.avg_response_ms,"common_error":s.most_common_error()})
}

pub async fn profile(State(state): State<AppState>, h: HeaderMap) -> ApiResult<Json<Value>> {
    let who = auth::identity(&state, &h, false).await?;
    let now = Utc::now();
    let mut tx = state.pool.begin().await?;
    let topics = topic_states(&mut tx, who.id).await?;
    let ids: Vec<String> = topics.iter().map(|(id, _)| id.clone()).collect();
    let meta = meta(&mut tx, &ids, &who.locale).await?;
    let skills = skills(&mut tx, who.id, &topics, &meta).await?;
    let mut concepts = concept_scores(&mut tx, who.id, &topics).await?;
    let totals = sqlx::query("SELECT count(*) AS n,count(*) FILTER(WHERE correct) AS ok FROM exercise_attempts WHERE user_id=$1")
        .bind(who.id)
        .fetch_one(&mut *tx)
        .await?;
    let (answered, correct): (i64, i64) = (totals.get("n"), totals.get("ok"));
    let words: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM vocabulary_reviews WHERE user_id=$1 AND interval_days>=$2",
    )
    .bind(who.id)
    .bind(WORD_LEARNED_INTERVAL)
    .fetch_one(&mut *tx)
    .await?;
    let errors = sqlx::query("SELECT error_type,count(*) AS n FROM exercise_attempts WHERE user_id=$1 AND error_type IS NOT NULL AND created_at>now()-make_interval(days=>$2) GROUP BY error_type ORDER BY n DESC,error_type LIMIT $3")
        .bind(who.id)
        .bind(PROFILE_WINDOW_DAYS)
        .bind(LIST_LIMIT as i64)
        .fetch_all(&mut *tx)
        .await?;
    tx.commit().await?;
    let view = |list: Vec<&(String, TopicState)>| {
        list.into_iter()
            .take(LIST_LIMIT)
            .map(|(id, s)| topic_json(id, s, meta.get(id), now))
            .collect::<Vec<_>>()
    };
    let mut by_mastery: Vec<&(String, TopicState)> = topics.iter().collect();
    by_mastery.sort_by(|a, b| {
        a.1.effective_mastery(now)
            .total_cmp(&b.1.effective_mastery(now))
            .then(a.0.cmp(&b.0))
    });
    let weak = by_mastery
        .iter()
        .copied()
        .filter(|(_, s)| {
            s.attempts >= MIN_WEAK_ATTEMPTS
                && topic::band(s.effective_mastery(now)) <= Band::Developing
        })
        .collect();
    let strong = by_mastery
        .iter()
        .rev()
        .copied()
        .filter(|(_, s)| s.effective_mastery(now) >= topic::GOOD_BELOW)
        .collect();
    concepts.retain(|c| {
        c.attempts >= i64::from(MIN_WEAK_ATTEMPTS) && topic::band(c.score()) <= Band::Developing
    });
    concepts.sort_by(|a, b| {
        a.score()
            .total_cmp(&b.score())
            .then(a.concept.id.cmp(&b.concept.id))
    });
    let weak_concepts: Vec<Value> = concepts
        .iter()
        .take(LIST_LIMIT)
        .map(|c| json!({"id":c.concept.id,"title":c.concept.title(&who.locale),"score":c.score().round() as i64,"attempts":c.attempts,"accuracy":c.accuracy}))
        .collect();
    let mut due: Vec<&(String, TopicState)> = topics
        .iter()
        .filter(|(_, s)| s.next_review_at <= now)
        .collect();
    due.sort_by_key(|(id, s)| (s.next_review_at, id.clone()));
    Ok(Json(json!({
        "skills":{"grammar":skills.grammar.map(f64::round),"vocabulary":skills.vocabulary.map(f64::round),"reading":skills.reading.map(f64::round),"listening":skills.listening.map(f64::round),"speaking":null,"writing":null},
        "totals":{"answered":answered,"accuracy":(answered>0).then(||correct as f64/answered as f64),"words_learned":words,"topics_practiced":topics.len(),"topics_learned":topics.iter().filter(|(_,s)|s.is_learned()).count(),"topics_due":due.len()},
        "weak_topics":view(weak),"weak_concepts":weak_concepts,"strong_topics":view(strong),"review_topics":view(due),
        "errors":errors.iter().map(|r|json!({"type":r.get::<String,_>("error_type"),"count":r.get::<i64,_>("n")})).collect::<Vec<_>>(),
        "basis":"answers_assessed_by_lingo; reading counts comprehension questions on lesson texts; listening, speaking and writing are not measured automatically yet",
    })))
}

/// Categorizes topics for today's practice, each list in priority order.
fn categorize(
    topics: &[(String, TopicState)],
    now: chrono::DateTime<Utc>,
) -> HashMap<Kind, Vec<&(String, TopicState)>> {
    let mut out: HashMap<Kind, Vec<&(String, TopicState)>> = HashMap::new();
    for t in topics {
        let s = &t.1;
        let due = s.next_review_at <= now;
        let recurring = s.error_counts.values().any(|n| *n >= RECURRING_ERROR);
        let kind = if due && s.stage == 0 && s.success_days <= 1 {
            Kind::Recent
        } else if due {
            Kind::Review
        } else if s.attempts >= MIN_WEAK_ATTEMPTS
            && (topic::band(s.effective_mastery(now)) <= Band::Developing || recurring)
        {
            Kind::Weak
        } else {
            continue;
        };
        out.entry(kind).or_default().push(t);
    }
    for list in out.values_mut() {
        list.sort_by(|a, b| {
            a.1.effective_mastery(now)
                .total_cmp(&b.1.effective_mastery(now))
                .then(a.1.next_review_at.cmp(&b.1.next_review_at))
                .then(a.0.cmp(&b.0))
        });
    }
    out
}

/// A snapshot item; `topic` is the practised lesson (titled `title`), which may differ from the
/// lesson the question comes from.
fn item(l: &Lesson, q: &Question, kind: &str, topic: &str, title: &str) -> Value {
    json!({"lesson_id":l.id,"content_version":l.content_version,"level":l.level,"question":q,"focus":{"kind":kind,"title":title},"topic":topic})
}

async fn recently_correct(
    tx: &mut Transaction<'_, Postgres>,
    user: Uuid,
) -> ApiResult<HashSet<String>> {
    let ids: Vec<String> = sqlx::query_scalar("SELECT DISTINCT question_id FROM exercise_attempts WHERE user_id=$1 AND correct AND created_at>now()-make_interval(days=>$2)")
        .bind(user)
        .bind(RECENT_CORRECT_DAYS)
        .fetch_all(&mut **tx)
        .await?;
    Ok(ids.into_iter().collect())
}

/// Builds today's mixed practice: same-day repetition of new topics, due reviews, contrast
/// questions for weak topics and recurring errors, and vocabulary recall, interleaved.
pub async fn daily_items(
    tx: &mut Transaction<'_, Postgres>,
    user: Uuid,
    locale: &str,
) -> ApiResult<Vec<Value>> {
    let now = Utc::now();
    let minutes: i32 = sqlx::query_scalar("SELECT study_minutes FROM users WHERE id=$1")
        .bind(user)
        .fetch_one(&mut **tx)
        .await?;
    let topics = topic_states(tx, user).await?;
    let ids: Vec<String> = topics.iter().map(|(id, _)| id.clone()).collect();
    let meta = meta(tx, &ids, locale).await?;
    let skills = skills(tx, user, &topics, &meta).await?;
    let groups = categorize(&topics, now);
    let words = vocabulary_items(tx, user, &ids, locale).await?;
    let mut available: HashMap<Kind, usize> = groups
        .iter()
        .map(|(k, v)| (*k, v.len() * plan::PER_TOPIC))
        .collect();
    available.insert(Kind::Vocabulary, words.len());
    let seen_for_listening = recently_correct(tx, user).await?;
    let heard = listening_items(tx, &ids, locale, &seen_for_listening).await?;
    available.insert(Kind::Listening, heard.len());
    let counts = plan::allocate(
        plan::budget(minutes),
        &plan::shares(skills.grammar, skills.vocabulary, skills.listening),
        &available,
    );

    // Only the lessons that can actually be used are loaded.
    let wanted: Vec<String> = [Kind::Recent, Kind::Review, Kind::Weak]
        .iter()
        .flat_map(|k| {
            groups
                .get(k)
                .into_iter()
                .flatten()
                .take(counts.get(k).copied().unwrap_or(0))
                .map(|(id, _)| id.clone())
        })
        .collect();
    // Reviews and weak topics may borrow same-concept questions from related lessons.
    let topic_levels: HashMap<String, String> = sqlx::query("SELECT lesson_id,payload->>'level' AS level FROM lesson_versions JOIN current_lessons USING(lesson_id,content_version) WHERE lesson_id=ANY($1)")
        .bind(&wanted)
        .fetch_all(&mut **tx)
        .await?
        .iter()
        .map(|r| (r.get("lesson_id"), r.get("level")))
        .collect();
    let mut to_load = wanted.clone();
    for (id, level) in &topic_levels {
        to_load.extend(related_lessons(id, level));
    }
    to_load.sort();
    to_load.dedup();
    let loaded = lessons(tx, &to_load, locale).await?;
    let seen = recently_correct(tx, user).await?;
    let last_types: HashMap<String, String> = sqlx::query("SELECT DISTINCT ON (lesson_id) lesson_id,question_type FROM exercise_attempts WHERE user_id=$1 AND lesson_id=ANY($2) ORDER BY lesson_id,id DESC")
        .bind(user)
        .bind(&wanted)
        .fetch_all(&mut **tx)
        .await?
        .iter()
        .map(|r| (r.get("lesson_id"), r.get("question_type")))
        .collect();
    let mut items = vec![];
    let mut chosen: HashSet<String> = HashSet::new();
    for kind in [Kind::Recent, Kind::Review, Kind::Weak] {
        let mut left = counts.get(&kind).copied().unwrap_or(0);
        for (id, s) in groups.get(&kind).into_iter().flatten() {
            if left == 0 {
                break;
            }
            let Some(l) = loaded.get(id) else { continue };
            // New topics are repeated from their own lesson; known ones may vary the source.
            let pool = topic_candidates(l, &loaded, kind != Kind::Recent);
            let candidates: Vec<Candidate> = pool.iter().map(|(c, _, _)| c.clone()).collect();
            // New topics are simply repeated; known topics are probed where the learner errs.
            let probe = match kind {
                Kind::Recent => &[][..],
                _ => s
                    .most_common_error()
                    .and_then(ErrorType::from_code)
                    .map_or(&[][..], ErrorType::probe_tokens),
            };
            for c in plan::pick(
                &candidates,
                left.min(plan::PER_TOPIC),
                &seen,
                &chosen,
                last_types.get(id).map(String::as_str),
                probe,
            ) {
                let (_, src, q) = pool.iter().find(|(x, _, _)| x.id == c.id).unwrap();
                items.push(item(src, q, kind_name(kind), id, &l.title));
                chosen.insert(c.id);
                left -= 1;
            }
        }
    }
    // Topic questions are interleaved; words and listening are spread evenly between them.
    let topics = plan::interleave(&items, |i| i["topic"].as_str().unwrap_or("").to_string());
    let words: Vec<Value> = words
        .into_iter()
        .take(counts.get(&Kind::Vocabulary).copied().unwrap_or(0))
        .collect();
    let heard: Vec<Value> = heard
        .into_iter()
        .take(counts.get(&Kind::Listening).copied().unwrap_or(0))
        .collect();
    let mut out = plan::spread(plan::spread(topics, words), heard);
    // One spoken answer closes the session: production after recognition and recall.
    out.extend(speaking_item(tx, &ids, locale).await?);
    Ok(out)
}

fn kind_name(k: Kind) -> &'static str {
    match k {
        Kind::Recent => "recent",
        Kind::Review => "review",
        Kind::Weak => "weak",
        Kind::Vocabulary => "vocabulary",
        Kind::Listening => "listening",
    }
}

/// A speaking question from a practised lesson's dialogue, rotating by day so it varies.
async fn speaking_item(
    tx: &mut Transaction<'_, Postgres>,
    practised: &[String],
    locale: &str,
) -> ApiResult<Option<Value>> {
    let loaded = lessons(tx, practised, locale).await?;
    let mut all = vec![];
    for id in practised {
        if let Some(l) = loaded.get(id) {
            all.extend(speaking::prompts(l).into_iter().map(|p| (l, p)));
        }
    }
    if all.is_empty() {
        return Ok(None);
    }
    let day = Utc::now().date_naive().num_days_from_ce() as usize;
    let (l, p) = &all[day % all.len()];
    let q = Question {
        id: p.id.clone(),
        kind: "speak".into(),
        prompt: p.question.clone(),
        answers: vec![p.model.clone()],
        explanation: p.model.clone(),
        options: vec![],
        words: vec![],
        strict_spelling: false,
        availability: "ready".into(),
        ru: Value::Null,
        source_prompt: None,
    };
    Ok(Some(
        json!({"lesson_id":l.id,"content_version":l.content_version,"level":l.level,"focus":{"kind":"speaking","title":l.title},"topic":format!("speak:{}",q.id),"audio":generate::speech(&p.question),"question":q}),
    ))
}

/// Most listening items one practised lesson contributes, so several lessons are heard.
pub const LISTENING_PER_LESSON: usize = 3;

fn listen_item(l: &Lesson, q: Question, spoken: &str) -> Value {
    json!({"lesson_id":l.id,"content_version":l.content_version,"level":l.level,"focus":{"kind":"listening","title":l.title},"topic":format!("listen:{}",q.id),"audio":generate::speech(spoken),"question":q})
}

/// Listening practice from practised lessons, spoken by the device voice: choose the meaning of
/// an example sentence, type a short sentence (including the lessons' own dictations), and
/// type the word missing from a vocabulary example. Recently mastered items are skipped.
async fn listening_items(
    tx: &mut Transaction<'_, Postgres>,
    practised: &[String],
    locale: &str,
    seen: &HashSet<String>,
) -> ApiResult<Vec<Value>> {
    let loaded = lessons(tx, practised, locale).await?;
    let mut per_lesson: Vec<Vec<Value>> = vec![];
    for id in practised {
        let Some(l) = loaded.get(id) else { continue };
        let mut choose = vec![];
        let mut dictate = vec![];
        let mut gaps = vec![];
        let examples: Vec<(&str, &str)> = l.material["ex"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|e| Some((e["en"].as_str()?, e["tr"].as_str()?)))
            .collect();
        for (i, (en, meaning)) in examples.iter().enumerate() {
            let others: Vec<&str> = examples.iter().map(|e| e.1).collect();
            if let Some(q) =
                generate::listen_choose(format!("{}:listen:ex:{i}", l.id), en, meaning, &others)
            {
                choose.push(listen_item(l, q, en));
            }
            if let Some(q) = generate::dictation(format!("{}:listen:say:{i}", l.id), en) {
                dictate.push(listen_item(l, q, en));
            }
        }
        // The lessons' own dictations have text but no reviewed recording yet.
        for q in l.questions.iter().filter(|q| q.kind == "dict") {
            if let Some(text) = q.answers.first()
                && let Some(d) = generate::dictation(format!("{}:listen", q.id), text)
            {
                dictate.insert(0, listen_item(l, d, text));
            }
        }
        for (i, v) in l.material["vocab"]
            .as_array()
            .into_iter()
            .flatten()
            .enumerate()
        {
            if let (Some(word), Some(example)) = (v["word"].as_str(), v["example"].as_str())
                && let Some(q) =
                    generate::listen_gap(format!("{}:v:{i}:listen", l.id), example, word.trim())
            {
                gaps.push(listen_item(l, q, example));
            }
        }
        let fresh = |list: Vec<Value>| {
            list.into_iter()
                .find(|i| !seen.contains(i["question"]["id"].as_str().unwrap_or("")))
        };
        per_lesson.push(
            [fresh(choose), fresh(dictate), fresh(gaps)]
                .into_iter()
                .flatten()
                .take(LISTENING_PER_LESSON)
                .collect(),
        );
    }
    // One item per lesson in turn, so a short session still hears several lessons.
    let mut out = vec![];
    for round in 0..LISTENING_PER_LESSON {
        out.extend(per_lesson.iter().filter_map(|l| l.get(round).cloned()));
    }
    Ok(out)
}

fn vocab_item(entries: &[&Value], q: Question) -> Value {
    let first = entries[0];
    let ids: Vec<&Value> = entries.iter().map(|e| &e["id"]).collect();
    json!({"lesson_id":first["lesson_id"],"content_version":first["content_version"],"level":first["level"],"focus":{"kind":"vocabulary","title":first["lesson_title"]},"topic":format!("vocab:{}",q.id),"vocab_ids":ids,"question":q})
}

/// Vocabulary practice in the order a word is met: words due for review first (spelled from
/// letters until recalled once, then typed), one word-bank passage from a practised lesson's
/// text, then new words introduced by matching (or spelling when too few share a lesson).
async fn vocabulary_items(
    tx: &mut Transaction<'_, Postgres>,
    user: Uuid,
    practised: &[String],
    locale: &str,
) -> ApiResult<Vec<Value>> {
    let reviews = sqlx::query("SELECT item_id,interval_days,due_at<=now() AS due FROM vocabulary_reviews WHERE user_id=$1 ORDER BY due_at,item_id")
        .bind(user)
        .fetch_all(&mut **tx)
        .await?;
    let due: Vec<(String, i32)> = reviews
        .iter()
        .filter(|r| r.get::<bool, _>("due"))
        .map(|r| (r.get("item_id"), r.get("interval_days")))
        .collect();
    let known: HashSet<String> = reviews.iter().map(|r| r.get("item_id")).collect();
    let mut ids: Vec<String> = practised.to_vec();
    ids.extend(
        due.iter()
            .filter_map(|(id, _)| id.split(":v:").next().map(str::to_string)),
    );
    ids.sort();
    ids.dedup();
    let rows: Vec<Value> = sqlx::query_scalar("SELECT payload FROM lesson_versions JOIN current_lessons USING(lesson_id,content_version) WHERE lesson_id=ANY($1) ORDER BY position,lesson_id")
        .bind(&ids)
        .fetch_all(&mut **tx)
        .await?;
    let words = crate::practice::vocabulary_rows(rows.clone(), locale)?;
    let by_id: HashMap<&str, &Value> = words
        .iter()
        .map(|w| (w["id"].as_str().unwrap_or(""), w))
        .collect();
    let mut items = vec![];
    for (id, interval) in &due {
        let Some(w) = by_id.get(id.as_str()) else {
            continue;
        };
        let q = match (*interval == 0).then(|| generate::anagram(w)).flatten() {
            Some(spell) => spell,
            None => crate::practice::vocab_question(w)?,
        };
        items.push(vocab_item(&[w], q));
    }
    for raw in rows {
        let l = content::localized(
            serde_json::from_value(raw).map_err(|_| unavailable())?,
            locale,
        );
        let Some(text) = l.material["text"]
            .as_str()
            .filter(|t| !t.trim().is_empty() && practised.contains(&l.id))
        else {
            continue;
        };
        let entries: Vec<&Value> = words
            .iter()
            .filter(|w| w["lesson_id"] == l.id.as_str())
            .collect();
        if let Some(q) = generate::word_bank(&l.id, text, &entries) {
            // Gap order decides which word each answer line belongs to.
            let ordered: Vec<&Value> = q.answers[0]
                .split('\n')
                .filter_map(|a| {
                    entries.iter().copied().find(|e| {
                        e["word"]
                            .as_str()
                            .is_some_and(|w| w.split(" / ").next() == Some(a))
                    })
                })
                .collect();
            items.push(vocab_item(&ordered, q));
            break;
        }
    }
    let fresh: Vec<&Value> = words
        .iter()
        .filter(|w| !known.contains(w["id"].as_str().unwrap_or("")))
        .collect();
    let mut lessons: Vec<&Value> = vec![];
    for w in &fresh {
        if !lessons.iter().any(|l| **l == w["lesson_id"]) {
            lessons.push(&w["lesson_id"]);
        }
    }
    for lesson in lessons {
        let group: Vec<&Value> = fresh
            .iter()
            .copied()
            .filter(|w| w["lesson_id"] == *lesson)
            .collect();
        let mut rest = group.as_slice();
        while rest.len() >= generate::MIN_MATCH_SIZE {
            let take = rest.len().min(generate::MATCH_SIZE);
            match generate::matching(&rest[..take]) {
                Some(q) => items.push(vocab_item(&rest[..take], q)),
                None => break,
            }
            rest = &rest[take..];
        }
        for w in rest {
            let q = match generate::anagram(w) {
                Some(spell) => spell,
                None => crate::practice::vocab_question(w)?,
            };
            items.push(vocab_item(&[w], q));
        }
    }
    Ok(items)
}

/// After a mistake in a daily session: another question on the same topic, preferring ones that
/// probe the same error and a different question type. None for vocabulary or exhausted topics.
pub async fn follow_up(
    tx: &mut Transaction<'_, Postgres>,
    user: Uuid,
    locale: &str,
    items: &[Value],
    missed: &Value,
    error: Option<ErrorType>,
) -> ApiResult<Option<Value>> {
    let topic = missed["topic"].as_str().unwrap_or("");
    let follow_ups = items
        .iter()
        .filter(|i| i["focus"]["kind"] == "follow_up")
        .count();
    if topic.is_empty()
        || topic.starts_with("vocab:")
        || topic.starts_with("listen:")
        || follow_ups >= plan::MAX_FOLLOW_UPS
    {
        return Ok(None);
    }
    let mut ids = vec![topic.to_string()];
    if let Some(level) = missed["level"].as_str() {
        ids.extend(related_lessons(topic, level));
    }
    let loaded = lessons(tx, &ids, locale).await?;
    let Some(l) = loaded.get(topic) else {
        return Ok(None);
    };
    let used: HashSet<String> = items
        .iter()
        .filter_map(|i| i["question"]["id"].as_str().map(str::to_string))
        .collect();
    let pool = topic_candidates(l, &loaded, true);
    let candidates: Vec<Candidate> = pool.iter().map(|(c, _, _)| c.clone()).collect();
    let probe = error.map_or(&[][..], ErrorType::probe_tokens);
    let seen = recently_correct(tx, user).await?;
    let pick = plan::pick(
        &candidates,
        1,
        &seen,
        &used,
        missed["question"]["type"].as_str(),
        probe,
    );
    Ok(pick.first().map(|c| {
        let (_, src, q) = pool.iter().find(|(x, _, _)| x.id == c.id).unwrap();
        item(src, q, "follow_up", topic, &l.title)
    }))
}

fn local_today(timezone: &str) -> ApiResult<NaiveDate> {
    let tz: chrono_tz::Tz = timezone.parse().map_err(|_| unavailable())?;
    Ok(Utc::now().with_timezone(&tz).date_naive())
}

/// Today's study plan: the next new lesson, then mixed practice. The home screen starts the first
/// unfinished step, so the learner never has to choose what to study.
pub async fn today(State(state): State<AppState>, h: HeaderMap) -> ApiResult<Json<Value>> {
    let who = auth::identity(&state, &h, false).await?;
    let today = local_today(&who.timezone)?;
    let mut tx = state.pool.begin().await?;
    let sql = format!(
        "SELECT lesson_id,payload->>'level' AS level,CASE WHEN $1='ru' THEN COALESCE(payload->'ru_material'->>'title',payload->>'title') ELSE payload->>'title' END AS title FROM lesson_versions JOIN current_lessons USING(lesson_id,content_version) WHERE lesson_id NOT IN (SELECT lesson_id FROM completions WHERE user_id=$2) ORDER BY {}",
        content::LESSON_ORDER
    );
    let open = sqlx::query(&sql)
        .bind(&who.locale)
        .bind(who.id)
        .fetch_all(&mut *tx)
        .await?;
    let placement: Option<String> = sqlx::query_scalar("SELECT placement_result->>'start_lesson_id' FROM users WHERE id=$1 AND start_point='placement'")
        .bind(who.id)
        .fetch_optional(&mut *tx)
        .await?
        .flatten();
    // A placement start skips earlier levels' lessons that are still open.
    let start = placement
        .as_ref()
        .and_then(|id| {
            open.iter()
                .position(|r| r.get::<String, _>("lesson_id") == *id)
        })
        .unwrap_or(0);
    let next = open
        .iter()
        .skip(start)
        .chain(open.iter().take(start))
        .next()
        .map(|r| {
            (
                r.get::<String, _>("lesson_id"),
                r.get::<String, _>("title"),
                r.get::<String, _>("level"),
            )
        });
    // A lesson the learner already started comes before a new one.
    let started: Option<String> = sqlx::query_scalar("SELECT lesson_id FROM lesson_sessions JOIN current_lessons USING(lesson_id) WHERE user_id=$1 AND status='active' ORDER BY created_at DESC LIMIT 1")
        .bind(who.id)
        .fetch_optional(&mut *tx)
        .await?;
    let lesson = match started {
        Some(id) => meta(&mut tx, std::slice::from_ref(&id), &who.locale)
            .await?
            .remove(&id)
            .map(|m| json!({"lesson_id":id,"title":m.title,"level":m.level,"in_progress":true})),
        None => next.map(|(id, title, level)| json!({"lesson_id":id,"title":title,"level":level,"in_progress":false})),
    };
    let lesson_done: bool = sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM completions WHERE user_id=$1 AND (completed_at AT TIME ZONE $2)::date=$3)")
        .bind(who.id)
        .bind(&who.timezone)
        .bind(today)
        .fetch_one(&mut *tx)
        .await?;
    let active: Option<Uuid> = sqlx::query_scalar("SELECT id FROM practice_sessions WHERE user_id=$1 AND mode='daily' AND status='active' ORDER BY created_at DESC LIMIT 1")
        .bind(who.id)
        .fetch_optional(&mut *tx)
        .await?;
    let practice_done: bool = sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM practice_sessions WHERE user_id=$1 AND mode='daily' AND status='completed' AND (created_at AT TIME ZONE $2)::date=$3)")
        .bind(who.id)
        .bind(&who.timezone)
        .bind(today)
        .fetch_one(&mut *tx)
        .await?;
    let items = daily_items(&mut tx, who.id, &who.locale).await?;
    let topics = topic_states(&mut tx, who.id).await?;
    // Prerequisites of today's lesson the learner has shown to be weak: guidance, never a lock.
    let scores = concept_scores(&mut tx, who.id, &topics).await?;
    let lesson_id = lesson
        .as_ref()
        .and_then(|l| l["lesson_id"].as_str())
        .unwrap_or("");
    let mut gaps: Vec<Value> = vec![];
    for c in tags::lesson_concepts(lesson_id) {
        for r in &c.requires {
            let weak = scores.iter().find(|s| s.concept.id == *r).is_some_and(|s| {
                s.attempts >= i64::from(MIN_WEAK_ATTEMPTS) && topic::band(s.score()) == Band::Weak
            });
            if weak && !gaps.iter().any(|g| g["id"] == r.as_str()) {
                let concept = tags::concept(r).unwrap();
                gaps.push(json!({"id":concept.id,"title":concept.title(&who.locale)}));
            }
        }
    }
    tx.commit().await?;
    let groups = categorize(&topics, Utc::now());
    let count = |k: Kind| groups.get(&k).map_or(0, Vec::len);
    let mut breakdown: HashMap<&str, usize> = HashMap::new();
    for i in &items {
        *breakdown
            .entry(i["focus"]["kind"].as_str().unwrap_or(""))
            .or_default() += 1;
    }
    Ok(Json(json!({
        "date":today,
        "lesson":lesson,
        "lesson_completed_today":lesson_done,
        "practice":{"available_items":items.len(),"breakdown":breakdown,"active_session_id":active,"completed_today":practice_done},
        "due_topic_count":count(Kind::Recent)+count(Kind::Review),
        "weak_topic_count":count(Kind::Weak),
        "prerequisite_gaps":gaps,
    })))
}
