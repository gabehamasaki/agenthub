import { Window } from "hamasakis-ui/window";
import { useCallback, useState } from "react";
import { useCeo } from "../features/agents/api/ceo";
import { useLiveAgents } from "../features/agents/api/live-agents";
import { useModelEvents } from "../features/agents/api/models";
import { useProposalEvents } from "../features/agents/api/team-proposal";
import { CeoCreation } from "../features/agents/components/ceo-creation";
import type { LiveAgent } from "../features/agents/types/live-agent";
import { useConversationEvents, useStartTask } from "../features/conversation/api/conversation";
import {
  useAttachmentEvents,
  useCommentEvents,
  useWorkItemEvents,
} from "../features/board/api/work-items";
import { useTeamEvents } from "../features/agents/api/agents";
import { ProjectKnowledgePage } from "../features/project-knowledge/components/project-knowledge-page";
import { CliExtensionsPage } from "../features/cli-extensions/components/cli-extensions-page";
import { DocumentReader } from "../features/documents/components/document-reader";
import { useConnectedProviders } from "../features/plans/api/plans";
import { PlanMeters } from "../features/plans/components/plan-meters";
import { type Project, useProjectEvents, useProjects } from "../features/projects/api/projects";
import { NewProjectDialog } from "../features/projects/components/new-project-dialog";
import { ProjectForm } from "../features/projects/components/project-form";
import { ProjectHeading } from "../features/projects/components/project-heading";
import { type ProjectActivity, ProjectRail } from "../features/projects/components/project-rail";
import type { PromptDrafts } from "../features/prompts/components/prompt-editor";
import { SettingsPage, type SettingsTab } from "../features/settings/components/settings-page";
import { readSeenVersion, saveSeenVersion } from "../features/settings/utils/seen-version";
import { useAppVersion } from "../features/updates/api/updates";
import { UpdateButton } from "../features/updates/components/update-button";
import { DownloadStatus } from "../features/voice/components/download-status";
import { resolvePath } from "../utils/links";
import { BoardPage } from "./board-page";
import { MeetingPage } from "./meeting-page";
import { ReviewScreen } from "./review-screen";
import { OfficeSetup } from "./office-setup";
import { ReadmeRequest } from "./readme-request";
import { type TeamPage, TeamView } from "./team-view";
import { AppearanceSettings } from "./appearance-settings";
import { ThemeToggle } from "./theme-toggle";
import { PluginDetectionNotice } from "../features/plugins/components/plugin-detection-notice";
import { RecoveryNotice } from "./recovery-notice";
import { ApprovalRequests } from "./approval-requests";
import { CommandPalette } from "./command-palette";
import { WorkAlerts } from "./work-alerts";

type ProjectPage = TeamPage | "board" | "meeting" | "review" | "documents" | "extensions" | "knowledge";
type Page = ProjectPage | "settings";

/** Set once the user answered the first-launch setup, so it is never offered again. */
const PREPARED_KEY = "agenthub-prepared";

/** Every new project starts with the CEO reading it and asking the user what it cannot tell. */
const ONBOARDING_REQUEST = "Este projeto acabou de chegar. Faça o onboarding dele com a skill onboarding.";

const PAGES: { id: ProjectPage; label: string }[] = [
  { id: "room", label: "Escritório" },
  { id: "orgChart", label: "Organograma" },
  { id: "board", label: "Quadro" },
  { id: "meeting", label: "Reunião" },
  { id: "review", label: "Revisão" },
  { id: "documents", label: "Documentos" },
  { id: "knowledge", label: "Memória e skills" },
  { id: "extensions", label: "Skills e plugins" },
];

function projectActivity(liveAgents: LiveAgent[]): Map<string, ProjectActivity> {
  const working = liveAgents.filter(({ activity }) => activity.type !== "idle");
  const asking = working.filter(({ permissions }) => permissions.length > 0);
  return new Map([
    ...working.map(({ projectId }) => [projectId, "working"] as const),
    ...asking.map(({ projectId }) => [projectId, "asking"] as const),
  ]);
}

