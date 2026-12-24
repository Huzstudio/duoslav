//! Daily practice composition: how many items of each kind, which questions, in what order.
//! Pure and deterministic so the same learner state always yields the same, explainable plan.
use serde::Serialize;
use std::collections::{HashMap, HashSet};

/// Items per minute of the learner's chosen study time, and the session size bounds.
pub const ITEMS_PER_MINUTE: f64 = 1.5;
pub const MIN_ITEMS: usize = 8;
pub const MAX_ITEMS: usize = 25;
/// Starting shares of a daily session before skill adjustments (sum to 1).
pub const BASE_SHARES: [(Kind, f64); 5] = [
    (Kind::Recent, 0.15),
    (Kind::Review, 0.35),
    (Kind::Weak, 0.20),
    (Kind::Vocabulary, 0.20),
    (Kind::Listening, 0.10),
];
/// When one skill trails the other by this many points, this share moves toward the weaker one.
pub const SKILL_GAP: f64 = 10.0;
pub const SKILL_SHIFT: f64 = 0.10;
/// At most this many questions from one topic per category, so one topic cannot fill a session.
pub const PER_TOPIC: usize = 2;
/// After a mistake in a daily session, a different question on the same topic is inserted this
/// many items later (never immediately), at most MAX_FOLLOW_UPS times per session.
pub const FOLLOW_UP_GAP: usize = 3;
pub const MAX_FOLLOW_UPS: usize = 4;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, PartialOrd, Ord)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    /// Topics first practised today: the same-day repetition after a lesson.
    Recent,
    /// Topics whose scheduled review is due.
    Review,
    /// Low-mastery topics and recurring error patterns, probed with contrasting questions.
    Weak,
    Vocabulary,
    /// Hearing sentences and words of practised lessons (device voice).
    Listening,
}

pub fn budget(study_minutes: i32) -> usize {
    ((f64::from(study_minutes) * ITEMS_PER_MINUTE).round() as usize).clamp(MIN_ITEMS, MAX_ITEMS)
}

/// Shares adjusted toward the weaker of grammar and vocabulary (0–100 scores, None = no data).
/// Listening gets more room when it trails the stronger of grammar and vocabulary.
pub fn shares(
    grammar: Option<f64>,
    vocabulary: Option<f64>,
    listening: Option<f64>,
) -> Vec<(Kind, f64)> {
    let mut s = BASE_SHARES.to_vec();
    let mut shift = |from: Kind, to: Kind| {
        let moved = s
            .iter()
            .find(|(k, _)| *k == from)
            .map_or(0.0, |(_, v)| v.min(SKILL_SHIFT));
        for (k, v) in s.iter_mut() {
            if *k == from {
                *v -= moved;
            } else if *k == to {
                *v += moved;
            }
        }
    };
    if let (Some(g), Some(v)) = (grammar, vocabulary) {
        if g - v >= SKILL_GAP {
            shift(Kind::Review, Kind::Vocabulary);
        } else if v - g >= SKILL_GAP {
            shift(Kind::Vocabulary, Kind::Weak);
        }
    }
    if let (Some(l), Some(best)) = (
        listening,
        [grammar, vocabulary].into_iter().flatten().reduce(f64::max),
    ) && best - l >= SKILL_GAP
    {
        shift(Kind::Review, Kind::Listening);
    }
    s
}

/// Splits `total` by shares (largest remainder), capped by what each kind can supply; capacity
/// left unused by one kind goes to the others in share order.
pub fn allocate(
    total: usize,
    shares: &[(Kind, f64)],
    available: &HashMap<Kind, usize>,
) -> HashMap<Kind, usize> {
    let avail = |k: &Kind| available.get(k).copied().unwrap_or(0);
    let mut out: HashMap<Kind, usize> = shares.iter().map(|(k, _)| (*k, 0)).collect();
    let mut remaining = total.min(shares.iter().map(|(k, _)| avail(k)).sum());
    // Repeatedly divide what is left among kinds that still have supply.
    while remaining > 0 {
        let open: Vec<(Kind, f64)> = shares
            .iter()
            .filter(|(k, _)| out[k] < avail(k))
            .copied()
            .collect();
        let weight: f64 = open.iter().map(|(_, w)| w).sum();
        if open.is_empty() {
            break;
        }
        let mut exact: Vec<(Kind, f64)> = open
            .iter()
            .map(|(k, w)| {
                (
                    *k,
                    if weight > 0.0 {
                        remaining as f64 * w / weight
                    } else {
                        remaining as f64 / open.len() as f64
                    },
                )
            })
            .collect();
        let mut given = 0;
        for (k, x) in &exact {
            let n = (x.floor() as usize).min(avail(k) - out[k]);
            *out.get_mut(k).unwrap() += n;
            given += n;
        }
        exact.sort_by(|a, b| {
            (b.1 - b.1.floor())
                .total_cmp(&(a.1 - a.1.floor()))
                .then(a.0.cmp(&b.0))
        });
        for (k, _) in exact {
            if given == remaining {
                break;
            }
            if out[&k] < avail(&k) {
                *out.get_mut(&k).unwrap() += 1;
                given += 1;
            }
        }
        remaining -= given;
        if given == 0 {
            break;
        }
    }
    out
}

