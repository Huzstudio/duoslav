//! Explainable study recommendations from the owner's latest answers, not a proficiency score.
use crate::{AppState, auth, content, error::*};
use axum::{Json, extract::State, http::HeaderMap};
use serde_json::{Value, json};
use sqlx::Row;
pub async fn get(State(s): State<AppState>, h: HeaderMap) -> ApiResult<Json<Value>> {
    let who = auth::identity(&s, &h, false).await?;
    let rows=sqlx::query("WITH latest AS (SELECT DISTINCT ON (ls.lesson_id,a.question_id) ls.lesson_id,a.question_id,a.correct FROM answers a JOIN lesson_sessions ls ON ls.id=a.session_id WHERE ls.user_id=$1 AND a.created_at>now()-interval '30 days' ORDER BY ls.lesson_id,a.question_id,a.created_at DESC,a.session_id DESC) SELECT lesson_id,count(*)::bigint AS attempted,count(*) FILTER(WHERE NOT correct)::bigint AS remaining,array_agg(question_id) FILTER(WHERE NOT correct) AS question_ids FROM latest GROUP BY lesson_id HAVING count(*) FILTER(WHERE NOT correct)>0 ORDER BY remaining DESC,lesson_id LIMIT 20")
 .bind(who.id).fetch_all(&s.pool).await?;
    let mut items = Vec::new();
    for row in rows {
        let id: String = row.get("lesson_id");
        let l = content::localized(content::get(&s.pool, &id, None).await?, &who.locale);
        let ids: Vec<String> = row.get("question_ids");
        let mut types: Vec<String> = l
            .questions
            .iter()
            .filter(|q| ids.contains(&q.id))
            .map(|q| q.kind.clone())
            .collect();
        types.sort();
        types.dedup();
        items.push(json!({"lesson_id":id,"title":l.title,"level":l.level,"attempted_questions":row.get::<i64,_>("attempted"),"latest_incorrect":row.get::<i64,_>("remaining"),"question_types":types}));
    }
    Ok(Json(
        json!({"basis":"latest_answer_per_question_last_30_days","proficiency_assessment":false,"items":items}),
    ))
}
