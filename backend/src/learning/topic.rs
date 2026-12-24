//! Per-topic learning state: mastery, review scheduling and decay. Pure functions; the store
//! module persists the state. Every tunable value is a named constant documented here.
use chrono::{DateTime, Duration, NaiveDate, Utc};
use serde::Serialize;
use std::collections::BTreeMap;

/// Review intervals by stage: a same-day check, then 1, 3, 7, 14, 30 and 60 days.
pub const STAGE_INTERVALS_DAYS: [i64; 7] = [0, 1, 3, 7, 14, 30, 60];
/// Stage 0 ("same day") and post-mistake reviews come back after this many hours.
pub const SAME_DAY_REVIEW_HOURS: i64 = 4;
/// A mistake drops the topic this many stages (at most once per study day).
pub const LAPSE_STAGES: i16 = 2;
/// Correct and fast this many times in a row lets a due review skip one extra stage.
pub const FAST_STREAK: i32 = 3;
/// Attempt fluency at or above this counts as "fast" for stage skipping.
pub const FAST_FLUENCY: f64 = 0.8;
/// Weight of the newest answer in the recent-accuracy and fluency moving averages.
pub const RECENT_WEIGHT: f64 = 0.3;
/// Response time relative to the learner's own median for that question type:
/// at or below FAST_RATIO is fully fluent, at or above SLOW_RATIO is not fluent at all.
pub const FAST_RATIO: f64 = 0.75;
pub const SLOW_RATIO: f64 = 2.5;
/// Attempts needed before accuracy is trusted fully; fewer attempts scale mastery down.
pub const MIN_EVIDENCE: i32 = 5;
/// Distinct question types answered correctly for full "variety" credit.
pub const VARIETY_TYPES: usize = 3;
/// Mastery ceilings by number of distinct days with a correct answer: one study day cannot make
/// a topic "strong"; only success on separate days can.
pub const RETENTION_CAPS: [f64; 3] = [70.0, 85.0, 100.0];
/// Each consecutive mistake lowers mastery by this much, up to the maximum.
pub const WRONG_STREAK_PENALTY: f64 = 5.0;
pub const MAX_WRONG_STREAK_PENALTY: f64 = 15.0;
/// Overdue topics lose this much mastery per overdue day, up to the maximum.
pub const DECAY_PER_OVERDUE_DAY: f64 = 0.5;
pub const MAX_DECAY: f64 = 20.0;
/// Component weights of the mastery score (sum to 1).
pub const W_ACCURACY: f64 = 0.30;
pub const W_RECENT: f64 = 0.30;
pub const W_FLUENCY: f64 = 0.15;
pub const W_RETENTION: f64 = 0.15;
pub const W_VARIETY: f64 = 0.10;
/// Fluency assumed while no timing baseline exists: neither rewarded nor punished.
pub const NEUTRAL_FLUENCY: f64 = 0.5;
/// Mastery band boundaries.
pub const WEAK_BELOW: f64 = 40.0;
pub const DEVELOPING_BELOW: f64 = 65.0;
pub const GOOD_BELOW: f64 = 80.0;
pub const STRONG_BELOW: f64 = 90.0;
/// "Learned" needs this mastery, success on this many separate days and this many question types.
pub const LEARNED_MASTERY: f64 = 80.0;
pub const LEARNED_DAYS: i32 = 3;
pub const LEARNED_TYPES: usize = 2;
pub const LEARNED_MIN_FLUENCY: f64 = 0.4;

#[derive(Clone, Debug, PartialEq)]
pub struct TopicState {
    pub mastery: f64,
    pub attempts: i32,
    pub correct: i32,
    pub recent_accuracy: f64,
    pub fluency: Option<f64>,
    pub avg_response_ms: Option<i32>,
    pub timed_attempts: i32,
    pub consecutive_correct: i32,
    pub consecutive_wrong: i32,
    pub stage: i16,
    pub next_review_at: DateTime<Utc>,
    pub last_practiced_at: DateTime<Utc>,
    pub success_days: i32,
    pub last_success_day: Option<NaiveDate>,
    pub last_lapse_day: Option<NaiveDate>,
    pub correct_types: Vec<String>,
    pub error_counts: BTreeMap<String, i32>,
    pub last_error_type: Option<String>,
}

