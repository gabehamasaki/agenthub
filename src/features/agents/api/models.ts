import { useQuery, useQueryClient } from "@tanstack/react-query";
import { listen } from "@tauri-apps/api/event";
import { useEffect } from "react";
import { callCommand } from "../../../lib/tauri";
import type { Provider } from "../types/agent";

export interface Model {
  id: string;
  name: string;
  /** Empty when the model has no levels. */
  efforts: { id: string; name: string }[];
}

/** The list the app keeps. It changes only when the CLI brings a different one. */
export function useModels(provider: Provider) {
  return useQuery({
    queryKey: ["models", provider],
    queryFn: () => callCommand<Model[]>("list_models", { provider }),
    staleTime: Infinity,
    gcTime: Infinity,
  });
}

/** Mount once: the app asks each CLI again on launch and tells when a list changed. */
export function useModelEvents() {
  const queryClient = useQueryClient();

  useEffect(() => {
    const listening = listen<Provider>("models-changed", ({ payload: provider }) => {
      void queryClient.invalidateQueries({ queryKey: ["models", provider] });
    });
    return () => {
      void listening.then((stopListening) => stopListening());
    };
  }, [queryClient]);
}
