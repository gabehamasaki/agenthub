import { isValidElement, type ReactNode, useRef, useState } from "react";

const FEEDBACK_MS = 2000;

export function CodeBlock({ children }: { children?: ReactNode }) {
  const code = useRef<HTMLPreElement>(null);
  const [copyLabel, setCopyLabel] = useState("Copiar");
  const className = isValidElement<{ className?: string }>(children) ? children.props.className : "";
  const language = /language-(\S+)/.exec(className ?? "")?.[1];

  async function copy() {
    try {
      await navigator.clipboard.writeText(code.current?.textContent ?? "");
      setCopyLabel("Copiado");
    } catch {
      setCopyLabel("Não foi possível copiar");
    }
    setTimeout(() => setCopyLabel("Copiar"), FEEDBACK_MS);
  }

  return (
    <figure className="code">
      <figcaption>
        <span>{language ?? "Texto"}</span>
        <button type="button" onClick={() => void copy()}>
          {copyLabel}
        </button>
      </figcaption>
      <pre ref={code}>{children}</pre>
    </figure>
  );
}