pub struct Attempt<'a> {
    pub correct: bool,
    pub question_type: &'a str,
    pub response_ms: Option<i32>,
    /// The learner's median response time for this question type, when enough samples exist.
    pub baseline_ms: Option<f64>,
    pub error_type: Option<&'a str>,
    pub at: DateTime<Utc>,
    pub study_day: NaiveDate,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Band {
    Weak,
    Developing,
    Good,
    Strong,
    Mastered,
}

pub fn band(mastery: f64) -> Band {
    match mastery {
        m if m < WEAK_BELOW => Band::Weak,
        m if m < DEVELOPING_BELOW => Band::Developing,
        m if m < GOOD_BELOW => Band::Good,
        m if m < STRONG_BELOW => Band::Strong,
        _ => Band::Mastered,
    }
}

/// 1.0 = as fast as the learner usually is (or faster), 0.0 = far slower than usual.
pub fn attempt_fluency(response_ms: i32, baseline_ms: f64) -> f64 {
    if baseline_ms <= 0.0 {
        return NEUTRAL_FLUENCY;
    }
    let ratio = f64::from(response_ms) / baseline_ms;
    ((SLOW_RATIO - ratio) / (SLOW_RATIO - FAST_RATIO)).clamp(0.0, 1.0)
}

fn interval(stage: i16) -> Duration {
    let i = usize::try_from(stage)
        .unwrap_or(0)
        .min(STAGE_INTERVALS_DAYS.len() - 1);
    match STAGE_INTERVALS_DAYS[i] {
        0 => Duration::hours(SAME_DAY_REVIEW_HOURS),
        days => Duration::days(days),
    }
}
const MAX_STAGE: i16 = STAGE_INTERVALS_DAYS.len() as i16 - 1;

impl TopicState {
    pub fn new(at: DateTime<Utc>) -> Self {
        Self {
            mastery: 0.0,
            attempts: 0,
            correct: 0,
            recent_accuracy: 0.0,
            fluency: None,
            avg_response_ms: None,
            timed_attempts: 0,
            consecutive_correct: 0,
            consecutive_wrong: 0,
            stage: 0,
            next_review_at: at,
            last_practiced_at: at,
            success_days: 0,
            last_success_day: None,
            last_lapse_day: None,
            correct_types: vec![],
            error_counts: BTreeMap::new(),
            last_error_type: None,
        }
    }

    /// Applies one assessed answer: counters, moving averages, schedule and mastery.
    pub fn record(&mut self, a: &Attempt) {
        let first = self.attempts == 0;
        let due = a.at >= self.next_review_at;
        self.attempts += 1;
        let hit = if a.correct { 1.0 } else { 0.0 };
        self.recent_accuracy = if first {
            hit
        } else {
            RECENT_WEIGHT * hit + (1.0 - RECENT_WEIGHT) * self.recent_accuracy
        };
        let mut fast = false;
        if let Some(ms) = a.response_ms {
            let total = i64::from(self.avg_response_ms.unwrap_or(0))
                * i64::from(self.timed_attempts)
                + i64::from(ms);
            self.timed_attempts += 1;
            self.avg_response_ms = Some((total / i64::from(self.timed_attempts)) as i32);
            // Only correct answers say anything about automaticity.
            if let (true, Some(base)) = (a.correct, a.baseline_ms) {
                let f = attempt_fluency(ms, base);
                fast = f >= FAST_FLUENCY;
                self.fluency = Some(
                    self.fluency
                        .map_or(f, |old| RECENT_WEIGHT * f + (1.0 - RECENT_WEIGHT) * old),
                );
            }
        }
        if a.correct {
            self.correct += 1;
            self.consecutive_correct += 1;
            self.consecutive_wrong = 0;
            if self.last_success_day != Some(a.study_day) {
                self.success_days += 1;
                self.last_success_day = Some(a.study_day);
            }
            if !self.correct_types.iter().any(|t| t == a.question_type) {
                self.correct_types.push(a.question_type.to_string());
            }
            if first {
                self.stage = 0;
                self.next_review_at = a.at + interval(0);
            } else if due {
                let skip = if fast && self.consecutive_correct >= FAST_STREAK {
                    2
                } else {
                    1
                };
                self.stage = (self.stage + skip).min(MAX_STAGE);
                self.next_review_at = a.at + interval(self.stage);
            }
        } else {
            self.consecutive_wrong += 1;
            self.consecutive_correct = 0;
            if let Some(e) = a.error_type {
                *self.error_counts.entry(e.to_string()).or_default() += 1;
                self.last_error_type = Some(e.to_string());
            }
            if self.last_lapse_day != Some(a.study_day) {
                self.stage = (self.stage - LAPSE_STAGES).max(0);
                self.last_lapse_day = Some(a.study_day);
            }
            // A mistake always brings the topic back later the same day, whatever its stage; never
            // "due right now", so an immediate lucky answer cannot advance the schedule.
            self.next_review_at = a.at + interval(0);
        }
        self.last_practiced_at = a.at;
        self.mastery = self.score();
    }

