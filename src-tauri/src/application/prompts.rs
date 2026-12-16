//! What the app tells the agents. The user can edit every text; the ones in `prompts/` are the
//! defaults.

use crate::domain::{
    project_skill::ProjectSkill,
    repositories::{PromptRepository, RepositoryError},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PromptKind {
    /// Sent by the app itself.
    Base,
    /// Read by the agents, through the `use_skill` tool, when they need it.
    Skill { only_ceo: bool },
}

#[derive(Debug, PartialEq, Eq)]
pub struct Prompt {
    pub id: &'static str,
    pub title: &'static str,
    pub kind: PromptKind,
    /// For a skill, agents choose by it.
    pub description: &'static str,
    /// Names that the app replaces, written between braces in the text.
    pub placeholders: &'static [&'static str],
    default_text: &'static str,
}

pub const ROLE: &Prompt = &PROMPTS[4];
pub const CEO: &Prompt = &PROMPTS[5];
pub const CONTINUATION: &Prompt = &PROMPTS[6];
pub const HANDOFF: &Prompt = &PROMPTS[7];
pub const COMPANY: &Prompt = &PROMPTS[8];
pub const DELEGATION: &Prompt = &PROMPTS[9];
pub const QA_CHECK: &Prompt = &PROMPTS[11];
pub const MEETING_ROUND: &Prompt = &PROMPTS[13];
pub const MEETING_MINUTES: &Prompt = &PROMPTS[14];
pub const MEETING_HANDOFF: &Prompt = &PROMPTS[15];
pub const MEETING_SPEECH: &Prompt = &PROMPTS[16];
pub const MEETING_ORDER: &Prompt = &PROMPTS[17];

