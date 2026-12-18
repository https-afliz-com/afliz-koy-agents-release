//! Two connectors with made-up data, for the example and the tests. They reach nothing.

use crate::connectors::Connector;
use std::sync::Mutex;

/// Notes kept in memory.
#[derive(Default)]
pub struct FakeNotes {
    pub notes: Mutex<Vec<String>>,
}

impl Connector for FakeNotes {
    fn id(&self) -> &str {
        "fake-notes"
    }
    fn name(&self) -> &str {
        "Fake Notes"
    }
    fn scopes(&self) -> Vec<String> {
        vec!["add notes kept in memory".into()]
    }
    fn how_to(&self) -> Option<String> {
        Some("Write the note's text.".into())
    }
    fn describe(&self, body: &str) -> Result<Vec<String>, String> {
        if body.trim().is_empty() {
            return Err("the note is empty".into());
        }
        Ok(vec![format!("Add the note “{}”", body.trim())])
    }
    fn act(&self, body: &str) -> Result<String, String> {
        self.notes.lock().map_err(|_| "the notes are locked")?.push(body.trim().into());
        Ok("added a note".into())
    }
}

/// A read-only calendar with two made-up events.
pub struct FakeCalendar;

impl Connector for FakeCalendar {
    fn id(&self) -> &str {
        "fake-calendar"
    }
    fn name(&self) -> &str {
        "Fake Calendar"
    }
    fn scopes(&self) -> Vec<String> {
        vec!["read two made-up events".into()]
    }
    fn read(&self) -> Option<Result<String, String>> {
        Some(Ok("09:30 Team meeting (sam@example.com)\n14:00 Dentist".into()))
    }
}