    /// Mastery (0–100) at the moment of the last practice, before any decay.
    pub fn score(&self) -> f64 {
        if self.attempts == 0 {
            return 0.0;
        }
        let accuracy = (f64::from(self.correct) + 1.0) / (f64::from(self.attempts) + 2.0);
        let retention = (f64::from(self.success_days) / RETENTION_CAPS.len() as f64).min(1.0);
        let variety = (self.correct_types.len() as f64 / VARIETY_TYPES as f64).min(1.0);
        let raw = W_ACCURACY * accuracy
            + W_RECENT * self.recent_accuracy
            + W_FLUENCY * self.fluency.unwrap_or(NEUTRAL_FLUENCY)
            + W_RETENTION * retention
            + W_VARIETY * variety;
        let evidence = (f64::from(self.attempts) / f64::from(MIN_EVIDENCE)).min(1.0);
        let days = usize::try_from(self.success_days)
            .unwrap_or(0)
            .clamp(1, RETENTION_CAPS.len());
        let penalty = (WRONG_STREAK_PENALTY * f64::from(self.consecutive_wrong))
            .min(MAX_WRONG_STREAK_PENALTY);
        (100.0 * raw * evidence)
            .min(RETENTION_CAPS[days - 1])
            .sub_floor(penalty)
    }

    /// Mastery as of `now`: topics left unreviewed past their due date slowly lose credit.
    pub fn effective_mastery(&self, now: DateTime<Utc>) -> f64 {
        let overdue_days = (now - self.next_review_at).num_hours() as f64 / 24.0;
        if overdue_days <= 0.0 || self.stage == 0 {
            return self.mastery;
        }
        self.mastery
            .sub_floor((overdue_days * DECAY_PER_OVERDUE_DAY).min(MAX_DECAY))
    }

    pub fn is_learned(&self) -> bool {
        self.mastery >= LEARNED_MASTERY
            && self.success_days >= LEARNED_DAYS
            && self.correct_types.len() >= LEARNED_TYPES
            && self.fluency.is_none_or(|f| f >= LEARNED_MIN_FLUENCY)
    }

    pub fn most_common_error(&self) -> Option<&str> {
        self.error_counts
            .iter()
            .max_by_key(|(_, n)| **n)
            .map(|(e, _)| e.as_str())
    }
}

trait SubFloor {
    fn sub_floor(self, by: f64) -> f64;
}
impl SubFloor for f64 {
    fn sub_floor(self, by: f64) -> f64 {
        (self - by).max(0.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn day(d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 11, d).unwrap()
    }
    fn at(d: u32, h: u32) -> DateTime<Utc> {
        day(d).and_hms_opt(h, 0, 0).unwrap().and_utc()
    }
    fn attempt(correct: bool, t: DateTime<Utc>) -> Attempt<'static> {
        Attempt {
            correct,
            question_type: "fill",
            response_ms: None,
            baseline_ms: None,
            error_type: if correct { None } else { Some("TO_BE_VS_DO") },
            at: t,
            study_day: t.date_naive(),
        }
    }

    #[test]
    fn first_session_cannot_make_a_topic_strong() {
        let mut s = TopicState::new(at(1, 9));
        for i in 0..15 {
            let mut a = attempt(true, at(1, 9) + Duration::minutes(i));
            a.question_type = ["fill", "mc", "order"][i as usize % 3];
            s.record(&a);
        }
        assert!(s.mastery <= RETENTION_CAPS[0]);
        assert!(!s.is_learned());
        assert_eq!(s.stage, 0, "one sitting never advances the schedule");
        assert_eq!(
            s.next_review_at,
            at(1, 9) + Duration::hours(SAME_DAY_REVIEW_HOURS)
        );
    }

