//! A colleague helping inside the worktree of the asker's run (`handoff_assist`).

use super::*;
use crate::{
    application::ports::{PermissionKind, PermissionOption},
    domain::conversation::ToolKind,
    orchestration::{
        peer_collab::{HandoffStep, plan_handoff},
        workflow_engine::AutonomyMode,
    },
};

const APPROVE: &str = "approve";
const REJECT: &str = "reject";

/// What a colleague is told when they are asked to write in someone else's worktree.
const ASSIST_INSTRUCTIONS: &str = "Um colega pediu a sua ajuda numa parte do trabalho dele, e você \\
está na cópia de trabalho dele (worktree). Faça só o que ele pediu, nos arquivos desta pasta, sem \\
commitar e sem mexer em mais nada. Ao terminar, responda em poucas linhas com o que mudou e em \\
quais arquivos.";

impl<S: WorkStore, R: AgentRuntime, E: OfficeEvents> TaskRunner<S, R, E> {
    /// `task` is done by `peer_id` in the worktree of the run that `seat` is working on. The
    /// answer is what the colleague says they did, to be checked by the asker.
    pub(super) async fn handoff_assist(
        self: &Arc<Self>,
        seat: Seat,
        peer_id: AgentId,
        task: &str,
    ) -> Result<String, TaskRunnerError> {
        let task = task.trim();
        if task.is_empty() {
            return Err(PeerError::BlankQuestion.into());
        }
        let origin = self.working_task_of(seat)?;
        let asker = self.find_agent(seat.agent_id)?;
        let peer = self.find_agent(peer_id)?;
        let project = ProjectRepository::find(&*self.store, seat.project_id)?
            .ok_or(TaskRunnerError::ProjectNotFound)?;
        if !peer.works_on(&project) {
            return Err(TaskRunnerError::AgentOutsideProject);
        }
        CallChain::started_by(asker.id()).ask(&peer)?;
        check_budget(self.store.peer_calls_of_task(origin.id())?)?;

        let card = origin.work_item();
        let run = match card {
            Some(card) => self.store.working_run_of_item(card)?,
            None => None,
        };
        let mode = match card {
            Some(card) => self.store.autonomy_of(card)?,
            None => AutonomyMode::Ask,
        };
        let step = plan_handoff(run.as_ref(), mode)?;
        let run = run.ok_or(PeerError::NoWorktree)?;
        let worktree = run.worktree_path.clone().ok_or(PeerError::NoWorktree)?;

        // The lock is taken before the approval, so two helpers do not both ask the user and then
        // write over each other.
        let lock = Arc::clone(
            self.assists
                .lock()
                .expect("an assist panicked")
                .entry(run.id)
                .or_default(),
        );
        let _writing = lock.lock().await;

        if step == HandoffStep::AskApproval {
            let question = approval_question(&asker, &peer, task);
            let answer = self.ask_owner(seat, question).await;
            if answer.as_deref() != Some(APPROVE) {
                return Err(TaskRunnerError::AssistRefused(peer.profile().name.clone()));
            }
        }
        // Whatever the colleague does can be undone from here.
        let label = format!("antes da ajuda de {}", peer.profile().name);
        self.workspaces
            .checkpoint(&*self.store, &run, &label)
            .map_err(|error| workflow_failure(error.into()))?;

        let peer_seat = Seat::of(&peer, &project);
        let role = self.role_instructions(&peer, &project, None)?;
        let request = TurnRequest {
            seat: peer_seat,
            provider: peer.profile().provider,
            model: peer.profile().model.clone(),
            directory: worktree.clone(),
            role_instructions: format!("{role}\\n\\n{ASSIST_INSTRUCTIONS}"),
            session_id: None,
            prompt: format!(
                "{} ({}) pede a sua ajuda:\\n\\n{task}",
                asker.profile().name,
                asker.profile().role_title
            ),
        };
        let policy = SandboxRepository::denied_commands(&*self.store, project.id()).unwrap_or_else(
            |error| {
                eprintln!("could not read the project's sandbox rules: {error}");
                SandboxPolicy::default()
            },
        );
        let listener = Arc::new(AssistListener {
            text: TextListener::default(),
            worktree,
            policy,
        });
        let outcome = self
            .runtime
            .run_turn(request, CancellationToken::new(), Arc::clone(&listener))
            .await;
        let spends = listener.text.spends();
        if !spends.is_empty() {
            self.store.record_spend(peer_seat, origin.id(), &spends)?;
        }
        let answer = listener.text.text().trim().to_owned();
        if outcome? != TurnOutcome::Completed || answer.is_empty() {
            return Err(TaskRunnerError::NoPeerAnswer(peer.profile().name.clone()));
        }
        self.store.record_peer_interaction(&PeerInteraction {
            run_id: Some(run.id),
            task_id: Some(origin.id()),
            from: asker.id(),
            to: peer.id(),
            question: task.to_owned(),
            answer: answer.clone(),
        })?;
        Ok(shorten_result(&answer))
    }

    fn working_task_of(&self, seat: Seat) -> Result<Task, TaskRunnerError> {
        let task_id = self
            .floor()
            .desks
            .get(&seat)
            .filter(|desk| !desk.cancel.is_cancelled())
            .map(|desk| desk.task_id)
            .ok_or(TaskRunnerError::NotWorking)?;
        self.store
            .find_task(task_id)?
            .ok_or(TaskRunnerError::TaskNotFound)
    }

    fn find_agent(&self, id: AgentId) -> Result<Agent, TaskRunnerError> {
        AgentRepository::find(&*self.store, id)?.ok_or(TaskRunnerError::AgentNotFound)
    }
}

fn approval_question(asker: &Agent, peer: &Agent, task: &str) -> PermissionQuestion {
    PermissionQuestion {
        tool_kind: ToolKind::Other,
        title: format!(
            "{} quer a ajuda de {} no trabalho dele",
            asker.profile().name,
            peer.profile().name
        ),
        detail: Some(task.to_owned()),
        changes: Vec::new(),
        paths: Vec::new(),
        options: vec![
            PermissionOption {
                id: APPROVE.into(),
                label: "Deixar ajudar".into(),
                kind: PermissionKind::AllowOnce,
            },
            PermissionOption {
                id: REJECT.into(),
                label: "Não".into(),
                kind: PermissionKind::RejectOnce,
            },
        ],
    }
}

/// Lets the colleague write inside the worktree and nowhere else, without bothering the user: the
/// user already said yes to the help itself.
struct AssistListener {
    text: TextListener,
    worktree: std::path::PathBuf,
    policy: SandboxPolicy,
}

impl TurnObserver for AssistListener {
    fn on_update(&self, update: TurnUpdate) {
        self.text.on_update(update);
    }

    async fn ask_permission(&self, question: PermissionQuestion) -> Option<String> {
        let allowed = denied_command(&self.policy, &question).is_none()
            && goes_ahead(Permissions::InsideProject, &self.worktree, &question);
        match (allowed, question.allow_option()) {
            (true, Some(option)) => Some(option.to_owned()),
            _ => question.reject_option(),
        }
    }
}
