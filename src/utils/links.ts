export type LinkTarget =
  | { type: "web"; url: string }
  | { type: "section"; id: string }
  | { type: "document"; path: string };

/** Where a link written in Markdown leads, or null when the app cannot open it. */
export function linkTarget(href: string): LinkTarget | null {
  if (/^https?:\/\//i.test(href)) return { type: "web", url: href };
  const address = decode(href);
  if (address.startsWith("#")) return { type: "section", id: address.slice(1) };
  // Agents point to a line as in "docs/rules.md:12".
  const path = address.replace(/[?#].*$/, "").replace(/(:\d+)+$/, "");
  if (/^[a-z][\w+-]*:/i.test(path) || !/\.md$/i.test(path)) return null;
  return { type: "document", path };
}

/** Path relative to the project's folder, for a link found in a file of `folder`. */
export function resolvePath(path: string, folder: string, projectPath: string): string {
  const base = path.startsWith("/") ? "" : folder;
  const inProject = path.startsWith(`${projectPath}/`) ? path.slice(projectPath.length) : path;
  const parts: string[] = [];
  for (const part of `${base}/${inProject}`.split("/")) {
    if (part === "..") parts.pop();
    else if (part !== "" && part !== ".") parts.push(part);
  }
  return parts.join("/");
}

/** The id GitHub gives to a heading, which is what links to a section use. */
export function headingId(text: string): string {
  return text
    .trim()
    .toLowerCase()
    .replace(/[^\p{L}\p{N}\s_-]/gu, "")
    .replace(/\s/g, "-");
}

function decode(href: string): string {
  try {
    return decodeURIComponent(href);
  } catch {
    return href;
  }
}
