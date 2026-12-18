//! What a new install starts with, the starter agents and the built-in apps.

use crate::model::*;
use serde_json::json;
use std::collections::{BTreeMap, VecDeque};

pub struct Template {
    pub key: &'static str,
    pub name: &'static str,
    pub role: &'static str,
    pub apps: &'static [&'static str],
}

pub const TEMPLATES: &[Template] = &[
    Template { key: "blank", name: "New Agent", role: "You are a helpful assistant.", apps: &[] },
    Template { key: "researcher", name: "Researcher", role: "Look up the topic on the web and collect the key facts with their sources.", apps: &["browser"] },
    Template { key: "summarizer", name: "Summarizer", role: "Summarize the input into 5 short bullet points.", apps: &[] },
    Template { key: "writer", name: "Post Writer", role: "Write a short, friendly social media post from the input.", apps: &[] },
    Template { key: "monitor", name: "Web Monitor", role: "Watch the listed web pages and tell me what changed.", apps: &["browser"] },
    Template { key: "analyst", name: "Data Analyst", role: "Read the data the listed web addresses return (JSON, CSV or a page) and give a few key findings.", apps: &["browser"] },
];

pub fn template(key: &str) -> &'static Template {
    TEMPLATES.iter().find(|t| t.key == key).unwrap_or(&TEMPLATES[0])
}

pub fn tool(app: &str) -> String {
    match app {
        "browser" => "browser.fetch".into(),
        other => format!("{other}.call"),
    }
}

/// The built-in apps. Anything else is a connector the host adds (`World::connect`).
pub fn apps() -> Vec<App> {
    let mut v = vec![App { id: "browser".into(), name: "Browser".into(), connected: true, kind: "Built-in".into(), scopes: vec!["read web pages, news feeds and public data (read-only)".into()] }];
    v.extend(crate::screen::catalogue());
    v
}

pub fn about() -> About {
    About {
        priorities: vec![],
        people: vec![],
        tone: "Friendly".into(),
        language: "English".into(),
        culture: "Vietnam".into(),
        lunar: true,
    }
}

pub fn agent(id: &str, name: &str, role: &str, apps: &[&str], x: f64, y: f64) -> Agent {
    Agent {
        id: id.into(),
        name: name.into(),
        owner: false,
        status: Status::Idle,
        model: "claude-sonnet-5-5".into(),
        role: role.into(),
        apps: apps.iter().map(|a| (a.to_string(), 0)).collect(),
        hands_to: vec![],
        x,
        y,
        sandbox: true,
        schedule: Trigger::manual(),
        budget: Budget { used: 0, max: 30000 },
        expect: BTreeMap::new(),
        prefs: vec![],
        trust: 0,
        high_risk: false,
        streak: 0,
        trust_ask: false,
        auto_runs: 0,
        feedback: vec![],
        nudged: None,
        runs: vec![],
        version: 1,
        step: String::new(),
        error: None,
        pending: None,
        needs_approval: None,
        result: None,
        dry: false,
        wf: None,
        chat: vec![],
        reqs: vec![],
        about: None,
        just_learned: false,
        last_report: None,
        inputs: vec![],
        files: vec![],
        staged: vec![],
        arrived: vec![],
        alerts: false,
        no_sensitive: false,
        checked: false,
    }
}

/// The built-in Assistant's skill. With it, the Assistant's runs are its daily plan, made locally (no model).
pub const ASSISTANT_ROLE: &str = "Look after me: plan my day each morning, remind me about bills, meetings and deadlines, and tell me when one of my agents needs me.";

/// The built-in Assistant: looks after the owner, never deleted, one per workspace.
pub fn assistant(id: &str) -> Agent {
    let mut a = agent(id, "Assistant", ASSISTANT_ROLE, &[], 470.0, 150.0);
    a.owner = true;
    a.sandbox = false;
    a.schedule = Trigger::schedule("Every morning at 8:00");
    a.budget.max = 60000;
    a.expect.insert("watch".into(), json!(["Bills", "My agents"]));
    a.about = Some(about());
    a
}

pub fn empty_page(id: &str, name: &str) -> Page {
    Page { id: id.into(), name: name.into(), color: "#2a9d8f".into(), desc: String::new(), agents: vec![], workflows: vec![], app_pos: BTreeMap::new() }
}

/// Nobody signed in on this computer.
pub fn guest_user() -> User {
    User { name: "Guest".into(), initials: "G".into(), signed_in: false }
}

/// A fresh install: a guest on this computer, one tab with the Assistant.
pub fn new_world() -> World {
    let mut first = empty_page("p1", "My first tab");
    first.agents.push(assistant("assistant"));
    World {
        user: guest_user(),
        workspace: Workspace { id: "local".into(), kind: "local".into(), name: "This computer".into(), pages: vec![first], page: "p1".into() },
        apps: apps(),
        settings: Settings { approval: true, screentime: true, default_model: "claude-sonnet-5-5".into(), language: String::new(), ui_locale: String::new(), mask_personal: true, blocked_apps: crate::model::default_blocked_apps() },
        keys: BTreeMap::new(),
        log: VecDeque::new(),
        chat: vec![],
        tokens: 0,
        screen: Screen {
            today: 0,
            avg: 0,
            since_break: 0,
            hourly: vec![0; 24],
            cats: vec![],
            date: String::new(),
            apps: BTreeMap::new(),
            days: vec![],
        },
        rem_done: BTreeMap::new(),
        chat_plan: vec![],
        health: Default::default(),
        connectors: Default::default(),
        toasts: vec![],
        chat_runs: Default::default(),
    }
}
