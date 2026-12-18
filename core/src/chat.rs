//! The chat: plain words, no commands. One conversation with the Assistant (acts on the map), and one per agent (what you
//! say becomes that agent's requirements). Replies are rule-based; what the rules don't understand can go to a model
//! (`assistant_prompt`), which may only offer steps. Nothing it offers happens until you say OK (`plan_from`, `go_ahead`).

use crate::model::*;
use crate::{assistant, questions, runtime, seed};
use regex::Regex;

pub struct Reply {
    pub text: String,
    pub actions: Vec<ChatAction>,
    pub out: Vec<runtime::Out>,
}

fn reply(text: impl Into<String>) -> Reply {
    Reply { text: text.into(), actions: vec![], out: vec![] }
}

fn say(label: &str, text: &str) -> ChatAction {
    ChatAction { label: label.into(), say: Some(text.into()), intent: None, id: None }
}

fn intent(label: &str, intent: &str, id: &str) -> ChatAction {
    ChatAction { label: label.into(), say: None, intent: Some(intent.into()), id: Some(id.into()) }
}

fn re(p: &str) -> Regex {
    Regex::new(p).unwrap()
}

/// the agent named in the text (longest name first, so "Post Writer" beats "Writer")
pub fn named(w: &World, text: &str) -> Option<String> {
    let t = format!(" {} ", text.to_lowercase());
    let mut v: Vec<&Agent> = w.agents().filter(|a| !a.owner).collect();
    v.sort_by_key(|a| std::cmp::Reverse(a.name.len()));
    v.into_iter().find(|a| t.contains(&a.name.to_lowercase())).map(|a| a.id.clone())
}

/// The clock times in a sentence: "at 9am", "7:30", "at 9 every day" (a bare number only right after "at", at the end
/// or before a schedule word, so "at 5 sites" isn't a time). Evening schedules read 7:30 as 19:30.
fn times_in(l: &str) -> Vec<(u32, u32)> {
    let l = re(r"https?://\S+").replace_all(l, " ");
    let evening = re(r"every evening|each evening|at night").is_match(&l);
    re(r"\b(\d{1,2})(?::(\d{2}))?\s*(am|pm)\b|\b(\d{1,2}):(\d{2})\b|\bat\s+(\d{1,2})(?:\s*o'?clock)?(?:\s+(?:every|each|on|daily|weekdays?)\b|\s*[,.;!?]?\s*$)")
        .captures_iter(&l)
        .filter_map(|c| {
            let num = |i: usize| c.get(i).and_then(|m| m.as_str().parse::<u32>().ok());
            let (h, m) = if let Some(h) = num(1) {
                if !(1..=12).contains(&h) {
                    return None;
                }
                let pm = &c[3] == "pm";
                (h % 12 + if pm { 12 } else { 0 }, num(2).unwrap_or(0))
            } else {
                let (h, m) = (num(4).or(num(6))?, num(5).unwrap_or(0));
                (if evening && h < 12 { h + 12 } else { h }, m)
            };
            (h < 24 && m < 60).then_some((h, m))
        })
        .collect()
}

pub fn schedule_from(l: &str) -> Option<Trigger> {
    let times = times_in(l);
    let at = |usual: &str| times.first().map(|(h, m)| format!("{h}:{m:02}")).unwrap_or_else(|| usual.into());
    const DAYS: &str = "monday|tuesday|wednesday|thursday|friday|saturday|sunday";
    Some(if re(r"every 2 min").is_match(l) {
        Trigger::schedule("Every 2 minutes (demo)")
    } else if re(r"every 5 min|every five min").is_match(l) {
        Trigger::schedule("Every 5 minutes")
    } else if re(r"twice a day|morning and evening").is_match(l) {
        match times[..] {
            [(h1, m1), (h2, m2), ..] => Trigger::schedule(&format!("Twice a day at {h1}:{m1:02} and {h2}:{m2:02}")),
            _ => Trigger::schedule("Twice a day at 8:00 and 20:00"),
        }
    } else if re(r"every 15 min|quarter of an hour").is_match(l) {
        Trigger::schedule("Every 15 minutes")
    } else if re(r"every hour|hourly").is_match(l) {
        Trigger::schedule("Every hour")
    } else if re(r"weekdays?").is_match(l) {
        Trigger::schedule(&format!("Weekdays at {}", at("8:00")))
    } else if let Some(d) = re(&format!(r"(?:every|each|on)\s+({DAYS})")).captures(l) {
        Trigger::schedule(&format!("Every {} at {}", cap(&d[1]), at("9:00")))
    } else if re(r"every evening|each evening|at night").is_match(l) {
        Trigger::schedule(&format!("Every evening at {}", at("18:00")))
    } else if re(r"every morning|each morning").is_match(l) {
        Trigger::schedule(&format!("Every morning at {}", at("8:00")))
    } else if re(r"every day|daily").is_match(l) {
        match times.first() {
            Some(_) => Trigger::schedule(&format!("Every day at {}", at(""))),
            None => Trigger::schedule("Every morning at 8:00"),
        }
    } else if !times.is_empty() && re(r"\b(run|runs|start|go)\b.*\bat\b").is_match(l) {
        Trigger::schedule(&format!("Every day at {}", at("")))
    } else if re(r"when a (new )?file|file arrives").is_match(l) {
        Trigger { kind: "file".into(), value: Some("Documents › Inbox".into()), ..Default::default() }
    } else if re(r"only when i click|manually").is_match(l) {
        Trigger::manual()
    } else {
        return None;
    })
}

/// A sentence without the names of agents and workflows: "Daily Brief" doesn't mean "daily".
fn without_names(w: &World, l: &str) -> String {
    let mut names: Vec<String> = w.agents().map(|a| a.name.to_lowercase()).chain(w.workflows().map(|f| f.name.to_lowercase())).collect();
    names.sort_by_key(|n| std::cmp::Reverse(n.len()));
    names.iter().filter(|n| !n.is_empty()).fold(l.to_string(), |t, n| t.replace(n, " "))
}

/// What to add when someone asked for a time this schedule won't run at: never confirm a different time in silence.
fn time_note(l: &str, s: &Trigger) -> String {
    let asked = times_in(l);
    let (_, have) = s.value.as_deref().map(clock_of).unwrap_or_default();
    let missed: Vec<String> = asked.iter().filter(|t| !have.contains(t)).map(|(h, m)| format!("{h}:{m:02}")).collect();
    if missed.is_empty() {
        String::new()
    } else {
        format!(" It doesn't run at {} on this schedule — tell me if you'd like a different one.", missed.join(" or "))
    }
}

/// Apps people name that KOY doesn't connect to (yet): said plainly instead of pretending.
const NOT_CONNECTED: &[(&str, &str)] = &[
    ("Slack", r"slack"), ("Notion", r"notion"), ("WhatsApp", r"whats ?app"), ("Facebook", r"facebook"), ("Instagram", r"instagram"), ("Threads", r"\bthreads\b"),
];

/// The apps a sentence names: the built-in Browser, and the connectors by their names.
fn apps_from(w: &World, l: &str) -> Vec<String> {
    let mut v = vec![];
    if re(r"\bweb\b|website|internet|online|news|feed").is_match(l) {
        v.push("browser".to_string());
    }
    v.extend(w.connectors.iter().filter(|c| re(&format!(r"\b{}\b", regex::escape(&c.name().to_lowercase()))).is_match(l)).map(|c| c.id().to_string()));
    v
}

