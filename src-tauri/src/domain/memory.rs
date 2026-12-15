use uuid::Uuid;

use super::{agent::AgentId, project::ProjectId};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct MemoryId(pub Uuid);

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum MemoryError {
    #[error("a memory needs a title")]
    BlankTitle,
    #[error("a memory needs a text")]
    BlankBody,
}

/// A note about a project that the agents keep between chats, so they do not find it out again.
/// It belongs to the whole project, or to one agent who keeps it for themselves.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Memory {
    id: MemoryId,
    project_id: ProjectId,
    owner_id: Option<AgentId>,
    title: String,
    body: String,
    author_id: Option<AgentId>,
    usage: MemoryUsage,
    push: MemoryPush,
}

/// What lets a note reach an agent without being asked for, and when it stops being true.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MemoryPush {
    /// Globs of the files the note is about: it is put in front of an agent that works on them.
    pub scope_paths: Vec<String>,
    /// Put in front of every turn that starts a task, whatever the files.
    pub always_inject: bool,
    /// The commit that the note was written at. Files of the scope that changed since then make it
    /// `stale`.
    pub source_commit_sha: Option<String>,
    pub stale: bool,
    pub expires_at: Option<String>,
    /// How many times it was put in front of an agent. Each one also counts as a recall, so
    /// `recall_count - injected_count` is how often an agent asked for it.
    pub injected_count: u32,
}

/// When the note was last written or consulted, as stored (UTC, ISO 8601).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MemoryUsage {
    pub recall_count: u32,
    pub last_recalled_at: Option<String>,
    pub updated_at: String,
}

impl Memory {
    /// A note of the whole project.
    pub fn new(
        project_id: ProjectId,
        title: &str,
        body: &str,
        author_id: Option<AgentId>,
    ) -> Result<Self, MemoryError> {
        Self::write(project_id, None, title, body, author_id)
    }

    /// A note that one agent keeps for themselves.
    pub fn personal(
        project_id: ProjectId,
        owner_id: AgentId,
        title: &str,
        body: &str,
    ) -> Result<Self, MemoryError> {
        Self::write(project_id, Some(owner_id), title, body, Some(owner_id))
    }

    fn write(
        project_id: ProjectId,
        owner_id: Option<AgentId>,
        title: &str,
        body: &str,
        author_id: Option<AgentId>,
    ) -> Result<Self, MemoryError> {
        let (title, body) = (title.trim(), body.trim());
        if title.is_empty() {
            return Err(MemoryError::BlankTitle);
        }
        if body.is_empty() {
            return Err(MemoryError::BlankBody);
        }
        Ok(Self::restore(
            MemoryId(Uuid::new_v4()),
            project_id,
            owner_id,
            title.into(),
            body.into(),
            author_id,
            MemoryUsage::default(),
        ))
    }

    pub fn restore(
        id: MemoryId,
        project_id: ProjectId,
        owner_id: Option<AgentId>,
        title: String,
        body: String,
        author_id: Option<AgentId>,
        usage: MemoryUsage,
    ) -> Self {
        Self {
            id,
            project_id,
            owner_id,
            title,
            body,
            author_id,
            usage,
            push: MemoryPush::default(),
        }
    }

    #[must_use]
    pub fn with_push(mut self, push: MemoryPush) -> Self {
        self.push = push;
        self
    }

    pub fn push(&self) -> &MemoryPush {
        &self.push
    }

    pub fn id(&self) -> MemoryId {
        self.id
    }

    pub fn project_id(&self) -> ProjectId {
        self.project_id
    }

    /// `None` for a note of the whole project.
    pub fn owner_id(&self) -> Option<AgentId> {
        self.owner_id
    }

    pub fn title(&self) -> &str {
        &self.title
    }

    pub fn body(&self) -> &str {
        &self.body
    }

    pub fn author_id(&self) -> Option<AgentId> {
        self.author_id
    }

