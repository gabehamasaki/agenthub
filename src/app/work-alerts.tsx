import { useQueryClient } from "@tanstack/react-query";
import { listen } from "@tauri-apps/api/event";
import { getCurrentWindow, UserAttentionType } from "@tauri-apps/api/window";
import { isPermissionGranted, requestPermission, sendNotification } from "@tauri-apps/plugin-notification";
import { useEffect, useState } from "react";
import { cycleReportKey, readCycleReport } from "../features/conversation/api/cycle-report";
import { CycleReport } from "../features/conversation/components/cycle-report";
import type { Task } from "../features/conversation/types/conversation";
import { describeFailure } from "../features/conversation/utils/describe-failure";
import type { Project } from "../features/projects/api/projects";

interface Alert {
  taskId: string;
  kind: "stopped" | "finished";
  title: string;
  body: string;
}

interface WorkAlertsProps {
  /** Kept as read, so that an unchanged list does not listen again. */
  projects: Project[] | undefined;
  onOpenDocument: (path: string) => void;
}

/**
 * Tells the user, in the app and in the system, when a task stops before finishing and when the
 * request they made is done, with everything that was delegated for it.
 */
export function WorkAlerts({ projects, onOpenDocument }: WorkAlertsProps) {
  const queryClient = useQueryClient();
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
        const agentName = report.find(({ id }) => id === task.id)?.agentName ?? "Um guaxinim";
        const room = projects?.find(({ id }) => id === task.projectId)?.name ?? "um projeto";
        const alert = describeAlert(kind, task, agentName, room);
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
              <p>{alert.body}</p>
              <footer className="actions">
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

function describeAlert(kind: Alert["kind"], task: Task, agentName: string, room: string): Alert {
  if (task.status === "failed") {
    return {
      taskId: task.id,
      kind,
      title: `${agentName} parou em ${room}`,
      body: `${describeFailure(task.failure)} Abra a conversa para enviar de novo.`,
    };
  }
  return {
    taskId: task.id,
    kind,
    title: `Ciclo concluído em ${room}`,
    body: `${agentName} terminou “${shorten(task.description)}”. Veja o relatório no AgentHub.`,
  };
}

function shorten(text: string): string {
  const line = text.split("\n")[0];
  return line.length > 80 ? `${line.slice(0, 79)}…` : line;
}

/** Desktop notifications cannot be clicked back into the app, so the taskbar button flashes too. */
async function notifySystem(alert: Alert) {
  const granted = (await isPermissionGranted()) || (await requestPermission()) === "granted";
  if (granted) sendNotification({ title: alert.title, body: alert.body });
  const attention = alert.kind === "stopped" ? UserAttentionType.Critical : UserAttentionType.Informational;
  await getCurrentWindow().requestUserAttention(attention);
}
