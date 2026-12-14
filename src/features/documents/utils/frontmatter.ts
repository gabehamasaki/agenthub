const FRONTMATTER = /^---\r?\n(\w[\s\S]*?)\r?\n---(?=\r?\n|$)/;

/** Shows the metadata at the top of a file as code; Markdown would read it as a heading. */
export function frontmatterAsCode(text: string): string {
  return text.replace(FRONTMATTER, (_, metadata: string) => `\`\`\`yaml\n${metadata}\n\`\`\``);
}