#[derive(Clone, Debug)]
pub struct Candidate {
    pub id: String,
    pub kind: String,
    pub answers: Vec<String>,
}

/// Chooses up to `n` questions from one topic: questions matching the learner's error pattern
/// first (so "do/does" mistakes get do/does and be contrasts), then ones not answered correctly
/// recently, then a question type different from the last one practised.
pub fn pick(
    candidates: &[Candidate],
    n: usize,
    recently_correct: &HashSet<String>,
    exclude: &HashSet<String>,
    last_type: Option<&str>,
    probe: &[&str],
) -> Vec<Candidate> {
    let probes = |c: &Candidate| {
        !probe.is_empty()
            && c.answers.iter().any(|a| {
                a.to_lowercase()
                    .split(|ch: char| !(ch.is_alphanumeric() || ch == '\''))
                    .any(|w| probe.contains(&w))
            })
    };
    let mut ranked: Vec<(usize, &Candidate)> = candidates
        .iter()
        .enumerate()
        .filter(|(_, c)| !exclude.contains(&c.id))
        .collect();
    ranked.sort_by_key(|(i, c)| {
        (
            !probes(c),
            recently_correct.contains(&c.id),
            Some(c.kind.as_str()) == last_type,
            *i,
        )
    });
    let mut out: Vec<Candidate> = vec![];
    for (_, c) in ranked {
        if out.len() == n {
            break;
        }
        // Prefer variety of question types inside one topic as well.
        if out.iter().any(|o| o.kind == c.kind)
            && candidates
                .iter()
                .filter(|x| !exclude.contains(&x.id))
                .map(|x| &x.kind)
                .collect::<HashSet<_>>()
                .len()
                > out.len()
        {
            continue;
        }
        out.push(c.clone());
    }
    if out.len() < n {
        for c in candidates.iter().filter(|c| !exclude.contains(&c.id)) {
            if out.len() == n {
                break;
            }
            if !out.iter().any(|o| o.id == c.id) {
                out.push(c.clone());
            }
        }
    }
    out
}

/// Orders items so the same topic never appears twice in a row when avoidable: the topic with
/// the most items left goes next, ties broken by first appearance.
pub fn interleave<T: Clone>(items: &[T], topic: impl Fn(&T) -> String) -> Vec<T> {
    let mut groups: Vec<(String, Vec<T>)> = vec![];
    for it in items {
        let t = topic(it);
        match groups.iter_mut().find(|(k, _)| *k == t) {
            Some((_, g)) => g.push(it.clone()),
            None => groups.push((t, vec![it.clone()])),
        }
    }
    let mut out = Vec::with_capacity(items.len());
    let mut last: Option<String> = None;
    while groups.iter().any(|(_, g)| !g.is_empty()) {
        let pick = groups
            .iter()
            .enumerate()
            .filter(|(_, (k, g))| !g.is_empty() && Some(k) != last.as_ref())
            .max_by(|a, b| a.1.1.len().cmp(&b.1.1.len()).then(b.0.cmp(&a.0)))
            .or_else(|| groups.iter().enumerate().find(|(_, (_, g))| !g.is_empty()))
            .map(|(i, _)| i)
            .unwrap();
        let (k, g) = &mut groups[pick];
        out.push(g.remove(0));
        last = Some(k.clone());
    }
    out
}

/// Inserts `extra` at evenly spaced positions of `main`, keeping both orders.
pub fn spread<T>(main: Vec<T>, extra: Vec<T>) -> Vec<T> {
    let total = main.len() + extra.len();
    let n = extra.len();
    let slots: Vec<usize> = (1..=n).map(|k| k * total / (n + 1)).collect();
    let (mut main, mut extra) = (main.into_iter(), extra.into_iter());
    let mut out = Vec::with_capacity(total);
    for i in 0..total {
        let next = if slots.contains(&i) {
            extra.next().or_else(|| main.next())
        } else {
            main.next().or_else(|| extra.next())
        };
        out.extend(next);
    }
    out
}

