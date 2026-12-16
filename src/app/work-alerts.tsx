import { Button } from "hamasakis-ui/button";
import { Textarea } from "hamasakis-ui/form";
import { type QueryClient, useQueryClient } from "@tanstack/react-query";
import { listen } from "@tauri-apps/api/event";
import { getCurrentWindow, UserAttentionType } from "@tauri-apps/api/window";
import { isPermissionGranted, requestPermission, sendNotification } from "@tauri-apps/plugin-notification";
import { useCallback, useEffect, useRef, useState } from "react";
import { Markdown } from "../components/markdown";
import type { Agent } from "../features/agents/types/agent";
import type { LiveAgent } from "../features/agents/types/live-agent";
import { describeRetry } from "../features/agents/utils/describe-activity";
import { useStartTask } from "../features/conversation/api/conversation";
import { cycleReportKey, readCycleReport } from "../features/conversation/api/cycle-report";
import { CycleReport } from "../features/conversation/components/cycle-report";
import type { Task } from "../features/conversation/types/conversation";
import type { Choice } from "../utils/choices";
import { describeFailure } from "../features/conversation/utils/describe-failure";
import { finishMessage } from "../features/conversation/utils/finish-message";
import type { Project } from "../features/projects/api/projects";
import { callCommand } from "../lib/tauri";
import { playSound, type Sound } from "../lib/sounds";

const SOUND_OF: Record<Alert["kind"], Sound> = {
  stopped: "failed",
  finished: "finished",
  paused: "paused",
  resumed: "resumed",
  update: "resumed",
  meeting: "meeting",
};

/** Time to see whether an agent that went back to work after a pause really got the limit back. */
const RESUME_AFTER_MS = 30_000;

interface Alert {
  /** Tells the alerts apart: the task that raised it, or the seat that waits for the limit. */
  id: string;
  /** What the report is about. Absent for what has no report. */
  taskId: string | null;
  projectId: string;
  /** Who the user answers to: whoever had the task. */
  agentId: string;
  kind: "stopped" | "finished" | "paused" | "resumed" | "update" | "meeting";
  title: string;
  body: string;
  /** What the agent reported when the cycle finished, in Markdown. */
  message: string;
  /** The ways forward that the agent offered. */
  choices: Choice[];
}

interface InvestorUpdate {
  projectId: string;
  ceoId: string;
  text: string;
}

interface WorkAlertsProps {
  /** Kept as read, so that an unchanged list does not listen again. */
  projects: Project[] | undefined;
  onOpenDocument: (path: string) => void;
  /** Takes the user to the chat with the agent, to answer in their own words. */
  onOpenConversation: (projectId: string, agentId: string) => void;
  /** Takes the user to the meeting room of the project. */
  onOpenMeeting: (projectId: string) => void;
}

/**
 * Tells the user, in the app and in the system, when a task stops before finishing and when the
 * request they made is done, with everything that was delegated for it. The agent who answers
 * to the user, usually the CEO, comes back with the result and the ways to go on, as buttons.
 */
