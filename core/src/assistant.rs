//! The Assistant: reminders, screen time, culture and the daily plan. It looks after the owner, not one task. Everything
//! here is worked out on this computer, without a model.

use crate::model::*;
use chrono::{Datelike, Local, NaiveDate, Timelike};
use serde::Serialize;

pub struct Culture {
    pub name: &'static str,
    /// day/month order and separators
    pub dmy: bool,
    /// (from hour, to hour, label)
    pub quiet: &'static [(f64, f64, &'static str)],
    pub days: &'static [(&'static str, &'static str)],
    pub lunar: &'static [(&'static str, &'static str)],
    pub note: &'static str,
}

pub const CULTURES: &[Culture] = &[
    Culture {
        name: "Vietnam",
        dmy: true,
        quiet: &[(12.0, 13.5, "nghỉ trưa (lunch rest)"), (21.5, 24.0, "evening")],
        days: &[("2026-10-20", "Vietnamese Women's Day"), ("2026-11-20", "Vietnamese Teachers' Day"), ("2027-02-06", "Tết Nguyên Đán — Lunar New Year")],
        lunar: &[("2026-10-25", "Rằm tháng Chín (15th of the 9th lunar month)")],
        note: "Dates as DD/MM, money in ₫, no meetings 12:00–13:30 or after 21:30.",
    },
    Culture {
        name: "Japan",
        dmy: false,
        quiet: &[(20.0, 24.0, "evening")],
        days: &[("2026-11-03", "Culture Day (文化の日)"), ("2026-11-15", "Shichi-Go-San"), ("2026-12-31", "Ōmisoka — New Year's Eve")],
        lunar: &[],
        note: "Dates as M/D, money in ¥, no messages after 20:00.",
    },
    Culture {
        name: "United States",
        dmy: false,
        quiet: &[(20.0, 24.0, "evening")],
        days: &[("2026-10-31", "Halloween"), ("2026-11-26", "Thanksgiving"), ("2026-12-25", "Christmas")],
        lunar: &[],
        note: "Dates as M/D, money in $, no messages after 20:00.",
    },
    Culture {
        name: "India",
        dmy: true,
        quiet: &[(21.0, 24.0, "evening")],
        days: &[("2026-11-08", "Diwali"), ("2026-11-14", "Children's Day"), ("2027-01-14", "Makar Sankranti")],
        lunar: &[],
        note: "Dates as DD/MM, money in ₹, no messages after 21:00.",
    },
];

pub fn culture(w: &World) -> &'static Culture {
    let name = w.about().map(|a| a.culture.as_str()).unwrap_or("Vietnam");
    CULTURES.iter().find(|c| c.name == name).unwrap_or(&CULTURES[0])
}

pub fn fmt_date(c: &Culture, d: NaiveDate) -> String {
    if c.dmy {
        format!("{:02}/{:02}", d.day(), d.month())
    } else {
        format!("{}/{}", d.month(), d.day())
    }
}

pub fn dur(m: u32) -> String {
    if m >= 60 {
        format!("{}h {:02}m", m / 60, m % 60)
    } else {
        format!("{m}m")
    }
}

fn now_h() -> f64 {
    let n = Local::now();
    n.hour() as f64 + n.minute() as f64 / 60.0
}

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Reminder {
    pub id: String,
    pub text: String,
    pub why: String,
    pub snooze: bool,
    /// an agent to open
    #[serde(skip_serializing_if = "Option::is_none")]
    pub open: Option<String>,
}

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Observance {
    pub date: String,
    pub title: String,
    pub in_days: i64,
}

/// What the dock shows. Computed fresh for every snapshot.
#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Dock {
    pub status: String,
    pub reminders: Vec<Reminder>,
    pub today: String,
    pub screen_on: bool,
    pub screen: Screen,
    pub culture: String,
    pub culture_note: String,
    pub observances: Vec<Observance>,
    pub quiet: Option<String>,
}

