//! A run from start to finish with a pretend model and pretend apps: nothing leaves this program.
//!
//!     cargo run --example review

use koy_agents_core::driver::{carry_out, Answer, Host};
use koy_agents_core::runtime::{self, Out};
use koy_agents_core::samples::{FakeCalendar, FakeNotes};
use koy_agents_core::{chat, seed};
use std::sync::Arc;

struct PretendModel;

impl Host for PretendModel {
    fn ask(&mut self, model: &str, system: &str, message: &str) -> Result<Answer, String> {
        println!("  (asked {model}; the calendar it got reads: {})", message.lines().find(|l| l.contains("Team meeting")).unwrap_or("nothing"));
        // a real model follows the owner's rules from the prompt; this one only knows how to leave a point out
        let short = system.contains("- Keep it to 2 points");
        let mut text = String::from("**Your day**\n- Team meeting at 09:30\n- Dentist at 14:00\n");
        if !short {
            text.push_str("- The evening is free\n");
        }
        text.push_str("\n```koy:fake-notes\nLeave for the dentist at 13:30\n```");
        Ok(Answer { text, tokens: 900 })
    }
}

fn main() -> Result<(), String> {
    let mut rng = rand::thread_rng();
    let mut w = seed::new_world();
    let notes = Arc::new(FakeNotes::default());
    w.connect(notes.clone());
    w.connect(Arc::new(FakeCalendar));
    w.keys.insert("anthropic".into(), true); // pretend a key is saved

    let said = "Create an agent called Planner that plans my day from Fake Calendar and Fake Notes every morning";
    println!("You: {said}\n\n{}\n", chat::respond(&mut w, said).text);
    let id = chat::named(&w, "Planner").ok_or("no Planner")?;

    println!("1. It runs, and its result waits for you");
    carry_out(&mut w, vec![Out::Start { id: id.clone(), dry: false, wf: None }], &mut PretendModel, &mut rng);
    show(&w, &id);

    println!("2. You ask for a redo: “Keep it to 2 points”");
    let out = runtime::sb_redo(&mut w, &id, "Keep it to 2 points", None)?;
    carry_out(&mut w, out, &mut PretendModel, &mut rng);
    show(&w, &id);

    println!("3. You approve it. Notes before: {}", notes.notes.lock().unwrap().len());
    let out = runtime::sb_pass(&mut w, &id, "", None)?;
    carry_out(&mut w, out, &mut PretendModel, &mut rng);
    println!("   Notes after: {:?}\n\nThe log, newest first:", notes.notes.lock().unwrap());
    for e in w.log.iter().take(6) {
        println!("  [{}] {}", e.level, e.text);
    }
    Ok(())
}

fn show(w: &koy_agents_core::model::World, id: &str) {
    let Some(r) = w.agent(id).and_then(|a| a.result.as_ref()) else { return };
    println!("\n{}\n\n  If you approve:", r.text);
    runtime::review_summary(r).iter().for_each(|l| println!("  → {l}"));
    println!("  Checks:");
    r.checks.iter().for_each(|c| println!("  {} {}", if c.ok { "✓" } else { "✗" }, c.text));
    println!();
}
