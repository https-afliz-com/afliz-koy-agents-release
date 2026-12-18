//! Learning what "good" means from reviews.
//!
//! People can't list every expectation up front, but they recognise a good result. So:
//! * notes, edits and approvals become short learned preferences ("Keep it to 3 points", "Never mention prices");
//! * every answered expectation and every preference becomes a named automatic check in the sandbox;
//! * the result itself follows them (real runs get them in the prompt; sample results are shaped by them here).

use crate::model::*;
use regex::Regex;
use std::sync::LazyLock;

// ───────────────────────── rules ─────────────────────────

#[derive(Clone, Debug)]
pub enum Kind {
    Len(usize),
    Count(usize),
    Short,
    Para,
    Tone(String),
    Avoid { term: String, re: Regex },
    Tags,
    Sources,
    Trusted,
    Said,
    Lang,
    Note,
}

#[derive(Clone, Debug)]
pub struct Rule {
    pub kind: Kind,
    pub name: String,
    /// "learned" | "answer" | "about"
    pub src: &'static str,
}

static NUMW: &[(&str, usize)] = &[("one", 1), ("two", 2), ("three", 3), ("four", 4), ("five", 5), ("six", 6), ("seven", 7), ("eight", 8), ("nine", 9), ("ten", 10)];
static RE_PARA: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^a short paragraph").unwrap());
static RE_LEN: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\b(\d+|one|two|three|four|five|six|seven|eight|nine|ten)\s+(?:short\s+|main\s+|key\s+)?(?:bullet\s+)?(points?|bullets?|items?|lines?|sentences?|sources?)\b").unwrap()
});
static RE_AVOID: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\b(?:never|don'?t|do not|no|without|avoid|stop|leave out|skip)\s+(?:(?:mention|include|add|use|talk about|say)(?:ing|s)?\s+)?(?:any\s+|the\s+)?([a-z][\w' -]{2,})").unwrap()
});
static RE_NOT_A_TERM: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^(like|want|think|need|know|get|care|mind)\b").unwrap());
static RE_SHORT: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\b(short(er)?|brief|concise|too long)\b").unwrap());
static RE_TONE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\b(friendl|warm|casual|professional|formal|neutral|playful)").unwrap());
static RE_SOURCES: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\b(sources?|links?)\b").unwrap());
static RE_ITEM: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^(\s*)(- |\d+\. )").unwrap());
static RE_NUMBERED: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^(\s*)\d+\. ").unwrap());
static RE_HEAD_COUNT: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^(\*\*[^*\n]*?)\b\d+(\s+(?:points?|sources?|pages?|attachments?)\b)").unwrap());
static RE_HASHTAG: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\s*#\w+").unwrap());
static RE_PIECES: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)[.;!\n]+|,\s*|\s+(?:and|but|also)\s+").unwrap());
static RE_LEAD: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)^(please|pls|just|and)\s+").unwrap());
static RE_FILLER: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)^(thanks?|thank you|ok(ay)?|great|good|nice|perfect|looks good|lgtm|love it)$").unwrap());

/// words people use when they remove something, and how to spot it in a result
fn terms() -> &'static [(&'static str, &'static str, Regex)] {
    static T: LazyLock<Vec<(&'static str, &'static str, Regex)>> = LazyLock::new(|| {
        vec![
            ("price", "prices", Regex::new(r"(?i)\$\s?\d|\bprices?\b|\bcosts?\b").unwrap()),
            ("hashtag", "hashtags", Regex::new(r"#\w").unwrap()),
            ("weather", "the weather", Regex::new(r"(?i)weather|°C|sunny").unwrap()),
            ("sport", "sport", Regex::new(r"(?i)football|\bsports?\b|wins? \d").unwrap()),
            ("emoji", "emoji", Regex::new(r"[\x{1F300}-\x{1FAFF}]").unwrap()),
        ]
    });
    &T
}

fn cap(s: &str) -> String {
    let mut c = s.chars();
    c.next().map(|f| f.to_uppercase().collect::<String>() + c.as_str()).unwrap_or_default()
}

