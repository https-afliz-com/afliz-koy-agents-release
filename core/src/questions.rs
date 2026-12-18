//! The card's AI helper: a short skill becomes clear expectations.
//! It asks a few plain questions with ready answers; the skill and About me fill in what they already say.

use crate::learning::kind_of;
use crate::model::*;
use regex::Regex;
use serde::Serialize;
use serde_json::{json, Value};

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Question {
    pub id: String,
    pub q: String,
    /// ready answers; None means a free-text answer
    pub opts: Option<Vec<String>>,
    pub multi: bool,
    pub input: Option<String>,
    /// the current answer: a string, or a list for multi-choice
    pub value: Value,
    /// answered by About me rather than on this card
    pub from_about: bool,
}

fn q(id: &str, text: &str, opts: &[&str]) -> Question {
    Question { id: id.into(), q: text.into(), opts: Some(opts.iter().map(|s| s.to_string()).collect()), multi: false, input: None, value: Value::Null, from_about: false }
}
fn qi(id: &str, text: &str, hint: &str) -> Question {
    Question { id: id.into(), q: text.into(), opts: None, multi: false, input: Some(hint.into()), value: Value::Null, from_about: false }
}

pub fn questions_for(a: &Agent) -> Vec<Question> {
    let k = kind_of(a);
    let mut by_kind = match k {
        "assistant" => vec![
            Question { multi: true, ..q("watch", "What should I keep an eye on for you?", &["Bills", "Deadlines", "My agents"]) },
            q("brief", "When do you want your daily plan?", &["7:00", "8:00", "9:00"]),
        ],
        "research" => vec![qi("topics", "Which topics matter to you?", "e.g. technology, local news, football"), q("count", "How many sources?", &["3", "5", "10"]), q("trust", "Only well-known news sites?", &["Yes", "Any site is fine"])],
        "summary" => vec![q("len", "How long should the summary be?", &["3 points", "5 points", "A short paragraph"]), q("tone", "Which tone?", &["Friendly", "Professional", "Neutral"])],
        "post" => vec![q("tone", "Which tone?", &["Friendly", "Professional", "Playful"]), q("len", "How long?", &["1–2 sentences", "A short paragraph"]), q("tags", "Add hashtags?", &["Yes", "No"])],
        "monitor" => vec![qi("pages", "Which pages should it watch?", "Paste the web addresses"), q("what", "Tell you about…", &["Any change", "Price changes only", "New posts only"])],
        "data" => vec![qi("source", "Where is the data?", "Paste the web address (a JSON or CSV link, or a page)"), q("focus", "What matters most?", &["Totals", "Trends", "Best sellers"])],
        _ => vec![qi("input", "What does it start from?", "e.g. a web page, a news feed, the step before it"), qi("output", "What should the result be?", "e.g. a short list, a draft message")],
    };
    let mut out = vec![];
    if a.role.trim().len() < 30 {
        out.push(qi("more", "Can you say a bit more about the job?", "One or two sentences"));
    }
    out.append(&mut by_kind);
    if k != "assistant" {
        out.push(q("when", "When should it run?", &["Only when I click Run", "Every morning", "Weekdays"]));
    }
    out.push(q("review", "Review results before they're used?", &["Yes, I'll check", "No, send straight on"]));
    out
}

/// The questions with their current answers filled in (from the card, its settings, or About me).
pub fn with_answers(a: &Agent, about: Option<&About>) -> Vec<Question> {
    questions_for(a)
        .into_iter()
        .map(|mut x| {
            x.value = match x.id.as_str() {
                "when" => json!(match a.schedule.kind.as_str() {
                    "manual" => "Only when I click Run".to_string(),
                    "file" => "When a file arrives".to_string(),
                    _ => match a.schedule.value.as_deref() {
                        Some("Every morning at 8:00") => "Every morning".to_string(),
                        Some("Weekdays at 8:00") => "Weekdays".to_string(),
                        v => v.unwrap_or_default().to_string(),
                    },
                }),
                "review" => json!(if a.sandbox { "Yes, I'll check" } else { "No, send straight on" }),
                id => a.expect.get(id).cloned().unwrap_or(Value::Null),
            };
            // About me answers what this card wasn't told
            if x.value.is_null() && !a.owner {
                if let Some(me) = about {
                    if x.id == "tone" && x.opts.as_ref().is_some_and(|o| o.contains(&me.tone)) {
                        x.value = json!(me.tone);
                        x.from_about = true;
                    }
                    if x.id == "urgent" && (!me.people.is_empty() || !me.priorities.is_empty()) {
                        x.value = json!([me.people.clone(), me.priorities.clone()].concat().join(", "));
                        x.from_about = true;
                    }
                }
            }
            x
        })
        .collect()
}

