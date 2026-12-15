import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { callCommand } from "../../../lib/tauri";

/** A note that the agents keep about the project between chats. */
export interface Memory {
  title: string;
  text: string;
  /** The agent that wrote it, or null when the owner did. */
  author: string | null;
  /** The agent that keeps it for themselves. Null for a note of the whole project. */
  ownerId: string | null;
  owner: string | null;
  /** The titles written as [[Title]] in the text. */
  links: string[];
  recallCount: number;
  /** ISO 8601, UTC. */
  lastRecalledAt: string | null;
  updatedAt: string;
}

/** What the owner sends: the rest is kept by the app. */
export type MemoryInput = Pick<Memory, "title" | "text" | "ownerId">;

/** Titles repeat: the project and each agent may have a note with the same one. */
export function memoryKey({ ownerId, title }: Pick<Memory, "ownerId" | "title">): string {
  return `${ownerId ?? "project"}|${title}`;
}

/** A procedure of this project that every agent can follow. */
export interface ProjectSkill {
  name: string;
  description: string;
  steps: string;
}

const memoriesKey = (projectId: string) => ["memories", projectId];
const skillsKey = (projectId: string) => ["project-skills", projectId];

export function useMemories(projectId: string) {
  return useQuery({
    queryKey: memoriesKey(projectId),
    queryFn: () => callCommand<Memory[]>("list_memories", { projectId }),
  });
}

export function useSaveMemory(projectId: string) {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (memory: MemoryInput) => callCommand<null>("save_memory", { projectId, ...memory }),
    onSuccess: () => queryClient.invalidateQueries({ queryKey: memoriesKey(projectId) }),
  });
}

export function useDeleteMemory(projectId: string) {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (memory: Pick<Memory, "title" | "ownerId">) =>
      callCommand<null>("delete_memory", { projectId, ...memory }),
    onSuccess: () => queryClient.invalidateQueries({ queryKey: memoriesKey(projectId) }),
  });
}

export function useProjectSkills(projectId: string) {
  return useQuery({
    queryKey: skillsKey(projectId),
    queryFn: () => callCommand<ProjectSkill[]>("list_project_skills", { projectId }),
  });
}

export function useSaveProjectSkill(projectId: string) {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (skill: ProjectSkill) => callCommand<null>("save_project_skill", { projectId, ...skill }),
    onSuccess: () => queryClient.invalidateQueries({ queryKey: skillsKey(projectId) }),
  });
}

export function useDeleteProjectSkill(projectId: string) {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (name: string) => callCommand<null>("delete_project_skill", { projectId, name }),
    onSuccess: () => queryClient.invalidateQueries({ queryKey: skillsKey(projectId) }),
  });
}