fn not_connected(w: &World, l: &str) -> Vec<&'static str> {
    NOT_CONNECTED.iter().filter(|(n, p)| re(p).is_match(l) && !w.connectors.iter().any(|c| c.name().eq_ignore_ascii_case(n))).map(|(n, _)| *n).collect()
}

fn guess_template(l: &str) -> &'static str {
    let pick = [
        (r"research|look up|find out", "researcher"), (r"summar|brief|digest", "summarizer"),
        (r"post|tweet|write", "writer"), (r"monitor|watch|track", "monitor"), (r"data|chart|spreadsheet|sales", "analyst"),
    ];
    pick.iter().find(|(p, _)| re(p).is_match(l)).map(|(_, k)| *k).unwrap_or("blank")
}

fn cap(s: &str) -> String {
    let mut c = s.chars();
    c.next().map(|f| f.to_uppercase().collect::<String>() + c.as_str()).unwrap_or_default()
}

/// The Assistant's conversation: acts on the map, explains what's going on.
/// What the Assistant's rules say when they don't understand; a model can answer instead.
/// A reply that is an error note (the chat shows it as one): no model could answer. Never part of the conversation.
pub const ERROR_ROLE: &str = "error";
/// Its words in the chat history; the app shows them in the app language.
pub const NO_ANSWER: &str = "No answer came back this time.";

pub const NOT_SURE: &str = "I'm not sure what to do with that yet. Try things like:\n- *“create an agent that watches competitor prices every hour”*\n- *“make Publisher run on weekdays”*\n- *“what went wrong?”*\n- *“plan my day”*";

/// The Assistant on a model: the system prompt + conversation for what its rules didn't understand.
/// Only names, settings and statuses of the map go in — never results, keys or screen time.
pub fn assistant_prompt(w: &World, text: &str) -> (String, String) {
    let me = w.about().cloned().unwrap_or_else(seed::about);
    let agents: Vec<String> = w.agents().filter(|a| !a.owner).map(|a| format!("- {} ({:?}, runs: {}): {}", a.name, a.status, a.schedule.label(), a.role.chars().take(160).collect::<String>())).collect();
    let flows: Vec<String> = w.workflows().map(|f| format!("- {} ({} agents)", f.name, f.agents.len())).collect();
    let system = format!(
        "You are the Assistant in KOY Agents, the desktop app where {name} builds agents, workflows and automations on a map. \
         Answer {name} directly and briefly, in Markdown, in {lang}. Tone: {tone}. Culture: {culture}. What matters most to them: {prio}. Important people: {people}.\n\n\
         KOY does the work for {name} once they say OK — never ask them to type or copy a command. When something should be \
         done, say briefly what you'll do, then put each step on its own line starting with \"DO: \" followed by the exact \
         words the app understands: “update <agent>: <what it should also do>”, “create an agent that … every …”, \
         “create a workflow called …”, “add <agent> to the <workflow> workflow”, “make <agent> run every …”, “run/test/pause <agent>”, “approve/reject <agent>”, \
         “remind me …”. Prefer updating an agent {name} already has (see AGENTS: what each one does) over creating a new \
         one — only create an agent when none of them fits the job. To refer to the agent an earlier step creates, write \
         <new agent> (e.g. \"DO: run <new agent>\"). Write the DO lines in English, whatever language you answer in. Don't add \
         “reply OK” yourself — KOY asks. If nothing needs doing, write no DO lines.\n\nAGENTS\n{agents}\n\nWORKFLOWS\n{flows}",
        name = w.user.name.split_whitespace().next().unwrap_or("the owner"),
        tone = me.tone, culture = me.culture,
        lang = crate::model::english_name(&crate::model::result_language(w)),
        prio = if me.priorities.is_empty() { "—".into() } else { me.priorities.join(", ") },
        people = if me.people.is_empty() { "—".into() } else { me.people.join(", ") },
        agents = if agents.is_empty() { "(none yet)".into() } else { agents.join("\n") },
        flows = if flows.is_empty() { "(none yet)".into() } else { flows.join("\n") },
    );
    // the last few turns, so follow-ups make sense (the new message is already the last one)
    let mut turns: Vec<String> = w.chat.iter().rev().filter(|m| m.role != ERROR_ROLE).take(10).map(|m| format!("{}: {}", if m.role == "user" { "User" } else { "Assistant" }, m.text)).collect();
    turns.reverse();
    let user = if turns.is_empty() { text.to_string() } else { turns.join("\n\n") };
    (system, user)
}

/// "ok", "yes, go ahead", "được", "ok làm đi"… — a short answer that only says yes.
pub fn is_yes(l: &str) -> bool {
    l.chars().count() <= 40
        && re(r"^(?:(?:ok\w*|yes|yep|yeah|yup|sure|go|ahead|do|it|please|pls|now|let'?s|y|làm|đi|được|rồi|đồng|ý|có|ừ|ừm|vâng|dạ|oke|okie|thanks|thank|you|cảm|ơn|nhé|nha|tiếp|tục)[\s,.!]*)+$").is_match(l)
        && re(r"\b(ok\w*|yes|yep|yeah|yup|sure|go|do it|y|oke|okie)\b|làm|được|đồng ý|có|ừ|vâng|dạ|tiếp tục").is_match(l)
}

/// "no", "cancel", "thôi", "không"… — a short answer that says no.
pub fn is_no(l: &str) -> bool {
    l.chars().count() <= 30 && re(r"^(?:no|nope|nah|cancel|stop|don'?t|never ?mind|không|thôi|hủy|huỷ|đừng)\b").is_match(l)
}

/// Split the Assistant's answer into what it says and the steps it offers ("DO: …" lines). The steps are kept for
/// your OK; the answer shows them as a numbered list and asks.
pub fn plan_from(answer: &str) -> (String, Vec<String>) {
    let mut said = vec![];
    let mut steps = vec![];
    for line in answer.lines() {
        let t = line.trim().trim_start_matches(['-', '*', '>', ' ']).trim_start_matches('`');
        match t.strip_prefix("DO:").or_else(|| t.strip_prefix("Do:")).or_else(|| t.strip_prefix("do:")) {
            Some(step) => {
                let step = step.trim().trim_matches(['`', '“', '”', '"']).trim();
                if !step.is_empty() {
                    steps.push(step.to_string());
                }
            }
            None => said.push(line),
        }
    }
    let said = said.join("\n").trim().to_string();
    if steps.is_empty() {
        return (said, steps);
    }
    let list = steps.iter().enumerate().map(|(i, s)| format!("{}. {}", i + 1, s.replace("<new agent>", "the new agent"))).collect::<Vec<_>>().join("\n");
    (format!("{said}\n\n**I'll do this:**\n{list}\n\nReply **OK** and I'll go ahead — or tell me what to change."), steps)
}