    #[test]
    fn spaced_successes_advance_stages_and_reach_learned() {
        let mut s = TopicState::new(at(1, 9));
        let types = ["fill", "mc"];
        let mut t = at(1, 9);
        for (i, gap_days) in [0, 0, 1, 3, 7].iter().enumerate() {
            t = t + Duration::days(*gap_days) + Duration::hours(5);
            for k in 0..3 {
                let mut a = attempt(true, t + Duration::minutes(k));
                a.question_type = types[(i + k as usize) % 2];
                s.record(&a);
            }
        }
        assert!(s.stage >= 3, "stage {}", s.stage);
        assert!(s.success_days >= LEARNED_DAYS);
        assert!(s.mastery >= LEARNED_MASTERY, "mastery {}", s.mastery);
        assert!(s.is_learned());
        assert_eq!(
            band(s.mastery),
            if s.mastery >= STRONG_BELOW {
                Band::Mastered
            } else {
                Band::Strong
            }
        );
    }

    #[test]
    fn mistakes_shorten_the_interval_once_per_day_and_track_error_types() {
        let mut s = TopicState::new(at(1, 9));
        s.record(&attempt(true, at(1, 9)));
        s.record(&attempt(true, at(1, 14)));
        s.record(&attempt(true, at(3, 9)));
        assert_eq!(s.stage, 2);
        let before = s.mastery;
        s.record(&attempt(false, at(10, 9)));
        s.record(&attempt(false, at(10, 9) + Duration::minutes(1)));
        assert_eq!(s.stage, 0, "two stages lost once, not twice");
        assert_eq!(
            s.next_review_at,
            at(10, 9) + Duration::minutes(1) + Duration::hours(SAME_DAY_REVIEW_HOURS),
            "the latest mistake sets the same-day check"
        );
        assert!(s.mastery < before);
        assert_eq!(s.most_common_error(), Some("TO_BE_VS_DO"));
        assert_eq!(s.consecutive_wrong, 2);
    }

    #[test]
    fn slow_correct_answers_count_less_than_fluent_ones() {
        let run = |ms: i32| {
            let mut s = TopicState::new(at(1, 9));
            for i in 0..6 {
                let mut a = attempt(true, at(1, 9) + Duration::minutes(i));
                a.response_ms = Some(ms);
                a.baseline_ms = Some(3000.0);
                s.record(&a);
            }
            s
        };
        let (fast, slow) = (run(2500), run(25000));
        assert!(fast.mastery > slow.mastery);
        assert_eq!(slow.fluency, Some(0.0));
        assert_eq!(fast.avg_response_ms, Some(2500));
        assert_eq!(
            attempt_fluency(3000, 3000.0),
            (SLOW_RATIO - 1.0) / (SLOW_RATIO - FAST_RATIO)
        );
    }

    #[test]
    fn fast_streak_skips_a_stage_when_due() {
        let mut s = TopicState::new(at(1, 9));
        let fast = |t| {
            let mut a = attempt(true, t);
            a.response_ms = Some(1000);
            a.baseline_ms = Some(3000.0);
            a
        };
        s.record(&fast(at(1, 9)));
        s.record(&fast(at(1, 9) + Duration::minutes(1)));
        s.record(&fast(at(1, 14)));
        assert_eq!(
            s.stage, 2,
            "third fast correct answer while due skips a stage"
        );
    }

    #[test]
    fn overdue_topics_decay_but_never_below_zero() {
        let mut s = TopicState::new(at(1, 9));
        s.record(&attempt(true, at(1, 9)));
        s.record(&attempt(true, at(1, 14)));
        assert_eq!(s.stage, 1);
        let due = s.next_review_at;
        assert_eq!(s.effective_mastery(due), s.mastery);
        let later = s.effective_mastery(due + Duration::days(10));
        assert!((s.mastery - later - 10.0 * DECAY_PER_OVERDUE_DAY).abs() < 1e-9);
        assert!(s.effective_mastery(due + Duration::days(1000)) >= s.mastery - MAX_DECAY);
        assert_eq!(band(10.0), Band::Weak);
        assert_eq!(band(95.0), Band::Mastered);
    }
}
