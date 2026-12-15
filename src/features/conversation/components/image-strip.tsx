import { useEffect, useState } from "react";
import { useImage } from "../api/images";
import { baseName } from "../utils/attachments";

/** Thumbnails of the images a message carries. A click opens the one chosen to look at it close. */
export function ImageStrip({ paths }: { paths: string[] }) {
  const [opened, setOpened] = useState<string | null>(null);
  if (paths.length === 0) return null;
  return (
    <>
      <ul className="image-strip" aria-label="Imagens">
        {paths.map((path) => (
          <li key={path}>
            <Thumbnail path={path} onOpen={() => setOpened(path)} />
          </li>
        ))}
      </ul>
      {opened && <ImageViewer path={opened} onClose={() => setOpened(null)} />}
    </>
  );
}

function Thumbnail({ path, onOpen }: { path: string; onOpen: () => void }) {
  const image = useImage(path);
  if (image.error) return <span className="image-missing" title={image.error.message}>{baseName(path)}: não deu para abrir</span>;
  return (
    <button type="button" title={path} aria-label={`Ampliar ${baseName(path)}`} disabled={!image.data} onClick={onOpen}>
      {image.data ? <img src={image.data} alt={baseName(path)} /> : <span>Carregando…</span>}
    </button>
  );
}

function ImageViewer({ path, onClose }: { path: string; onClose: () => void }) {
  const image = useImage(path);
  const [isActualSize, setIsActualSize] = useState(false);

  useEffect(() => {
    function onKeyDown(event: KeyboardEvent) {
      if (event.key === "Escape") onClose();
    }
    document.addEventListener("keydown", onKeyDown);
    return () => document.removeEventListener("keydown", onKeyDown);
  }, [onClose]);

  return (
    <div className="image-viewer" role="dialog" aria-modal="true" aria-label={baseName(path)} onClick={onClose}>
      <header onClick={(event) => event.stopPropagation()}>
        <strong title={path}>{baseName(path)}</strong>
        <button type="button" className="button" onClick={() => setIsActualSize((current) => !current)}>
          {isActualSize ? "Ajustar à tela" : "Tamanho real"}
        </button>
        <button type="button" className="button" autoFocus onClick={onClose}>
          Fechar
        </button>
      </header>
      {image.data && (
        <div className="image-canvas" data-actual={isActualSize}>
          <img
            src={image.data}
            alt={baseName(path)}
            onClick={(event) => {
              event.stopPropagation();
              setIsActualSize((current) => !current);
            }}
          />
        </div>
      )}
    </div>
  );
}