/// One plain sentence → a rule KOY can apply and check.
pub fn rule_of(text: &str) -> Kind {
    let l = text.to_lowercase();
    if RE_PARA.is_match(&l) {
        return Kind::Para;
    }
    if let Some(m) = RE_LEN.captures(&l) {
        let n = NUMW.iter().find(|(w, _)| *w == &m[1]).map(|(_, n)| *n).unwrap_or_else(|| m[1].parse().unwrap_or(3));
        return if m[2].starts_with("source") { Kind::Count(n) } else { Kind::Len(n) };
    }
    if let Some(m) = RE_AVOID.captures(&l) {
        let term = m[1].trim_end_matches(['.', '!']).trim().to_string();
        if !RE_NOT_A_TERM.is_match(&term) {
            let re = match terms().iter().find(|(k, _, _)| term.starts_with(k)) {
                Some((_, _, re)) => re.clone(),
                None => {
                    let word: String = term.chars().filter(|c| c.is_alphanumeric() || *c == ' ' || *c == '_').collect();
                    let word = word.trim_end_matches('s').trim_end_matches('e').to_string();
                    Regex::new(&format!(r"(?i)\b{}", regex::escape(&word))).unwrap()
                }
            };
            return Kind::Avoid { term, re };
        }
    }
    if l.contains("hashtag") {
        return Kind::Tags;
    }
    if RE_SHORT.is_match(&l) {
        return Kind::Short;
    }
    if let Some(m) = RE_TONE.captures(&l) {
        let t = match &m[1] {
            "friendl" | "warm" | "casual" => "Friendly".to_string(),
            "formal" => "Professional".to_string(),
            other => cap(other),
        };
        return Kind::Tone(t);
    }
    if RE_SOURCES.is_match(&l) {
        return Kind::Sources;
    }
    Kind::Note
}

/// rules about the same thing replace each other (length, tone, count…)
pub fn fam_of(k: &Kind) -> String {
    match k {
        Kind::Len(_) | Kind::Short | Kind::Para => "length".into(),
        Kind::Avoid { term, .. } => format!("avoid:{term}"),
        Kind::Count(_) => "count".into(),
        Kind::Tone(_) => "tone".into(),
        Kind::Tags => "tags".into(),
        Kind::Sources => "sources".into(),
        other => format!("{other:?}"),
    }
}

/// How a learned preference is worded: short, plain, the same every time.
pub fn pref_text(piece: &str) -> String {
    match rule_of(piece) {
        Kind::Len(n) => format!("Keep it to {n} points"),
        Kind::Count(n) => format!("Use {n} sources"),
        Kind::Short => "Keep it short".into(),
        Kind::Tone(t) => format!("Use a {} tone", t.to_lowercase()),
        Kind::Sources => "Always include sources".into(),
        Kind::Tags => "Add hashtags".into(),
        Kind::Avoid { term, .. } if term.starts_with("hashtag") => "No hashtags".into(),
        Kind::Avoid { term, .. } => format!("Never mention {term}"),
        _ => cap(piece.trim().trim_end_matches(['.', '!'])),
    }
}

/// Split a review note into separate lessons.
pub fn note_pieces(note: &str) -> Vec<String> {
    RE_PIECES
        .split(note)
        .map(|x| RE_LEAD.replace(x.trim(), "").to_string())
        .filter(|x| x.len() > 2 && !RE_FILLER.is_match(x))
        .collect()
}

fn items_of(t: &str) -> Vec<&str> {
    t.lines().filter(|x| RE_ITEM.is_match(x)).collect()
}

/// An edit says more than a note: fewer points means a length, a removed price means "never mention prices".
pub fn learn_from_edit(before: &str, after: &str) -> Vec<String> {
    let b = items_of(before);
    let c = items_of(after);
    let mut out = vec![];
    if !b.is_empty() && !c.is_empty() && c.len() < b.len() {
        out.push(format!("Keep it to {} points", c.len()));
    }
    // what's left after the cut — anything missing from it was removed on purpose
    let region = if !c.is_empty() && c.len() < b.len() { b[..c.len()].join("\n") } else { before.to_string() };
    for (k, word, re) in terms() {
        if re.is_match(&region) && !re.is_match(after) {
            out.push(if *k == "hashtag" { "No hashtags".into() } else { format!("Never mention {word}") });
        }
    }
    if out.is_empty() && (after.len() as f64) < before.len() as f64 * 0.6 {
        out.push("Keep it short".into());
    }
    out
}

