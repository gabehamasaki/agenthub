import { useQuery } from "@tanstack/react-query";
import { callCommand } from "../../../lib/tauri";
import { mimeTypeOf } from "../utils/image-paths";

/** The image on disk as an address the page can show. Null while it is read or when it cannot be. */
export function useImage(path: string, isEnabled = true) {
  return useQuery({
    queryKey: ["images", path],
    enabled: isEnabled,
    queryFn: async () => {
      const bytes = await callCommand<ArrayBuffer>("read_image", { path });
      return URL.createObjectURL(new Blob([bytes], { type: mimeTypeOf(path) }));
    },
    // The file at that path is the same one the message talked about, so it is read once.
    staleTime: Number.POSITIVE_INFINITY,
    gcTime: 5 * 60_000,
  });
}
