import { useDownloadProgress, useVoicesInstall } from "../api/voice";

/** The first-launch download goes on after its screen closes, so it is followed from the top bar. */
export function DownloadStatus() {
  const install = useVoicesInstall();
  const isPending = install?.isPending ?? false;
  const progress = useDownloadProgress(isPending);
  if (install?.error) {
    return (
      <p className="download-status error" role="alert">
        {install.error.message}
      </p>
    );
  }
  if (!isPending) return null;
  const percent = progress && progress.total > 0 ? Math.floor((progress.received / progress.total) * 100) : 0;
  return (
    <p className="download-status" role="status">
      Baixando as vozes… {percent}%
      <progress max={100} value={percent} />
    </p>
  );
}