    pub fn usage(&self) -> &MemoryUsage {
        &self.usage
    }

    /// The titles written as `[[Title]]` in the text, in order and without repeats.
    pub fn links(&self) -> Vec<String> {
        let mut titles: Vec<String> = Vec::new();
        let mut rest = self.body.as_str();
        while let Some(start) = rest.find("[[") {
            let after = &rest[start + 2..];
            let Some(end) = after.find("]]") else {
                break;
            };
            let title = after[..end].trim();
            let is_title = !title.is_empty() && !title.contains(['\n', '[']);
            let is_new = !titles.iter().any(|known| known.eq_ignore_ascii_case(title));
            if is_title && is_new {
                titles.push(title.to_owned());
            }
            rest = &after[end + 2..];
        }
        titles
    }
}

/// The note that `[[title]]` points to when it is written in a note of `from`: that agent's own
/// note first, then the project's. A project note only reaches project notes.
pub fn resolve_link<'a>(
    memories: &'a [Memory],
    from: Option<AgentId>,
    title: &str,
) -> Option<&'a Memory> {
    let named = |owner: Option<AgentId>| {
        memories
            .iter()
            .find(|memory| memory.owner_id == owner && memory.title.eq_ignore_ascii_case(title))
    };
    from.and_then(|agent| named(Some(agent)))
        .or_else(|| named(None))
}

/// The notes whose links lead to `target`.
pub fn cited_by<'a>(memories: &'a [Memory], target: &Memory) -> Vec<&'a Memory> {
    memories
        .iter()
        .filter(|note| note.id != target.id)
        .filter(|note| {
            note.links().iter().any(|title| {
                resolve_link(memories, note.owner_id, title)
                    .is_some_and(|found| found.id == target.id)
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn note(owner: Option<AgentId>, title: &str, body: &str) -> Memory {
        let project = ProjectId(Uuid::nil());
        match owner {
            Some(agent) => Memory::personal(project, agent, title, body),
            None => Memory::new(project, title, body, None),
        }
        .unwrap()
    }

    #[test]
    fn reads_the_titles_between_double_brackets() {
        let memory = note(
            None,
            "Mapa",
            "Veja [[Deploy]] e [[ Build do Rust ]], de novo [[deploy]]. [[]] [[aberto",
        );
        assert_eq!(memory.links(), ["Deploy", "Build do Rust"]);
    }

    #[test]
    fn a_link_reaches_the_own_note_before_the_projects_and_never_another_agents() {
        let zeca = AgentId(Uuid::new_v4());
        let bento = AgentId(Uuid::new_v4());
        let memories = vec![
            note(None, "Deploy", "do projeto"),
            note(Some(zeca), "Deploy", "do Zeca"),
            note(Some(bento), "Segredo", "do Bento"),
            note(Some(zeca), "Estado", "Veja [[Deploy]] e [[Segredo]]"),
            note(None, "Mapa", "Veja [[deploy]]"),
        ];
        let of = |from, title| resolve_link(&memories, from, title).map(|found| found.body());
        assert_eq!(of(Some(zeca), "Deploy"), Some("do Zeca"));
        assert_eq!(of(None, "Deploy"), Some("do projeto"));
        assert_eq!(of(Some(zeca), "Segredo"), None);

        let titles = |target: &Memory| -> Vec<String> {
            cited_by(&memories, target)
                .iter()
                .map(|note| note.title().to_owned())
                .collect()
        };
        assert_eq!(titles(&memories[0]), ["Mapa"]);
        assert_eq!(titles(&memories[1]), ["Estado"]);
    }

    #[test]
    fn refuses_a_blank_title_or_text() {
        let project = ProjectId(Uuid::new_v4());
        assert_eq!(
            Memory::new(project, "  ", "text", None),
            Err(MemoryError::BlankTitle)
        );
        assert_eq!(
            Memory::new(project, "title", "\n", None),
            Err(MemoryError::BlankBody)
        );
    }
}
