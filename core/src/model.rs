//! The data KOY Agents keeps: workspaces hold tabs (pages), pages hold agents and workflows.
//! Everything is serialised in camelCase so the React side reads it as-is (see src/lib/types.ts).

use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, VecDeque};

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Status {
    Idle,
    Running,
    Waiting,
    Scheduled,
    Error,
    Disabled,
    Review,
}

/// When something runs — the same choices for agents and workflows.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Trigger {
    /// "manual" | "schedule" | "file"
    #[serde(rename = "type")]
    pub kind: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub value: Option<String>,
    /// seconds between runs for the short demo schedules; counts down in `left`
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub every: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub left: Option<u32>,
}

impl Trigger {
    pub fn manual() -> Self {
        Self { kind: "manual".into(), ..Default::default() }
    }
    pub fn schedule(value: &str) -> Self {
        let every = match value {
            "Every 2 minutes (demo)" => Some(120),
            "Every 5 minutes" => Some(300),
            "Every 15 minutes" => Some(900),
            "Every hour" => Some(3600),
            _ => None,
        };
        Self { kind: "schedule".into(), value: Some(value.into()), every, left: every }
    }
    /// A schedule at clock times ("Every morning at 8:00", "Weekdays at 8:00", "Every Monday at 9:00",
    /// "Twice a day at 8:00 and 20:00"…): whether it's due in this minute. Interval schedules use `every`.
    pub fn due_at(&self, weekday: u32, hour: u32, minute: u32) -> bool {
        if self.kind != "schedule" || self.every.is_some() {
            return false;
        }
        let Some(v) = self.value.as_deref() else { return false };
        let (days, times) = clock_of(v);
        days.contains(&weekday) && times.contains(&(hour, minute))
    }
    pub fn label(&self) -> String {
        match self.kind.as_str() {
            "manual" => "Manual".into(),
            "file" => format!("When a file arrives in {}", self.value.as_deref().unwrap_or("Documents › Inbox")),
            _ => self.value.clone().unwrap_or_default(),
        }
    }
}