/// The owner said OK: carry out the plan, step by step, as if each step had been typed. `<new agent>` (or any
/// `<…>` placeholder) is the agent an earlier step created.
pub fn go_ahead(w: &mut World) -> Reply {
    let steps = std::mem::take(&mut w.chat_plan);
    let mut said = vec![];
    let mut out = vec![];
    let mut actions = vec![];
    let mut created: Option<(String, String)> = None;
    for step in steps {
        let before: Vec<String> = w.agents().map(|a| a.id.clone()).collect();
        let run_new = re(r"(?i)^(run|start|test|try)\s+<[^>]*>\s*$").captures(&step).map(|m| m[1].to_lowercase());
        let r = match (run_new, &created) {
            // the agent the plan just made — by id, so a common name like "New Agent" can't pick the wrong one
            (Some(verb), Some((id, name))) => {
                let dry = verb == "test" || verb == "try";
                Reply { text: format!("{} **{name}**{}.", if dry { "Testing" } else { "Started" }, if dry { " in the sandbox — nothing will be sent" } else { "" }), actions: vec![], out: vec![runtime::Out::Start { id: id.clone(), dry, wf: None }] }
            }
            // a step a model planned as a tool call
            _ if step.starts_with(TOOL_STEP) => do_tool(w, &step),
            _ => {
                let typed = match &created {
                    Some((_, name)) => re(r"<[^>]*>").replace_all(&step, name.as_str()).to_string(),
                    None => step.clone(),
                };
                respond(w, &typed)
            }
        };
        if let Some(a) = w.agents().find(|a| !before.contains(&a.id)) {
            created = Some((a.id.clone(), a.name.clone()));
        }
        if r.text == NOT_SURE {
            said.push(format!("I couldn't do “{step}” — ask me again in other words."));
            continue;
        }
        said.push(r.text);
        out.extend(r.out);
        if !r.actions.is_empty() {
            actions = r.actions;
        }
    }
    Reply { text: said.join("\n\n"), actions, out }
}

