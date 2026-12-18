//! Screen time: counting and describing it. Which app is in front comes from the host; only app names are ever counted.

use crate::model::{App, Screen, ScreenDay, World};
use chrono::{Local, Timelike};
use std::collections::BTreeMap;

pub const ID: &str = "screen";
/// no input for this long: you're away (and that was a break)
pub const AWAY_SECS: f64 = 300.0;
pub const DAYS: usize = 14;

pub fn catalogue() -> Vec<App> {
    vec![App {
        id: ID.into(),
        name: "Screen time".into(),
        connected: false,
        kind: "Built-in".into(),
        scopes: vec!["which apps you use and for how long, on this computer — app names only".into()],
    }]
}

pub fn usable_by(w: &World, id: &str) -> bool {
    w.settings.screentime && w.agent(id).is_some_and(|a| a.apps.contains_key(ID) && !a.no_sensitive)
}

// ───────────────────────── counting ─────────────────────────

/// One minute: count it for the app in front, unless you're away or the app is blocked. `date` and `hour` are now.
pub fn count(s: &mut Screen, app: Option<&str>, idle: f64, blocked: &[String], date: &str, hour: usize) {
    if s.date != date {
        if !s.date.is_empty() && s.today > 0 {
            s.days.push(ScreenDay { date: s.date.clone(), total: s.today, apps: std::mem::take(&mut s.apps) });
            if s.days.len() > DAYS {
                let cut = s.days.len() - DAYS;
                s.days.drain(..cut);
            }
        }
        s.date = date.to_string();
        s.today = 0;
        s.apps.clear();
        s.hourly = vec![0; 24];
        if !s.days.is_empty() {
            s.avg = s.days.iter().map(|d| d.total).sum::<u32>() / s.days.len() as u32;
        }
    }
    if idle >= AWAY_SECS {
        s.since_break = 0;
        return;
    }
    let Some(app) = app.filter(|a| !crate::privacy::app_blocked(a, blocked)) else { return };
    s.today += 1;
    s.since_break += 1;
    if s.hourly.len() < 24 {
        s.hourly = vec![0; 24];
    }
    s.hourly[hour.min(23)] += 1;
    *s.apps.entry(app.to_string()).or_insert(0) += 1;
    s.cats = top(&s.apps, 4);
}

/// The apps with the most minutes, the rest together as "Other".
pub fn top(apps: &BTreeMap<String, u32>, n: usize) -> Vec<(String, u32)> {
    let mut v: Vec<(String, u32)> = apps.iter().map(|(k, m)| (k.clone(), *m)).collect();
    v.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    if v.len() > n {
        let other: u32 = v[n..].iter().map(|x| x.1).sum();
        v.truncate(n);
        v.push(("Other".into(), other));
    }
    v
}

/// The minute tick: count the app the host says is in front (only while screen time is on).
pub fn tick(w: &mut World, front: Option<&str>, idle_secs: f64) {
    if !w.settings.screentime {
        return;
    }
    let now = Local::now();
    let blocked = w.settings.blocked_apps.clone();
    count(&mut w.screen, front, idle_secs, &blocked, &now.format("%Y-%m-%d").to_string(), now.hour() as usize);
}

pub fn hm(m: u32) -> String {
    if m >= 60 {
        format!("{}h {:02}m", m / 60, m % 60)
    } else {
        format!("{m}m")
    }
}

/// Screen time as an agent reads it.
pub fn for_prompt(s: &Screen) -> String {
    let mut out = format!("Today ({}): {} at the screen; longest stretch without a break right now: {}.\n", s.date, hm(s.today), hm(s.since_break));
    let hours: Vec<String> = s.hourly.iter().enumerate().filter(|(_, m)| **m > 0).map(|(h, m)| format!("{h:02}h {}", hm(*m))).collect();
    if !hours.is_empty() {
        out.push_str(&format!("By hour: {}\n", hours.join(", ")));
    }
    let apps: Vec<String> = top(&s.apps, 12).into_iter().map(|(a, m)| format!("{a} {}", hm(m))).collect();
    if !apps.is_empty() {
        out.push_str(&format!("By app today: {}\n", apps.join(", ")));
    }
    if !s.days.is_empty() {
        out.push_str(&format!("The last {} days (usual: {} a day):\n", s.days.len(), hm(s.avg)));
        for d in s.days.iter().rev().take(7) {
            let apps: Vec<String> = top(&d.apps, 6).into_iter().map(|(a, m)| format!("{a} {}", hm(m))).collect();
            out.push_str(&format!("- {}: {} — {}\n", d.date, hm(d.total), apps.join(", ")));
        }
    }
    out
}