const PROMPTS: &[Prompt] = &[
    Prompt {
        id: "onboarding",
        title: "Onboarding",
        kind: PromptKind::Skill { only_ceo: true },
        description: "Conhecer um projeto, descrevê-lo e propor o primeiro time.",
        placeholders: &[],
        default_text: include_str!("prompts/onboarding.md"),
    },
    Prompt {
        id: "hiring",
        title: "Contratação",
        kind: PromptKind::Skill { only_ceo: true },
        description: "Propor novas contratações ou mudar uma proposta em aberto.",
        placeholders: &[],
        default_text: include_str!("prompts/hiring.md"),
    },
    Prompt {
        id: "interview",
        title: "Entrevista",
        kind: PromptKind::Skill { only_ceo: true },
        description: "Entrevistar o dono, uma pergunta por vez, para entender o projeto antes de \
                      propor o time.",
        placeholders: &[],
        default_text: include_str!("prompts/interview.md"),
    },
    Prompt {
        id: "readme",
        title: "README",
        kind: PromptKind::Skill { only_ceo: false },
        description: "Escrever ou atualizar o README do projeto.",
        placeholders: &[],
        default_text: include_str!("prompts/readme.md"),
    },
    Prompt {
        id: "role",
        title: "Guaxinim do time",
        kind: PromptKind::Base,
        description: "Quem é cada guaxinim do time. Acompanha todas as mensagens.",
        placeholders: &["name", "role", "project", "brief", "instructions", "skills"],
        default_text: include_str!("prompts/role.md"),
    },
    Prompt {
        id: "ceo",
        title: "CEO",
        kind: PromptKind::Base,
        description: "Quem é o CEO. Acompanha todas as mensagens.",
        placeholders: &["name", "project", "brief", "instructions", "skills"],
        default_text: include_str!("prompts/ceo.md"),
    },
    Prompt {
        id: "continuation",
        title: "Chat novo",
        kind: PromptKind::Base,
        description: "Entrega ao chat novo a nota que o guaxinim deixou no anterior.",
        placeholders: &["note"],
        default_text: include_str!("prompts/continuation.md"),
    },
    Prompt {
        id: "handoff",
        title: "Nota de passagem",
        kind: PromptKind::Base,
        description: "Pede a nota de passagem quando o contexto do chat enche.",
        placeholders: &[],
        default_text: include_str!("prompts/handoff.md"),
    },
    Prompt {
        id: "company",
        title: "Como a empresa funciona",
        kind: PromptKind::Base,
        description: "Persona base de todos os agentes: quadro, status, planejamento, delegação e \
                      relato. Vem depois do texto de cada papel, em todas as mensagens.",
        placeholders: &[],
        default_text: include_str!("prompts/company.md"),
    },
    Prompt {
        id: "delegation",
        title: "Pedido de um colega",
        kind: PromptKind::Base,
        description: "O que o guaxinim recebe quando alguém lhe passa uma tarefa: quem pediu, o card, \
                      o pedido e como reportar.",
        placeholders: &["delegator", "card", "task"],
        default_text: include_str!("prompts/delegation.md"),
    },
    Prompt {
        id: "reporte",
        title: "Reportar",
        kind: PromptKind::Skill { only_ceo: false },
        description: "Entregar o relatório de uma tarefa passada por um colega: feito, ficou \
                      de fora, o que conferir e riscos.",
        placeholders: &[],
        default_text: include_str!("prompts/reporte.md"),
    },
    Prompt {
        id: "qa_check",
        title: "Pedido ao QA",
        kind: PromptKind::Base,
        description: "O que o QA recebe quando um card entra em teste: o card, quem o entregou e o \
                      relatório dessa pessoa.",
        placeholders: &["developer", "card", "report"],
        default_text: include_str!("prompts/qa_check.md"),
    },
    Prompt {
        id: "study",
        title: "Estudar o projeto",
        kind: PromptKind::Skill { only_ceo: true },
        description: "Estudar a fundo um projeto que já está em andamento e gravar na memória o \
                      mapa dele (arquitetura, módulos, fluxos, comandos, convenções), além de \
                      criar as skills do projeto.",
        placeholders: &[],
        default_text: include_str!("prompts/study.md"),
    },
    Prompt {
        id: "meeting_round",
        title: "Rodada de reunião",
        kind: PromptKind::Base,
        description: "O que o CEO recebe para fechar cada rodada de uma reunião de planejamento: a \
                      pauta, o resumo da rodada anterior, o que o dono disse e as falas da rodada.",
        placeholders: &["topic", "round", "summary", "owner_message", "speeches"],
        default_text: include_str!("prompts/meeting_round.md"),
    },
    Prompt {
        id: "meeting_minutes",
        title: "Ata da reunião",
        kind: PromptKind::Base,
        description: "O que o CEO recebe quando o dono encerra a reunião: escrever a ata para \
                      aprovação.",
        placeholders: &["topic", "transcript"],
        default_text: include_str!("prompts/meeting_minutes.md"),
    },
    Prompt {
        id: "meeting_handoff",
        title: "Ata aprovada",
        kind: PromptKind::Base,
        description: "O que o CEO recebe quando o dono aprova a ata: criar os cards e passá-los \
                      ao time.",
        placeholders: &["topic", "minutes"],
        default_text: include_str!("prompts/meeting_handoff.md"),
    },
    Prompt {
        id: "meeting_speech",
        title: "Fala na reunião",
        kind: PromptKind::Base,
        description: "O que cada diretor recebe na sua vez de falar numa rodada: a pauta, o \
                      resumo da rodada anterior, o que o dono disse e as falas dos colegas que \
                      falaram antes.",
        placeholders: &[
            "topic",
            "round",
            "speaker",
            "summary",
            "owner_message",
            "earlier",
        ],
        default_text: include_str!("prompts/meeting_speech.md"),
    },
    Prompt {
        id: "meeting_order",
        title: "Ordem de fala na reunião",
        kind: PromptKind::Base,
        description: "O que o CEO recebe a cada fala do dono numa reunião: escolher quem fala na \
                      rodada e em que ordem, com base no que o dono disse.",
        placeholders: &["topic", "round", "directors", "summary", "owner_message"],
        default_text: include_str!("prompts/meeting_order.md"),
    },
    // New prompts go at the end: the constants above point at fixed positions.
    Prompt {
        id: "dag_proposal",
        title: "Proposta de grafo de cards",
        kind: PromptKind::Skill { only_ceo: true },
        description: "Propor vários cards que dependem uns dos outros, para o dono aprovar de \
                      uma vez.",
        placeholders: &[],
        default_text: include_str!("prompts/dag_proposal.md"),
    },
];

