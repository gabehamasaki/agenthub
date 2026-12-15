import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { callCommand } from "../../../lib/tauri";

/** An optional integration of AgentHub that the user turns on for each project. */
export interface Plugin {
  id: string;
  name: string;
  description: string;
  enabled: boolean;
}

const pluginsKey = (projectId: string) => ["plugins", projectId];

export function usePlugins(projectId: string) {
  return useQuery({
    queryKey: pluginsKey(projectId),
    queryFn: () => callCommand<Plugin[]>("list_plugins", { projectId }),
  });
}

export function useSetPluginEnabled(projectId: string) {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: ({ pluginId, enabled }: { pluginId: string; enabled: boolean }) =>
      callCommand<null>("set_plugin_enabled", { projectId, pluginId, enabled }),
    onSuccess: () => queryClient.invalidateQueries({ queryKey: pluginsKey(projectId) }),
  });
}

export interface GodotStatus {
  executablePath: string | null;
  version: string | null;
  /** Why the saved path stopped working. */
  problem: string | null;
}

const godotKey = (projectId: string) => ["godot", projectId];

export function useGodotStatus(projectId: string, enabled: boolean) {
  return useQuery({
    queryKey: godotKey(projectId),
    queryFn: () => callCommand<GodotStatus>("get_godot_status", { projectId }),
    enabled,
  });
}

/** A blank path forgets the saved one. */
export function useSetGodotExecutable(projectId: string) {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (executablePath: string) =>
      callCommand<GodotStatus>("set_godot_executable", { projectId, executablePath }),
    onSuccess: (status) => queryClient.setQueryData(godotKey(projectId), status),
  });
}

const detectionsKey = (projectId: string) => ["plugin-detections", projectId];

/** Turns on, once, the plugins that the folder of the project is for; returns the ones not yet announced. */
export function useDetectedPlugins(projectId: string) {
  const queryClient = useQueryClient();
  return useQuery({
    queryKey: detectionsKey(projectId),
    queryFn: async () => {
      const found = await callCommand<Plugin[]>("detect_plugins", { projectId });
      await queryClient.invalidateQueries({ queryKey: pluginsKey(projectId) });
      return found;
    },
    staleTime: Infinity,
  });
}

export function useAcknowledgePluginDetection(projectId: string) {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (pluginId: string) => callCommand<null>("acknowledge_plugin_detection", { projectId, pluginId }),
    onSuccess: () => queryClient.invalidateQueries({ queryKey: detectionsKey(projectId) }),
  });
}