export function WorkAlerts({ projects, onOpenDocument, onOpenConversation, onOpenMeeting }: WorkAlertsProps) {
  const queryClient = useQueryClient();
  const startTask = useStartTask();
  const [alerts, setAlerts] = useState<Alert[]>([]);
  const [reportOf, setReportOf] = useState<string | null>(null);
  const finishedAlerted = useRef(new Set<string>());
  const projectsRef = useRef(projects);
  useEffect(() => {
    projectsRef.current = projects;
  }, [projects]);

  const show = useCallback((alert: Alert) => {
    playSound(SOUND_OF[alert.kind]);
    // The meeting is waiting for the owner: its alert goes on top of the others.
    setAlerts((current) => {
      const others = current.filter(({ id }) => id !== alert.id);
      return alert.kind === "meeting" ? [alert, ...others] : [...others, alert];
    });
    notifySystem(alert).catch((error: unknown) => console.error("could not notify the user", error));
  }, []);

  useEffect(() => {
    const listening = listen<Task>("task-changed", ({ payload: task }) => {
      const kind = alertKind(task);
      if (!kind) return;
      // The task is saved again after it ends, and each save would sound the alert once more.
      if (kind === "finished") {
        if (finishedAlerted.current.has(task.id)) return;
        finishedAlerted.current.add(task.id);
      }
      void (async () => {
        // Read now, so the report does not show what was cached before the task ended.
        const report = await queryClient.fetchQuery({
          queryKey: cycleReportKey(task.id),
          queryFn: () => readCycleReport(task.id),
          staleTime: 0,
        });
        const reported = report.find(({ id }) => id === task.id);
        const agentName = reported?.agentName ?? "Um guaxinim";
        const room = projects?.find(({ id }) => id === task.projectId)?.name ?? "um projeto";
        const meeting =
          kind === "finished"
            ? await callCommand<{ meetingId: string; awaitsOwner: boolean } | null>("meeting_of_task", { taskId: task.id })
            : null;
        if (meeting) {
          // The speeches that come before the summary show up in the meeting, with no alert.
          if (meeting.awaitsOwner) {
            show(describeMeetingAlert(task, agentName, room, finishMessage(reported?.entries ?? []).text));
          }
          return;
        }
        const alert = describeAlert(kind, task, agentName, room, finishMessage(reported?.entries ?? []), report.length > 1);
        show(alert);
      })().catch((error: unknown) => console.error("could not alert the user", error));
    });
    return () => {
      void listening.then((stopListening) => stopListening());
    };
  }, [projects, queryClient, show]);

  // The CEO reports on the team by itself. While the user is looking at the app it does not interrupt.
  useEffect(() => {
    const listening = listen<InvestorUpdate>("investor-update", ({ payload: update }) => {
      void (async () => {
        if (await getCurrentWindow().isFocused()) return;
        const room = projectsRef.current?.find(({ id }) => id === update.projectId)?.name ?? "um projeto";
        show({
          id: `update-${update.projectId}`,
          taskId: null,
          projectId: update.projectId,
          agentId: update.ceoId,
          kind: "update",
          title: `Repasse do CEO em ${room}`,
          body: update.text.replace(/[*#]/g, "").slice(0, 240),
          message: update.text,
          choices: [],
        });
      })().catch((error: unknown) => console.error("could not show the CEO's update", error));
    });
    return () => {
      void listening.then((stopListening) => stopListening());
    };
  }, [show]);

  // An agent whose plan ran out waits and goes on by itself: tell when it stops and when it is back.
  useEffect(() => {
    const paused = new Map<string, ReturnType<typeof setTimeout> | null>();
    const waitingForApproval = new Map<string, number>();
    const roomOf = (live: LiveAgent) =>
      projectsRef.current?.find(({ id }) => id === live.projectId)?.name ?? "um projeto";
    const listening = listen<LiveAgent>("agent-changed", ({ payload: live }) => {
      if (live.permissions.length > (waitingForApproval.get(live.id) ?? 0)) playSound("approval");
      waitingForApproval.set(live.id, live.permissions.length);
      const resumeTimer = paused.get(live.id);
      if (live.activity.type === "waitingForLimit") {
        if (resumeTimer) clearTimeout(resumeTimer);
        // Each new attempt that fails comes back here, and it is still the same pause.
        if (!paused.has(live.id)) {
          show(describeLimitAlert("paused", live, findAgentName(queryClient, live.agentId), roomOf(live)));
        }
        paused.set(live.id, null);
        return;
      }
      if (!paused.has(live.id)) return;
      if (live.activity.type === "idle") {
        if (resumeTimer) clearTimeout(resumeTimer);
        paused.delete(live.id);
        return;
      }
      if (resumeTimer) return;
      const resumed = setTimeout(() => {
        paused.delete(live.id);
        show(describeLimitAlert("resumed", live, findAgentName(queryClient, live.agentId), roomOf(live)));
      }, RESUME_AFTER_MS);
      paused.set(live.id, resumed);
    });
    return () => {
      for (const timer of paused.values()) if (timer) clearTimeout(timer);
      void listening.then((stopListening) => stopListening());
    };
  }, [queryClient, show]);

  function dismiss(id: string) {
    setAlerts((current) => current.filter((alert) => alert.id !== id));
  }

  function openReport({ id, taskId }: Alert) {
    dismiss(id);
    setReportOf(taskId);
  }

  function answer({ id, projectId, agentId }: Alert, description: string) {
    dismiss(id);
    startTask.mutate({ projectId, agentId, description });
    onOpenConversation(projectId, agentId);
  }

  return (
    <>
      {alerts.length > 0 && !reportOf && (
        <AlertDialog
          alerts={alerts}
          isAnswering={startTask.isPending}
          onOpenDocument={onOpenDocument}
          onDismiss={dismiss}
          onOpenReport={openReport}
          onAnswer={answer}
          onOpenConversation={(alert) => {
            dismiss(alert.id);
            if (alert.kind === "meeting") onOpenMeeting(alert.projectId);
            else onOpenConversation(alert.projectId, alert.agentId);
          }}
        />
      )}
      {reportOf && (
        <CycleReport taskId={reportOf} onOpenDocument={onOpenDocument} onClose={() => setReportOf(null)} />
      )}
    </>
  );
}

interface AlertDialogProps {
  alerts: Alert[];
  isAnswering: boolean;
  onOpenDocument: (path: string) => void;
  onDismiss: (id: string) => void;
  onOpenReport: (alert: Alert) => void;
  onAnswer: (alert: Alert, description: string) => void;
  onOpenConversation: (alert: Alert) => void;
}

/** In the middle of the screen, over a dimmed backdrop: the user switches between alerts by hand. */
function AlertDialog({ alerts, isAnswering, onOpenDocument, onDismiss, onOpenReport, onAnswer, onOpenConversation }: AlertDialogProps) {
  const dialog = useRef<HTMLDialogElement>(null);
  const [position, setPosition] = useState(0);
  useEffect(() => {
    if (!dialog.current?.open) dialog.current?.showModal();
  }, []);

  const index = Math.min(position, alerts.length - 1);
  const alert = alerts[index];
  const hasMany = alerts.length > 1;

  return (
    <dialog
      ref={dialog}
      className={`window work-alert-dialog${alert.kind === "stopped" ? " is-error" : ""}${alert.kind === "meeting" ? " is-meeting" : ""}`}
      aria-label="Avisos"
      onCancel={(event) => {
        event.preventDefault();
        onDismiss(alert.id);
      }}
    >
      <section role={alert.kind === "stopped" ? "alert" : "status"} className="work-alert">
        <h2 className="window-title">{alert.title}</h2>
        {alert.message ? (
          <div className="work-alert-message">
            <Markdown text={alert.message} onOpenDocument={onOpenDocument} />
          </div>
        ) : (
          <p>{alert.body}</p>
        )}
        {alert.choices.length > 0 && (
          <div className="choices" role="group" aria-label="Como seguir">
            {alert.choices.map(({ label, isRecommended }) => (
              <Button
                key={label}
                type="button"
                variant={isRecommended ? "primary" : "default"}
                className="inline-flex items-center gap-2 text-left"
                disabled={isAnswering}
                onClick={() => onAnswer(alert, label)}
              >
                {label}
                {isRecommended && <span className="border-2 border-current px-1.5 text-xs font-bold uppercase">recomendado</span>}
              </Button>
            ))}
          </div>
        )}
        {alert.kind === "finished" && (
          <ReplyBox key={alert.id} disabled={isAnswering} onSend={(text) => onAnswer(alert, text)} />
        )}
        <footer className="actions">
          <Button type="button" onClick={() => onOpenConversation(alert)}>
            {alert.kind === "meeting" ? "Voltar à reunião" : "Abrir conversa"}
          </Button>
          {alert.taskId && alert.kind !== "meeting" && (
            <Button type="button" onClick={() => onOpenReport(alert)}>
              Ver relatório
            </Button>
          )}
          <Button type="button" onClick={() => onDismiss(alert.id)}>
            {hasMany ? "Próximo" : "Fechar"}
          </Button>
        </footer>
        {hasMany && (
          <nav className="work-alert-nav" aria-label="Avisos pendentes">
            <Button type="button" size="sm" aria-label="Aviso anterior" disabled={index === 0} onClick={() => setPosition(index - 1)}>
              ‹
            </Button>
            <span aria-live="polite">
              {index + 1} de {alerts.length}
            </span>
            <Button
              type="button"
              size="sm"
              aria-label="Próximo aviso"
              disabled={index === alerts.length - 1}
              onClick={() => setPosition(index + 1)}
            >
              ›
            </Button>
          </nav>
        )}
      </section>
    </dialog>
  );
}

/** Answers right in the dialog, so the user does not have to go to the chat to type. */
function ReplyBox({ disabled, onSend }: { disabled: boolean; onSend: (text: string) => void }) {
  const [text, setText] = useState("");
  const reply = text.trim();
  return (
    <form
      className="work-alert-reply"
      onSubmit={(event) => {
        event.preventDefault();
        if (reply) onSend(reply);
      }}
    >
      <Textarea
        aria-label="Sua resposta"
        placeholder="Ou responda com suas palavras…"
        value={text}
        rows={2}
        onChange={(event) => setText(event.target.value)}
        onKeyDown={(event) => {
          if (event.key === "Enter" && (event.ctrlKey || event.metaKey)) event.currentTarget.form?.requestSubmit();
        }}
      />
      <Button type="submit" variant="primary" disabled={disabled || !reply}>
        Enviar
      </Button>
    </form>
  );
}

/** Any task that fails stops the work; only the user's own task closes the cycle. */
function alertKind(task: Task): Alert["kind"] | null {
  if (task.status === "failed") return "stopped";
  if (task.status === "done" && task.delegatorId === null) return "finished";
  return null;
}

function describeAlert(
  kind: Alert["kind"],
  task: Task,
  agentName: string,
  room: string,
  report: { text: string; choices: Choice[] },
  /** Whether the agent passed work on: otherwise it only answered, such as with a plan to approve. */
  hadTeamWork: boolean,
): Alert {
  const base = { id: task.id, taskId: task.id, projectId: task.projectId, agentId: task.assigneeId, kind };
  if (task.status === "failed") {
    return {
      ...base,
      title: `${agentName} parou em ${room}`,
      body: `${describeFailure(task.failure)} Abra a conversa para enviar de novo.`,
      message: "",
      choices: [],
    };
  }
  const message = report.text.trim();
  const decision = report.choices.length > 0 ? " Escolha como seguir no AgentHub." : " Veja o relatório no AgentHub.";
  return {
    ...base,
    title: hadTeamWork ? `Ciclo concluído em ${room}` : `${agentName} respondeu em ${room}`,
    body: `${agentName}: ${shorten(message || task.description)}${decision}`,
    message,
    choices: report.choices,
  };
}

function describeMeetingAlert(task: Task, agentName: string, room: string, text: string): Alert {
  const message = text.trim();
  return {
    id: `meeting-${task.id}`,
    taskId: task.id,
    projectId: task.projectId,
    agentId: task.assigneeId,
    kind: "meeting",
    title: `Reunião em ${room}: sua vez`,
    body: `${agentName}: ${shorten(message)} A reunião espera por você.`,
    message,
    choices: [],
  };
}

function describeLimitAlert(kind: "paused" | "resumed", live: LiveAgent, agentName: string, room: string): Alert {
  const base = { id: `limit-${live.id}`, taskId: null, projectId: live.projectId, agentId: live.agentId, kind };
  const message = "";
  const choices: Choice[] = [];
  if (live.activity.type === "waitingForLimit") {
    return {
      ...base,
      title: `${agentName} está esperando o limite de uso voltar`,
      body: `O limite de uso acabou em ${room}. A tarefa continua sozinha, e ele tenta de novo ${describeRetry(live.activity.retryAtMs)}.`,
      message,
      choices,
    };
  }
  return {
    ...base,
    title: `${agentName} voltou ao trabalho`,
    body: `O limite de uso voltou em ${room}, e a tarefa seguiu de onde parou.`,
    message,
    choices,
  };
}

/** Whoever the agents of the screen say it is, since the event only carries the id. */
export function findAgentName(queryClient: QueryClient, agentId: string): string {
  const lists = queryClient.getQueriesData<Agent | Agent[] | null>({ queryKey: ["agents"] });
  const agents = lists.flatMap(([, data]) => (Array.isArray(data) ? data : data ? [data] : []));
  return agents.find(({ id }) => id === agentId)?.name ?? "Um guaxinim";
}

function shorten(text: string): string {
  const line = text.split("\n").find((line) => line.trim() !== "") ?? "";
  return line.length > 140 ? `${line.slice(0, 139)}…` : line;
}

/**
 * Only when the user is not looking at the app, whether it is hidden, minimized or behind another
 * one: with the window in focus, the alert on screen is enough. Desktop notifications cannot be
 * clicked back into the app, so the taskbar button flashes too.
 */
export async function notifySystem(alert: Pick<Alert, "title" | "body" | "kind">) {
  const window = getCurrentWindow();
  if (await window.isFocused()) return;
  const granted = (await isPermissionGranted()) || (await requestPermission()) === "granted";
  if (granted) sendNotification({ title: alert.title, body: alert.body });
  const isUrgent = alert.kind === "stopped" || alert.kind === "paused" || alert.kind === "meeting";
  const attention = isUrgent ? UserAttentionType.Critical : UserAttentionType.Informational;
  await window.requestUserAttention(attention);
}
