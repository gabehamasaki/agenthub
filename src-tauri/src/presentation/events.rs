use serde::Serialize;
use tauri::{AppHandle, Emitter};

use super::dto::{ContextUsageDto, EntryDto, LiveAgentDto, TaskDto};
use crate::{
    application::ports::{LiveAgent, OfficeEvents},
    domain::{agent::AgentId, chat::ContextUsage, conversation::Entry, task::Task},
};

pub struct TauriEvents(pub AppHandle);

impl TauriEvents {
    fn emit(&self, event: &str, payload: impl Serialize + Clone) {
        // The window may already be closed; everything shown is also stored or queryable.
        if let Err(error) = self.0.emit(event, payload) {
            eprintln!("could not emit {event}: {error}");
        }
    }
}

impl OfficeEvents for TauriEvents {
    fn task_changed(&self, task: &Task) {
        self.emit("task-changed", TaskDto::from(task));
    }

    fn entry_changed(&self, agent_id: AgentId, entry: &Entry) {
        self.emit("entry-changed", EntryDto::new(agent_id, entry));
    }

    fn agent_changed(&self, agent: &LiveAgent) {
        self.emit("agent-changed", LiveAgentDto::from(agent));
    }

    fn context_changed(&self, agent_id: AgentId, context: Option<ContextUsage>) {
        self.emit("context-changed", ContextUsageDto::new(agent_id, context));
    }
}