/// Keep the lessons on the agent; a newer lesson about the same thing replaces the older one.
/// Returns the preferences that were added or changed.
pub fn learn(a: &mut Agent, lessons: &[String], from: &str) -> Vec<String> {
    let mut added = vec![];
    for raw in lessons {
        let text = pref_text(raw);
        if text.is_empty() {
            continue;
        }
        let r = rule_of(&text);
        let fam = fam_of(&r);
        let same = a.prefs.iter_mut().find(|p| p.text.eq_ignore_ascii_case(&text) || (!matches!(r, Kind::Note) && fam_of(&rule_of(&p.text)) == fam));
        match same {
            Some(p) if p.text == text => continue,
            Some(p) => {
                p.text = text.clone();
                p.from = from.into();
                p.at = now_ms();
                p.kept = 0;
            }
            None => a.prefs.push(Pref { id: uid("pref"), text: text.clone(), from: from.into(), at: now_ms(), kept: 0 }),
        }
        // keep the card's answers in step with what it learned
        match r {
            Kind::Len(n) => {
                a.expect.insert("len".into(), format!("{n} points").into());
            }
            Kind::Tone(t) => {
                a.expect.insert("tone".into(), t.into());
            }
            Kind::Count(n) => {
                a.expect.insert("count".into(), n.to_string().into());
            }
            _ => {}
        }
        added.push(text);
    }
    if !added.is_empty() {
        a.just_learned = true;
        a.version += 1;
    }
    added
}

/// The most an agent keeps; past that, the least confirmed learned ones go first.
pub const MAX_PREFS: usize = 12;
const STALE_MS: i64 = 90 * 86_400_000;

/// Tidying (a few times a day): learned preferences no clean approval ever confirmed fade after 90 days, and an agent
/// keeps at most MAX_PREFS — the ones with the most clean approvals, newest first. What you wrote yourself stays.
/// Returns the texts that were dropped.
pub fn tidy(a: &mut Agent, now: i64) -> Vec<String> {
    let mut gone = vec![];
    a.prefs.retain(|p| {
        let keep = p.from == "you" || p.kept > 0 || now - p.at < STALE_MS;
        if !keep {
            gone.push(p.text.clone());
        }
        keep
    });
    if a.prefs.len() > MAX_PREFS {
        let mut order: Vec<usize> = (0..a.prefs.len()).collect();
        order.sort_by_key(|&i| (a.prefs[i].from == "you", a.prefs[i].kept, a.prefs[i].at));
        let drop: std::collections::HashSet<usize> = order.into_iter().take(a.prefs.len() - MAX_PREFS).filter(|&i| a.prefs[i].from != "you").collect();
        let mut i = 0;
        a.prefs.retain(|p| {
            let keep = !drop.contains(&i);
            if !keep {
                gone.push(p.text.clone());
            }
            i += 1;
            keep
        });
    }
    gone
}

fn expect_str(a: &Agent, key: &str) -> Option<String> {
    match a.expect.get(key)? {
        serde_json::Value::String(s) if !s.is_empty() => Some(s.clone()),
        serde_json::Value::Array(v) if !v.is_empty() => Some(v.iter().filter_map(|x| x.as_str()).collect::<Vec<_>>().join(", ")),
        _ => None,
    }
}