#[derive(Debug, thiserror::Error)]
pub enum PromptError {
    #[error("unknown prompt: {0}")]
    NotFound(String),
    #[error("a prompt cannot be blank")]
    Blank,
    #[error(transparent)]
    Repository(#[from] RepositoryError),
}

/// A prompt as it is in use.
pub struct CurrentPrompt {
    pub prompt: &'static Prompt,
    pub text: String,
    pub is_edited: bool,
}

pub fn list_prompts(store: &impl PromptRepository) -> Result<Vec<CurrentPrompt>, RepositoryError> {
    PROMPTS
        .iter()
        .map(|prompt| {
            let edited = store.edited_prompt(prompt.id)?;
            Ok(CurrentPrompt {
                prompt,
                is_edited: edited.is_some(),
                text: edited.unwrap_or_else(|| prompt.default_text.to_owned()),
            })
        })
        .collect()
}

/// The default text is not stored, so that it keeps following the app's own version.
pub fn save_prompt(store: &impl PromptRepository, id: &str, text: &str) -> Result<(), PromptError> {
    let prompt = PROMPTS
        .iter()
        .find(|prompt| prompt.id == id)
        .ok_or_else(|| PromptError::NotFound(id.into()))?;
    if text.trim().is_empty() {
        return Err(PromptError::Blank);
    }
    if text.trim() == prompt.default_text.trim() {
        return Ok(store.forget_prompt(id)?);
    }
    Ok(store.save_prompt(id, text)?)
}

pub fn reset_prompt(store: &impl PromptRepository, id: &str) -> Result<(), RepositoryError> {
    store.forget_prompt(id)
}

/// The CLIs take a message that starts with "/" for one of their own commands, so the skills that
/// the user names as `/name` are listed in a line before the message.
pub fn name_requested_skills(text: &str, is_ceo: bool, project_skills: &[ProjectSkill]) -> String {
    let named: Vec<_> = text
        .split_whitespace()
        .filter_map(|word| word.strip_prefix('/'))
        .map(|word| word.trim_end_matches(|c: char| !c.is_alphanumeric()))
        .collect();
    let requested: Vec<_> = skills_for(is_ceo)
        .map(|skill| skill.id)
        .chain(project_skills.iter().map(ProjectSkill::name))
        .filter(|name| named.contains(name))
        .collect();
    if requested.is_empty() {
        return text.to_owned();
    }
    format!(
        "Skills pedidas: {}. Leia cada uma com use_skill antes de começar.\n\n{text}",
        requested.join(", ")
    )
}

pub fn skills_for(is_ceo: bool) -> impl Iterator<Item = &'static Prompt> {
    PROMPTS.iter().filter(move |prompt| match prompt.kind {
        PromptKind::Base => false,
        PromptKind::Skill { only_ceo } => is_ceo || !only_ceo,
    })
}

/// The text in use, with each `{name}` replaced by its value.
pub fn render(
    store: &impl PromptRepository,
    prompt: &Prompt,
    values: &[(&str, &str)],
) -> Result<String, RepositoryError> {
    let mut text = store
        .edited_prompt(prompt.id)?
        .unwrap_or_else(|| prompt.default_text.to_owned());
    for (name, value) in values {
        text = text.replace(&format!("{{{name}}}"), value.trim());
    }
    // An empty value leaves its blank lines behind.
    while text.contains("\n\n\n") {
        text = text.replace("\n\n\n", "\n\n");
    }
    Ok(text.trim().to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_the_skills_that_the_agent_may_use() {
        let text = "Escreva o /readme, depois /hiring. Pasta /tmp/x";
        assert_eq!(
            name_requested_skills(text, false, &[]),
            format!(
                "Skills pedidas: readme. Leia cada uma com use_skill antes de começar.\n\n{text}"
            )
        );
        assert!(
            name_requested_skills(text, true, &[]).starts_with("Skills pedidas: hiring, readme.")
        );
        assert_eq!(
            name_requested_skills("Sem skill: a/readme", true, &[]),
            "Sem skill: a/readme"
        );
    }
}
