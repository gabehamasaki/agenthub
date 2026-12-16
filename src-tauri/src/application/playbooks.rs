//! Ready-made graphs of cards for the jobs that repeat. Running one creates its cards, with the
//! waits between them, as if the CEO had proposed them and the user approved.

use super::dag_proposal::{DagNode, DagProposal};

pub struct PlaybookStep {
    pub key: &'static str,
    pub kind: &'static str,
    /// `{subject}` becomes what the person typed after the command.
    pub title: &'static str,
    pub description: &'static str,
    pub depends_on: &'static [&'static str],
    pub autonomy: &'static str,
}

pub struct Playbook {
    /// Typed as `/id`.
    pub id: &'static str,
    pub title: &'static str,
    pub steps: &'static [PlaybookStep],
}

const fn step(
    key: &'static str,
    title: &'static str,
    description: &'static str,
    depends_on: &'static [&'static str],
) -> PlaybookStep {
    PlaybookStep {
        key,
        kind: "task",
        title,
        description,
        depends_on,
        autonomy: "supervised",
    }
}

pub const PLAYBOOKS: &[Playbook] = &[
    Playbook {
        id: "bugfix",
        title: "Corrigir um bug",
        steps: &[
            step(
                "reproduce",
                "Reproduzir: {subject}",
                "Escreva um teste que falha pelo motivo do bug, sem mexer no código de produção.",
                &[],
            ),
            step(
                "fix",
                "Corrigir: {subject}",
                "Faça o teste passar com a menor mudança possível.",
                &["reproduce"],
            ),
            step(
                "verify",
                "Conferir regressões: {subject}",
                "Rode a suíte inteira e relate o que mudou.",
                &["fix"],
            ),
        ],
    },
    Playbook {
        id: "feature-tdd",
        title: "Feature com TDD",
        steps: &[
            step(
                "tests",
                "Escrever os testes: {subject}",
                "Descreva o comportamento esperado em testes que ainda falham.",
                &[],
            ),
            step(
                "implement",
                "Implementar: {subject}",
                "Faça os testes passarem sem mudar o que não foi pedido.",
                &["tests"],
            ),
            step(
                "review",
                "Revisar e limpar: {subject}",
                "Simplifique o que sobrou e confira a suíte inteira.",
                &["implement"],
            ),
        ],
    },
    Playbook {
        id: "refactor",
        title: "Refatorar com segurança",
        steps: &[
            step(
                "pin",
                "Fixar o comportamento: {subject}",
                "Cubra o código atual com testes que descrevem o que ele faz hoje.",
                &[],
            ),
            step(
                "refactor",
                "Refatorar: {subject}",
                "Mude a estrutura sem mudar o comportamento. Os testes não podem mudar.",
                &["pin"],
            ),
            step(
                "verify",
                "Conferir: {subject}",
                "Rode a suíte inteira e compare com o estado anterior.",
                &["refactor"],
            ),
        ],
    },
    Playbook {
        id: "testes-headless",
        title: "Testes sem interface",
        steps: &[
            step(
                "write",
                "Escrever os testes headless: {subject}",
                "Escreva testes que rodam sem abrir janela, no terminal.",
                &[],
            ),
            step(
                "run",
                "Rodar e relatar: {subject}",
                "Rode os testes, anexe o resultado compacto e liste o que falhou.",
                &["write"],
            ),
        ],
    },
    Playbook {
        id: "exe-de-teste",
        title: "Executável de teste",
        steps: &[
            step(
                "build",
                "Gerar o executável de teste: {subject}",
                "Gere o build de teste e diga onde ele ficou.",
                &[],
            ),
            step(
                "smoke",
                "Teste de fumaça: {subject}",
                "Abra o executável, siga o caminho principal e relate o que viu.",
                &["build"],
            ),
        ],
    },
];

pub fn find(id: &str) -> Option<&'static Playbook> {
    PLAYBOOKS.iter().find(|playbook| playbook.id == id)
}

impl Playbook {
    pub fn instantiate(&self, subject: &str) -> DagProposal {
        let nodes = self
            .steps
            .iter()
            .map(|step| DagNode {
                key: step.key.to_owned(),
                kind: step.kind.to_owned(),
                title: step.title.replace("{subject}", subject.trim()),
                description: step.description.to_owned(),
                assignee_id: None,
                depends_on: step
                    .depends_on
                    .iter()
                    .map(|key| (*key).to_owned())
                    .collect(),
                autonomy: Some(step.autonomy.to_owned()),
            })
            .collect();
        DagProposal { nodes }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_playbook_is_a_valid_graph() {
        for playbook in PLAYBOOKS {
            let proposal = playbook.instantiate("algo");
            assert!(proposal.validate().is_ok(), "{}", playbook.id);
            assert!(proposal.nodes[0].title.contains("algo"));
        }
    }

    #[test]
    fn playbook_ids_are_unique_and_lowercase_slugs() {
        let mut ids: Vec<_> = PLAYBOOKS.iter().map(|playbook| playbook.id).collect();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), PLAYBOOKS.len());
        assert!(PLAYBOOKS.iter().all(|playbook| {
            playbook
                .id
                .chars()
                .all(|c| c.is_ascii_lowercase() || c == '-')
        }));
    }
}
