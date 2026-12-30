use chrono::{Local, NaiveDate, TimeZone, Timelike};
use csv::ReaderBuilder;
use std::fs;
use std::process::exit;

/// Units sorted longest-first so "мин." wins over "мин", "часов" over "час", etc.
const UNITS: &[(&str, f64)] = &[
    ("мин.", 60.0),
    ("мин", 60.0),
    ("часов", 3600.0),
    ("час", 3600.0),
    ("дн", 86400.0),
    ("д", 86400.0),
    ("h", 3600.0),
    ("min", 60.0),
    ("m", 60.0),
    ("d", 86400.0),
    ("м", 60.0),
    ("ч", 3600.0),
];

fn time_err(text: &str) -> String {
    format!("не понял формат времени: '{}'", text)
}

/// Parse a leading number (digits with optional single decimal comma/dot).
/// Returns (value, bytes_consumed).
fn parse_number(s: &str) -> Option<(f64, usize)> {
    let b = s.as_bytes();
    let mut i = 0;
    while i < b.len() && b[i].is_ascii_digit() {
        i += 1;
    }
    if i == 0 {
        return None;
    }
    if i + 1 < b.len() && (b[i] == b'.' || b[i] == b',') && b[i + 1].is_ascii_digit() {
        i += 1;
        while i < b.len() && b[i].is_ascii_digit() {
            i += 1;
        }
    }
    s[..i].replace(',', ".").parse().ok().map(|v| (v, i))
}

fn match_unit(s: &str) -> Option<(usize, f64)> {
    let lower = s.to_lowercase();
    for (unit, mult) in UNITS {
        if lower.starts_with(unit) {
            return Some((unit.chars().count(), *mult));
        }
    }
    None
}

/// "2h 30m", "1д 2ч", "45м", "30 мин", "0.5h", "1,5 ч"; bare number = hours.
/// Anything with leftover garbage is rejected.
fn parse_time(text: &str) -> Result<u32, String> {
    let text = text.trim();
    if text.is_empty() {
        return Err(time_err(text));
    }
    // bare number = hours
    if let Some((v, consumed)) = parse_number(text) {
        if consumed == text.len() && v > 0.0 {
            return Ok((v * 3600.0).round() as u32);
        }
    }
    let mut total: f64 = 0.0;
    let mut found = false;
    let mut rest = text;
    loop {
        rest = rest.trim_start_matches(|c: char| c == ' ' || c == ',' || c == '+');
        if rest.is_empty() {
            break;
        }
        let (num, consumed) = parse_number(rest).ok_or_else(|| time_err(text))?;
        let mut after = &rest[consumed..];
        after = after.trim_start_matches(' ');
        if let Some((unit_len, mult)) = match_unit(after) {
            let bytes: usize = after.chars().take(unit_len).map(|c| c.len_utf8()).sum();
            total += num * mult;
            rest = &after[bytes..];
        } else if found {
            // number without unit after ones with units, e.g. "1h30"
            return Err(time_err(text));
        } else {
            total += num * 3600.0; // first bare number = hours
            rest = after;
        }
        found = true;
    }
    if !found || total <= 0.0 {
        return Err(time_err(text));
    }
    Ok(total.round() as u32)
}

fn valid_issue(key: &str) -> bool {
    let b = key.as_bytes();
    if b.is_empty() || !b[0].is_ascii_alphabetic() {
        return false;
    }
    let mut i = 1;
    while i < b.len() && b[i].is_ascii_alphanumeric() {
        i += 1;
    }
    if i >= b.len() || b[i] != b'-' {
        return false;
    }
    let digits = &b[i + 1..];
    !digits.is_empty() && digits.iter().all(|c| c.is_ascii_digit())
}

fn json_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

fn home_dir() -> std::path::PathBuf {
    std::env::var_os("HOME")
        .map(std::path::PathBuf::from)
        .unwrap_or_default()
}

fn load_config() -> (String, String) {
    let mut url = std::env::var("JIRA_URL").ok();
    let mut pat = std::env::var("JIRA_PAT").ok();
    if url.is_none() || pat.is_none() {
        if let Ok(content) = fs::read_to_string(home_dir().join(".jira-worklog.conf")) {
            for line in content.lines() {
                let line = line.trim();
                if line.is_empty() || line.starts_with('#') || line.starts_with('[') {
                    continue;
                }
                if let Some((k, v)) = line.split_once('=') {
                    let (k, v) = (k.trim(), v.trim());
                    if k == "JIRA_URL" && url.is_none() {
                        url = Some(v.to_string());
                    }
                    if k == "JIRA_PAT" && pat.is_none() {
                        pat = Some(v.to_string());
                    }
                }
            }
        }
    }
    match (url, pat) {
        (Some(u), Some(p)) => (u.trim_end_matches('/').to_string(), p),
        _ => {
            eprintln!(
                "Ошибка: задай JIRA_URL и JIRA_PAT (переменные окружения или файл ~/.jira-worklog.conf)."
            );
            exit(2);
        }
    }
}