/// The days (0 = Monday … 6 = Sunday) and times of a clock schedule; empty when it isn't one.
pub fn clock_of(value: &str) -> (Vec<u32>, Vec<(u32, u32)>) {
    let l = value.to_lowercase();
    let times: Vec<(u32, u32)> = l
        .split(|c: char| !(c.is_ascii_digit() || c == ':'))
        .filter_map(|t| {
            let (h, m) = t.split_once(':')?;
            let (h, m) = (h.parse::<u32>().ok()?, m.parse::<u32>().ok()?);
            (h < 24 && m < 60).then_some((h, m))
        })
        .collect();
    const NAMES: [&str; 7] = ["monday", "tuesday", "wednesday", "thursday", "friday", "saturday", "sunday"];
    let days: Vec<u32> = if l.starts_with("weekdays") {
        (0..5).collect()
    } else if let Some(d) = NAMES.iter().position(|d| l.contains(d)) {
        vec![d as u32]
    } else {
        (0..7).collect()
    };
    (days, times)
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct Budget {
    pub used: u64,
    pub max: u64,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct RunRec {
    pub ok: bool,
    pub label: String,
    pub dur: String,
}

/// A learned preference: a short, plain rule taken from a review (note, edit or approval).
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Pref {
    pub id: String,
    pub text: String,
    /// "redo" | "edit" | "approval" | "you"
    pub from: String,
    pub at: i64,
    pub kept: u32,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Feedback {
    pub t: i64,
    /// "redo" | "discard"
    pub kind: String,
    #[serde(default)]
    pub note: String,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Check {
    pub ok: bool,
    pub text: String,
    /// where the check came from: "learned" | "answer" | "about"; None for built-in checks
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub src: Option<String>,
    /// the text as a catalog entry with {placeholders}, for the window to show in the app's language (`text` is it in
    /// English, filled in)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub vars: std::collections::BTreeMap<String, String>,
}

impl Check {
    pub fn new(ok: bool, text: impl Into<String>, src: Option<String>) -> Self {
        Check { ok, text: text.into(), src, key: None, vars: Default::default() }
    }
    /// a check whose text has parts filled in: `key` with {name} holes, `vars` what goes in them
    pub fn with(ok: bool, key: &str, vars: &[(&str, String)], src: Option<String>) -> Self {
        let mut text = key.to_string();
        for (k, v) in vars {
            text = text.replace(&format!("{{{k}}}"), v);
        }
        Check { ok, text, src, key: Some(key.into()), vars: vars.iter().map(|(k, v)| (k.to_string(), v.clone())).collect() }
    }
}

/// The app's language: Settings › General › Language, else what the window resolved from the Mac, else English.
pub fn app_locale(w: &World) -> String {
    let set = w.settings.language.trim();
    let l = if set.is_empty() { w.settings.ui_locale.trim() } else { set };
    let l = l.split(['-', '_']).next().unwrap_or("").to_lowercase();
    if LANGUAGES.iter().any(|(c, _, _)| *c == l) { l } else { "en".into() }
}

/// The app's languages (src/i18n/locales.ts): code, English name, own name.
pub const LANGUAGES: [(&str, &str, &str); 19] = [
    ("en", "English", "English"), ("vi", "Vietnamese", "Tiếng Việt"), ("ja", "Japanese", "日本語"), ("ko", "Korean", "한국어"),
    ("zh", "Chinese (Simplified)", "简体中文"), ("th", "Thai", "ไทย"), ("id", "Indonesian", "Bahasa Indonesia"), ("ms", "Malay", "Bahasa Melayu"),
    ("fr", "French", "Français"), ("de", "German", "Deutsch"), ("es", "Spanish", "Español"), ("pt", "Portuguese", "Português"),
    ("it", "Italian", "Italiano"), ("nl", "Dutch", "Nederlands"), ("pl", "Polish", "Polski"), ("ru", "Russian", "Русский"),
    ("uk", "Ukrainian", "Українська"), ("tr", "Turkish", "Türkçe"), ("ar", "Arabic", "العربية"),
];

/// The language results are written in: About me's, when it was set to one; else (empty, or English as every install
/// started with) the app's. Its own name, as people know it.
pub fn result_language(w: &World) -> String {
    let me = w.about().map(|a| a.language.trim().to_string()).unwrap_or_default();
    if !me.is_empty() && me != "English" {
        return me;
    }
    let l = app_locale(w);
    LANGUAGES.iter().find(|(c, _, _)| *c == l).map(|(_, _, own)| own.to_string()).unwrap_or_else(|| "English".into())
}

/// A language's English name from its own name (for instructions to a model), or the name as given.
pub fn english_name(own: &str) -> String {
    LANGUAGES.iter().find(|(_, en, o)| *o == own || *en == own).map(|(_, en, _)| en.to_string()).unwrap_or_else(|| own.to_string())
}

/// A result held in the sandbox until a person checks it.
#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct SbResult {
    pub text: String,
    pub checks: Vec<Check>,
    pub effects: Vec<String>,
    pub dry: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub why: Option<String>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct ChatAction {
    pub label: String,
    /// send this text as if the user typed it
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub say: Option<String>,
    /// a UI intent the frontend performs: "open_sandbox" | "open_agent" | "open_dock" | "test_agent"
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub intent: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct ChatMsg {
    /// "user" | "agent"
    pub role: String,
    pub text: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub actions: Vec<ChatAction>,
    /// files dropped on the chat with this message (names only — the text isn't kept in the chat)
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub files: Vec<FileRef>,
    /// how long the reply took, from the moment the person sent their message to the final answer (milliseconds);
    /// shown on the reply as "· 14s". Only on replies to a chat message, and only from this version on.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ms: Option<u64>,
}

/// A file attached in the chat. An agent keeps its files' text in the data folder (`attachments/<agent>/`) and
/// reads them on every run until they're removed.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct FileRef {
    pub name: String,
    /// bytes, as dropped
    pub size: u64,
}

/// "About me": kept by the Assistant and shared with every agent.
#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct About {
    pub priorities: Vec<String>,
    pub people: Vec<String>,
    pub tone: String,
    pub language: String,
    pub culture: String,
    pub lunar: bool,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Agent {
    pub id: String,
    pub name: String,
    /// the built-in Assistant: one per workspace, never deleted, docked top-right instead of on the map
    #[serde(default)]
    pub owner: bool,
    pub status: Status,
    pub model: String,
    pub role: String,
    /// app id → calls in the last 24 h
    pub apps: BTreeMap<String, u32>,
    pub hands_to: Vec<String>,
    pub x: f64,
    pub y: f64,
    pub sandbox: bool,
    pub schedule: Trigger,
    pub budget: Budget,
    #[serde(default)]
    pub expect: BTreeMap<String, serde_json::Value>,
    #[serde(default)]
    pub prefs: Vec<Pref>,
    /// trust ladder: 0 review every result · 1 review only when a check fails · 2 autopilot with a spot check every 10 runs
    #[serde(default)]
    pub trust: u8,
    /// a high-risk agent (its use case says `"risk": "high"`): every result waits for the owner's check, whatever the
    /// trust ladder or its sandbox setting says
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub high_risk: bool,
    #[serde(default)]
    pub streak: u32,
    #[serde(default)]
    pub trust_ask: bool,
    #[serde(default)]
    pub auto_runs: u32,
    #[serde(default)]
    pub feedback: Vec<Feedback>,
    #[serde(default)]
    pub nudged: Option<i64>,
    #[serde(default)]
    pub runs: Vec<RunRec>,
    #[serde(default = "one")]
    pub version: u32,
    #[serde(default)]
    pub step: String,
    #[serde(default)]
    pub error: Option<String>,
    #[serde(default)]
    pub pending: Option<String>,
    /// an action this agent asks approval for before it goes on
    #[serde(default)]
    pub needs_approval: Option<String>,
    #[serde(default)]
    pub result: Option<SbResult>,
    #[serde(default)]
    pub dry: bool,
    /// the workflow run this agent is part of right now
    #[serde(default)]
    pub wf: Option<String>,
    #[serde(default)]
    pub chat: Vec<ChatMsg>,
    #[serde(default)]
    pub reqs: Vec<String>,
    #[serde(default)]
    pub about: Option<About>,
    #[serde(default)]
    pub just_learned: bool,
    /// the last real report this agent made, so the next run can say what changed since
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_report: Option<LastReport>,
    /// in a workflow run: the results the earlier steps sent on, which this step works from
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub inputs: Vec<Handoff>,
    /// files attached in its chat: it reads them on every run (their text is in `attachments/<id>/`)
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub files: Vec<FileRef>,
    /// "When a file arrives": the new files waiting for its next run, and the ones this run works from
    #[serde(skip)]
    pub staged: Vec<Handoff>,
    #[serde(skip)]
    pub arrived: Vec<Handoff>,
    /// an alert agent: its headline says P1 (look now: a desktop notification), P2 (soon) or Quiet (nothing needs
    /// you: the result doesn't wait for a check)
    #[serde(default)]
    pub alerts: bool,
    /// "No sensitive data": this agent can't read Mail, Calendar, screen time, Google files or attached files
    #[serde(default)]
    pub no_sensitive: bool,
    /// the owner checked the result being passed on just now
    #[serde(skip)]
    pub checked: bool,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct LastReport {
    pub at: i64,
    pub text: String,
}

/// One earlier step's result, handed on in a workflow run.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Handoff {
    pub from: String,
    pub text: String,
}

fn one() -> u32 {
    1
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Workflow {
    pub id: String,
    pub name: String,
    pub agents: Vec<String>,
    pub trigger: Trigger,
    #[serde(default)]
    pub last_run: Option<String>,
    pub x: f64,
    pub y: f64,
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default)]
pub struct Pos {
    pub x: f64,
    pub y: f64,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Page {
    pub id: String,
    pub name: String,
    pub color: String,
    #[serde(default)]
    pub desc: String,
    pub agents: Vec<Agent>,
    pub workflows: Vec<Workflow>,
    /// where each app node sits on this tab
    #[serde(default)]
    pub app_pos: BTreeMap<String, Pos>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Workspace {
    pub id: String,
    /// "local" | "personal" | "org"
    pub kind: String,
    pub name: String,
    pub pages: Vec<Page>,
    pub page: String,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct App {
    pub id: String,
    pub name: String,
    pub connected: bool,
    /// "Built-in" | "Account"
    pub kind: String,
    pub scopes: Vec<String>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct LogAct {
    pub label: String,
    /// "agent" | "sandbox" | "settings" | "trust-up" | "skill-fix" | "chat"
    pub kind: String,
    pub id: String,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct LogEvent {
    pub id: String,
    /// unix ms
    pub t: i64,
    /// "run" | "ok" | "err" | "wait" | "sched" | "info"
    pub level: String,
    pub who: Option<String>,
    pub text: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub act: Option<LogAct>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Settings {
    pub approval: bool,
    pub screentime: bool,
    pub default_model: String,
    /// the app's language: "" = automatic (from the Mac's languages and region), else a locale (src/i18n)
    #[serde(default)]
    pub language: String,
    /// the language the app shows when `language` is automatic, as the window resolved it (the Rust side can't read the
    /// Mac's languages the same way): what results, checks and the chat follow
    #[serde(default)]
    pub ui_locale: String,
    /// mask personal details before anything goes to a model (src/privacy.rs) — on unless you turn it off
    #[serde(default = "on")]
    pub mask_personal: bool,
    /// screen time never counts these apps
    #[serde(default = "default_blocked_apps")]
    pub blocked_apps: Vec<String>,
}

fn on() -> bool {
    true
}
pub fn default_blocked_apps() -> Vec<String> {
    crate::privacy::DEFAULT_BLOCKED_APPS.iter().map(|s| s.to_string()).collect()
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct User {
    pub name: String,
    pub initials: String,
    pub signed_in: bool,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Screen {
    /// minutes today, the usual (14-day average), and since the last break
    pub today: u32,
    pub avg: u32,
    pub since_break: u32,
    pub hourly: Vec<u32>,
    pub cats: Vec<(String, u32)>,
    /// the day these numbers are for (YYYY-MM-DD), and today's minutes by app (src/screen.rs)
    #[serde(default)]
    pub date: String,
    #[serde(default)]
    pub apps: BTreeMap<String, u32>,
    /// the last 14 days
    #[serde(default)]
    pub days: Vec<ScreenDay>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ScreenDay {
    pub date: String,
    pub total: u32,
    pub apps: BTreeMap<String, u32>,
}

/// Everything the app holds in memory. Persisted by `db`, sent to the UI as a snapshot.
#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct World {
    pub user: User,
    pub workspace: Workspace,
    pub apps: Vec<App>,
    pub settings: Settings,
    /// which AI providers have a key in the keychain (never the key itself)
    pub keys: BTreeMap<String, bool>,
    pub log: VecDeque<LogEvent>,
    pub chat: Vec<ChatMsg>,
    pub tokens: u64,
    pub screen: Screen,
    /// reminder id → hidden until (unix ms); i64::MAX = done
    #[serde(default)]
    pub rem_done: BTreeMap<String, i64>,
    /// what the Assistant offered to do and is waiting for your OK on (src/chat.rs: plan_from, go_ahead) — the
    /// exact steps, as you would type them
    #[serde(default)]
    pub chat_plan: Vec<String>,
    /// apps and MCP servers that failed in the last 24 hours (src/health.rs)
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub health: BTreeMap<String, crate::health::Health>,
    /// what agents can reach outside KOY (src/connectors.rs). Never saved: the host adds them at every start
    #[serde(skip)]
    pub connectors: crate::connectors::Connectors,
    /// toasts waiting for the next `commit` (raised where no app handle is at hand, e.g. `log`)
    #[serde(skip)]
    pub toasts: Vec<String>,
    /// runs started from a chat, by agent: their outcome goes back to that chat (`chat::report_runs`)
    #[serde(skip)]
    pub chat_runs: BTreeMap<String, ChatRun>,
}

/// A run someone started from a chat.
#[derive(Clone, Debug)]
pub struct ChatRun {
    /// the Assistant's chat; otherwise the agent's own
    pub assistant: bool,
    /// seen running, so "idle" now means it ended
    pub seen: bool,
}

impl World {
    pub fn agents(&self) -> impl Iterator<Item = &Agent> {
        self.workspace.pages.iter().flat_map(|p| p.agents.iter())
    }
    pub fn agent(&self, id: &str) -> Option<&Agent> {
        self.agents().find(|a| a.id == id)
    }
    pub fn agent_mut(&mut self, id: &str) -> Option<&mut Agent> {
        self.workspace.pages.iter_mut().flat_map(|p| p.agents.iter_mut()).find(|a| a.id == id)
    }
    pub fn owner(&self) -> Option<&Agent> {
        self.agents().find(|a| a.owner)
    }
    pub fn workflows(&self) -> impl Iterator<Item = &Workflow> {
        self.workspace.pages.iter().flat_map(|p| p.workflows.iter())
    }
    pub fn workflow(&self, id: &str) -> Option<&Workflow> {
        self.workflows().find(|w| w.id == id)
    }
    pub fn workflow_mut(&mut self, id: &str) -> Option<&mut Workflow> {
        self.workspace.pages.iter_mut().flat_map(|p| p.workflows.iter_mut()).find(|w| w.id == id)
    }
    pub fn workflow_of(&self, agent_id: &str) -> Option<&Workflow> {
        self.workflows().find(|w| w.agents.iter().any(|a| a == agent_id))
    }
    pub fn page_of(&self, id: &str) -> Option<usize> {
        self.workspace.pages.iter().position(|p| p.agents.iter().any(|a| a.id == id) || p.workflows.iter().any(|w| w.id == id))
    }
    pub fn current_page_mut(&mut self) -> &mut Page {
        let id = self.workspace.page.clone();
        let i = self.workspace.pages.iter().position(|p| p.id == id).unwrap_or(0);
        &mut self.workspace.pages[i]
    }
    pub fn app(&self, id: &str) -> Option<&App> {
        self.apps.iter().find(|a| a.id == id)
    }
    pub fn about(&self) -> Option<&About> {
        self.owner().and_then(|o| o.about.as_ref())
    }
    /// agents that count toward plan limits — the Assistant never does
    pub fn counted_agents(&self) -> usize {
        self.agents().filter(|a| !a.owner).count()
    }
    pub fn log(&mut self, level: &str, who: Option<&str>, text: impl Into<String>, act: Option<LogAct>) -> LogEvent {
        let e = LogEvent { id: uid("ev"), t: now_ms(), level: level.into(), who: who.map(String::from), text: text.into(), act };
        // an error that points at an app's settings is that app failing
        if let Some(app) = e.act.as_ref().filter(|a| e.level == "err" && a.kind == "settings").map(|a| a.id.clone()) {
            if let Some(t) = crate::health::failed(self, &app, &e.text) {
                self.toasts.push(t);
            }
        }
        self.log.push_front(e.clone());
        while self.log.len() > 300 {
            self.log.pop_back();
        }
        e
    }
}

pub fn now_ms() -> i64 {
    chrono::Utc::now().timestamp_millis()
}

pub fn uid(prefix: &str) -> String {
    let u = uuid::Uuid::new_v4().simple().to_string();
    format!("{prefix}-{}", &u[..6])
}

pub fn clock() -> String {
    chrono::Local::now().format("%H:%M").to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clock_schedules_are_due_at_their_times() {
        let morning = Trigger::schedule("Every morning at 8:00");
        assert!(morning.due_at(6, 8, 0) && !morning.due_at(6, 8, 1) && !morning.due_at(0, 9, 0));
        let weekdays = Trigger::schedule("Weekdays at 8:00");
        assert!(weekdays.due_at(4, 8, 0) && !weekdays.due_at(5, 8, 0));
        let monday = Trigger::schedule("Every Monday at 9:00");
        assert!(monday.due_at(0, 9, 0) && !monday.due_at(1, 9, 0));
        let twice = Trigger::schedule("Twice a day at 8:00 and 20:00");
        assert!(twice.due_at(2, 8, 0) && twice.due_at(2, 20, 0) && !twice.due_at(2, 12, 0));
        // interval schedules count down instead; manual never runs by itself
        assert!(!Trigger::schedule("Every 5 minutes").due_at(0, 8, 0) && Trigger::schedule("Every 5 minutes").every == Some(300));
        assert!(!Trigger::manual().due_at(0, 8, 0));
    }
}
