//! The smallest host: it takes a run from start to result and carries out what the runtime allows. KOY Agents has its own
//! (with schedules, background work and a window); this one is for the example, the tests and reading along.

use crate::browser::Report;
use crate::model::World;
use crate::privacy;
use crate::runtime::{self, Begin, Out};
use rand::Rng;

pub struct Answer {
    pub text: String,
    pub tokens: u64,
}

/// What the runtime needs from outside.
pub trait Host {
    /// Ask the model. Personal details are already masked, if the owner left that on.
    fn ask(&mut self, model: &str, system: &str, message: &str) -> Result<Answer, String>;
    /// Fetch pages for the Browser app, read-only. None: this host can't.
    fn read_pages(&mut self, _targets: &[String]) -> Option<Report> {
        None
    }
}

/// Carry out effects in order, following each run to its end. What only a person can use (toasts, notifications, the Undo
/// of a lesson) comes back.
pub fn carry_out(w: &mut World, outs: Vec<Out>, host: &mut dyn Host, rng: &mut impl Rng) -> Vec<Out> {
    let mut todo: std::collections::VecDeque<Out> = outs.into();
    let mut shown = vec![];
    while let Some(o) = todo.pop_front() {
        match o {
            Out::Start { id, dry, wf } => match runtime::start(w, &id, dry, wf) {
                Ok(more) => {
                    todo.extend(more);
                    todo.extend(work(w, &id, host, rng));
                }
                Err(e) => shown.push(Out::Toast(e, None)),
            },
            Out::Resume { id } => todo.extend(work(w, &id, host, rng)),
            Out::Act { id, connector, body } => {
                let how = match w.connectors.get(&connector).filter(|_| w.app(&connector).is_some_and(|a| a.connected)) {
                    Some(c) => c.act(&body),
                    None => Err("it isn't connected any more".into()),
                };
                runtime::acted(w, &id, &connector, how);
            }
            seen => shown.push(seen),
        }
    }
    shown
}

