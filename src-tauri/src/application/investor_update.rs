use std::collections::BTreeMap;

use crate::domain::work_item::{WorkItem, WorkItemStatus};

/// Where each card of a project stood when the last update was made.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Snapshot {
    statuses: BTreeMap<u32, WorkItemStatus>,
}

impl Snapshot {
    pub fn of(cards: &[WorkItem]) -> Self {
        let statuses = cards
            .iter()
            .map(|card| (card.number(), card.status()))
            .collect();
        Self { statuses }
    }
}

/// An agent with a task running, and the card it carries out, if any.
pub struct Working {
    pub agent: String,
    pub card_number: Option<u32>,
}

/// The update the CEO gives the user, built from the board alone so it costs no tokens.
/// `None` when no card moved since `previous`: there is nothing new to report.
pub fn investor_update(
    previous: &Snapshot,
    cards: &[WorkItem],
    working: &[Working],
) -> Option<String> {
    let moved: Vec<String> = cards
        .iter()
        .filter_map(|card| describe_move(previous, card))
        .collect();
    if moved.is_empty() {
        return None;
    }
    let mut text = format!("**Repasse do CEO**\n\n**O que andou**\n{}", bullets(&moved));
    if !working.is_empty() {
        let now: Vec<String> = working.iter().map(describe_work).collect();
        text.push_str(&format!("\n\n**Em andamento agora**\n{}", bullets(&now)));
    }
    Some(text)
}

fn describe_move(previous: &Snapshot, card: &WorkItem) -> Option<String> {
    let label = format!("#{} {}", card.number(), card.title());
    let Some(before) = previous.statuses.get(&card.number()) else {
        return Some(format!(
            "{label}: novo card ({})",
            status_name(card.status())
        ));
    };
    if *before == card.status() {
        return None;
    }
    let ending = if before.is_rejection(card.status()) {
        " (voltou para ajustes)"
    } else {
        ""
    };
    Some(format!(
        "{label}: {} → {}{ending}",
        status_name(*before),
        status_name(card.status())
    ))
}

fn describe_work(working: &Working) -> String {
    match working.card_number {
        Some(number) => format!("{} no card #{number}", working.agent),
        None => format!("{} numa tarefa", working.agent),
    }
}

fn bullets(lines: &[String]) -> String {
    lines
        .iter()
        .map(|line| format!("- {line}"))
        .collect::<Vec<_>>()
        .join("\n")
}

fn status_name(status: WorkItemStatus) -> &'static str {
    match status {
        WorkItemStatus::Backlog => "Backlog",
        WorkItemStatus::Todo => "A fazer",
        WorkItemStatus::InProgress => "Em desenvolvimento",
        WorkItemStatus::Testing => "Em teste",
        WorkItemStatus::ReadyToDeploy => "Pronto para entrega",
        WorkItemStatus::Done => "Concluído",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::{
        project::ProjectId,
        work_item::{NewWorkItem, WorkItemKind},
    };
    use uuid::Uuid;

    fn card(number: u32, status: WorkItemStatus) -> WorkItem {
        let mut card = WorkItem::create(NewWorkItem {
            project_id: ProjectId(Uuid::nil()),
            number,
            kind: WorkItemKind::Task,
            title: "Login",
            description: "",
            parent: None,
            assignee_id: None,
            reporter_id: None,
        })
        .unwrap();
        card.move_to(status);
        card
    }

    #[test]
    fn says_nothing_when_no_card_moved() {
        let cards = [card(1, WorkItemStatus::Todo)];
        assert_eq!(investor_update(&Snapshot::of(&cards), &cards, &[]), None);
    }

    #[test]
    fn reports_moves_new_cards_and_who_is_working() {
        let before = Snapshot::of(&[card(1, WorkItemStatus::InProgress)]);
        let cards = [
            card(1, WorkItemStatus::Testing),
            card(2, WorkItemStatus::Todo),
        ];
        let working = [Working {
            agent: "Ana".into(),
            card_number: Some(2),
        }];
        let text = investor_update(&before, &cards, &working).unwrap();
        assert!(text.contains("- #1 Login: Em desenvolvimento → Em teste"));
        assert!(text.contains("- #2 Login: novo card (A fazer)"));
        assert!(text.contains("- Ana no card #2"));
    }

    #[test]
    fn flags_a_card_sent_back() {
        let before = Snapshot::of(&[card(1, WorkItemStatus::Testing)]);
        let text = investor_update(&before, &[card(1, WorkItemStatus::InProgress)], &[]).unwrap();
        assert!(text.contains("(voltou para ajustes)"));
    }
}
