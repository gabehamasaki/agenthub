import { useQuery } from "@tanstack/react-query";
import { callCommand } from "../../../lib/tauri";
import type { Provider } from "../types/agent";

export interface Model {
  id: string;
  name: string;
  /** Empty when the model has no levels. */
  efforts: { id: string; name: string }[];
}

/** Read once each time the app opens: asking Claude takes several seconds. */
export function useModels(provider: Provider) {
  return useQuery({
    queryKey: ["models", provider],
    queryFn: () => callCommand<Model[]>("list_models", { provider }),
    staleTime: Infinity,
    gcTime: Infinity,
  });
}
