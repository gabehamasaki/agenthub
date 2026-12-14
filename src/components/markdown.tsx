import { openUrl } from "@tauri-apps/plugin-opener";
import { memo, type SyntheticEvent } from "react";
import ReactMarkdown, { type Components } from "react-markdown";
import rehypeHighlight from "rehype-highlight";
import remarkGfm from "remark-gfm";
import { headingId, linkTarget } from "../utils/links";
import { stripHtml } from "../utils/strip-html";
import { CodeBlock } from "./code-block";

interface MarkdownProps {
  text: string;
  /** Receives the path as it was written in the link. */
  onOpenDocument: (path: string) => void;
  stripsHtml?: boolean;
}

const COMPONENTS: Components = {
  // Without an href, no kind of click can take the window away from the app.
  a: ({ href = "", children }) =>
    linkTarget(href) ? (
      <a role="link" tabIndex={0} title={href} data-href={href}>
        {children}
      </a>
    ) : (
      <span title={href}>{children}</span>
    ),
  // The app does not load images, neither from the web nor from the project.
  img: ({ alt }) => <span className="image-text">{alt || "Imagem"}</span>,
  pre: ({ children }) => <CodeBlock>{children}</CodeBlock>,
  table: ({ children }) => (
    <div className="table-scroll">
      <table>{children}</table>
    </div>
  ),
};
const REHYPE_PLUGINS = [rehypeHighlight];
const REMARK_PLUGINS = [remarkGfm];
const REMARK_PLUGINS_WITHOUT_HTML = [remarkGfm, stripHtml];
const FOOTNOTE_LABELS = { footnoteLabel: "Notas", footnoteBackLabel: "Voltar ao texto" };
// Links never become an href, and dropping their address would hide where they lead.
const keepUrl = (url: string) => url;

/** Memoized because a streamed answer renders the whole conversation again at each piece. */
export const Markdown = memo(function Markdown({ text, onOpenDocument, stripsHtml }: MarkdownProps) {
  function follow(event: SyntheticEvent<HTMLElement>) {
    const link = (event.target as Element).closest<HTMLElement>("[data-href]");
    const target = linkTarget(link?.dataset.href ?? "");
    if (target?.type === "web") void openUrl(target.url).catch(console.error);
    if (target?.type === "document") onOpenDocument(target.path);
    if (target?.type === "section") scrollToSection(event.currentTarget, target.id);
  }

  return (
    <div
      className="markdown"
      onClick={follow}
      onKeyDown={(event) => {
        if (event.key === "Enter") follow(event);
      }}
    >
      <ReactMarkdown
        components={COMPONENTS}
        rehypePlugins={REHYPE_PLUGINS}
        remarkPlugins={stripsHtml ? REMARK_PLUGINS_WITHOUT_HTML : REMARK_PLUGINS}
        remarkRehypeOptions={FOOTNOTE_LABELS}
        urlTransform={keepUrl}
      >
        {text}
      </ReactMarkdown>
    </div>
  );
});

function scrollToSection(container: HTMLElement, id: string) {
  const headings = [...container.querySelectorAll("h1, h2, h3, h4, h5, h6")];
  const section =
    container.querySelector(`[id="${CSS.escape(id)}"]`) ??
    headings.find((heading) => headingId(heading.textContent ?? "") === id);
  section?.scrollIntoView({ block: "start" });
}
