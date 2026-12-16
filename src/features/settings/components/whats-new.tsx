import { Badge } from "hamasakis-ui/badge";
import { Window } from "hamasakis-ui/window";
import changelog from "../../../../CHANGELOG.md?raw";
import { Markdown } from "../../../components/markdown";
import { parseChangelog } from "../utils/parse-changelog";

const RELEASES = parseChangelog(changelog);

function formatDate(isoDate: string): string {
  const [year, month, day] = isoDate.split("-");
  return `${day}/${month}/${year}`;
}

/** What changed in each version. `currentVersion` is marked so it is clear where the user stands. */
export function WhatsNew({ currentVersion }: { currentVersion: string | undefined }) {
  return (
    <div className="whats-new">
      {RELEASES.map(({ version, date, body }) => (
        <Window key={version} title={`Versão ${version} · ${formatDate(date)}`} className="shrink-0">
          {version === currentVersion && <Badge variant="lamp" className="self-start">Você está aqui</Badge>}
          <Markdown text={body} onOpenDocument={() => undefined} />
        </Window>
      ))}
    </div>
  );
}
