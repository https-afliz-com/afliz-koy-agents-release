//! Connector health: how often an app failed in the last 24 hours. The owner gets one nudge a day to reconnect one that
//! keeps breaking, instead of agents quietly writing their reports without it.

use crate::model::{now_ms, World};
use serde::{Deserialize, Serialize};

const DAY: i64 = 86_400_000;
/// this many failures within a day: "keeps failing"
pub const FAILING: usize = 3;

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct Health {
    /// unix ms of each failure in the last 24 hours
    pub fails: Vec<i64>,
    pub last_error: String,
    /// unix ms the owner was last told it keeps failing
    pub nudged: Option<i64>,
}

/// A failure of `id`. Returns the toast to show the first time it reaches FAILING in a day.
pub fn failed(w: &mut World, id: &str, error: &str) -> Option<String> {
    let now = now_ms();
    let h = w.health.entry(id.into()).or_default();
    h.fails.retain(|t| now - t < DAY);
    h.fails.push(now);
    h.last_error = error.chars().take(200).collect();
    if h.fails.len() < FAILING || h.nudged.is_some_and(|t| now - t < DAY) {
        return None;
    }
    h.nudged = Some(now);
    let n = h.fails.len();
    Some(format!("{} keeps failing ({n} times today) — reconnect it in Settings › Apps", name_of(w, id)))
}

/// It worked: forget the failures.
pub fn ok(w: &mut World, id: &str) {
    w.health.remove(id);
}

/// Daily: drop what hasn't failed for a day.
pub fn prune(w: &mut World) {
    let now = now_ms();
    w.health.retain(|_, h| h.fails.iter().any(|t| now - t < DAY));
}

fn name_of(w: &World, id: &str) -> String {
    w.app(id).map(|a| a.name.clone()).unwrap_or_else(|| id.into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nudges_once_when_it_keeps_failing() {
        let mut w = crate::seed::new_world();
        assert_eq!(failed(&mut w, "mail", "auth expired"), None);
        assert_eq!(failed(&mut w, "mail", "auth expired"), None);
        let t = failed(&mut w, "mail", "auth expired").expect("third failure nudges");
        assert!(t.contains("keeps failing (3 times today)"), "{t}");
        assert_eq!(failed(&mut w, "mail", "auth expired"), None, "once a day");
        assert_eq!(w.health["mail"].fails.len(), 4);
        ok(&mut w, "mail");
        assert!(!w.health.contains_key("mail"));
    }

    #[test]
    fn old_failures_fade() {
        let mut w = crate::seed::new_world();
        w.health.insert("notes".into(), Health { fails: vec![now_ms() - 2 * DAY; 5], last_error: "x".into(), nudged: None });
        assert_eq!(failed(&mut w, "notes", "x"), None, "only today's failures count");
        assert_eq!(w.health["notes"].fails.len(), 1);
        w.health.get_mut("notes").unwrap().fails = vec![now_ms() - 2 * DAY];
        prune(&mut w);
        assert!(w.health.is_empty());
    }
}
