import { useQuery } from "@tanstack/react-query";
import { callCommand } from "../../../lib/tauri";

export type ExtensionProvider = "claude" | "antigravity";

export type ExtensionKind = "skill" | "plugin" | "mcpServer";

export type ExtensionOrigin = { type: "user" } | { type: "project" } | { type: "plugin"; name: string };

/** Something the user installed in a CLI, which the CLI loads on its own. */
export interface CliExtension {
  provider: ExtensionProvider;
  kind: ExtensionKind;
  name: string;
  description: string | null;
  origin: ExtensionOrigin;
}

/** A file that exists but could not be read; everything else is still listed. */
export interface UnreadableSource {
  path: string;
  reason: string;
}

export interface CliExtensions {
  extensions: CliExtension[];
  unreadable: UnreadableSource[];
}

export function useCliExtensions(projectId: string) {
  return useQuery({
    queryKey: ["cli-extensions", projectId],
    queryFn: () => callCommand<CliExtensions>("list_cli_extensions", { projectId }),
  });
}