/// Where a follow-up for a mistake at `answered_index` goes in a session of `len` items.
pub fn follow_up_position(answered_index: usize, len: usize) -> usize {
    (answered_index + 1 + FOLLOW_UP_GAP).min(len)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn cand(id: &str, kind: &str, answer: &str) -> Candidate {
        Candidate {
            id: id.into(),
            kind: kind.into(),
            answers: vec![answer.into()],
        }
    }
    #[test]
    fn budget_follows_study_minutes_within_bounds() {
        assert_eq!(budget(5), MIN_ITEMS);
        assert_eq!(budget(10), 15);
        assert_eq!(budget(60), MAX_ITEMS);
    }
    #[test]
    fn shares_shift_toward_the_weaker_skill() {
        let base: f64 = shares(None, None, None).iter().map(|(_, v)| v).sum();
        assert!((base - 1.0).abs() < 1e-9);
        let weak_vocab = shares(Some(80.0), Some(50.0), None);
        let get = |s: &[(Kind, f64)], k| s.iter().find(|(x, _)| *x == k).unwrap().1;
        assert!(get(&weak_vocab, Kind::Vocabulary) > get(&BASE_SHARES, Kind::Vocabulary));
        let weak_grammar = shares(Some(40.0), Some(90.0), None);
        assert!(get(&weak_grammar, Kind::Weak) > get(&BASE_SHARES, Kind::Weak));
        assert_eq!(shares(Some(70.0), Some(65.0), None), BASE_SHARES.to_vec());
        let weak_listening = shares(Some(80.0), Some(70.0), Some(55.0));
        assert!(get(&weak_listening, Kind::Listening) > get(&BASE_SHARES, Kind::Listening));
    }
    #[test]
    fn allocation_respects_shares_supply_and_total() {
        let all = HashMap::from([
            (Kind::Recent, 50),
            (Kind::Review, 50),
            (Kind::Weak, 50),
            (Kind::Vocabulary, 50),
            (Kind::Listening, 50),
        ]);
        let a = allocate(20, &BASE_SHARES, &all);
        assert_eq!(a.values().sum::<usize>(), 20);
        assert_eq!(a[&Kind::Review], 7);
        assert_eq!(a[&Kind::Listening], 2);
        assert_eq!(a[&Kind::Recent], 3);
        // Nothing due: review capacity flows to the other kinds.
        let scarce = HashMap::from([
            (Kind::Recent, 2),
            (Kind::Review, 0),
            (Kind::Weak, 4),
            (Kind::Vocabulary, 30),
        ]);
        let b = allocate(15, &BASE_SHARES, &scarce);
        assert_eq!(
            (b[&Kind::Recent], b[&Kind::Review], b[&Kind::Weak]),
            (2, 0, 4)
        );
        assert_eq!(b[&Kind::Vocabulary], 9);
        let none = allocate(15, &BASE_SHARES, &HashMap::new());
        assert_eq!(none.values().sum::<usize>(), 0);
    }
    #[test]
    fn picking_prefers_error_probes_unseen_and_varied_types() {
        let cs = vec![
            cand("a", "fill", "She is happy."),
            cand("b", "fill", "Do you work here?"),
            cand("c", "mc", "Does she like tea?"),
            cand("d", "fill", "Are you tired?"),
        ];
        let probe = super::super::errors::ErrorType::DoDoesConfusion.probe_tokens();
        let none = HashSet::new();
        let p = pick(&cs, 2, &none, &none, None, probe);
        assert_eq!(
            p.iter().map(|c| c.id.as_str()).collect::<Vec<_>>(),
            ["b", "c"]
        );
        let seen = HashSet::from(["b".to_string()]);
        let p = pick(&cs, 1, &seen, &none, None, probe);
        assert_eq!(p[0].id, "c");
        let excluded = HashSet::from(["b".to_string(), "c".to_string()]);
        let p = pick(&cs, 3, &none, &excluded, Some("fill"), &[]);
        assert_eq!(p.len(), 2);
    }
    #[test]
    fn interleaving_avoids_adjacent_topics() {
        let items = vec![
            ("t1", 1),
            ("t1", 2),
            ("t1", 3),
            ("t2", 4),
            ("t3", 5),
            ("t2", 6),
        ];
        let out = interleave(&items, |i| i.0.to_string());
        assert_eq!(out.len(), items.len());
        assert!(out.windows(2).all(|w| w[0].0 != w[1].0), "{out:?}");
        assert_eq!(out[0].0, "t1");
        let single = interleave(&[("t", 1), ("t", 2)], |i| i.0.to_string());
        assert_eq!(single.len(), 2);
        assert_eq!(follow_up_position(2, 10), 6);
        assert_eq!(follow_up_position(8, 10), 10);
    }
    #[test]
    fn spreading_places_extras_evenly() {
        assert_eq!(
            spread(vec![1, 2, 3, 4, 5, 6], vec![10, 20]),
            [1, 2, 10, 3, 4, 20, 5, 6]
        );
        assert_eq!(spread(Vec::<u8>::new(), vec![7, 8]), [7, 8]);
        assert_eq!(spread(vec![1, 2], vec![]), [1, 2]);
    }
}
