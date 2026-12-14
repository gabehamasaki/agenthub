import { type QueryKey, useQueryClient } from "@tanstack/react-query";
import { listen } from "@tauri-apps/api/event";
import { useEffect } from "react";

/** Reads again what a finished task may have changed. `queryKey` must be a constant. */
export function useRefetchAfterTask(queryKey: QueryKey) {
  const queryClient = useQueryClient();

  useEffect(() => {
    const listening = listen<{ status: string }>("task-changed", ({ payload: { status } }) => {
      if (status === "queued" || status === "running") return;
      void queryClient.invalidateQueries({ queryKey });
    });
    return () => {
      void listening.then((stopListening) => stopListening());
    };
  }, [queryKey, queryClient]);
}
