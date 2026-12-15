import { useAgents } from "../features/agents/api/agents";
import { useCeo } from "../features/agents/api/ceo";
import { MeetingRoom } from "../features/meetings/components/meeting-room";
import type { Person } from "../features/meetings/types/meeting";
import type { Project } from "../features/projects/api/projects";

interface MeetingPageProps {
  project: Project;
  onOpenDocument: (path: string) => void;
}

/** The meeting room of a project, where the owner plans with the CEO and the directors. */
export function MeetingPage({ project, onOpenDocument }: MeetingPageProps) {
  const team = useAgents(project.teamId);
  const ceo = useCeo();
  const people: Person[] = [
    ...(ceo.data ? [{ ...ceo.data, isCeo: true }] : []),
    ...(team.data ?? []).map((agent) => ({ ...agent, isCeo: false })),
  ].map(({ id, name, roleTitle, outfit, isCeo }) => ({ id, name, roleTitle, outfit, isCeo }));
  return <MeetingRoom key={project.id} projectId={project.id} people={people} onOpenDocument={onOpenDocument} />;
}