/// Everything that defines "good" for this agent — what it learned, its answers, and About me.
/// `lang`: the language results are written in (model::result_language).
pub fn rules_for(a: &Agent, about: Option<&About>, lang: &str) -> Vec<Rule> {
    let mut out: Vec<Rule> = vec![];
    let mut fams: Vec<String> = vec![];
    let k = kind_of(a);
    let mut add = |out: &mut Vec<Rule>, kind: Kind, name: String, src: &'static str| {
        let f = fam_of(&kind);
        if fams.contains(&f) {
            return;
        }
        fams.push(f);
        out.push(Rule { kind, name, src });
    };
    for p in &a.prefs {
        let r = rule_of(&p.text);
        if matches!(r, Kind::Note) {
            out.push(Rule { kind: r, name: p.text.clone(), src: "learned" });
        } else {
            add(&mut out, r, p.text.clone(), "learned");
        }
    }
    if let Some(v) = expect_str(a, "len") {
        add(&mut out, rule_of(&v), format!("Length: {}", v.to_lowercase()), "answer");
    }
    if let Some(v) = expect_str(a, "count") {
        add(&mut out, rule_of(&format!("{v} sources")), format!("{v} sources"), "answer");
    }
    if let Some(v) = expect_str(a, "tone") {
        add(&mut out, Kind::Tone(v.clone()), format!("Tone: {}", v.to_lowercase()), "answer");
    }
    if let Some(v) = expect_str(a, "tags") {
        let yes = v == "Yes";
        let kind = if yes { Kind::Tags } else { Kind::Avoid { term: "hashtags".into(), re: terms()[1].2.clone() } };
        add(&mut out, kind, if yes { "Has hashtags".into() } else { "No hashtags".into() }, "answer");
    }
    if expect_str(a, "trust").as_deref() == Some("Yes") {
        out.push(Rule { kind: Kind::Trusted, name: "Only well-known news sites".into(), src: "answer" });
    }
    for (id, label) in [("topics", "Sticks to your topics"), ("urgent", "Flags as urgent"), ("what", "Tells you about"), ("focus", "Focuses on"), ("output", "Result is"), ("watch", "Covers")] {
        if let Some(v) = expect_str(a, id) {
            out.push(Rule { kind: Kind::Said, name: format!("{label}: {}", v.to_lowercase()), src: "answer" });
        }
    }
    // About me fills in what this agent wasn't told
    if let Some(me) = about {
        if !a.owner && matches!(k, "summary" | "post" | "other") {
            add(&mut out, Kind::Tone(me.tone.clone()), format!("Tone: {}", me.tone.to_lowercase()), "about");
        }
        if !me.people.is_empty() && expect_str(a, "urgent").is_none() && k == "assistant" {
            let two = me.people.iter().take(2).cloned().collect::<Vec<_>>().join(" and ");
            out.push(Rule { kind: Kind::Said, name: format!("Puts {two}{} first", if me.people.len() > 2 { " and others you named" } else { "" }), src: "about" });
        }
        let _ = me;
        out.push(Rule { kind: Kind::Lang, name: format!("Written in {lang}"), src: "about" });
    }
    out
}

// ───────────────────────── shaping a result ─────────────────────────

fn split_sentences(s: &str) -> Vec<String> {
    let mut out = vec![];
    let mut cur = String::new();
    let chars: Vec<char> = s.chars().collect();
    for (i, c) in chars.iter().enumerate() {
        cur.push(*c);
        if matches!(c, '.' | '!' | '?') && chars.get(i + 1).is_some_and(|n| n.is_whitespace()) {
            out.push(cur.trim().to_string());
            cur.clear();
        }
    }
    if !cur.trim().is_empty() {
        out.push(cur.trim().to_string());
    }
    out
}

fn is_head(x: &str) -> bool {
    x.starts_with("**")
}

fn quote_prefix(x: &str) -> &str {
    if x.starts_with("> ") {
        "> "
    } else if x.starts_with('>') {
        ">"
    } else {
        ""
    }
}

fn sentences_of(t: &str) -> Vec<String> {
    let body: Vec<&str> = t.lines().filter(|x| !x.trim().is_empty() && !RE_ITEM.is_match(x) && !is_head(x)).collect();
    let joined = body.join(" ");
    split_sentences(joined.trim_start_matches('>').trim())
}

