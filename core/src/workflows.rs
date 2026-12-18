//! Putting agents into workflows.

use crate::model::*;

/// An agent joins a workflow as the last step; the previous last step hands off to it. It stays in any other workflow
/// it is in: an agent can be a step of several.
pub fn join(w: &mut World, agent_id: &str, wf: &str) -> Result<(), String> {
    if w.agent(agent_id).is_some_and(|a| a.owner) {
        return Err("Your Assistant looks after you, not a single workflow".into());
    }
    let f = w.workflow_mut(wf).ok_or("That workflow no longer exists")?;
    if f.agents.iter().any(|a| a == agent_id) {
        return Ok(());
    }
    let last = f.agents.last().cloned();
    f.agents.push(agent_id.into());
    let name = f.name.clone();
    if let Some(last) = last {
        if let Some(l) = w.agent_mut(&last) {
            if !l.hands_to.iter().any(|t| t == agent_id) {
                l.hands_to.push(agent_id.into());
            }
        }
    }
    let an = w.agent(agent_id).map(|a| a.name.clone()).unwrap_or_default();
    w.log("info", Some(agent_id), format!("{an} joined “{name}”"), None);
    Ok(())
}
