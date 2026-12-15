import { useMutation, useQuery } from "@tanstack/react-query";
import { callCommand } from "../../../lib/tauri";

const CHECK_INTERVAL = 6 * 60 * 60 * 1000;

/** The version waiting on GitHub, or `null` when this one is the latest. */
export function useAvailableUpdate() {
  return useQuery({
    queryKey: ["available-update"],
    queryFn: () => callCommand<string | null>("check_update"),
    staleTime: Infinity,
    refetchInterval: CHECK_INTERVAL,
    // Offline, the next check tries again. Nothing for the user to do.
    retry: false,
  });
}

/** Never resolves on success: the app closes and opens the new version. */
export function useInstallUpdate() {
  return useMutation({ mutationFn: () => callCommand<null>("install_update") });
}
