import { useAgentsOfTeams } from "../features/agents/api/agents";
import { useContextUsage } from "../features/agents/api/context-usage";
import { ContextRing } from "../features/agents/components/context-ring";
import type { Agent } from "../features/agents/types/agent";
import type { LiveAgent } from "../features/agents/types/live-agent";
import { describeActivity } from "../features/agents/utils/describe-activity";
import type { ToolKind } from "../types/tool-kind";
import type { Project } from "../features/projects/api/projects";
import { useMeetings } from "../features/meetings/api/meetings";
import { useRefetchAfterTask } from "../lib/use-refetch-after-task";
import { Building } from "../features/room/components/building";
import type { Mood, RoomMember } from "../features/room/types/room-member";

interface BuildingViewProps {
  project: Project;
  projects: Project[];
  ceo: Agent;
  liveAgents: LiveAgent[];
  selectedId: string | null;
  onSelect: (agentId: string) => void;
  onVisit: (projectId: string, agentId: string | null) => void;
}

const MEETINGS_KEY = ["meetings"];

/** The company's office, with everyone in sight whatever project is open. */
export function BuildingView({
  project,
  projects,
  ceo,
  liveAgents,
  selectedId,
  onSelect,
  onVisit,
}: BuildingViewProps) {
  const contextUsage = useContextUsage();
  const meetings = useMeetings(project.id);
  useRefetchAfterTask(MEETINGS_KEY);
  const inMeeting = new Set(meetings.data?.filter(({ isOpen }) => isOpen).flatMap(({ participantIds }) => participantIds));
  const teamIds = [...new Set(projects.map(({ teamId }) => teamId))];
  const agents = useAgentsOfTeams(teamIds);
  const busy = liveAgents.filter(({ activity }) => activity.type !== "idle");
  const error = agents.error ?? contextUsage.error;
  if (error) return <p className="error app-error">{error.message}</p>;
  if (!agents.data) return null;

  /** The project on screen comes first when the team works on it. */
  const projectsOf = (teamId: string | null) =>
    projects
      .filter((candidate) => candidate.teamId === teamId)
      .sort((a, b) => Number(b.id === project.id) - Number(a.id === project.id));

  function toMember(agent: Agent): RoomMember {
    const own = busy.filter(({ agentId }) => agentId === agent.id);
    const current = own.find((live) => !isResting(live)) ?? own[0];
    const isOnBreak = current !== undefined && isResting(current);
    const workplace = projects.find(({ id }) => id === current?.projectId);
    const shown = workplace ?? projectsOf(agent.teamId)[0] ?? project;
    const activity = describeActivity(current);
    return {
      id: agent.id,
      name: agent.name,
      roleTitle: agent.roleTitle,
      outfit: agent.outfit,
      provider: agent.provider,
      isWorking: current !== undefined && !isOnBreak,
      isResting: isOnBreak,
      isAsking: current !== undefined && current.permissions.length > 0,
      isInMeeting: inMeeting.has(agent.id),
      status: workplace && workplace.id !== project.id ? `${workplace.name}: ${activity}` : activity,
      mood: moodOf(current),
      badge: (
        <ContextRing
          usage={contextUsage.data?.find(
            ({ projectId, agentId }) => projectId === shown.id && agentId === agent.id,
          )}
        />
      ),
    };
  }

  const areas = teamIds.map((teamId) => {
    const team = agents.data?.filter((agent) => agent.teamId === teamId) ?? [];
    const isDirector = ({ id }: Agent) => team.some(({ reportsTo }) => reportsTo === id);
    return {
      id: teamId,
      sign: projectsOf(teamId)
        .map(({ name }) => name)
        .join(", "),
      directors: team.filter(isDirector).map(toMember),
      staff: team.filter((agent) => !isDirector(agent)).map(toMember),
    };
  });

  function select(agentId: string, teamId: string | null) {
    const workplace = busy.find((live) => live.agentId === agentId)?.projectId;
    // Whoever works elsewhere is met there, where the conversation is.
    const home = teamId === null || teamId === project.teamId ? project.id : projectsOf(teamId)[0].id;
    const destination = workplace ?? home;
    if (destination === project.id) onSelect(agentId);
    else onVisit(destination, agentId);
  }

  return (
    <Building
      ceo={toMember(ceo)}
      areas={areas}
      areaId={project.teamId}
      onAreaChange={(teamId) => onVisit(projectsOf(teamId)[0].id, null)}
      selectedId={selectedId}
      onSelect={select}
    />
  );
}

const TOOL_MOODS: Record<ToolKind, Mood> = {
  read: "reading",
  edit: "editing",
  delete: "tidying",
  move: "tidying",
  search: "searching",
  execute: "running",
  fetch: "browsing",
  other: "working",
};

/** The command line has no kind for tests, so their usual words give them away. */
const TEST_COMMAND = /\b(test|tests|vitest|jest|pytest|spec)\b/i;

/** Writing the note and the wait for the new chat both happen away from the desk. */
const isResting = ({ activity }: LiveAgent) =>
  activity.type === "writingHandoff" || activity.type === "resting";

function moodOf(live: LiveAgent | undefined): Mood {
  if (!live) return "thinking";
  if (live.permissions.length > 0) return "asking";
  const { activity } = live;
  if (activity.type === "resting") return "resting";
  if (activity.type === "writingHandoff") return "handingOff";
  if (activity.type === "waitingForLimit") return "waitingLimit";
  if (activity.type !== "usingTool") return "thinking";
  if (activity.toolKind === "execute" && TEST_COMMAND.test(activity.title)) return "testing";
  return TOOL_MOODS[activity.toolKind];
}