pub fn size_of(t: &str) -> usize {
    let n = items_of(t).len();
    if n > 0 {
        n
    } else {
        sentences_of(t).len()
    }
}

fn body_of(t: &str) -> String {
    t.lines().filter(|x| !is_head(x)).collect::<Vec<_>>().join("\n")
}

fn renumber(lines: Vec<String>) -> String {
    let mut j = 0;
    lines
        .into_iter()
        .map(|x| {
            if let Some(m) = RE_NUMBERED.captures(&x) {
                j += 1;
                let lead = m[1].to_string();
                RE_NUMBERED.replace(&x, format!("{lead}{j}. ")).to_string()
            } else {
                x
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// keep the first n points (or sentences)
fn cut_to(t: &str, n: usize) -> String {
    if !items_of(t).is_empty() {
        let mut i = 0;
        let kept = t.lines().filter(|x| !RE_ITEM.is_match(x) || {
            i += 1;
            i <= n
        });
        return renumber(kept.map(String::from).collect());
    }
    let mut left = n;
    t.lines()
        .filter_map(|x| {
            if x.trim().is_empty() || is_head(x) {
                return Some(x.to_string());
            }
            let q = quote_prefix(x);
            let ss = split_sentences(&x[q.len()..]);
            let keep: Vec<String> = ss.into_iter().take(left).collect();
            left -= keep.len();
            if keep.is_empty() {
                None
            } else {
                Some(format!("{q}{}", keep.join(" ")))
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn drop_matching(t: &str, re: &Regex) -> String {
    let lines: Vec<String> = t
        .lines()
        .filter(|x| !(RE_ITEM.is_match(x) && re.is_match(x)))
        .map(|x| {
            if RE_ITEM.is_match(x) || is_head(x) || x.trim().is_empty() {
                return x.to_string();
            }
            let q = quote_prefix(x);
            let kept: Vec<String> = split_sentences(&x[q.len()..]).into_iter().filter(|s| !re.is_match(s)).collect();
            format!("{q}{}", kept.join(" "))
        })
        .collect();
    renumber(lines)
}

pub fn apply_rules(text: &str, rules: &[&Rule]) -> String {
    let n0 = items_of(text).len();
    let mut t = text.to_string();
    for r in rules {
        match &r.kind {
            Kind::Avoid { term, re } => {
                t = if term.starts_with("hashtag") {
                    t.lines().map(|x| if is_head(x) { x.to_string() } else { RE_HASHTAG.replace_all(x, "").to_string() }).collect::<Vec<_>>().join("\n")
                } else {
                    drop_matching(&t, re)
                }
            }
            Kind::Len(n) | Kind::Count(n) => t = cut_to(&t, *n),
            Kind::Short if size_of(&t) > 3 => t = cut_to(&t, 3),
            Kind::Para if !items_of(&t).is_empty() => {
                let items: Vec<String> = items_of(&t).iter().map(|x| {
                    let s = RE_ITEM.replace(x, "").to_string();
                    if s.ends_with('.') { s } else { format!("{s}.") }
                }).collect();
                let rest: Vec<&str> = t.lines().filter(|x| !RE_ITEM.is_match(x)).collect();
                t = format!("{}\n{}", rest.join("\n"), items.join(" "));
            }
            Kind::Tone(tone) if tone == "Professional" || tone == "Neutral" => t = t.replace('!', "."),
            Kind::Tags if !body_of(&t).contains('#') => t = format!("{} #GoodMorning #Daily", t.trim_end()),
            Kind::Sources if !t.contains("— *") && !t.contains("Sources:") => t.push_str("\n*Sources: Reuters, The Verge, BBC Sport*"),
            _ => {}
        }
    }
    // keep the heading honest: "5 points" becomes "3 points"
    let n1 = items_of(&t).len();
    if n0 > 0 && n1 != n0 {
        t = RE_HEAD_COUNT.replace(&t, format!("${{1}}{n1}${{2}}")).to_string();
    }
    t
}

/// Each rule becomes one named check; learned and answered ones say where they came from.
pub fn check_rule(r: &Rule, t: &str) -> Check {
    let c = |ok: bool| Check::new(ok, r.name.clone(), Some(r.src.into()));
    let src = || Some(r.src.to_string());
    match &r.kind {
        // shown in the app's language: the window fills these in from its catalog
        Kind::Tone(tone) if r.name.starts_with("Tone: ") => Check::with(!(tone == "Professional" || tone == "Neutral") || !t.contains('!'), "Tone: {tone}", &[("tone", tone.clone())], src()),
        Kind::Lang => Check::with(true, "Written in {language}", &[("language", r.name.trim_start_matches("Written in ").to_string())], src()),
        Kind::Len(n) => c(size_of(t) <= *n),
        Kind::Count(n) => {
            let have = items_of(t).len();
            if have >= *n { c(true) } else { Check::new(false, format!("{} — found {have} of {n}", r.name), Some(r.src.into())) }
        }
        Kind::Short => c(size_of(t) <= 3),
        Kind::Para => c(items_of(t).is_empty()),
        Kind::Avoid { re, .. } => c(!re.is_match(&body_of(t))),
        Kind::Tags => c(body_of(t).contains('#')),
        Kind::Tone(tone) => c(!(tone == "Professional" || tone == "Neutral") || !t.contains('!')),
        Kind::Sources => c(t.contains("— *") || t.contains("Sources:")),
        // "said", "lang", "trusted", plain notes: followed, shown so you can see what it took into account
        _ => c(true),
    }
}

// ───────────────────────── what an agent makes (stub until a model runs) ─────────────────────────

static RE_KIND: LazyLock<[(Regex, &'static str); 4]> = LazyLock::new(|| {
    [
        (Regex::new(r"research|look up").unwrap(), "research"),
        (Regex::new(r"summar|brief").unwrap(), "summary"),
        (Regex::new(r"publish|post|social").unwrap(), "post"),
        (Regex::new(r"monitor|watch").unwrap(), "monitor"),
    ]
});

pub fn kind_of(a: &Agent) -> &'static str {
    if a.owner {
        return "assistant";
    }
    let t = format!("{} {}", a.name, a.role).to_lowercase();
    for (re, k) in RE_KIND.iter() {
        if re.is_match(&t) {
            return k;
        }
    }
    if Regex::new(r"data|chart|spreadsheet").unwrap().is_match(&t) {
        return "data";
    }
    "other"
}

pub fn base_text(kind: &str, name: &str) -> String {
    match kind {
        "research" => "**5 sources found for today's brief**\n- Interest rates stay the same — *News site*\n- New phone launch draws long queues — *Tech site*\n- Weather: sunny, 29°C — *Weather service*\n- Home-robot startup raises $20M — *Business site*\n- Football: home team wins 2–1 — *Sports site*".into(),
        "summary" => "**Morning brief — 5 points**\n1. Interest rates stay the same this month.\n2. The new phone is selling fast.\n3. Sunny day ahead, 29°C.\n4. A home-robot startup raised $20M.\n5. Your team won 2–1 last night.".into(),
        "post" => "**Draft post for #daily**\n> Autumn is here! Our new seasonal coffee blend is in store this week — come by for a free taste. #AutumnBlend #CoffeeLovers".into(),
        "monitor" => "**2 pages changed**\n- Competitor pricing page — the Pro plan is now $15\n- Competitor blog — new post: “Autumn sale”".into(),
        "data" => "**Sales summary**\n- Up 12% on last month\n- Best seller: coffee beans (340 bags)\n- Quietest day: Tuesday".into(),
        _ => format!("**Result from {name}**\nHere is what I made from the input. Check it before it's passed on."),
    }
}

/// The sandbox result: text shaped by the rules, and the named checks.
/// `slip_roll` in 0..1: below 0.2 the agent "forgets" one learned rule, so the checks have something to catch.
pub fn make_result(w: &World, a: &Agent, base: String, slip_roll: f64, slip_pick: usize) -> SbResult {
    let rules = rules_for(a, w.about(), &crate::model::result_language(w));
    let learned: Vec<&Rule> = rules.iter().filter(|r| r.src == "learned" && !matches!(r.kind, Kind::Note)).collect();
    let slip = if !learned.is_empty() && !a.just_learned && slip_roll < 0.2 { Some(learned[slip_pick % learned.len()].name.clone()) } else { None };
    let applied: Vec<&Rule> = rules.iter().filter(|r| Some(&r.name) != slip.as_ref()).collect();
    let text = apply_rules(&base, &applied);
    let sources = text.matches("— *").count();
    let personal = Regex::new(r"@\w|\d{3}[- ]\d{4}").unwrap();
    let mut checks = vec![
        Check::new(!text.trim().is_empty(), "The result is not empty", None),
        Check::new(!personal.is_match(&text), "No personal details (email addresses, phone numbers)", None),
    ];
    if sources > 0 && !rules.iter().any(|r| matches!(r.kind, Kind::Trusted)) {
        checks.push(Check::with(false, "Mentions {n} outside sources — check they're right", &[("n", sources.to_string())], None));
    }
    checks.extend(rules.iter().map(|r| check_rule(r, &text)));
    // what it would do outside KOY is added by `runtime::finish_with`, which reads the proposals in the text
    SbResult { text, checks, effects: vec![], dry: a.dry, why: None }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::seed;

    #[test]
    fn results_and_checks_follow_the_apps_language_unless_about_me_names_another() {
        use crate::model::{app_locale, result_language};
        let mut w = seed::new_world();
        assert_eq!((app_locale(&w).as_str(), result_language(&w).as_str()), ("en", "English"));
        // automatic: what the window shows; a chosen language wins over it
        w.settings.ui_locale = "vi-VN".into();
        assert_eq!((app_locale(&w).as_str(), result_language(&w).as_str()), ("vi", "Tiếng Việt"));
        w.settings.language = "fr".into();
        assert_eq!(result_language(&w), "Français");
        w.settings.language = "vi".into();
        // the check is a catalog entry the window fills in, and the model is told in English which language to use
        let o = w.workspace.pages.iter_mut().flat_map(|p| p.agents.iter_mut()).find(|a| a.owner).unwrap();
        o.about.get_or_insert_with(seed::about);
        let a = seed::agent("a1", "Recap", "Summarize this discussion", &[], 0.0, 0.0);
        let r = make_result(&w, &a, "x".into(), 1.0, 0);
        let lang = r.checks.iter().find(|c| c.key.as_deref() == Some("Written in {language}")).expect("language check");
        assert_eq!((lang.text.as_str(), lang.vars["language"].as_str()), ("Written in Tiếng Việt", "Tiếng Việt"));
        assert!(r.checks.iter().any(|c| c.text == "The result is not empty" && c.key.is_none()));
        assert_eq!(crate::model::english_name("Tiếng Việt"), "Vietnamese");
        // About me set to another language: results use it
        let o = w.workspace.pages.iter_mut().flat_map(|p| p.agents.iter_mut()).find(|a| a.owner).unwrap();
        o.about.get_or_insert_with(seed::about).language = "日本語".into();
        assert_eq!(result_language(&w), "日本語");
    }

    #[test]
    fn notes_become_plain_preferences() {
        let pieces = note_pieces("Make it shorter and more professional. Never mention the weather");
        let prefs: Vec<String> = pieces.iter().map(|p| pref_text(p)).collect();
        assert_eq!(prefs, vec!["Keep it short", "Use a professional tone", "Never mention weather"]);
        assert_eq!(pref_text("no more than three bullet points"), "Keep it to 3 points");
        assert_eq!(pref_text("no hashtags please"), "No hashtags");
        assert_eq!(pref_text("I don't like it"), "I don't like it");
        assert!(note_pieces("thanks, looks good").is_empty());
    }

    #[test]
    fn edits_teach_length_and_avoided_topics() {
        let before = base_text("summary", "Summarizer");
        let after = "**Morning brief — 2 points**\n1. Interest rates stay the same this month.\n2. The new phone is selling fast.";
        assert_eq!(learn_from_edit(&before, after), vec!["Keep it to 2 points"]);
        let monitor = base_text("monitor", "Web Monitor");
        let edited = "**2 pages changed**\n- Competitor pricing page — updated\n- Competitor blog — new post: “Autumn sale”";
        assert_eq!(learn_from_edit(&monitor, edited), vec!["Never mention prices"]);
    }

    #[test]
    fn a_newer_lesson_replaces_the_older_one() {
        let mut a = seed::agent("s", "Summarizer", seed::template("summarizer").role, &[], 0.0, 0.0);
        assert_eq!(learn(&mut a, &["keep it to 3 points".into()], "redo"), vec!["Keep it to 3 points"]);
        assert_eq!(learn(&mut a, &["only two points".into()], "edit"), vec!["Keep it to 2 points"]);
        assert_eq!(a.prefs.len(), 1);
        assert_eq!(a.expect.get("len").and_then(|v| v.as_str()), Some("2 points"));
        assert!(learn(&mut a, &["Keep it to 2 points".into()], "you").is_empty());
    }

    #[test]
    fn tidying_lets_unconfirmed_old_lessons_fade_and_caps_the_list() {
        let mut a = seed::agent("s", "Summarizer", seed::template("summarizer").role, &[], 0.0, 0.0);
        let now = 1_000 * 86_400_000;
        let old = now - 100 * 86_400_000;
        let p = |text: &str, from: &str, at: i64, kept: u32| Pref { id: uid("pref"), text: text.into(), from: from.into(), at, kept };
        a.prefs = vec![p("Old, never confirmed", "redo", old, 0), p("Old but approved since", "edit", old, 2), p("Old, yours", "you", old, 0), p("New", "redo", now, 0)];
        assert_eq!(tidy(&mut a, now), vec!["Old, never confirmed"]);
        assert_eq!(a.prefs.len(), 3);

        a.prefs = (0..15).map(|i| p(&format!("Rule {i}"), if i == 0 { "you" } else { "redo" }, now - i, (i % 3) as u32)).collect();
        let gone = tidy(&mut a, now);
        assert_eq!((gone.len(), a.prefs.len()), (3, MAX_PREFS));
        assert!(a.prefs.iter().any(|p| p.from == "you"), "what you wrote yourself stays");
        assert!(a.prefs.iter().filter(|p| p.kept == 0).count() < 5, "the least confirmed go first");
    }

    #[test]
    fn results_follow_the_rules_and_checks_say_so() {
        let w = seed::new_world();
        let mut a = seed::agent("s", "Summarizer", seed::template("summarizer").role, &[], 0.0, 0.0);
        learn(&mut a, &["Keep it to 3 points".into(), "Never mention prices".into()], "redo");
        a.just_learned = false;
        let r = make_result(&w, &a, base_text("summary", "Summarizer"), 0.9, 0);
        assert!(r.text.starts_with("**Morning brief — 3 points**"), "{}", r.text);
        assert!(!r.text.contains("$20M"));
        assert!(r.checks.iter().all(|c| c.ok), "{:?}", r.checks);
        assert!(r.checks.iter().any(|c| c.text == "Keep it to 3 points" && c.src.as_deref() == Some("learned")));
        // a slip: one learned rule ignored, and its check catches it
        let slipped = make_result(&w, &a, base_text("summary", "Summarizer"), 0.1, 0);
        assert!(slipped.checks.iter().any(|c| !c.ok));
    }

    #[test]
    fn hashtags_in_the_heading_are_left_alone() {
        let a = {
            let mut a = seed::agent("w", "Post Writer", seed::template("writer").role, &[], 0.0, 0.0);
            a.prefs.push(Pref { id: "p".into(), text: "No hashtags".into(), from: "redo".into(), at: 0, kept: 0 });
            a
        };
        let w = seed::new_world();
        let r = make_result(&w, &a, base_text("post", "x"), 0.9, 0);
        assert!(r.text.starts_with("**Draft post for #daily**"));
        assert!(!r.text.contains("#Autumn"));
    }
}
