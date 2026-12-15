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
