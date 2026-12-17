use ara1111::grafico::chart_svg;
use ara1111::json::parse_routine;
use ara1111::nucleo::{build_plan, demo_routine, est_km, level_cap, markers_for, plan_json, schedule, Routine};
use ara1111::web::PAGE;

#[test]
fn demo_plan_is_gradual() {
    let p = build_plan(&demo_routine()).unwrap();
    assert_eq!(p.target_minutes, 20);
    assert_eq!(p.weeks.len(), 4);
    assert!(p.weeks[0].minutes_per_session < p.weeks[3].minutes_per_session);
    assert_eq!(p.weeks[3].minutes_per_session, 20);
    assert_eq!(p.weeks[3].weekly_minutes, 100);
    assert_eq!(p.schedule, vec!["mon", "tue", "wed", "fri", "sat"]);
    assert_eq!(p.warmup_minutes + p.main_minutes + p.cooldown_minutes, 20);
}

#[test]
fn caps_by_level() {
    assert_eq!(level_cap("starting"), Some(20));
    assert_eq!(level_cap("light"), Some(30));
    assert_eq!(level_cap("regular"), Some(45));
    assert_eq!(level_cap("athlete"), None);
    // Available minutes below the cap win; above the cap is gently capped.
    let low = build_plan(&Routine { level: "regular".into(), minutes_available: 10, days_per_week: 3 }).unwrap();
    assert_eq!(low.target_minutes, 10);
    let high = build_plan(&Routine { level: "starting".into(), minutes_available: 90, days_per_week: 3 }).unwrap();
    assert_eq!(high.target_minutes, 20);
    // Ramp never exceeds the target.
    assert!(high.weeks.iter().all(|w| w.minutes_per_session <= 20));
}

#[test]
fn markers_and_distance() {
    let m = markers_for(20);
    assert_eq!(m.len(), 4);
    assert_eq!(m[0].at_percent, 25);
    assert_eq!(m[3].at_minute, 20);
    assert_eq!(m[3].at_km, 1.4);
    assert_eq!(est_km(10), 0.7);
    assert_eq!(schedule(3), vec!["mon", "wed", "fri"]);
    assert_eq!(schedule(7).len(), 7);
}

#[test]
fn errors() {
    assert!(build_plan(&Routine { level: "x".into(), minutes_available: 20, days_per_week: 3 }).is_err());
    assert!(build_plan(&Routine { level: "light".into(), minutes_available: 2, days_per_week: 3 }).is_err());
    assert!(build_plan(&Routine { level: "light".into(), minutes_available: 20, days_per_week: 8 }).is_err());
    assert!(parse_routine("{}").is_err());
}

#[test]
fn parse_example_and_json() {
    let raw = std::fs::read_to_string("exemplo/rotina.json").unwrap();
    let r = parse_routine(&raw).unwrap();
    assert_eq!(r.level, "starting");
    let p = build_plan(&r).unwrap();
    let j = plan_json(&p);
    assert!(j.contains("\"target_minutes\":20"));
    assert!(j.contains("tip_hydrate"));
    // Aliases minutes/days also parse.
    let r2 = parse_routine("{\"level\":\"light\",\"minutes\":25,\"days\":4}").unwrap();
    assert_eq!(r2.minutes_available, 25);
    assert_eq!(r2.days_per_week, 4);
}

#[test]
fn chart_deterministic() {
    assert_eq!(chart_svg(&demo_routine()), chart_svg(&demo_routine()));
    assert!(chart_svg(&demo_routine()).contains("100%"));
}

#[test]
fn trilingual_page() {
    for needle in [
        "en:{", "pt:{", "es:{", "localStorage", "ara1111-lang",
        "data-lang=\"en\"", "data-lang=\"pt\"", "data-lang=\"es\"",
    ] {
        assert!(PAGE.contains(needle), "missing {needle}");
    }
    for key in [
        "title", "subtitle", "trail", "session", "weeks", "tips", "build",
        "makeplan", "limits", "cue_water", "tip_hydrate", "tip_rest", "mon",
    ] {
        let n = PAGE.matches(&format!("{{{key}:\"")).count()
            + PAGE.matches(&format!(",{key}:\"")).count();
        assert_eq!(n, 3, "key {key}");
    }
}

#[test]
fn readmes_trilingual() {
    for f in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let txt = std::fs::read_to_string(f).unwrap();
        for link in ["README.pt-BR.md", "README.es.md", "assets/demo.gif"] {
            assert!(txt.contains(link), "{f} missing {link}");
        }
    }
}
