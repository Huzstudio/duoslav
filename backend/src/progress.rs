use crate::{AppState, auth, content, error::*};
use axum::{Json, extract::State, http::HeaderMap};
use chrono::{Days, NaiveDate, Utc};
use serde::Deserialize;
use serde_json::{Value, json};
use sqlx::Row;
use std::collections::HashSet;
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Preferences {
    locale: String,
    timezone: String,
    daily_goal: i32,
    english_variant: String,
    study_minutes: i32,
    theme: Option<String>,
    sound: Option<bool>,
    reduced_motion: Option<bool>,
    slow_audio: Option<bool>,
    reminders: Option<bool>,
    goal: Option<String>,
}
pub async fn preferences(State(s): State<AppState>, h: HeaderMap) -> ApiResult<Json<Value>> {
    let who = auth::identity(&s, &h, false).await?;
    Ok(Json(read_preferences(&s, who.id).await?))
}
async fn read_preferences(s: &AppState, id: uuid::Uuid) -> ApiResult<Value> {
    let r = sqlx::query(
        "SELECT locale,timezone,daily_goal,english_variant,study_minutes,theme,sound,reduced_motion,slow_audio,reminders,learning_goal,onboarded FROM users WHERE id=$1",
    )
    .bind(id)
    .fetch_one(&s.pool)
    .await?;
    Ok(
        json!({"locale":r.get::<String,_>("locale"),"timezone":r.get::<String,_>("timezone"),"daily_goal":r.get::<i32,_>("daily_goal"),"english_variant":r.get::<String,_>("english_variant"),"study_minutes":r.get::<i32,_>("study_minutes"),"theme":r.get::<String,_>("theme"),"sound":r.get::<bool,_>("sound"),"reduced_motion":r.get::<bool,_>("reduced_motion"),"slow_audio":r.get::<bool,_>("slow_audio"),"reminders":r.get::<bool,_>("reminders"),"goal":r.get::<Option<String>,_>("learning_goal"),"onboarded":r.get::<bool,_>("onboarded")}),
    )
}
pub async fn set_preferences(
    State(s): State<AppState>,
    h: HeaderMap,
    Json(p): Json<Preferences>,
) -> ApiResult<Json<Value>> {
    let who = auth::identity(&s, &h, true).await?;
    if !["tr", "ru"].contains(&p.locale.as_str())
        || p.timezone.parse::<chrono_tz::Tz>().is_err()
        || ![20, 30, 50].contains(&p.daily_goal)
        || !["american", "british"].contains(&p.english_variant.as_str())
        || ![5, 10, 15, 20, 30, 60].contains(&p.study_minutes)
    {
        return Err(bad("invalid_preferences"));
    }
    if p.theme
        .as_ref()
        .is_some_and(|t| !["system", "light", "dark"].contains(&t.as_str()))
        || p.goal.as_ref().is_some_and(|g| {
            !["daily", "travel", "work", "study", "exam", "culture"].contains(&g.as_str())
        })
    {
        return Err(bad("invalid_preferences"));
    }
    sqlx::query("UPDATE users SET locale=$2,timezone=$3,daily_goal=$4,english_variant=$5,study_minutes=$6,theme=COALESCE($7,theme),sound=COALESCE($8,sound),reduced_motion=COALESCE($9,reduced_motion),slow_audio=COALESCE($10,slow_audio),reminders=COALESCE($11,reminders),learning_goal=COALESCE($12,learning_goal) WHERE id=$1").bind(who.id).bind(p.locale).bind(p.timezone).bind(p.daily_goal).bind(p.english_variant).bind(p.study_minutes).bind(p.theme).bind(p.sound).bind(p.reduced_motion).bind(p.slow_audio).bind(p.reminders).bind(p.goal).execute(&s.pool).await?;
    Ok(Json(read_preferences(&s, who.id).await?))
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PreferencePatch {
    theme: Option<String>,
    sound: Option<bool>,
    reduced_motion: Option<bool>,
    slow_audio: Option<bool>,
    reminders: Option<bool>,
}
pub async fn patch_preferences(
    State(s): State<AppState>,
    h: HeaderMap,
    Json(p): Json<PreferencePatch>,
) -> ApiResult<Json<Value>> {
    let who = auth::identity(&s, &h, true).await?;
    if p.theme
        .as_ref()
        .is_some_and(|t| !["system", "light", "dark"].contains(&t.as_str()))
    {
        return Err(bad("invalid_preferences"));
    }
    sqlx::query("UPDATE users SET theme=COALESCE($2,theme),sound=COALESCE($3,sound),reduced_motion=COALESCE($4,reduced_motion),slow_audio=COALESCE($5,slow_audio),reminders=COALESCE($6,reminders) WHERE id=$1").bind(who.id).bind(p.theme).bind(p.sound).bind(p.reduced_motion).bind(p.slow_audio).bind(p.reminders).execute(&s.pool).await?;
    Ok(Json(read_preferences(&s, who.id).await?))
}
pub fn streak(days: &HashSet<NaiveDate>, today: NaiveDate) -> i32 {
    let mut current = if days.contains(&today) {
        today
    } else {
        today.checked_sub_days(Days::new(1)).unwrap()
    };
    let mut count = 0;
    while days.contains(&current) {
        count += 1;
        let Some(previous) = current.checked_sub_days(Days::new(1)) else {
            break;
        };
        current = previous;
    }
    count
}
pub async fn calendar(s: &AppState, id: uuid::Uuid, timezone: &str) -> ApiResult<Value> {
    let tz: chrono_tz::Tz = timezone.parse().map_err(|_| unavailable())?;
    let today = Utc::now().with_timezone(&tz).date_naive();
    let rows=sqlx::query("SELECT study_day,sum(amount)::bigint AS xp FROM xp_ledger WHERE user_id=$1 AND amount>0 GROUP BY study_day ORDER BY study_day DESC").bind(id).fetch_all(&s.pool).await?;
    let days: HashSet<NaiveDate> = rows.iter().map(|r| r.get("study_day")).collect();
    let day_xp = rows
        .iter()
        .find(|r| r.get::<NaiveDate, _>("study_day") == today)
        .map(|r| r.get::<i64, _>("xp"))
        .unwrap_or(0);
    Ok(
        json!({"streak_days":streak(&days,today),"today_xp":day_xp,"study_days":rows.iter().take(365).map(|r|json!({"date":r.get::<NaiveDate,_>("study_day"),"xp":r.get::<i64,_>("xp")})).collect::<Vec<_>>()}),
    )
}
pub async fn reviews(State(s): State<AppState>, h: HeaderMap) -> ApiResult<Json<Value>> {
    let who = auth::identity(&s, &h, false).await?;
    let rows=sqlx::query("SELECT question_id,lesson_id,content_version,due_at,interval_days FROM reviews WHERE user_id=$1 AND due_at<=now() ORDER BY due_at,question_id LIMIT 50").bind(who.id).fetch_all(&s.pool).await?;
    let mut items = vec![];
    for r in rows {
        let id: String = r.get("lesson_id");
        let version: String = r.get("content_version");
        let question: String = r.get("question_id");
        let l = content::get(&s.pool, &id, Some(&version)).await?;
        let l = content::localized(l, &who.locale);
        let public = content::public(&l);
        let q = public["questions"]
            .as_array()
            .unwrap()
            .iter()
            .find(|q| q["id"] == question)
            .ok_or_else(unavailable)?;
        items.push(json!({"lesson_id":id,"content_version":version,"question":q,"due_at":r.get::<chrono::DateTime<Utc>,_>("due_at"),"interval_days":r.get::<i32,_>("interval_days")}));
    }
    Ok(Json(json!({"items":items,"limit":50})))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn streak_grace_and_boundaries() {
        let days = HashSet::from([
            NaiveDate::from_ymd_opt(2026, 12, 31).unwrap(),
            NaiveDate::from_ymd_opt(2027, 1, 1).unwrap(),
        ]);
        assert_eq!(
            streak(&days, NaiveDate::from_ymd_opt(2027, 1, 1).unwrap()),
            2
        );
        assert_eq!(
            streak(&days, NaiveDate::from_ymd_opt(2027, 1, 2).unwrap()),
            2
        );
        assert_eq!(
            streak(&days, NaiveDate::from_ymd_opt(2027, 1, 3).unwrap()),
            0
        );
    }
    #[test]
    fn timezone_day_boundary() {
        let at = chrono::DateTime::parse_from_rfc3339("2026-11-01T22:30:00Z").unwrap();
        assert_eq!(
            at.with_timezone(&chrono_tz::Europe::Istanbul)
                .date_naive()
                .to_string(),
            "2026-11-02"
        );
        assert_eq!(
            at.with_timezone(&chrono_tz::America::New_York)
                .date_naive()
                .to_string(),
            "2026-11-01"
        );
    }
}