/// Jira expects `started` with a timezone offset, e.g. 2026-12-28T14:00:00.000+03:00.
fn build_started(d: NaiveDate) -> String {
    let now = Local::now();
    let naive = d
        .and_hms_opt(now.hour(), now.minute(), 0)
        .expect("valid hms");
    let tz = now.timezone();
    let dt = tz
        .from_local_datetime(&naive)
        .single()
        .unwrap_or(now);
    dt.format("%Y-%m-%dT%H:%M:%S.000%:z").to_string()
}

fn fmt_seconds(s: u32) -> String {
    let (h, m) = (s / 3600, (s % 3600) / 60);
    if h > 0 && m > 0 {
        format!("{}ч {}м", h, m)
    } else if h > 0 {
        format!("{}ч", h)
    } else {
        format!("{}м", m)
    }
}

fn truncate(s: &str, n: usize) -> String {
    match s.chars().count() {
        0 => "(без описания)".to_string(),
        _ if s.chars().count() <= n => s.to_string(),
        _ => {
            let t: String = s.chars().take(n).collect();
            format!("{}…", t)
        }
    }
}

fn hint(code: u16) -> &'static str {
    match code {
        401 => " (неверный PAT)",
        403 => " (нет прав 'Work On Issue' или неверный JIRA_URL)",
        404 => " (задача не найдена — проверь номер/URL)",
        400 => " (некорректные started/время)",
        _ => "",
    }
}

fn add_worklog(
    url: &str,
    pat: &str,
    issue: &str,
    seconds: u32,
    comment: &str,
    started: &str,
) -> Result<(), String> {
    let mut body = format!(
        "{{\"timeSpentSeconds\":{},\"started\":\"{}\"",
        seconds, started
    );
    if !comment.is_empty() {
        body.push_str(",\"comment\":\"");
        body.push_str(&json_escape(comment));
        body.push('"');
    }
    body.push('}');

    let endpoint = format!("{}/rest/api/2/issue/{}/worklog", url, issue);
    let req = ureq::post(&endpoint)
        .set("Authorization", &format!("Bearer {}", pat))
        .set("Content-Type", "application/json")
        .set("Accept", "application/json");

    match req.send_string(&body) {
        Ok(_) => Ok(()),
        Err(ureq::Error::Status(code, resp)) => {
            let detail = resp.into_string().unwrap_or_default();
            let detail = detail.trim();
            let detail = if detail.chars().count() > 120 {
                format!("{}…", detail.chars().take(120).collect::<String>())
            } else {
                detail.to_string()
            };
            Err(format!("HTTP {}{} {}", code, hint(code), detail))
        }
        Err(e) => Err(format!("сеть: {}", e)),
    }
}

