import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { callCommand } from "../../../lib/tauri";

/** A text that the app gives to the agents. */
export interface Prompt {
  id: string;
  title: string;
  /** Skills are read by the agents when they need them. The app itself sends the others. */
  isSkill: boolean;
  /** A skill that only the CEO gets. */
  onlyCeo: boolean;
  description: string;
  placeholders: string[];
  text: string;
  isEdited: boolean;
}

const promptsKey = ["prompts"];

export function usePrompts() {
  return useQuery({
    queryKey: promptsKey,
    queryFn: () => callCommand<Prompt[]>("list_prompts"),
  });
}

export function useSavePrompt(id: string) {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (text: string) => callCommand<null>("save_prompt", { id, text }),
    onSuccess: () => queryClient.invalidateQueries({ queryKey: promptsKey }),
  });
}

export function useResetPrompt(id: string) {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: () => callCommand<null>("reset_prompt", { id }),
    onSuccess: () => queryClient.invalidateQueries({ queryKey: promptsKey }),
  });
}
