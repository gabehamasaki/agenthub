export interface ChangelogRelease {
  version: string;
  date: string;
  /** Markdown of the release: the categories and their lines. */
  body: string;
}

const RELEASE_HEADING = /^## \[(\d+\.\d+\.\d+)\] - (\d{4}-\d{2}-\d{2})\s*$/;

/** Newest first, as written in CHANGELOG.md. The "Não lançado" section is not a release, so it is left out. */
export function parseChangelog(text: string): ChangelogRelease[] {
  const releases: ChangelogRelease[] = [];
  let lines: string[] = [];
  for (const line of text.split("\n")) {
    const heading = RELEASE_HEADING.exec(line);
    if (heading) {
      releases.push({ version: heading[1], date: heading[2], body: "" });
      lines = [];
      continue;
    }
    if (line.startsWith("## ")) {
      lines = [];
      continue;
    }
    const current = releases.at(-1);
    if (!current) continue;
    lines.push(line);
    current.body = lines.join("\n").trim();
  }
  return releases;
}
