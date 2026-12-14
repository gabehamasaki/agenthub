import { useQuery } from "@tanstack/react-query";
import { callCommand } from "../../../lib/tauri";
import { useRefetchAfterTask } from "../../../lib/use-refetch-after-task";

const ALL_DOCUMENTS = ["documents"];

export function useDocumentEvents() {
  useRefetchAfterTask(ALL_DOCUMENTS);
}

/** Paths of the Markdown files, relative to the project's folder. */
export function useDocuments(projectId: string) {
  return useQuery({
    queryKey: [...ALL_DOCUMENTS, projectId],
    queryFn: () => callCommand<string[]>("list_documents", { projectId }),
  });
}

export function useDocument(projectId: string, path: string) {
  return useQuery({
    queryKey: [...ALL_DOCUMENTS, projectId, path],
    queryFn: () => callCommand<string>("read_document", { projectId, path }),
  });
}