pub fn upcoming(w: &World) -> Vec<Observance> {
    let c = culture(w);
    let lunar = w.about().is_some_and(|a| a.lunar);
    let today = Local::now().date_naive();
    let mut v: Vec<Observance> = c
        .days
        .iter()
        .chain(if lunar { c.lunar } else { &[] })
        .filter_map(|(d, t)| {
            let date = NaiveDate::parse_from_str(d, "%Y-%m-%d").ok()?;
            let in_days = (date - today).num_days();
            (in_days >= 0).then(|| Observance { date: fmt_date(c, date), title: (*t).into(), in_days })
        })
        .collect();
    v.sort_by_key(|o| o.in_days);
    v.truncate(3);
    v
}

pub fn quiet_now(w: &World) -> Option<String> {
    let n = now_h();
    culture(w).quiet.iter().find(|(a, b, _)| n >= *a && n < *b).map(|(_, _, l)| l.to_string())
}

/// A few plain reminders, each with its reason.
pub fn reminders(w: &World) -> Vec<Reminder> {
    let st = w.settings.screentime;
    let n = now_h();
    let mut out = vec![];
    let r = |id: &str, text: String, why: String| Reminder { id: id.into(), text, why, snooze: false, open: None };
    if st && w.screen.since_break >= 60 {
        let mut x = r("break", format!("Take a short break — {} at the screen without one", dur(w.screen.since_break)), "Stand up, drink some water, look at something 20 metres away for 20 seconds".into());
        x.snooze = true;
        out.push(x);
    }
    if let Some(o) = upcoming(w).into_iter().next().filter(|o| o.in_days < 14) {
        out.push(r("day", format!("{} is in {} day{} ({})", o.title, o.in_days, if o.in_days == 1 { "" } else { "s" }, o.date), "Worth a note so it doesn't slip by.".into()));
    }
    let waiting: Vec<&Agent> = w.agents().filter(|a| matches!(a.status, Status::Waiting | Status::Review)).collect();
    if !waiting.is_empty() {
        let mut x = r(
            "agents",
            format!("{} agent{} need{} you", waiting.len(), if waiting.len() > 1 { "s" } else { "" }, if waiting.len() > 1 { "" } else { "s" }),
            waiting.iter().map(|a| a.name.as_str()).collect::<Vec<_>>().join(", "),
        );
        x.open = Some(waiting[0].id.clone());
        out.push(x);
    }
    if st && n >= 21.0 {
        out.push(r("wind", "Time to wind down — screens off by 22:30".into(), format!("You've had {} of screen time today", dur(w.screen.today))));
    }
    let now = now_ms();
    out.into_iter().filter(|x| w.rem_done.get(&x.id).is_none_or(|until| *until < now)).collect()
}

pub fn dock(w: &World) -> Dock {
    let owner = w.owner();
    let quiet = quiet_now(w);
    let status = match owner {
        Some(o) if o.status == Status::Running => if o.step.is_empty() { "Working…".into() } else { o.step.clone() },
        _ => match &quiet {
            Some(q) => format!("Quiet time ({q}) — I'll hold anything that can wait"),
            None => "Looking after you and your agents".into(),
        },
    };
    let c = culture(w);
    Dock {
        status,
        reminders: reminders(w),
        today: fmt_date(c, Local::now().date_naive()),
        screen_on: w.settings.screentime,
        screen: w.screen.clone(),
        culture: c.name.into(),
        culture_note: c.note.into(),
        observances: upcoming(w),
        quiet,
    }
}

