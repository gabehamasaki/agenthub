import type { DownloadProgress } from "../api/voice";

interface DownloadOfferProps {
  what: string;
  megabytes: number;
  progress: DownloadProgress | null;
  isDownloading: boolean;
  onAccept: () => void;
  onDecline: () => void;
}

/** Models are downloaded only after the user agrees, once. */
export function DownloadOffer({ what, megabytes, progress, isDownloading, onAccept, onDecline }: DownloadOfferProps) {
  if (isDownloading) {
    const percent = progress && progress.total > 0 ? Math.floor((progress.received / progress.total) * 100) : 0;
    return (
      <p className="voice-note" role="status">
        Baixando {what}… {percent}%
        <progress max={100} value={percent} />
      </p>
    );
  }
  return (
    <p className="voice-note">
      Para isso, o app baixa {what} ({megabytes} MB) uma vez. Depois, tudo roda nesta máquina, sem
      internet.
      <span className="actions">
        <button type="button" className="button primary" onClick={onAccept}>
          Baixar
        </button>
        <button type="button" className="button" onClick={onDecline}>
          Agora não
        </button>
      </span>
    </p>
  );
}