/// Answers the skill already gives (numbers, tone, sources) are filled in for the user to confirm.
pub fn infer_from_skill(a: &mut Agent) -> usize {
    let t = a.role.to_lowercase();
    let qs = questions_for(a);
    let mut n = 0;
    let mut set = |a: &mut Agent, id: &str, v: String| {
        let fits = qs.iter().any(|q| q.id == id && q.opts.as_ref().is_none_or(|o| o.contains(&v)));
        if fits && !a.expect.contains_key(id) {
            a.expect.insert(id.into(), json!(v));
            n += 1;
        }
    };
    if let Some(m) = Regex::new(r"(\d+)\s+(?:short\s+)?(?:bullet\s+)?points?").unwrap().captures(&t) {
        set(a, "len", format!("{} points", &m[1]));
    }
    if t.contains("paragraph") {
        set(a, "len", "A short paragraph".into());
    }
    for tone in ["friendly", "professional", "neutral", "playful"] {
        if t.contains(tone) {
            let mut c = tone.chars();
            set(a, "tone", c.next().unwrap().to_uppercase().collect::<String>() + c.as_str());
        }
    }
    if let Some(m) = Regex::new(r"(\d+)\s+sources").unwrap().captures(&t) {
        set(a, "count", m[1].to_string());
    }
    n
}

/// Record an answer. Answers about timing and reviewing change those settings.
pub fn answer(a: &mut Agent, qid: &str, v: &str) -> Result<String, String> {
    let qs = questions_for(a);
    let q = qs.iter().find(|x| x.id == qid).ok_or("Unknown question")?;
    if q.multi {
        let mut cur: Vec<String> = a.expect.get(qid).and_then(|x| serde_json::from_value(x.clone()).ok()).unwrap_or_default();
        if let Some(i) = cur.iter().position(|x| x == v) {
            cur.remove(i);
        } else {
            cur.push(v.into());
        }
        a.expect.insert(qid.into(), json!(cur));
    } else {
        a.expect.insert(qid.into(), json!(v));
    }
    match qid {
        "when" => {
            a.schedule = match v {
                "Only when I click Run" => Trigger::manual(),
                "Weekdays" => Trigger::schedule("Weekdays at 8:00"),
                "Every morning" => Trigger::schedule("Every morning at 8:00"),
                other => Trigger::schedule(other),
            }
        }
        "brief" => a.schedule = Trigger::schedule("Every morning at 8:00"),
        "review" => a.sandbox = v.starts_with("Yes"),
        "more" => {
            let base = a.role.trim().trim_end_matches('.').to_string();
            a.role = format!("{base}. {}.", v.trim().trim_end_matches('.'));
        }
        _ => {}
    }
    // a fresh answer is newer than an older lesson about the same thing
    let fams: &[&str] = match qid {
        "len" => &["length"],
        "count" => &["count"],
        "tone" => &["tone"],
        "tags" => &["tags", "avoid:hashtags"],
        _ => &[],
    };
    if !fams.is_empty() {
        a.prefs.retain(|p| !fams.contains(&crate::learning::fam_of(&crate::learning::rule_of(&p.text)).as_str()));
    }
    a.version += 1;
    Ok(format!("{}: {} → {}", a.name, q.q, v))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::seed;

    #[test]
    fn the_skill_fills_in_what_it_already_says() {
        let mut a = seed::agent("s", "Summarizer", "Summarize the input into 5 short bullet points.", &[], 0.0, 0.0);
        assert_eq!(infer_from_skill(&mut a), 1);
        assert_eq!(a.expect.get("len"), Some(&json!("5 points")));
    }

    #[test]
    fn answers_change_settings() {
        let mut a = seed::agent("w", "Post Writer", seed::template("writer").role, &[], 0.0, 0.0);
        assert!(questions_for(&a).iter().all(|q| q.id != "dest" && q.id != "platforms"), "no questions about apps KOY can't connect to");
        answer(&mut a, "when", "Weekdays").unwrap();
        assert_eq!(a.schedule.value.as_deref(), Some("Weekdays at 8:00"));
        answer(&mut a, "review", "No, send straight on").unwrap();
        assert!(!a.sandbox);
    }
}
