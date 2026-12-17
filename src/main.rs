use ara1111::grafico::chart_svg;
use ara1111::json::parse_routine;
use ara1111::nucleo::{build_plan, demo_routine, plan_json, Plan};
use ara1111::web::PAGE;
use std::io::{Read, Write};
use std::net::TcpListener;

fn show(p: &Plan, lang: &str) {
    let (title, week, min, limits) = match lang {
        "pt" => (
            "ARA 1111 — Guia de Movimento Diário (demo, 2026-12-17)",
            "Semana",
            "min",
            "Informação geral em linguagem simples; não substitui profissional de saúde, sem diagnóstico nem prescrição individual.",
        ),
        "es" => (
            "ARA 1111 — Guía de Movimiento Diario (demo, 2026-12-17)",
            "Semana",
            "min",
            "Información general en lenguaje simple; no sustituye a un profesional de salud, sin diagnóstico ni prescripción individual.",
        ),
        _ => (
            "ARA 1111 — Daily Movement Guide (demo, 2026-12-17)",
            "Week",
            "min",
            "General information in plain language; does not replace a health professional, no diagnosis, no individual prescription.",
        ),
    };
    println!("{}", title);
    println!(
        "level {} · {} {} available · {} days/week -> target {} {}/walk (warm-up {} + main {} + cool-down {})",
        p.level, p.minutes_available, min, p.days_per_week, p.target_minutes, min,
        p.warmup_minutes, p.main_minutes, p.cooldown_minutes
    );
    println!("schedule: {}", p.schedule.join(" "));
    for w in &p.weeks {
        println!(
            "- {} {}: {} {}/walk · {} {}/week · ~{:.2} km/walk · ~{:.2} km/week",
            week, w.week, w.minutes_per_session, min, w.weekly_minutes, min,
            w.est_km_per_session, w.est_km_week
        );
    }
    for m in &p.markers {
        println!("- marker {}%: {} {} · ~{:.2} km · {}", m.at_percent, m.at_minute, min, m.at_km, m.cue);
    }
    println!("tips: {}", p.tips.join(", "));
    println!("{}", limits);
}

fn respond(stream: &mut std::net::TcpStream, code: &str, ctype: &str, body: &str) {
    let _ = write!(
        stream,
        "HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        code,
        ctype,
        body.len(),
        body
    );
}

fn serve() {
    let listener = TcpListener::bind("127.0.0.1:11110").expect("bind 127.0.0.1:11110");
    println!("ARA 1111 Daily Movement Guide at http://127.0.0.1:11110");
    for stream in listener.incoming() {
        let mut stream = match stream {
            Ok(s) => s,
            Err(_) => continue,
        };
        let mut raw: Vec<u8> = Vec::new();
        let mut buf = [0u8; 8192];
        loop {
            let n = stream.read(&mut buf).unwrap_or(0);
            if n == 0 {
                break;
            }
            raw.extend_from_slice(&buf[..n]);
            let text = String::from_utf8_lossy(&raw);
            if let Some(pos) = text.find("\r\n\r\n") {
                let want: usize = text[..pos]
                    .lines()
                    .find_map(|l| {
                        l.to_lowercase()
                            .strip_prefix("content-length:")
                            .and_then(|v| v.trim().parse().ok())
                    })
                    .unwrap_or(0);
                if raw.len() >= pos + 4 + want {
                    break;
                }
            }
            if raw.len() > 1_000_000 {
                break;
            }
        }
        let req = String::from_utf8_lossy(&raw).to_string();
        let first = req.lines().next().unwrap_or("").to_string();
        if first.starts_with("GET /api/health") {
            respond(
                &mut stream,
                "200 OK",
                "application/json",
                "{\"ok\":true,\"agente\":\"ara1111\",\"porta\":11110}",
            );
        } else if first.starts_with("GET /api/demo") {
            let p = build_plan(&demo_routine()).unwrap();
            respond(&mut stream, "200 OK", "application/json", &plan_json(&p));
        } else if first.starts_with("POST /api/plan") {
            let body = req.split("\r\n\r\n").nth(1).unwrap_or("");
            match parse_routine(body).and_then(|r| build_plan(&r)) {
                Ok(p) => respond(&mut stream, "200 OK", "application/json", &plan_json(&p)),
                Err(e) => respond(
                    &mut stream,
                    "400 Bad Request",
                    "application/json",
                    &format!("{{\"error\":\"{}\"}}", e),
                ),
            }
        } else if first.starts_with("GET / ") || first.starts_with("GET /index") {
            respond(&mut stream, "200 OK", "text/html; charset=utf-8", PAGE);
        } else {
            respond(&mut stream, "404 Not Found", "application/json", "{\"error\":\"not found\"}");
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let lang = args
        .windows(2)
        .find(|w| w[0] == "--lang")
        .map(|w| w[1].as_str())
        .unwrap_or("en");
    let cmd = args.first().map(|s| s.as_str()).unwrap_or("demo");
    match cmd {
        "--version" | "version" => println!("ara1111 1.0.0"),
        "demo" => show(&build_plan(&demo_routine()).unwrap(), lang),
        "plan" | "roteiro" => {
            let path = args.get(1).expect("usage: ara1111 plan exemplo/rotina.json");
            let raw = std::fs::read_to_string(path).expect("read example");
            let routine = parse_routine(&raw).expect("parse routine");
            show(&build_plan(&routine).expect("build plan"), lang);
        }
        "grafico" => {
            let out = args.get(1).map(|s| s.as_str()).unwrap_or("assets/grafico.svg");
            std::fs::write(out, chart_svg(&demo_routine())).expect("write chart");
            println!("wrote {}", out);
        }
        "serve" => serve(),
        _ => {
            eprintln!("commands: demo | plan <file.json> | grafico [out.svg] | serve | --version [--lang en|pt|es]");
            std::process::exit(2);
        }
    }
}