export function App() {
  useConversationEvents();
  useProjectEvents();
  useProposalEvents();
  useModelEvents();
  useWorkItemEvents();
  useAttachmentEvents();
  useCommentEvents();
  useTeamEvents();
  const [isPrepared, setIsPrepared] = useState(() => localStorage.getItem(PREPARED_KEY) !== null);
  const liveAgents = useLiveAgents();
  const projects = useProjects();
  const ceo = useCeo();
  const providers = useConnectedProviders();
  const [chosenId, setChosenId] = useState<string | null>(null);
  const [page, setPage] = useState<Page>("room");
  const [settingsTab, setSettingsTab] = useState<SettingsTab>("general");
  const [panel, setPanel] = useState<string | null>(null);
  const [documentPath, setDocumentPath] = useState<string | null>(null);
  const [promptDrafts, setPromptDrafts] = useState<PromptDrafts>({});
  const [isAdding, setIsAdding] = useState(false);
  const startTask = useStartTask();
  const appVersion = useAppVersion().data;

  const [seenVersion, setSeenVersion] = useState(readSeenVersion);
  // The update restarts the app by itself, so the first launch in a new version is where the user learns what changed.
  // A first install only records the version: there is nothing to show yet.
  if (appVersion && appVersion !== seenVersion) {
    saveSeenVersion(appVersion);
    setSeenVersion(appVersion);
    if (seenVersion !== null) {
      setSettingsTab("whatsNew");
      setPage("settings");
    }
  }
  const project = projects.data?.find(({ id }) => id === chosenId) ?? projects.data?.[0];
  const founder = ceo.data;
  const error = projects.error ?? ceo.error ?? liveAgents.error ?? startTask.error;

  const projectPath = project?.path ?? "";
  const openDocument = useCallback(
    (path: string, folder = "") => {
      setDocumentPath(resolvePath(path, folder, projectPath));
      setPage("documents");
    },
    [projectPath],
  );

  function choose(projectId: string) {
    if (page === "settings") setPage("room");
    if (projectId === project?.id) return;
    setChosenId(projectId);
    setPanel(null);
    setDocumentPath(null);
  }

  function talkTo(agentId: string) {
    setPage("room");
    setPanel(agentId);
  }

  function openConversation(projectId: string, agentId: string) {
    setPage("room");
    choose(projectId);
    setPanel(agentId);
  }

  function openMeeting(projectId: string) {
    setPage("meeting");
    choose(projectId);
  }

  function open(created: Project) {
    setIsAdding(false);
    choose(created.id);
    if (!founder) return;
    startTask.mutate({ projectId: created.id, agentId: founder.id, description: ONBOARDING_REQUEST });
    talkTo(founder.id);
  }

  if (ceo.isPending) return null;
  if (ceo.data === null) {
    return (
      <div className="office founding">
        <header className="top-bar">
          <p className="brand">AgentHub</p>
          <PlanMeters />
          <DownloadStatus />
        <UpdateButton />
          <ThemeToggle />
        </header>
        {isPrepared ? (
          // Starts again once the logins are read, so it never begins with a CLI the user has no login for.
          <CeoCreation key={providers.join()} providers={providers} />
        ) : (
          <OfficeSetup
            onDone={() => {
              localStorage.setItem(PREPARED_KEY, "yes");
              setIsPrepared(true);
            }}
          />
        )}
      </div>
    );
  }

  return (
    <div className="office">
      <ProjectRail
        projects={projects.data ?? []}
        selectedId={project?.id ?? null}
        activity={projectActivity(liveAgents.data ?? [])}
        onSelect={choose}
        onAdd={() => setIsAdding(true)}
        isSettingsOpen={page === "settings"}
        onToggleSettings={() => setPage(page === "settings" ? "room" : "settings")}
      />
      <header className="top-bar">
        {project && <ProjectHeading project={project} />}
        {project && (
          <nav className="pages" aria-label="Páginas">
            {PAGES.map(({ id, label }) => (
              <button
                key={id}
                type="button"
                aria-current={id === page ? "page" : undefined}
                onClick={() => setPage(id)}
              >
                {label}
              </button>
            ))}
          </nav>
        )}
        <PlanMeters />
        <DownloadStatus />
        <UpdateButton />
      </header>
      <div className="workspace">
        {error && <p className="error app-error">{error.message}</p>}
        {page === "settings" && (
          <SettingsPage
            tab={settingsTab}
            onTabChange={setSettingsTab}
            appearance={<AppearanceSettings />}
            promptDrafts={promptDrafts}
            onPromptDraftsChange={setPromptDrafts}
          />
        )}
        {project && page === "documents" && (
          <DocumentReader
            key={project.id}
            projectId={project.id}
            path={documentPath}
            onOpen={setDocumentPath}
            missingReadme={
              founder && (
                <ReadmeRequest
                  projectId={project.id}
                  ceo={founder}
                  onAsked={() => talkTo(founder.id)}
                />
              )
            }
            onFollow={openDocument}
          />
        )}
        {project && page === "board" && <BoardPage project={project} />}
        {project && page === "meeting" && <MeetingPage project={project} onOpenDocument={openDocument} />}
        {project && page === "review" && <ReviewScreen project={project} onSent={(agentId) => openConversation(project.id, agentId)} />}
        {project && page === "knowledge" && <ProjectKnowledgePage
            key={project.id}
            projectId={project.id}
            ceo={founder ?? null}
            onAsked={() => founder && talkTo(founder.id)}
          />}
        {project && page === "extensions" && <CliExtensionsPage key={project.id} projectId={project.id} />}
        {project &&
          page !== "documents" &&
          page !== "board" &&
          page !== "meeting" &&
          page !== "review" &&
          page !== "extensions" &&
          page !== "knowledge" &&
          page !== "settings" && (
          <TeamView
            project={project}
            page={page}
            liveAgents={liveAgents.data ?? []}
            projects={projects.data ?? []}
            panel={panel}
            onPanelChange={setPanel}
            onVisit={(projectId, agentId) => {
              choose(projectId);
              setPanel(agentId);
            }}
            onOpenDocument={openDocument}
          />
        )}
        {projects.data?.length === 0 && page !== "settings" && (
          <main className="stage-scroll">
            <Window title="Abra sua primeira sala" className="welcome">
              <p>Cada projeto é uma pasta sua e vira uma sala, onde {ceo.data?.name ?? "o CEO"} já espera.</p>
              <ProjectForm onCreated={open} />
            </Window>
          </main>
        )}
      </div>
      <RecoveryNotice />
      {project && <PluginDetectionNotice key={project.id} projectId={project.id} />}
      {project && <CommandPalette
          projectId={project.id}
          teamId={project.teamId}
          ceo={founder}
          pages={PAGES}
          onGo={(pageId) => setPage(pageId as ProjectPage)}
          onTalkTo={talkTo}
        />}
      <ApprovalRequests onOpenDocument={openDocument} />
      <WorkAlerts projects={projects.data} onOpenDocument={openDocument} onOpenConversation={openConversation} onOpenMeeting={openMeeting} />
      {isAdding && <NewProjectDialog onCreated={open} onClose={() => setIsAdding(false)} />}
    </div>
  );
}
