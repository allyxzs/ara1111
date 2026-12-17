//! Core of ARA 1111 Daily Movement Guide.
//!
//! Plain-language, general information only: from a self-described current
//! level, the minutes available per day and the days per week, it builds a
//! gentle, gradual 4-week walking routine with distance markers. It gives
//! no diagnosis and no individual prescription.

#[derive(Debug, Clone, PartialEq)]
pub struct Routine {
    pub level: String, // starting | light | regular
    pub minutes_available: u32,
    pub days_per_week: u32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Marker {
    pub at_percent: u32,
    pub at_minute: u32,
    pub at_km: f64,
    pub cue: &'static str, // i18n key
}

#[derive(Debug, Clone, PartialEq)]
pub struct Week {
    pub week: u32,
    pub minutes_per_session: u32,
    pub weekly_minutes: u32,
    pub est_km_per_session: f64,
    pub est_km_week: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Plan {
    pub level: String,
    pub minutes_available: u32,
    pub days_per_week: u32,
    pub target_minutes: u32,
    pub warmup_minutes: u32,
    pub main_minutes: u32,
    pub cooldown_minutes: u32,
    pub schedule: Vec<&'static str>, // mon..sun keys
    pub weeks: Vec<Week>,
    pub markers: Vec<Marker>,
    pub tips: Vec<&'static str>, // i18n keys, general guidance only
}

/// Gentle cap per session by self-described level (general information).
pub fn level_cap(level: &str) -> Option<u32> {
    match level {
        "starting" => Some(20),
        "light" => Some(30),
        "regular" => Some(45),
        _ => None,
    }
}

/// Rough, clearly-labelled distance estimate: easy pace ~70 m/min.
pub fn est_km(minutes: u32) -> f64 {
    round2(minutes as f64 * 0.07)
}

fn round2(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}

fn round_min(v: f64) -> u32 {
    (v.round() as u32).max(5)
}

/// Spread walking days through the week, leaving rest days between when possible.
pub fn schedule(days: u32) -> Vec<&'static str> {
    match days {
        1 => vec!["sat"],
        2 => vec!["tue", "sat"],
        3 => vec!["mon", "wed", "fri"],
        4 => vec!["mon", "tue", "thu", "sat"],
        5 => vec!["mon", "tue", "wed", "fri", "sat"],
        6 => vec!["mon", "tue", "wed", "thu", "fri", "sat"],
        _ => vec!["mon", "tue", "wed", "thu", "fri", "sat", "sun"],
    }
}

pub fn markers_for(session_minutes: u32) -> Vec<Marker> {
    [(25, "cue_start_slow"), (50, "cue_halfway"), (75, "cue_water"), (100, "cue_finish_easy")]
        .iter()
        .map(|(pct, cue)| {
            let at = ((session_minutes as f64 * *pct as f64 / 100.0).round() as u32).max(1);
            Marker { at_percent: *pct, at_minute: at, at_km: est_km(at), cue }
        })
        .collect()
}

pub fn build_plan(r: &Routine) -> Result<Plan, String> {
    let cap = level_cap(&r.level).ok_or("level must be starting|light|regular")?;
    if !(5..=120).contains(&r.minutes_available) {
        return Err("minutes_available out of 5..120".into());
    }
    if !(1..=7).contains(&r.days_per_week) {
        return Err("days_per_week out of 1..7".into());
    }
    let target = r.minutes_available.min(cap);
    // Gradual ramp: 60% -> 75% -> 90% -> 100% of the target,
    // never above the target nor above the minutes available.
    let mut weeks = Vec::new();
    let mut prev = 0u32;
    for (i, frac) in [0.6f64, 0.75, 0.9, 1.0].iter().enumerate() {
        let w = i as u32 + 1;
        let cur = round_min(target as f64 * frac).min(target).max(prev);
        prev = cur;
        weeks.push(Week {
            week: w,
            minutes_per_session: cur,
            weekly_minutes: cur * r.days_per_week,
            est_km_per_session: est_km(cur),
            est_km_week: round2(est_km(cur) * r.days_per_week as f64),
        });
    }
    let warmup = if target >= 15 { 3 } else { 2 };
    let cooldown = warmup;
    let main = target.saturating_sub(warmup + cooldown).max(1);
    Ok(Plan {
        level: r.level.clone(),
        minutes_available: r.minutes_available,
        days_per_week: r.days_per_week,
        target_minutes: target,
        warmup_minutes: warmup,
        main_minutes: main,
        cooldown_minutes: cooldown,
        schedule: schedule(r.days_per_week),
        markers: markers_for(target),
        weeks,
        tips: vec![
            "tip_start_slow",
            "tip_warm_up",
            "tip_hydrate",
            "tip_rest",
            "tip_shoes",
            "tip_stop_if_pain",
        ],
    })
}

pub fn demo_routine() -> Routine {
    Routine { level: "starting".into(), minutes_available: 20, days_per_week: 5 }
}

pub fn plan_json(p: &Plan) -> String {
    let weeks: Vec<String> = p
        .weeks
        .iter()
        .map(|w| {
            format!(
                "{{\"week\":{},\"minutes_per_session\":{},\"weekly_minutes\":{},\"est_km_per_session\":{},\"est_km_week\":{}}}",
                w.week, w.minutes_per_session, w.weekly_minutes, w.est_km_per_session, w.est_km_week
            )
        })
        .collect();
    let markers: Vec<String> = p
        .markers
        .iter()
        .map(|m| {
            format!(
                "{{\"at_percent\":{},\"at_minute\":{},\"at_km\":{},\"cue\":\"{}\"}}",
                m.at_percent, m.at_minute, m.at_km, m.cue
            )
        })
        .collect();
    let sched: Vec<String> = p.schedule.iter().map(|d| format!("\"{}\"", d)).collect();
    let tips: Vec<String> = p.tips.iter().map(|t| format!("\"{}\"", t)).collect();
    format!(
        "{{\"agent\":\"ara1111\",\"date\":\"2026-12-17\",\"level\":\"{}\",\"minutes_available\":{},\"days_per_week\":{},\"target_minutes\":{},\"warmup_minutes\":{},\"main_minutes\":{},\"cooldown_minutes\":{},\"schedule\":[{}],\"weeks\":[{}],\"markers\":[{}],\"tips\":[{}]}}",
        crate::json::escape(&p.level),
        p.minutes_available,
        p.days_per_week,
        p.target_minutes,
        p.warmup_minutes,
        p.main_minutes,
        p.cooldown_minutes,
        sched.join(","),
        weeks.join(","),
        markers.join(","),
        tips.join(",")
    )
}