/// The daily plan, written from reminders, culture and the agents that need you.
pub fn daily_plan(w: &World) -> String {
    let first = if w.user.signed_in { w.user.name.split_whitespace().next().unwrap_or("there") } else { "there" };
    let mut lines = vec![];
    if let Some(o) = upcoming(w).into_iter().next() {
        lines.push(format!("{}: {}", o.date, o.title));
    }
    let waiting: Vec<&str> = w.agents().filter(|a| matches!(a.status, Status::Waiting | Status::Review)).map(|a| a.name.as_str()).collect();
    if !waiting.is_empty() {
        lines.push(format!("{} {} waiting for your OK", waiting.join(", "), if waiting.len() > 1 { "are" } else { "is" }));
    }
    let failed: Vec<&str> = w.agents().filter(|a| a.status == Status::Error).map(|a| a.name.as_str()).collect();
    if !failed.is_empty() {
        lines.push(format!("{} didn't finish last time — worth a look", failed.join(", ")));
    }
    if lines.is_empty() {
        lines.push("Nothing is waiting for you".into());
    }
    if w.settings.screentime {
        lines.push(format!("Yesterday: {} of screen time — I'll nudge you to take breaks", dur(w.screen.avg)));
    }
    format!("**Good morning, {first} — here's your day**\n{}", lines.iter().map(|l| format!("- {l}")).collect::<Vec<_>>().join("\n"))
}

/// One minute of screen time: what's in front, as the host tells it (src/screen.rs). Returns true when it's time
/// for the one break nudge.
pub fn screen_tick(w: &mut World, front: Option<&str>, idle_secs: f64) -> bool {
    if !w.settings.screentime {
        return false;
    }
    crate::screen::tick(w, front, idle_secs);
    w.screen.since_break == 90 && quiet_now(w).is_none()
}

/// What the Assistant reads for a work summary: every other agent — its tab, schedule and status — and what it produced
/// since the Assistant's previous report (the whole latest result when it's new; only when it was, otherwise).
pub fn work_overview(w: &World, me: &str) -> String {
    let since = w.agent(me).and_then(|a| a.last_report.as_ref()).map_or(0, |l| l.at);
    let hm = |ms: i64| chrono::DateTime::from_timestamp_millis(ms).map(|t| t.with_timezone(&Local).format("%H:%M").to_string()).unwrap_or_default();
    let mut out = format!("<agents_work since=\"{}\">\n", if since > 0 { format!("your previous report at {}", hm(since)) } else { "the start — your first report".into() });
    for p in &w.workspace.pages {
        for a in p.agents.iter().filter(|a| a.id != me && !a.owner) {
            let status = match a.status {
                Status::Idle => "idle",
                Status::Running => "running now",
                Status::Waiting => "waiting for the owner's OK",
                Status::Scheduled => "scheduled",
                Status::Error => "error",
                Status::Disabled => "turned off",
                Status::Review => "its result waits for the owner's check",
            };
            out.push_str(&format!("- {} (tab {}) · {} · {status}", a.name, p.name, a.schedule.label()));
            if let Some(e) = a.error.as_deref().filter(|e| !e.is_empty()) {
                out.push_str(&format!(" · last error: {e}"));
            }
            match &a.last_report {
                Some(l) if l.at > since && !l.text.trim().is_empty() => {
                    let text: String = l.text.chars().take(1_200).collect();
                    out.push_str(&format!(" · new result at {}:\n  <result>\n{}\n  </result>\n", hm(l.at), text.trim()));
                }
                Some(l) => out.push_str(&format!(" · nothing new since your previous report (its last result at {})\n", hm(l.at))),
                None => out.push_str(" · no result yet\n"),
            }
        }
    }
    out.push_str("</agents_work>\n");
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::seed;

    #[test]
    fn dates_follow_the_culture() {
        let d = NaiveDate::from_ymd_opt(2026, 10, 20).unwrap();
        assert_eq!(fmt_date(&CULTURES[0], d), "20/10");
        assert_eq!(fmt_date(&CULTURES[1], d), "10/20");
    }

    #[test]
    fn the_daily_plan_greets_the_owner() {
        let mut w = seed::new_world();
        w.user.name = "Sam Doe".into();
        w.user.signed_in = true;
        let plan = daily_plan(&w);
        assert!(plan.starts_with("**Good morning, Sam"), "{plan}");
    }

    #[test]
    fn a_long_stretch_without_a_break_becomes_a_reminder() {
        let mut w = seed::new_world();
        w.screen.since_break = 75;
        assert!(reminders(&w).iter().any(|r| r.id == "break"));
        w.rem_done.insert("break".into(), i64::MAX);
        assert!(!reminders(&w).iter().any(|r| r.id == "break"));
    }
}
