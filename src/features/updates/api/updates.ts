import { useMutation, useQuery } from "@tanstack/react-query";
import { getVersion } from "@tauri-apps/api/app";
import { callCommand } from "../../../lib/tauri";

const MINUTE = 60 * 1000;
/** A check is one small request to GitHub, so this is cheap enough to keep releases visible soon. */
const CHECK_INTERVAL = 30 * MINUTE;
/** Coming back to the window checks again only when the last check is older than this. */
const FRESH_FOR = 10 * MINUTE;

/** The version waiting on GitHub, or `null` when this one is the latest. */
export function useAvailableUpdate() {
  return useQuery({
    queryKey: ["available-update"],
    queryFn: () => callCommand<string | null>("check_update"),
    staleTime: FRESH_FOR,
    // Hidden windows are not polled (the default), and it stops once there is a version to offer.
    refetchInterval: ({ state }) => !state.data && CHECK_INTERVAL,
    refetchOnWindowFocus: true,
    // Offline, the next check tries again. Nothing for the user to do.
    retry: false,
  });
}

/** Never resolves on success: the app closes and opens the new version. */
export function useInstallUpdate() {
  return useMutation({ mutationFn: () => callCommand<null>("install_update") });
}

/** The version running now. */
export function useAppVersion() {
  return useQuery({ queryKey: ["app-version"], queryFn: getVersion, staleTime: Infinity });
}
