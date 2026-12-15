import { useQueryClient } from "@tanstack/react-query";
import { listen } from "@tauri-apps/api/event";
import { getCurrentWindow, UserAttentionType } from "@tauri-apps/api/window";
import { isPermissionGranted, requestPermission, sendNotification } from "@tauri-apps/plugin-notification";
import { useEffect, useState } from "react";
import { Markdown } from "../components/markdown";
import { useStartTask } from "../features/conversation/api/conversation";
import { cycleReportKey, readCycleReport } from "../features/conversation/api/cycle-report";
import { CycleReport } from "../features/conversation/components/cycle-report";
import type { Task } from "../features/conversation/types/conversation";
import type { Choice } from "../features/conversation/utils/choices";
import { describeFailure } from "../features/conversation/utils/describe-failure";
import { finishMessage } from "../features/conversation/utils/finish-message";
import type { Project } from "../features/projects/api/projects";

interface Alert {
  taskId: string;
  projectId: string;
  /** Who the user answers to: whoever had the task. */
  agentId: string;
  kind: "stopped" | "finished";
  title: string;
  body: string;
  /** What the agent reported when the cycle finished, in Markdown. */
  message: string;
  /** The ways forward that the agent offered. */
  choices: Choice[];
}

interface WorkAlertsProps {
  /** Kept as read, so that an unchanged list does not listen again. */
  projects: Project[] | undefined;
  onOpenDocument: (path: string) => void;
  /** Takes the user to the chat with the agent, to answer in their own words. */
  onOpenConversation: (projectId: string, agentId: string) => void;
}

/**
 * Tells the user, in the app and in the system, when a task stops before finishing and when the
 * request they made is done, with everything that was delegated for it. The agent who answers
 * to the user, usually the CEO, comes back with the result and the ways to go on, as buttons.
 */
export function WorkAlerts({ projects, onOpenDocument, onOpenConversation }: WorkAlertsProps) {
  const queryClient = useQueryClient();
  const startTask = useStartTask();
  const [alerts, setAlerts] = useState<Alert[]>([]);
  const [reportOf, setReportOf] = useState<string | null>(null);

  useEffect(() => {
    const listening = listen<Task>("task-changed", ({ payload: task }) => {
      const kind = alertKind(task);
      if (!kind) return;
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
        const alert = describeAlert(kind, task, agentName, room, finishMessage(reported?.entries ?? []));
        setAlerts((current) => [...current.filter(({ taskId }) => taskId !== task.id), alert]);
        await notifySystem(alert);
      })().catch((error: unknown) => console.error("could not alert the user", error));
    });
    return () => {
      void listening.then((stopListening) => stopListening());
    };
  }, [projects, queryClient]);

  function dismiss(taskId: string) {
    setAlerts((current) => current.filter((alert) => alert.taskId !== taskId));
  }

  function openReport(taskId: string) {
    dismiss(taskId);
    setReportOf(taskId);
  }

  function answer({ taskId, projectId, agentId }: Alert, description: string) {
    dismiss(taskId);
    startTask.mutate({ projectId, agentId, description });
    onOpenConversation(projectId, agentId);
  }

  return (
    <>
      {alerts.length > 0 && (
        <aside className="work-alerts" aria-label="Avisos">
          {alerts.map((alert) => (
            <section
              key={alert.taskId}
              className={alert.kind === "stopped" ? "error work-alert" : "notice work-alert"}
              role={alert.kind === "stopped" ? "alert" : "status"}
            >
              <strong>{alert.title}</strong>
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
                    <button
                      key={label}
                      type="button"
                      className={isRecommended ? "button primary" : "button"}
                      disabled={startTask.isPending}
                      onClick={() => answer(alert, label)}
                    >
                      {label}
                      {isRecommended && <small>recomendado</small>}
                    </button>
                  ))}
                </div>
              )}
              <footer className="actions">
                <button
                  type="button"
                  className="button"
                  onClick={() => {
                    dismiss(alert.taskId);
                    onOpenConversation(alert.projectId, alert.agentId);
                  }}
                >
                  {alert.choices.length > 0 ? "Responder com minhas palavras" : "Abrir conversa"}
                </button>
                <button type="button" className="button" onClick={() => openReport(alert.taskId)}>
                  Ver relatório
                </button>
                <button type="button" className="button" onClick={() => dismiss(alert.taskId)}>
                  Fechar
                </button>
              </footer>
            </section>
          ))}
        </aside>
      )}
      {reportOf && (
        <CycleReport taskId={reportOf} onOpenDocument={onOpenDocument} onClose={() => setReportOf(null)} />
      )}
    </>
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
): Alert {
  const base = { taskId: task.id, projectId: task.projectId, agentId: task.assigneeId, kind };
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
    title: `Ciclo concluído em ${room}`,
    body: `${agentName}: ${shorten(message || task.description)}${decision}`,
    message,
    choices: report.choices,
  };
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
async function notifySystem(alert: Alert) {
  const window = getCurrentWindow();
  if (await window.isFocused()) return;
  const granted = (await isPermissionGranted()) || (await requestPermission()) === "granted";
  if (granted) sendNotification({ title: alert.title, body: alert.body });
  const attention = alert.kind === "stopped" ? UserAttentionType.Critical : UserAttentionType.Informational;
  await window.requestUserAttention(attention);
}
