/** The last part of a path, in the way of either system. */
export function baseName(path: string): string {
  return path.split(/[/\\]/).filter(Boolean).at(-1) ?? path;
}

/** The agents read an attachment by its path, so the message lists them after what the user wrote. */
export function withAttachments(description: string, paths: string[]): string {
  if (paths.length === 0) return description;
  const list = paths.map((path) => `- ${path}`).join("\n");
  const intro = description.trim() === "" ? "" : `${description.trimEnd()}\n\n`;
  return `${intro}Anexos:\n${list}`;
}

/** Adds the paths that are not there yet, keeping the order. */
export function addAttachments(current: string[], added: string[]): string[] {
  return [...new Set([...current, ...added])];
}
