//! Minimal JSON helpers (no external crates): parse one routine object.
use crate::nucleo::Routine;

pub fn escape(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

fn field_str(obj: &str, key: &str) -> Option<String> {
    let pat = format!("\"{}\"", key);
    let i = obj.find(&pat)? + pat.len();
    let rest = obj[i..].trim_start().strip_prefix(':')?.trim_start();
    let rest = rest.strip_prefix('"')?;
    let end = rest.find('"')?;
    Some(rest[..end].to_string())
}

fn field_num(obj: &str, key: &str) -> Option<f64> {
    let pat = format!("\"{}\"", key);
    let i = obj.find(&pat)? + pat.len();
    let rest = obj[i..].trim_start().strip_prefix(':')?.trim_start();
    let mut end = 0;
    for (j, c) in rest.char_indices() {
        if c.is_ascii_digit() || c == '.' || c == '-' {
            end = j + c.len_utf8();
        } else {
            break;
        }
    }
    if end == 0 {
        return None;
    }
    rest[..end].parse().ok()
}

/// Parse {"level":"starting","minutes_available":20,"days_per_week":5}.
/// Aliases: "minutes" for minutes_available, "days" for days_per_week.
pub fn parse_routine(input: &str) -> Result<Routine, String> {
    let level = field_str(input, "level").ok_or("missing level")?;
    let minutes = field_num(input, "minutes_available")
        .or_else(|| field_num(input, "minutes"))
        .ok_or("missing minutes_available")?;
    let days = field_num(input, "days_per_week")
        .or_else(|| field_num(input, "days"))
        .ok_or("missing days_per_week")?;
    if minutes < 0.0 || days < 0.0 {
        return Err("negative values".into());
    }
    Ok(Routine {
        level,
        minutes_available: minutes.round() as u32,
        days_per_week: days.round() as u32,
    })
}