struct Row {
    issue: String,
    secs: u32,
    desc: String,
    date: NaiveDate,
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|a| a == "--help" || a == "-h") {
        println!(
            "jira-worklog — списание времени в Jira из CSV\n\n\
             Использование: jira-worklog <worklog.csv> [--dry-run]\n\
             В docker без аргументов: /data/worklog.csv\n\n\
             CSV: issue,time,description[,date]\n\
             Время: 2h 30m | 30 мин | 1,5 ч | 8 (часы)\n\
             Конфиг: JIRA_URL и JIRA_PAT (env или ~/.jira-worklog.conf)"
        );
        exit(0);
    }
    let dry_run = args.iter().any(|a| a == "--dry-run");
    let path = match args.iter().find(|a| !a.starts_with("--")) {
        Some(p) => p.clone(),
        // в докере без аргументов берём смонтированный /data/worklog.csv
        None if std::path::Path::new("/data/worklog.csv").exists() => {
            "/data/worklog.csv".to_string()
        }
        None => {
            eprintln!("Использование: jira-worklog <worklog.csv> [--dry-run]");
            exit(2);
        }
    };

    let (url, pat) = if dry_run {
        (String::new(), String::new())
    } else {
        load_config()
    };

    let file = match fs::File::open(&path) {
        Ok(f) => f,
        Err(e) => {
            eprintln!("Ошибка: не открылся '{}': {}", path, e);
            exit(2);
        }
    };
    let mut rdr = ReaderBuilder::new().has_headers(true).flexible(true).from_reader(file);
    let headers: Vec<String> = match rdr.headers() {
        Ok(h) => h.iter().map(|x| x.trim().to_lowercase()).collect(),
        Err(e) => {
            eprintln!("Ошибка: не прочитал заголовок CSV: {}", e);
            exit(2);
        }
    };
    let col = |name: &str| headers.iter().position(|h| h == name);
    for required in ["issue", "time", "description"] {
        if col(required).is_none() {
            eprintln!(
                "Ошибка: в заголовке нужны колонки issue,time,description (найдено: {:?})",
                headers
            );
            exit(2);
        }
    }
    let i_issue = col("issue").unwrap();
    let i_time = col("time").unwrap();
    let i_desc = col("description").unwrap();
    let i_date = col("date");

    let mut rows: Vec<Row> = Vec::new();
    for (i, rec) in rdr.records().enumerate() {
        let line = i + 2;
        let rec = match rec {
            Ok(r) => r,
            Err(e) => {
                println!("Строка {}: ПРОПУСК — {}", line, e);
                continue;
            }
        };
        let get = |idx: Option<usize>| {
            idx.and_then(|j| rec.get(j))
                .map(|s| s.trim())
                .unwrap_or("")
        };
        let issue = get(Some(i_issue)).to_uppercase();
        if issue.is_empty() {
            println!("Строка {}: пропуск — пустой issue", line);
            continue;
        }
        if !valid_issue(&issue) {
            println!(
                "Строка {}: ПРОПУСК — '{}' не похож на ключ задачи (ожидаю вид PROJ-123)",
                line, issue
            );
            continue;
        }
        let secs = match parse_time(get(Some(i_time))) {
            Ok(s) => s,
            Err(e) => {
                println!("Строка {}: ПРОПУСК — {}", line, e);
                continue;
            }
        };
        let date_str = get(i_date);
        let date = if date_str.is_empty() {
            Local::now().date_naive()
        } else {
            match NaiveDate::parse_from_str(date_str, "%Y-%m-%d") {
                Ok(d) => d,
                Err(_) => {
                    println!(
                        "Строка {}: ПРОПУСК — неверная дата '{}', жду YYYY-MM-DD",
                        line, date_str
                    );
                    continue;
                }
            }
        };
        rows.push(Row {
            issue,
            secs,
            desc: get(Some(i_desc)).to_string(),
            date,
        });
    }

    if rows.is_empty() {
        eprintln!("Нечего списывать: валидных строк нет.");
        exit(2);
    }

    let mut ok = 0;
    let mut fail = 0;
    for row in &rows {
        let started = build_started(row.date);
        let label = format!(
            "{}: {} — {}",
            row.issue,
            fmt_seconds(row.secs),
            truncate(&row.desc, 50)
        );
        if dry_run {
            println!(
                "[dry-run] POST {}/worklog  timeSpentSeconds={}  started={}  comment='{}'",
                row.issue, row.secs, started, row.desc
            );
            ok += 1;
            continue;
        }
        match add_worklog(&url, &pat, &row.issue, row.secs, &row.desc, &started) {
            Ok(()) => {
                ok += 1;
                println!("  OK   {}", label);
            }
            Err(e) => {
                fail += 1;
                println!("  FAIL {} — {}", label, e);
            }
        }
    }

    println!("\nИтого: успешно {}, ошибок {}.", ok, fail);
    if fail > 0 {
        exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn time_formats() {
        let cases = [
            ("2h 30m", 9000),
            ("1д 2ч", 93600),
            ("45м", 2700),
            ("8", 28800),
            ("0.5h", 1800),
            ("1h30m", 5400),
            ("30 мин", 1800),
            ("2d", 172800),
            ("1,5 ч", 5400),
            ("2 час", 7200),
            ("3 часов", 10800),
            ("1h, 30m", 5400),
            ("1дн", 86400),
            ("30 мин.", 1800),
        ];
        for (input, want) in cases {
            assert_eq!(parse_time(input), Ok(want), "input: {}", input);
        }
    }

    #[test]
    fn rejects_garbage() {
        for bad in ["abc", "1h xyz", "", "1h30", "2 days", "1, 5", "-2h"] {
            assert!(parse_time(bad).is_err(), "should reject: {:?}", bad);
        }
    }

    #[test]
    fn issue_keys() {
        for good in ["PROJ-123", "ABC-1", "myproj-42"] {
            assert!(valid_issue(good), "{}", good);
        }
        for bad in ["", "PROJ", "123-PROJ", "PROJ-", "PROJ-12a", "PRO J-1"] {
            assert!(!valid_issue(bad), "{}", bad);
        }
    }

    #[test]
    fn escaping() {
        assert_eq!(json_escape("a\"b\\c\nd"), "a\\\"b\\\\c\\nd");
        assert_eq!(json_escape("привет"), "привет");
    }
}