pub fn respond(w: &mut World, text: &str) -> Reply {
    let l = text.trim().to_lowercase();
    if w.chat_plan.is_empty() && (is_yes(&l) || is_no(&l)) {
        return reply("There's no plan waiting. Tell me what you'd like to do.");
    }
    // the Assistant offered a plan: OK carries it out, no drops it, anything else moves on to the new message
    if !w.chat_plan.is_empty() {
        if is_yes(&l) {
            return go_ahead(w);
        }
        w.chat_plan.clear();
        if is_no(&l) {
            return reply("OK — I didn't change anything.");
        }
    }
    // teach an agent you have: "update Inbox Watch: also move mail from notifications@github.com to Junk" — its skill
    // grows (the same as saying it in the agent's own chat), no new agent
    if let Some(m) = re(r"(?is)^(?:update|tell|teach|change)\s+(.+?)\s*:\s*(.+)$").captures(text.trim()) {
        if let Some(id) = named(w, &m[1]) {
            let mut r = respond_agent(w, &id, m[2].trim());
            let name = w.agent(&id).map(|a| a.name.clone()).unwrap_or_default();
            r.text = format!("Updated **{name}**. {}", r.text);
            return r;
        }
        return reply(format!("I don't have an agent called “{}” — say *what agents do I have?* to see them.", m[1].trim()));
    }
    // "add Sales Recap to the Daily Brief workflow"
    if let Some(m) = re(r"(?i)^(?:please\s+)?(?:add|put|move|include)\s+(.+?)\s+(?:in|into|to|on)\s+(?:the\s+|my\s+)?(.+?)\s+(?:workflow|routine)[.!]?$").captures(text.trim()) {
        let Some(id) = named(w, &m[1]) else {
            return reply(format!("I don't have an agent called “{}” — say *what agents do I have?* to see them.", m[1].trim()));
        };
        let wanted = m[2].trim().to_lowercase();
        let Some(wf) = w.workflows().find(|f| f.name.to_lowercase() == wanted).map(|f| f.id.clone()) else {
            return reply(format!("I don't have a workflow called “{}”. Say *create a workflow called {}* first.", m[2].trim(), m[2].trim()));
        };
        return match crate::workflows::join(w, &id, &wf) {
            Ok(()) => {
                let name = w.agent(&id).map(|a| a.name.clone()).unwrap_or_default();
                let flow = w.workflow(&wf).map(|f| f.name.clone()).unwrap_or_default();
                reply(format!("Added **{name}** to the workflow **{flow}**. Its schedule hasn't changed."))
            }
            Err(e) => reply(e),
        };
    }
    if re(r"^(hi|hello|hey|xin chào|chào)\b").is_match(&l) {
        let first = w.user.name.split_whitespace().next().unwrap_or("there").to_string();
        return reply(format!("Hi {first}! Tell me what you'd like your agents to do — for example *“create an agent that sorts my inbox every morning”* or *“what's running?”*"));
    }
    if re(r"plan my day|daily plan|my day today").is_match(&l) {
        return Reply { text: assistant::daily_plan(w), actions: vec![intent("Open the Assistant", "open_dock", "")], out: vec![] };
    }
    if re(r"about me|my (priorities|profile)|important people").is_match(&l) {
        let me = w.about().cloned().unwrap_or_else(seed::about);
        return reply(format!(
            "Here's what I know about you — every agent uses it:\n- **Matters most:** {}\n- **Important people:** {}\n- **Tone:** {} · **Language:** {} · **Culture:** {}",
            if me.priorities.is_empty() { "—".into() } else { me.priorities.join(", ") },
            if me.people.is_empty() { "—".into() } else { me.people.join(", ") },
            me.tone, me.language, me.culture
        ));
    }
    if let Some(m) = re(r"(?i)ideas? for (.+?)(?: for (.+?))?[?.]?$").captures(text) {
        let what = m[1].trim().to_string();
        let who = m.get(2).map(|x| re(r"\s*\(.*\)$").replace(x.as_str(), "").trim().to_string()).unwrap_or_default();
        return Reply {
            text: format!(
                "A few ideas for {what}{}:\n- Flowers and a short handwritten card — order a day ahead\n- Book dinner somewhere {} love{} (I'll keep it out of your quiet hours)\n- A small gift linked to something {} mentioned recently\n- Take the afternoon off together, if work allows",
                if who.is_empty() { String::new() } else { format!(" for **{who}**") },
                if who.is_empty() { "they" } else { &who }, if who.is_empty() { "" } else { "s" }, if who.is_empty() { "they" } else { &who }
            ),
            actions: vec![say("Remind me the day before", &format!("Remind me the day before {what}"))],
            out: vec![],
        };
    }
    if l.starts_with("remind me") {
        let owner = w.owner().map(|o| o.id.clone());
        w.log("ok", owner.as_deref(), format!("Reminder set: {}", text.trim()), None);
        return reply("Done — I'll remind you.");
    }
    if re(r"(why|what).*(fail|error|wrong|broke|stopp)|problems?\b").is_match(&l) {
        let bad: Vec<String> = w.agents().filter(|a| a.status == Status::Error).map(|a| format!("- **{}**: {}", a.name, a.error.clone().unwrap_or_default())).collect();
        return reply(if bad.is_empty() { "Nothing is broken right now.".into() } else { format!("Here's what went wrong:\n{}\n\nPress *Retry* on the card once it's fixed.", bad.join("\n")) });
    }
    if re(r"(check|review).*(results?|sandbox)|waiting for me").is_match(&l) {
        let rev: Vec<(String, String)> = w.agents().filter(|a| a.status == Status::Review).map(|a| (a.id.clone(), a.name.clone())).collect();
        if rev.is_empty() {
            return reply("No results are waiting for a check.");
        }
        return Reply {
            text: format!("These results are waiting for your check:\n{}", rev.iter().map(|(_, n)| format!("- {n}")).collect::<Vec<_>>().join("\n")),
            actions: rev.iter().map(|(id, n)| intent(&format!("Check {n}"), "open_sandbox", id)).collect(),
            out: vec![],
        };
    }
    if re(r"status|running|happening|overview|going on|how are (things|my agents)").is_match(&l) {
        let c = |s: Status| w.agents().filter(|a| a.status == s).count();
        let running: Vec<String> = w.agents().filter(|a| a.status == Status::Running).map(|a| a.name.clone()).collect();
        return reply(format!(
            "**{} agents · {} workflows** — {} running, {} to check, {} waiting for you, {} with an error.{}",
            w.counted_agents(), w.workflows().count(), c(Status::Running), c(Status::Review), c(Status::Waiting), c(Status::Error),
            if running.is_empty() { String::new() } else { format!("\n\nRunning now: {}", running.join(", ")) }
        ));
    }
    if let Some(m) = re(r"^(approve|accept|ok|reject|decline)\s+(.+)").captures(&l) {
        let Some(id) = named(w, &m[2]).filter(|id| w.agent(id).is_some_and(|a| a.status == Status::Waiting)) else { return reply("Nothing like that is waiting for you.") };
        let ok = !m[1].starts_with("rej") && !m[1].starts_with("dec");
        let name = w.agent(&id).unwrap().name.clone();
        let out = runtime::approve(w, &id, ok);
        return Reply { text: format!("{} — {name}.", if ok { "Approved" } else { "Rejected" }), actions: vec![], out };
    }
    // create a workflow
    if re(r"(create|make|build|new|set ?up)").is_match(&l) && re(r"workflow|routine").is_match(&l) {
        let name = re(r#"(?i)(?:called|named)\s+["“]?([^"”,]+)"#).captures(text).map(|m| cap(m[1].trim())).unwrap_or_else(|| "New workflow".into());
        make_workflow(w, &name);
        return reply(format!("Created the workflow **{name}**. Drag agents into its frame, or open an agent's card and pick it under *Workflow*."));
    }
    // create an agent
    // "run New Agent", "test Sales Helper": an agent you have, whose name happens to hold one of the words below — never
    // a request for another one
    let about_one_i_have = re(r"^(?:please\s+)?(?:run|test|start|try|stop|open|check)\b").is_match(&l) && named(w, &l).is_some();
    if !about_one_i_have && re(r"(create|make|add|new|build|set ?up|i need)").is_match(&l) && re(r"(agent|assistant|bot|helper)").is_match(&l) {
        let tk = guess_template(&l);
        let t = seed::template(tk);
        let name = re(r#"(?i)(?:called|named)\s+["“]?(.+?)(?:["”,.]|\s+(?:that|which|who|to|every|each|on|in|for|and)\b|$)"#).captures(text).map(|m| cap(m[1].trim()));
        let what = re(r"(?i)\b(?:that|which|who)\s+(.+)$").captures(text).map(|m| re(r"(?i)\s*(every|each|on weekdays|when a file).*$").replace(&m[1], "").trim().to_string());
        let id = uid(&t.name.to_lowercase().replace(' ', "-"));
        let y = w.workspace.pages.iter().find(|p| p.id == w.workspace.page).map(|p| p.agents.iter().filter(|a| !a.owner).map(|a| a.y).fold(0.0, f64::max) + 160.0).unwrap_or(90.0);
        let skill = t.role.to_string();
        let mut a = seed::agent(&id, name.as_deref().unwrap_or(t.name), &skill, t.apps, 60.0, y);
        if let Some(what) = what.filter(|s| !s.is_empty()) {
            a.role = if tk == "blank" { format!("{}.", cap(&what)) } else { format!("{}. {skill}", cap(&what)) };
            for p in apps_from(w, &what.to_lowercase()) {
                a.apps.entry(p).or_insert(0);
            }
        }
        a.model = w.settings.default_model.clone();
        let when = without_names(w, &name.as_deref().map(|n| l.replace(&n.to_lowercase(), " ")).unwrap_or_else(|| l.clone()));
        let mut note = String::new();
        if let Some(s) = schedule_from(&when) {
            note = time_note(&when, &s);
            a.schedule = s;
        }
        questions::infer_from_skill(&mut a);
        let summary = format!(
            "Created **{}**.\n- **Does:** {}\n- **Runs:** {}{note}\n- **Uses:** {}\n- Its results wait in the **sandbox** for your check first.",
            a.name, a.role, a.schedule.label(),
            if a.apps.is_empty() { "no apps yet".into() } else { a.apps.keys().filter_map(|p| w.app(p).map(|x| x.name.clone())).collect::<Vec<_>>().join(", ") }
        );
        w.log("info", Some(&id), format!("Agent {} created from the chat", a.name), None);
        w.current_page_mut().agents.push(a);
        let test = format!("test {}", w.agent(&id).map(|a| a.name.clone()).unwrap_or_default());
        return Reply { text: summary, actions: vec![say("Test it in the sandbox", &test), intent("Open its card", "open_agent", &id)], out: vec![] };
    }
    // schedules: "make Web Monitor run every hour"
    let when = without_names(w, &l);
    if let (Some(s), Some(id)) = (schedule_from(&when), named(w, &l)) {
        if re(r"\b(run|runs|start|check|go|make|have|set|schedule)\b").is_match(&when) {
            let note = time_note(&when, &s);
            let a = w.agent_mut(&id).unwrap();
            a.schedule = s.clone();
            let name = a.name.clone();
            w.log("info", Some(&id), format!("{name} runs: {}", s.label()), None);
            return reply(format!("**{name}** now runs: **{}**.{note}", s.label()));
        }
    }
    if let Some(m) = re(r"^(run|start|test|try|pause|stop)\s+(.+)$").captures(&l) {
        if let Some(id) = named(w, &m[2]) {
            let name = w.agent(&id).unwrap().name.clone();
            return match &m[1] {
                "pause" | "stop" => {
                    runtime::pause(w, &id);
                    reply(format!("Paused {name}."))
                }
                verb => {
                    let dry = verb == "test" || verb == "try";
                    Reply { text: format!("{} {name}{}.", if dry { "Testing" } else { "Started" }, if dry { " in the sandbox — nothing will be sent" } else { "" }), actions: vec![], out: vec![runtime::Out::Start { id, dry, wf: None }] }
                }
            };
        }
        let wf = w.workflows().find(|f| m[2].contains(&f.name.to_lowercase())).map(|f| f.id.clone());
        if let Some(wf) = wf {
            return match runtime::run_workflow(w, &wf) {
                Ok(out) => Reply { text: "Started the workflow.".into(), actions: vec![], out },
                Err(e) => reply(e),
            };
        }
    }
    Reply {
        text: NOT_SURE.into(),
        actions: vec![say("What's running?", "What's running right now?"), say("Plan my day", "Plan my day")],
        out: vec![],
    }
}

/// An agent's conversation: what you say becomes its requirements (and settings, where it's about timing, apps or checking).
pub fn respond_agent(w: &mut World, id: &str, text: &str) -> Reply {
    let l = text.trim().to_lowercase();
    if re(r"^(test|try)( it)?\b").is_match(&l) {
        return Reply { text: "Testing in the sandbox — nothing will be sent. I'll show you the result.".into(), actions: vec![], out: vec![runtime::Out::Start { id: id.into(), dry: true, wf: None }] };
    }
    if re(r"^(run|start|go|do it)( now)?$").is_match(&l) {
        return Reply { text: "Starting now.".into(), actions: vec![], out: vec![runtime::Out::Start { id: id.into(), dry: false, wf: None }] };
    }
    let mut changes = vec![];
    let when = without_names(w, &l);
    let sch = schedule_from(&when);
    let note = sch.as_ref().map(|s| time_note(&when, s)).unwrap_or_default();
    let (wanted, missing) = (apps_from(w, &l), not_connected(w, &l));
    let names: Vec<(String, String)> = w.apps.iter().map(|a| (a.id.clone(), a.name.clone())).collect();
    let Some(a) = w.agent_mut(id) else { return reply("This agent was deleted.") };
    if let Some(s) = &sch {
        a.schedule = s.clone();
        changes.push(format!("Runs: **{}**{note}", s.label()));
    }
    if re(r"(post|send|share|save|put|use|read|check|look|add|from|to)\b").is_match(&l) {
        for p in wanted {
            if !a.apps.contains_key(&p) {
                let n = names.iter().find(|(i, _)| *i == p).map(|(_, n)| n.clone()).unwrap_or_default();
                a.apps.insert(p, 0);
                changes.push(format!("Can use **{n}**"));
            }
        }
    }
    if !missing.is_empty() {
        changes.push(format!("KOY can't reach **{}** yet, so the result stays here in KOY for you to copy", missing.join(", ")));
    }
    if re(r"(check|review|see|approve).*(before|first)|let me check").is_match(&l) {
        a.sandbox = true;
        changes.push("Results wait in the **sandbox** for your check".into());
    }
    if re(r"no need to check|don'?t (need to )?check|send (it )?(straight|directly)").is_match(&l) {
        a.sandbox = false;
        changes.push("Results go straight on, without a check".into());
    }
    // only a settings change when little is left after removing the timing / checking words
    let leftover = re(r"let me check[^,.]*|check (it |them )?(before|first)[^,.]*|no need to check|don'?t (need to )?check|send (it )?(straight|directly)|every\s+\w+(\s+at\s+[\d:]+)?|weekdays( at [\d:]+)?|at \d{1,2}(:\d\d)?\s*(am|pm)?|\b(run|runs|please|and|it|the|to|me|a|post|result|on)\b")
        .replace_all(&l, " ")
        .split_whitespace()
        .filter(|x| x.len() > 2)
        .count();
    if changes.is_empty() || leftover >= 3 {
        let r = format!("{}.", cap(text.trim().trim_end_matches(['.', '!'])));
        a.reqs.push(r.clone());
        let good_marker = "\n\nWhat a good result looks like:";
        let good = a.role.find(good_marker).map(|i| a.role[i..].to_string()).unwrap_or_default();
        let mut base = a.role.replace(&good, "");
        if let Some(i) = base.find("\n\nRequirements:") {
            base.truncate(i);
        }
        a.role = format!("{base}\n\nRequirements:\n{}{good}", a.reqs.iter().map(|r| format!("- {r}")).collect::<Vec<_>>().join("\n"));
        changes.insert(0, format!("Added to what I should do: *“{r}”*"));
    }
    a.version += 1;
    let (name, v) = (a.name.clone(), a.version);
    w.log("info", Some(id), format!("{name} updated from chat → v{v}"), None);
    Reply { text: format!("Got it — here's what changed:\n{}", changes.iter().map(|c| format!("- {c}")).collect::<Vec<_>>().join("\n")), actions: vec![intent("Test it in the sandbox", "test_agent", id)], out: vec![] }
}

/// A new empty workflow on the current tab.
fn make_workflow(w: &mut World, name: &str) -> String {
    let y = w.workspace.pages.iter().find(|p| p.id == w.workspace.page).map(|p| p.agents.iter().map(|a| a.y).fold(0.0, f64::max) + 200.0).unwrap_or(80.0);
    let id = uid("wf");
    w.current_page_mut().workflows.push(Workflow { id: id.clone(), name: name.to_string(), agents: vec![], trigger: Trigger::manual(), last_run: None, x: 40.0, y });
    w.log("info", None, format!("Workflow “{name}” created"), None);
    id
}

/// A new agent from a template.
fn make_agent(w: &mut World, key: &str, name: &str, skill: &str, when: &str) -> String {
    let tk = seed::template(key);
    let id = uid(&tk.name.to_lowercase().replace(' ', "-"));
    let y = w.workspace.pages.iter().find(|p| p.id == w.workspace.page).map(|p| p.agents.iter().filter(|a| !a.owner).map(|a| a.y).fold(0.0, f64::max) + 160.0).unwrap_or(90.0);
    let base = tk.role.to_string();
    let mut made = seed::agent(&id, name, &base, tk.apps, 60.0, y);
    made.role = if skill.trim().is_empty() {
        base
    } else if tk.key == "blank" { format!("{}.", cap(skill.trim_end_matches('.'))) } else { format!("{}. {base}", cap(skill.trim_end_matches('.'))) };
    for p in apps_from(w, &skill.to_lowercase()) {
        made.apps.entry(p).or_insert(0);
    }
    made.model = w.settings.default_model.clone();
    if !when.eq_ignore_ascii_case("manual") {
        if let Some(s) = schedule_from(&when.to_lowercase()) {
            made.schedule = s;
        }
    }
    questions::infer_from_skill(&mut made);
    w.log("info", Some(&id), format!("Agent {name} created from the chat"), None);
    w.current_page_mut().agents.push(made);
    id
}

/// The prefix of a step a model planned as a tool call, in `World.chat_plan`: the tool and its arguments as JSON.
pub const TOOL_STEP: &str = "koy-tool:";

/// Carry out one planned step, once the client said Go ahead: through the same functions as typing it, so the checks
/// stay in one place. Anything the map no longer allows says so.
pub fn do_tool(w: &mut World, step: &str) -> Reply {
    let j: serde_json::Value = serde_json::from_str(step.strip_prefix(TOOL_STEP).unwrap_or_default()).unwrap_or_default();
    let a = &j["args"];
    let t = |k: &str| a[k].as_str().map(str::trim).unwrap_or_default().to_string();
    let found = |w: &World, name: &str| w.agents().filter(|a| !a.owner).find(|a| a.name.eq_ignore_ascii_case(name)).map(|a| a.id.clone()).or_else(|| named(w, name));
    let missing = |name: &str| reply(format!("I couldn't find **{name}** any more, so I skipped that step."));
    match j["tool"].as_str().unwrap_or_default() {
        "create_agent" => {
            let id = make_agent(w, &t("template"), &t("name"), &t("skill"), &t("schedule"));
            let (name, runs) = w.agent(&id).map(|a| (a.name.clone(), a.schedule.label())).unwrap_or_default();
            Reply { text: format!("Created **{name}**. Runs: {runs}."), actions: vec![say("Test it in the sandbox", &format!("test {name}")), intent("Open its card", "open_agent", &id)], out: vec![] }
        }
        "set_delivery" => {
            let (name, app) = (t("agent"), t("app"));
            let Some(id) = found(w, &name) else { return missing(&name) };
            let Some(shown) = w.app(&app).map(|x| x.name.clone()) else { return missing(&app) };
            if let Some(x) = w.agent_mut(&id) {
                x.apps.entry(app.clone()).or_insert(0);
            }
            w.log("info", Some(&id), format!("{name}'s approved results go to {shown}"), None);
            reply(format!("**{name}**'s result goes to {shown} once it's approved."))
        }
        "update_agent" => {
            let name = t("agent");
            let Some(id) = found(w, &name) else { return missing(&name) };
            let mut lines = vec![];
            let skill = t("skill");
            if !skill.is_empty() {
                lines.push(respond_agent(w, &id, &skill).text);
            }
            if let Some(s) = schedule_from(&t("schedule").to_lowercase()) {
                let label = s.label();
                if let Some(x) = w.agent_mut(&id) {
                    x.schedule = s;
                }
                w.log("info", Some(&id), format!("{name} runs: {label}"), None);
                lines.push(format!("**{name}** now runs: **{label}**."));
            }
            reply(lines.join("\n"))
        }
        "create_workflow" => {
            let name = t("name");
            let wf = make_workflow(w, &name);
            let when = t("trigger");
            if let Some(s) = schedule_from(&when.to_lowercase()) {
                if let Some(f) = w.workflow_mut(&wf) {
                    f.trigger = s;
                }
            }
            let mut said = vec![format!("Created the workflow **{name}**.")];
            for st in a["steps"].as_array().cloned().unwrap_or_default() {
                let (who, key, does) = (st["agent"].as_str().unwrap_or_default().trim().to_string(), st["template"].as_str().unwrap_or_default().to_string(), st["does"].as_str().unwrap_or_default().to_string());
                let id = match found(w, &who) {
                    Some(id) => id,
                    None => make_agent(w, &key, &who, &does, "Manual"),
                };
                match crate::workflows::join(w, &id, &wf) {
                    Ok(()) => said.push(format!("Added **{who}** to it.")),
                    Err(e) => said.push(e),
                }
            }
            reply(said.join("\n"))
        }
        "join_workflow" => {
            let (name, flow) = (t("agent"), t("workflow"));
            let Some(id) = found(w, &name) else { return missing(&name) };
            let Some(wf) = w.workflows().find(|f| f.name.eq_ignore_ascii_case(&flow)).map(|f| f.id.clone()) else { return missing(&flow) };
            match crate::workflows::join(w, &id, &wf) {
                Ok(()) => reply(format!("Added **{name}** to the workflow **{flow}**.")),
                Err(e) => reply(e),
            }
        }
        verb @ ("test_agent" | "run_agent") => {
            let name = t("agent");
            let Some(id) = found(w, &name) else { return missing(&name) };
            let dry = verb == "test_agent";
            Reply { text: format!("{} **{name}**{}.", if dry { "Testing" } else { "Started" }, if dry { " in the sandbox — nothing will be sent" } else { "" }), actions: vec![], out: vec![runtime::Out::Start { id, dry, wf: None }] }
        }
        "pause_agent" => {
            let name = t("agent");
            let Some(id) = found(w, &name) else { return missing(&name) };
            runtime::pause(w, &id);
            reply(format!("Paused **{name}**."))
        }
        _ => reply("I couldn't do that step."),
    }
}

/// Follow a run started from a chat: its outcome goes back to that chat (`report_runs`, on every commit).
pub fn watch_run(w: &mut World, id: &str, assistant: bool) {
    w.chat_runs.insert(id.to_string(), ChatRun { assistant, seen: false });
}

/// The runs started from a chat that have ended say so there, with the button that helps next.
pub fn report_runs(w: &mut World) {
    for id in w.chat_runs.keys().cloned().collect::<Vec<_>>() {
        let Some((name, status, error)) = w.agent(&id).map(|a| (a.name.clone(), a.status, a.error.clone().unwrap_or_default())) else {
            w.chat_runs.remove(&id);
            continue;
        };
        let seen = w.chat_runs[&id].seen;
        let (text, actions) = match status {
            Status::Running | Status::Scheduled => {
                w.chat_runs.get_mut(&id).unwrap().seen = true;
                continue;
            }
            Status::Idle if !seen => continue,
            Status::Disabled => {
                w.chat_runs.remove(&id);
                continue;
            }
            Status::Idle => (format!("**{name}** finished."), vec![]),
            Status::Error => {
                let fix = if error.contains("Settings › AI providers") { vec![intent("Open AI providers", "open_ai_providers", "")] } else { vec![intent("Open its card", "open_agent", &id)] };
                (format!("**{name}** couldn't finish: {error}"), fix)
            }
            Status::Review => (format!("**{name}** finished. Its result is waiting for your check."), vec![intent("Check the result", "open_sandbox", &id)]),
            Status::Waiting => (format!("**{name}** is waiting for your OK."), vec![intent("Open its card", "open_agent", &id)]),
        };
        let run = w.chat_runs.remove(&id).unwrap();
        let msg = ChatMsg { ms: None, role: "agent".into(), text, actions, files: vec![] };
        if run.assistant {
            w.chat.push(msg);
        } else if let Some(a) = w.agent_mut(&id) {
            a.chat.push(msg);
        }
    }
}

/// A few next messages that fit who you're talking to and what needs you now.
pub fn suggestions(w: &World, agent: Option<&str>) -> Vec<String> {
    let mut out: Vec<String> = vec![];
    let said: Vec<String>;
    match agent.and_then(|id| w.agent(id)).filter(|a| !a.owner) {
        Some(a) => {
            for q in questions::with_answers(a, w.about()) {
                let empty = q.value.is_null() || q.value.as_str() == Some("") || q.value.as_array().is_some_and(|v| v.is_empty());
                if !empty || q.opts.is_none() {
                    continue;
                }
                let first = q.opts.as_ref().unwrap()[0].to_lowercase();
                match q.id.as_str() {
                    "len" => out.push(format!("Keep it to {first}")),
                    "tone" => out.push(format!("Use a {first} tone")),
                    "tags" => out.push("No hashtags".into()),
                    "count" => out.push("Use 5 sources".into()),
                    _ => {}
                }
            }
            if a.schedule.kind == "manual" {
                out.push("Run every morning at 8:00".into());
            }
            if !a.sandbox {
                out.push("Let me check results before they are sent".into());
            }
            out.push("Test it in the sandbox".into());
            said = a.chat.iter().filter(|m| m.role == "user").map(|m| m.text.to_lowercase()).chain(a.prefs.iter().map(|p| p.text.to_lowercase())).collect();
        }
        None => {
            if w.agents().any(|a| a.status == Status::Review) {
                out.push("Check the results waiting for me".into());
            }
            if let Some(a) = w.agents().find(|a| a.status == Status::Waiting) {
                out.push(format!("Approve {}", a.name));
            }
            if let Some(a) = w.agents().find(|a| a.status == Status::Error) {
                out.push(format!("Why did {} fail?", a.name));
            }
            out.push("Plan my day".into());
            out.push("What's running right now?".into());
            out.push("Create an agent that summarizes the news every morning".into());
            said = w.chat.iter().filter(|m| m.role == "user").map(|m| m.text.to_lowercase()).collect();
        }
    }
    out.dedup();
    out.into_iter().filter(|x| !said.contains(&x.to_lowercase())).take(4).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const ANSWER: &str = "Được rồi, mình sẽ tạo một agent chuyển mail GitHub vào Junk rồi chạy nó ngay để dọn mail cũ.\n\nDO: create an agent that moves all emails from notifications@github.com in Apple Mail to Junk, including existing ones, every 15 minutes\nDO: run <new agent>";

    #[test]
    fn the_assistant_offers_steps_instead_of_asking_you_to_type_them() {
        let (text, steps) = plan_from(ANSWER);
        assert_eq!(steps, vec!["create an agent that moves all emails from notifications@github.com in Apple Mail to Junk, including existing ones, every 15 minutes", "run <new agent>"]);
        assert!(!text.contains("DO:") && text.contains("1. create an agent") && text.contains("2. run the new agent") && text.contains("Reply **OK**"), "{text}");
        assert_eq!(plan_from("All good, nothing to do.").1, Vec::<String>::new());
        let w = seed::new_world();
        let (system, _) = assistant_prompt(&w, "hi");
        assert!(system.contains("DO: ") && system.contains("never ask them to type"), "{system}");
    }

    #[test]
    fn ok_carries_out_the_plan_and_runs_the_agent_it_made() {
        let mut w = seed::new_world();
        let before = w.agents().count();
        w.chat_plan = plan_from(ANSWER).1;
        let r = respond(&mut w, "OK làm đi");
        assert_eq!(w.agents().count(), before + 1);
        let new = w.agents().find(|a| a.role.contains("notifications@github.com")).unwrap();
        assert_eq!(new.schedule.label(), "Every 15 minutes");
        assert!(r.out.iter().any(|o| matches!(o, runtime::Out::Start { id, dry: false, .. } if *id == new.id)), "{:?}", r.out);
        assert!(r.text.contains("Created") && r.text.contains("Started"), "{}", r.text);
        assert!(w.chat_plan.is_empty());
    }

    #[test]
    fn no_or_a_new_question_drops_the_plan() {
        let mut w = seed::new_world();
        let before = w.agents().count();
        w.chat_plan = plan_from(ANSWER).1;
        assert_eq!(respond(&mut w, "thôi").text, "OK — I didn't change anything.");
        assert!(w.chat_plan.is_empty() && w.agents().count() == before);
        w.chat_plan = plan_from(ANSWER).1;
        respond(&mut w, "what's running?");
        assert!(w.chat_plan.is_empty() && w.agents().count() == before);
    }

    #[test]
    fn an_existing_agent_learns_the_job_instead_of_a_new_agent() {
        let mut w = seed::new_world();
        w.workspace.pages[0].agents.push(seed::agent("iw", "Inbox Watch", "Sort my new mail and move clear spam to Junk.", &["mail"], 60.0, 90.0));
        let before = w.agents().count();
        let (_, steps) = plan_from("Inbox Watch can do this.\nDO: update Inbox Watch: move every email from notifications@github.com to Junk, including existing ones\nDO: run Inbox Watch");
        w.chat_plan = steps;
        let r = respond(&mut w, "ok");
        assert_eq!(w.agents().count(), before, "no new agent");
        let a = w.agent("iw").unwrap();
        assert!(a.role.contains("notifications@github.com") && a.version == 2, "{}", a.role);
        assert!(r.text.contains("Updated **Inbox Watch**") && r.text.contains("Started"), "{}", r.text);
        assert!(r.out.iter().any(|o| matches!(o, runtime::Out::Start { id, .. } if id == "iw")));
        assert!(respond(&mut w, "update Nobody: do things").text.contains("don't have an agent"));
        let (system, _) = assistant_prompt(&w, "hi");
        assert!(system.contains("update <agent>:") && system.contains("Prefer updating an agent"));
    }

    fn agent_named(w: &mut World, name: &str) -> String {
        respond(w, &format!("Create an agent called {name} that summarizes the news"));
        w.agents().find(|a| a.name == name).unwrap().id.clone()
    }

    #[test]
    fn adding_an_agent_to_a_workflow_adds_it_and_leaves_its_schedule() {
        let mut w = seed::new_world();
        let id = agent_named(&mut w, "Sales Recap");
        respond(&mut w, "make Sales Recap run on weekdays");
        respond(&mut w, "Create a workflow called Daily Brief");
        for said in ["Add Sales Recap to the Daily Brief workflow", "Put Sales Recap into the Daily Brief workflow"] {
            let r = respond(&mut w, said);
            assert!(r.text.contains("Added **Sales Recap**"), "{}", r.text);
            assert_eq!(w.agent(&id).unwrap().schedule.label(), "Weekdays at 8:00", "{said}");
            assert_eq!(w.workflows().find(|f| f.name == "Daily Brief").unwrap().agents, vec![id.clone()]);
        }
        assert!(respond(&mut w, "Add Nobody to the Daily Brief workflow").text.contains("don't have an agent"));
        assert!(respond(&mut w, "Add Sales Recap to the Missing workflow").text.contains("don't have a workflow"));
    }

    #[test]
    fn a_name_is_not_a_schedule() {
        let mut w = seed::new_world();
        let id = agent_named(&mut w, "Daily Report");
        assert_eq!(w.agent(&id).unwrap().schedule.kind, "manual", "“Daily” in the name");
        // not a schedule request at all: nothing changes
        assert_eq!(respond(&mut w, "make Daily Report shorter").text, NOT_SURE);
        assert_eq!(w.agent(&id).unwrap().schedule.kind, "manual");
        // and in its own chat
        respond_agent(&mut w, &id, "Use the Daily Report format please");
        assert_eq!(w.agent(&id).unwrap().schedule.kind, "manual");
        // its real schedule still works
        assert!(respond(&mut w, "make Daily Report run every hour").text.contains("Every hour"));
    }

    #[test]
    fn the_time_you_ask_for_is_the_time_it_runs() {
        for (said, label) in [
            ("every day at 7:30", "Every day at 7:30"),
            ("every morning at 7:30", "Every morning at 7:30"),
            ("every weekday at 9am", "Weekdays at 9:00"),
            ("weekdays at 5:45 pm", "Weekdays at 17:45"),
            ("every tuesday at 14:00", "Every Tuesday at 14:00"),
            ("on fridays at 12pm", "Every Friday at 12:00"),
            ("every evening at 7", "Every evening at 19:00"),
            ("every day at 12am", "Every day at 0:00"),
            ("twice a day at 9:00 and 21:30", "Twice a day at 9:00 and 21:30"),
            ("run at 6:15", "Every day at 6:15"),
            ("every morning", "Every morning at 8:00"),
            ("daily", "Every morning at 8:00"),
            ("every monday", "Every Monday at 9:00"),
        ] {
            let s = schedule_from(said).unwrap_or_else(|| panic!("{said}"));
            assert_eq!(s.label(), label, "{said}");
            assert_eq!(time_note(said, &s), "", "{said}");
        }
        // what the clock runs: 7:30 means 7:30
        let s = schedule_from("every day at 7:30").unwrap();
        assert!(s.due_at(2, 7, 30) && !s.due_at(2, 8, 0));
        assert!(schedule_from("every weekday at 9am").unwrap().due_at(0, 9, 0) && !schedule_from("every weekday at 9am").unwrap().due_at(5, 9, 0));
        // numbers that aren't times
        assert!(times_in("watch https://x.test:80/a at 5 sites and 15 pages").is_empty());
        // a time this schedule can't keep is said out loud
        let hourly = schedule_from("every hour at 9am").unwrap();
        assert!(time_note("every hour at 9am", &hourly).contains("9:00"));
        let mut w = seed::new_world();
        agent_named(&mut w, "Sales Recap");
        assert!(respond(&mut w, "make Sales Recap run every day at 7:30").text.contains("**Every day at 7:30**"));
        assert!(respond(&mut w, "make Sales Recap run every hour at 9am").text.contains("doesn't run at 9:00"));
        let made = respond(&mut w, "Create an agent called Morning Note that writes a note every weekday at 9am");
        assert!(made.text.contains("Weekdays at 9:00"), "{}", made.text);
    }

    #[test]
    fn a_run_started_from_a_chat_reports_back_there() {
        let mut w = seed::new_world();
        let id = agent_named(&mut w, "Sales Recap");
        // the button runs through the chat, so the outcome comes back
        let made = w.chat.len();
        assert_eq!(respond(&mut w, "Create an agent called Second that summarizes the news").actions[0].say.as_deref(), Some("test Second"));
        w.chat.truncate(made);
        // a failure at the start, before anything was seen running: no key
        watch_run(&mut w, &id, true);
        w.agent_mut(&id).unwrap().model = "gpt-none".into();
        let out = runtime::start(&mut w, &id, true, None).unwrap();
        assert!(!out.is_empty());
        report_runs(&mut w);
        let last = w.chat.last().unwrap();
        assert!(last.text.contains("couldn't finish") && last.text.contains("No AI key"), "{}", last.text);
        assert_eq!(last.actions[0].intent.as_deref(), Some("open_ai_providers"));
        assert!(w.chat_runs.is_empty());
        // once only
        let n = w.chat.len();
        report_runs(&mut w);
        assert_eq!(w.chat.len(), n);
        // a run that's still going says nothing; its end goes to the agent's own chat
        w.agent_mut(&id).unwrap().status = Status::Idle;
        watch_run(&mut w, &id, false);
        report_runs(&mut w);
        assert!(w.chat_runs.contains_key(&id), "not started yet");
        w.agent_mut(&id).unwrap().status = Status::Running;
        report_runs(&mut w);
        assert_eq!(w.agent(&id).unwrap().chat.len(), 0);
        w.agent_mut(&id).unwrap().status = Status::Review;
        report_runs(&mut w);
        let a = w.agent(&id).unwrap();
        assert!(a.chat[0].text.contains("waiting for your check") && a.chat[0].actions[0].intent.as_deref() == Some("open_sandbox"));
        assert_eq!(w.chat.len(), n, "not in the Assistant's chat");
    }

    fn tool(name: &str, args: serde_json::Value) -> String {
        format!("{TOOL_STEP}{}", serde_json::json!({ "tool": name, "args": args }))
    }

    #[test]
    fn a_planned_step_changes_nothing_until_go_ahead() {
        let mut w = seed::new_world();
        w.chat_plan = vec![
            tool("create_agent", serde_json::json!({ "template": "summarizer", "name": "Team Recap", "skill": "Summarize our discussions", "schedule": "Weekdays at 9:00" })),
            tool("create_workflow", serde_json::json!({ "name": "Daily Brief" })),
            tool("join_workflow", serde_json::json!({ "agent": "Team Recap", "workflow": "Daily Brief" })),
            tool("test_agent", serde_json::json!({ "agent": "Team Recap" })),
        ];
        assert!(!w.agents().any(|a| a.name == "Team Recap"), "nothing yet");
        // Cancel: nothing happens
        let kept = w.chat_plan.clone();
        assert!(respond(&mut w, "cancel").text.contains("didn't change"));
        assert!(w.chat_plan.is_empty() && !w.agents().any(|a| a.name == "Team Recap"));
        // Go ahead
        w.chat_plan = kept;
        let r = respond(&mut w, "go ahead");
        let a = w.agents().find(|a| a.name == "Team Recap").unwrap().clone();
        assert!(a.role.contains("Summarize our discussions") && a.role.contains("5 short bullet points"), "{}", a.role);
        assert_eq!(a.schedule.label(), "Weekdays at 9:00");
        assert_eq!(w.workflows().find(|f| f.name == "Daily Brief").unwrap().agents, vec![a.id.clone()]);
        assert!(r.out.iter().any(|o| matches!(o, runtime::Out::Start { id, dry: true, .. } if *id == a.id)));
    }

    #[test]
    fn a_step_that_no_longer_fits_says_so() {
        let mut w = seed::new_world();
        assert!(do_tool(&mut w, &tool("pause_agent", serde_json::json!({ "agent": "Nobody" }))).text.contains("skipped"));
        assert_eq!(do_tool(&mut w, &tool("delete_everything", serde_json::json!({}))).text, "I couldn't do that step.");
    }

    #[test]
    fn a_workflow_from_a_sentence_runs_its_steps_in_order_and_sends_the_result_on() {
        let mut w = seed::new_world();
        w.connect(std::sync::Arc::new(crate::samples::FakeNotes::default()));
        w.chat_plan = vec![
            tool("create_workflow", serde_json::json!({ "name": "Morning News", "trigger": "Weekdays at 9:00", "steps": [
                { "agent": "Team Recap", "template": "summarizer", "does": "Summarize our discussions" },
                { "agent": "Note Writer", "template": "writer", "does": "Write it up as a short note" } ] })),
            tool("set_delivery", serde_json::json!({ "agent": "Note Writer", "app": "fake-notes" })),
        ];
        respond(&mut w, "go ahead");
        let f = w.workflows().find(|f| f.name == "Morning News").unwrap().clone();
        assert_eq!(f.trigger.label(), "Weekdays at 9:00");
        assert_eq!(f.agents.len(), 2);
        let (first, second) = (w.agent(&f.agents[0]).unwrap(), w.agent(&f.agents[1]).unwrap());
        assert_eq!(first.name, "Team Recap");
        assert_eq!(first.hands_to, vec![second.id.clone()], "each step hands to the next");
        assert!(second.apps.contains_key("fake-notes"));
        assert!(second.sandbox, "the check stays on");
    }

    #[test]
    fn yes_and_no_in_english_and_vietnamese() {
        for y in ["ok", "OK", "okay", "yes", "yes please", "go ahead", "ok, go ahead!", "do it", "được", "ok làm đi", "đồng ý", "có", "oke"] {
            assert!(is_yes(&y.to_lowercase()), "{y}");
        }
        for n in ["ok but make it hourly", "what's running?", "create an agent that sorts my inbox", "please", "no"] {
            assert!(!is_yes(&n.to_lowercase()), "{n}");
        }
        for n in ["no", "cancel", "thôi", "không", "don't"] {
            assert!(is_no(n), "{n}");
        }
    }

    #[test]
    fn what_the_rules_dont_understand_can_go_to_a_model() {
        let mut w = seed::new_world();
        assert_eq!(respond(&mut w, "Write a short thank-you note for my landlord").text, NOT_SURE);
        assert_ne!(respond(&mut w, "what's running?").text, NOT_SURE);
        respond(&mut w, "Create an agent called Bill Reminder that reminds me about my bills every morning");
        w.chat.push(ChatMsg { ms: None, role: "user".into(), text: "Write a short thank-you note".into(), actions: vec![], files: vec![] });
        let (system, user) = assistant_prompt(&w, "Write a short thank-you note");
        assert!(system.contains("Bill Reminder") && system.contains("create an agent that"), "{system}");
        assert!(user.ends_with("User: Write a short thank-you note"), "{user}");
    }

    #[test]
    fn creating_an_agent_from_plain_words() {
        let mut w = seed::new_world();
        let r = respond(&mut w, "Create an agent called Bill Reminder that reminds me about my bills every morning");
        assert!(r.text.contains("Bill Reminder"), "{}", r.text);
        let a = w.agents().find(|a| a.name == "Bill Reminder").unwrap();
        assert_eq!(a.schedule.value.as_deref(), Some("Every morning at 8:00"));
    }

    #[test]
    fn telling_an_agent_what_you_need() {
        let mut w = seed::new_world();
        w.workspace.pages[0].agents.push(seed::agent("p", "Publisher", "Post the brief.", &[], 0.0, 0.0));
        let r = respond_agent(&mut w, "p", "Post the result to Slack every evening");
        assert!(r.text.contains("can't reach **Slack**") && r.text.contains("Every evening"), "{}", r.text);
        assert!(w.agent("p").unwrap().apps.is_empty(), "no access to an app KOY doesn't connect to");
        let r = respond_agent(&mut w, "p", "Keep it short and friendly, and always thank the readers");
        assert!(r.text.contains("Added to what I should do"));
        assert!(w.agent("p").unwrap().role.contains("Requirements:"));
    }

    #[test]
    fn suggestions_skip_what_was_already_said() {
        let mut w = seed::new_world();
        w.workspace.pages[0].agents.push(seed::agent("s", "Summarizer", seed::template("summarizer").role, &[], 0.0, 0.0));
        let before = suggestions(&w, Some("s"));
        assert!(before.iter().any(|x| x == "Keep it to 3 points"), "{before:?}");
        w.agent_mut("s").unwrap().chat.push(ChatMsg { ms: None, role: "user".into(), text: "Keep it to 3 points".into(), actions: vec![], files: vec![] });
        assert!(!suggestions(&w, Some("s")).iter().any(|x| x == "Keep it to 3 points"));
    }
}