/// A started run: read, ask the model, shape the result.
fn work(w: &mut World, id: &str, host: &mut dyn Host, rng: &mut impl Rng) -> Vec<Out> {
    let plan = match runtime::begin(w, id) {
        Begin::Real(p) => p,
        Begin::Sample => return runtime::finish(w, id, rng),
        Begin::Stop => return vec![],
    };
    let pages = if plan.targets.is_empty() { None } else { host.read_pages(&plan.targets) };
    if let Some(r) = &pages {
        runtime::browsed(w, id, r);
    }
    let (mut system, mut message) = runtime::prompt(w, id, pages.as_ref(), &plan.targets, &[]);
    if w.settings.mask_personal {
        (system, message) = (privacy::mask(&system), privacy::mask(&message));
    }
    let answer = match host.ask(&plan.model, &system, &message) {
        Ok(a) => a,
        Err(e) => return runtime::fail(w, id, &e),
    };
    if let Some(over) = runtime::spend(w, id, answer.tokens) {
        return over;
    }
    if answer.text.trim().is_empty() {
        return runtime::fail(w, id, "The model sent back an empty answer");
    }
    runtime::finish_with(w, id, Some(answer.text), rng)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::connectors;
    use crate::model::Status;
    use crate::samples::{FakeCalendar, FakeNotes};
    use crate::seed;
    use rand::{rngs::StdRng, SeedableRng};
    use std::sync::Arc;

    /// answers with the same text, and keeps what it was asked
    struct Says(&'static str, Vec<String>);
    impl Host for Says {
        fn ask(&mut self, _: &str, system: &str, message: &str) -> Result<Answer, String> {
            self.1.push(format!("{system}\n{message}"));
            Ok(Answer { text: self.0.into(), tokens: 100 })
        }
    }
    const NOTE: &str = "**Plan**\n- Dentist at 14:00\n```koy:fake-notes\nDentist at 14:00\n```";

    fn world() -> (World, Arc<FakeNotes>) {
        let mut w = seed::new_world();
        let notes = Arc::new(FakeNotes::default());
        w.connect(notes.clone());
        w.connect(Arc::new(FakeCalendar));
        w.keys.insert("anthropic".into(), true);
        w.workspace.pages[0].agents.push(seed::agent("p", "Planner", "Plan my day.", &["fake-notes", "fake-calendar"], 0.0, 0.0));
        (w, notes)
    }
    fn run(w: &mut World, host: &mut Says, dry: bool) -> Vec<Out> {
        carry_out(w, vec![Out::Start { id: "p".into(), dry, wf: None }], host, &mut StdRng::seed_from_u64(5))
    }
    fn pass(w: &mut World, host: &mut Says, edited: Option<&str>) {
        let out = runtime::sb_pass(w, "p", "", edited).unwrap();
        carry_out(w, out, host, &mut StdRng::seed_from_u64(5));
    }

    #[test]
    fn an_action_waits_for_the_owner_is_listed_and_then_done_once() {
        let (mut w, notes) = world();
        let mut host = Says(NOTE, vec![]);
        run(&mut w, &mut host, false);
        let r = w.agent("p").unwrap().result.clone().unwrap();
        assert_eq!(runtime::review_summary(&r), ["Fake Notes: Add the note “Dentist at 14:00”"]);
        assert!(notes.notes.lock().unwrap().is_empty(), "nothing before the review");
        pass(&mut w, &mut host, None);
        assert_eq!(*notes.notes.lock().unwrap(), ["Dentist at 14:00"]);
        assert!(w.log.iter().any(|e| e.text.contains("Planner → fake-notes: added a note")));
        // what it read was masked before it went to the model
        assert!(host.1[0].contains("Team meeting ([email])") && !host.1[0].contains("sam@example.com"));
    }

    #[test]
    fn neither_autopilot_nor_a_switched_off_review_acts_by_itself() {
        let (mut w, notes) = world();
        let mut host = Says(NOTE, vec![]);
        runtime::set_trust(&mut w, "p", 2, "test");
        run(&mut w, &mut host, false);
        assert_eq!(w.agent("p").unwrap().status, Status::Idle, "sent on without a review");
        w.agent_mut("p").unwrap().sandbox = false;
        run(&mut w, &mut host, false);
        assert!(notes.notes.lock().unwrap().is_empty());
    }

    #[test]
    fn a_test_run_never_acts_and_says_so() {
        let (mut w, notes) = world();
        let mut host = Says(NOTE, vec![]);
        run(&mut w, &mut host, true);
        assert!(runtime::review_summary(w.agent("p").unwrap().result.as_ref().unwrap())[0].starts_with("Test run"));
        pass(&mut w, &mut host, None);
        assert!(notes.notes.lock().unwrap().is_empty());
    }

    #[test]
    fn your_edit_decides_what_is_done_and_what_the_log_says() {
        let (mut w, notes) = world();
        let mut host = Says(NOTE, vec![]);
        run(&mut w, &mut host, false);
        pass(&mut w, &mut host, Some("**Plan**\n```koy:fake-notes\nCall the dentist\n```"));
        assert_eq!(*notes.notes.lock().unwrap(), ["Call the dentist"]);
        assert!(w.log.iter().any(|e| e.text == "Approved: Fake Notes: Add the note “Call the dentist”"));
        assert!(!w.log.iter().any(|e| e.text.contains("Approved") && e.text.contains("14:00")));
    }

    #[test]
    fn after_a_restart_a_waiting_result_never_claims_to_do_nothing() {
        let (mut w, _) = world();
        run(&mut w, &mut Says(NOTE, vec![]), false);
        let mut back: World = serde_json::from_str(&serde_json::to_string(&w).unwrap()).unwrap();
        // the host hasn't added its connectors yet: listed as not carried out, never as harmless
        runtime::restore_effects(&mut back);
        let shown = runtime::review_summary(back.agent("p").unwrap().result.as_ref().unwrap());
        assert!(shown[0].starts_with("Won't be carried out"), "{shown:?}");
        back.connect(Arc::new(FakeNotes::default()));
        runtime::restore_effects(&mut back);
        assert_eq!(back.agent("p").unwrap().result.as_ref().unwrap().effects, connectors::effects(&w, "p", NOTE));
    }

    #[test]
    fn a_model_that_fails_or_says_nothing_fails_the_run() {
        let (mut w, _) = world();
        run(&mut w, &mut Says("  ", vec![]), false);
        assert_eq!(w.agent("p").unwrap().status, Status::Error);
    }
}
